use std::io::{Read, Write};

use anyhow::{Context, Result, ensure};

use super::{EditFile, Precondition, Preview, PreviewDisasm};
use crate::{
    args::Patch,
    assembly::{Assembled, Programs, Sequence, header::Hints},
    color::{ColorConfig, Palette},
    files,
    input::WindowInput,
    language,
};

mod write;

struct OffsetEdit<'a> {
    start: u64,
    end: u64,
    replacement: Assembled,
    expected: Option<&'a [u8]>,
    anchor: Option<u64>,
}

impl OffsetEdit<'_> {
    fn original<'a>(&self, bytes: &'a [u8], origin: u64) -> Result<&'a [u8]> {
        let start = usize::try_from(self.start - origin)?;
        let end = usize::try_from(self.end - origin)?;
        let before = bytes
            .get(start..end)
            .context("input ended inside the edit range")?;
        self.check_instructions(|anchor| Ok(&bytes[(anchor - origin) as usize..]))?;
        self.check_bytes(before)?;
        Ok(before)
    }

    fn check_instructions<R: Read>(&self, from: impl FnOnce(u64) -> Result<R>) -> Result<()> {
        if let Some(anchor) = self.anchor {
            let arch = self
                .replacement
                .arch
                .as_deref()
                .context("missing instruction architecture")?;
            ensure!(
                anchor <= self.start
                    && bsed_lang::is_instruction_span(
                        from(anchor)?,
                        arch,
                        anchor,
                        self.start,
                        self.end
                    )?,
                "edit {:#x}..{:#x} does not span complete instructions from {anchor:#x}",
                self.start,
                self.end
            );
        }
        Ok(())
    }

    fn check_bytes(&self, before: &[u8]) -> Result<()> {
        if let Some(expected) = self.expected {
            ensure!(
                before == expected,
                "original bytes at {:#x} differ: expected {}, found {}",
                self.start,
                hex::encode(expected),
                hex::encode(before)
            );
        }
        Ok(())
    }

    fn output_size(&self, size: u64) -> Result<u64> {
        (size - (self.end - self.start))
            .checked_add(self.replacement.bytes.len() as u64)
            .context("output size overflow")
    }

    #[allow(clippy::too_many_arguments)]
    fn preview(
        &self,
        args: &Patch,
        size: u64,
        before: &[u8],
        display_vma: Option<u64>,
        container_arch: Option<&'static str>,
        prepared: Option<&files::PreparedInput>,
        palette: Palette,
        out: &mut dyn Write,
    ) -> Result<()> {
        let bytes = &self.replacement.bytes;
        let after_size = self.output_size(size)?;
        let mut plan = Preview::new(args.input.display().to_string(), 1, size, after_size);
        if before != bytes {
            plan.change(self.start, before, bytes, None);
        }
        let json = args.options.destination.json;
        if json {
            plan.precondition = Some(Precondition::Bytes {
                offset: self.start,
                expected: before.to_vec(),
                arch: self.replacement.arch.clone(),
                code_start: self.anchor,
            });
        }
        let disasm = args.options.destination.disasm.then(|| {
            let explicit_arch = self
                .replacement
                .arch
                .as_deref()
                .or(args.language.arch.as_deref())
                .or(container_arch);
            if let Some(vma) = display_vma {
                if let Some(p) = prepared {
                    PreviewDisasm::for_prepared(
                        p,
                        explicit_arch,
                        Some(vma.wrapping_sub(self.start)),
                    )
                } else {
                    let mut d = PreviewDisasm::for_path(&args.input, explicit_arch);
                    d.vma_map = None;
                    d.vma_delta = Some(vma.wrapping_sub(self.start));
                    d
                }
            } else if let Some(p) = prepared {
                PreviewDisasm::for_prepared(p, explicit_arch, None)
            } else {
                PreviewDisasm::for_path(&args.input, explicit_arch)
            }
        });
        plan.print(json, disasm.as_ref(), palette, out)
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn patch(
    args: &Patch,
    start: u64,
    display_vma: Option<u64>,
    default_len: Option<u64>,
    container_arch: Option<&'static str>,
    mut prepared: Option<files::PreparedInput>,
    editing: Option<EditFile>,
    color: ColorConfig,
    out: &mut dyn Write,
) -> Result<()> {
    ensure!(
        args.asm
            || args.nop
            || args.vma.is_some()
            || args.symbol.is_some()
            || args.options.destination.disasm
            || args.language.arch.is_none(),
        "--arch with --at requires --asm, --nop, or --disasm"
    );
    let anchor = args.options.code_start;
    let expected = args
        .expect_bytes
        .as_deref()
        .map(|s| language::bytes_arg(s, args.text))
        .transpose()?;
    if args.options.destination.disasm
        && let Some(explicit) = args.language.arch.as_deref()
    {
        crate::asm::validate_arch_arg(explicit)?;
    }
    let remove = args
        .remove
        .or_else(|| expected.as_ref().map(|bytes| bytes.len() as u64))
        .or(if args.nop { default_len } else { None });

    let needs_container_probe = args.asm
        || args.options.destination.disasm
        || (args.nop && args.language.arch.is_none() && container_arch.is_none());
    if prepared.is_none()
        && editing.is_none()
        && files::stdin_path(&args.input)
        && needs_container_probe
        && !args.options.destination.in_place
    {
        prepared = Some(files::prepare_seekable(&args.input)?);
    }

    let asm_base = display_vma
        .or_else(|| {
            if let Some(p) = &prepared {
                crate::container::load_vma_map_input(p).and_then(|m| m.resolve(start))
            } else {
                crate::container::load_vma_map_file(&args.input).and_then(|m| m.resolve(start))
            }
        })
        .unwrap_or(start);

    let encodings = if args.nop {
        let width = remove.context(
            "--nop with --at/--vma requires --remove N or --expect-bytes HEX (or a sized --symbol)",
        )?;
        let arch = args
            .language
            .arch
            .clone()
            .or_else(|| container_arch.map(str::to_owned))
            .or_else(|| {
                let hints = if let Some(p) = &prepared {
                    p.region_reader()
                        .ok()
                        .and_then(|mut rr| {
                            crate::assembly::header::probe_for_offset(
                                &mut rr,
                                Some(p.len),
                                true,
                                Some(start),
                            )
                            .ok()
                            .map(|h| h.names(start..start.saturating_add(1)))
                        })
                        .unwrap_or_default()
                } else {
                    crate::assembly::header::probe_file_offset_hints(&args.input, start).0
                };
                (hints.len() == 1).then(|| hints[0].clone())
            })
            .context(
                "--nop requires an architecture (pass --arch ARCH or target an ELF/Mach-O/PE/Wasm binary)",
            )?;
        let bytes = bsed_lang::canonical_nop_fill(&arch, usize::try_from(width)?)
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        Programs::One(Assembled {
            arch: Some(arch),
            bytes,
        })
    } else {
        let text = args
            .replace
            .as_deref()
            .context("--at/--vma/--symbol requires --replace or --nop")?;
        if args.asm {
            let (hints, is_universal) =
                if args.language.arch.is_none() && !args.language.syntax_only {
                    if let Some(arch) = container_arch {
                        (vec![arch.to_owned()], false)
                    } else if let Some(p) = &prepared {
                        p.region_reader()
                            .ok()
                            .and_then(|mut rr| {
                                crate::assembly::header::probe_for_offset(
                                    &mut rr,
                                    Some(p.len),
                                    true,
                                    Some(start),
                                )
                                .ok()
                                .map(|h| {
                                    let universal = matches!(h, Hints::Universal(_));
                                    (h.names(start..start.saturating_add(1)), universal)
                                })
                            })
                            .unwrap_or_default()
                    } else {
                        crate::assembly::header::probe_file_offset_hints(&args.input, start)
                    }
                } else {
                    (Vec::new(), false)
                };
            Sequence::parse(text)?.bytes_with_hints_at_source(
                "<command-line>",
                text,
                args.language.arch.as_deref(),
                args.language.syntax_only,
                anchor.is_some(),
                &hints,
                is_universal,
                asm_base,
            )?
        } else {
            Programs::One(Assembled {
                arch: None,
                bytes: language::bytes_arg(text, args.text)?,
            })
        }
    };
    let resolve = |hints: &Hints, size: u64| -> Result<OffsetEdit<'_>> {
        let mut replacement = encodings.at_offset(hints, start, remove, size)?.clone();
        let width = remove.unwrap_or(replacement.bytes.len() as u64);
        if args.asm
            && !args.options.resize
            && (replacement.bytes.len() as u64) < width
            && let Some(arch) = replacement.arch.as_deref()
        {
            let pad_len = usize::try_from(width - replacement.bytes.len() as u64)?;
            let pad =
                bsed_lang::canonical_nop_fill(arch, pad_len).map_err(|e| anyhow::anyhow!("{e}"))?;
            replacement.bytes.extend_from_slice(&pad);
        }
        ensure!(
            args.options.resize || replacement.bytes.len() as u64 == width,
            "changing byte width requires --resize"
        );
        let end = start.checked_add(width).context("edit range overflows")?;
        ensure!(
            end <= size,
            "edit {start:#x}..{end:#x} exceeds file size {size:#x}"
        );
        Ok(OffsetEdit {
            start,
            end,
            replacement,
            expected: expected.as_deref(),
            anchor,
        })
    };

    let dest = &args.options.destination;
    if !dest.in_place && dest.output.is_none() {
        let origin = anchor.map_or(start, |a| a.min(start));
        let possible_end = start.saturating_add(remove.unwrap_or_else(|| encodings.max_width()));
        let mut input = match &prepared {
            Some(p) => p.window_input(origin..possible_end)?,
            None => WindowInput::open(&args.input, origin..possible_end)?,
        };
        let known_size = input.length();
        let hints = encodings.probe_offset(
            &mut input,
            known_size,
            anchor.is_some(),
            known_size.map(|_| start),
        )?;
        let size = input.measure_length()?;
        let plan = resolve(&hints, size)?;
        let bytes = input
            .read_window(plan.end)?
            .context("input ended before the edit")?;
        let palette = if dest.json {
            Palette::disabled()
        } else {
            color.stdout()
        };
        return plan.preview(
            args,
            size,
            plan.original(&bytes, origin)?,
            display_vma,
            container_arch,
            prepared.as_ref(),
            palette,
            out,
        );
    }

    write::apply(&args.input, prepared, editing, dest, out, |input, size| {
        let hints = encodings.probe_offset(input, Some(size), anchor.is_some(), Some(start))?;
        resolve(&hints, size)
    })
}
