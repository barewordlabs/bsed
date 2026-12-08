use std::io::{Read, Write};

use anyhow::{Context, Result, ensure};

use super::{Precondition, Preview};
use crate::{
    args::Patch,
    assembly::{Assembled, Programs, Sequence, header::Hints},
    color::{ColorConfig, Palette},
    input::WindowInput,
    language,
};

mod write;

struct OffsetEdit<'a> {
    start: u64,
    end: u64,
    replacement: &'a Assembled,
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

    fn preview(
        &self,
        args: &Patch,
        size: u64,
        before: &[u8],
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
        plan.print(json, palette, out)
    }
}

pub(super) fn patch(
    args: &Patch,
    start: u64,
    color: ColorConfig,
    out: &mut dyn Write,
) -> Result<()> {
    ensure!(
        args.asm || args.language.arch.is_none(),
        "--arch with --at requires --asm"
    );
    let text = args.replace.as_deref().context("--at requires --replace")?;
    let anchor = args.options.code_start;
    let encodings = if args.asm {
        let (hints, is_universal) = if args.language.arch.is_none() && !args.language.syntax_only {
            crate::assembly::header::probe_file_offset_hints(&args.input, start)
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
            start,
        )?
    } else {
        Programs::One(Assembled {
            arch: None,
            bytes: language::bytes_arg(text, args.text)?,
        })
    };
    let expected = args
        .expect_bytes
        .as_deref()
        .map(|s| language::bytes_arg(s, args.text))
        .transpose()?;
    let remove = args
        .remove
        .or_else(|| expected.as_ref().map(|bytes| bytes.len() as u64));
    let resolve = |hints: &Hints, size: u64| -> Result<OffsetEdit<'_>> {
        let replacement = encodings.at_offset(hints, start, remove, size)?;
        let width = remove.unwrap_or(replacement.bytes.len() as u64);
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
        // On a pipe the header may come after the edit. Keep at most the bytes
        // any candidate could need until the dialect and total size are known.
        let possible_end = start.saturating_add(remove.unwrap_or_else(|| encodings.max_width()));
        let mut input = WindowInput::open(&args.input, origin..possible_end)?;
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
        return plan.preview(args, size, plan.original(&bytes, origin)?, palette, out);
    }

    write::apply(&args.input, dest, out, |input, size| {
        let hints = encodings.probe_offset(input, Some(size), anchor.is_some(), Some(start))?;
        resolve(&hints, size)
    })
}
