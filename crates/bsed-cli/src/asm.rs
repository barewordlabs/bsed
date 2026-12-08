//! Standalone `bsed asm` (assemble) and `bsed disasm` (disassemble) commands,
//! plus shared disassembly formatting for `search --disasm`.
use std::io::Write;

use anyhow::{Context, Result, bail, ensure};
use bsed_lang::{DescribedInstruction, assembly_architectures};
use serde_json::json;

use crate::{
    args::{Asm, Disasm},
    assembly::{Programs, Sequence, header},
    color::{ColorConfig, Palette},
    container, files,
    input::WindowInput,
};

/// Disassemble all instructions spanning `bytes` under `arch`, resynchronizing
/// over undecodable bytes by emitting `.byte 0x..`.
pub fn disassemble_slice(arch: &str, bytes: &[u8]) -> Option<Vec<(usize, usize, String)>> {
    let backend = bsed_lang::active_backend()?;
    let info = backend.parse_architecture(arch)?;
    let step = info.alignment.max(1);
    let mut out = Vec::new();
    let mut at = 0usize;
    while at < bytes.len() {
        let rest = &bytes[at..];
        if let Some(DescribedInstruction { text, len }) =
            backend.describe_instruction(info.key, rest)
            && len > 0
            && len <= rest.len()
        {
            out.push((at, len, text));
            at += len;
        } else {
            let take = step.min(rest.len());
            let mut literal = String::from(".byte ");
            for (i, b) in rest[..take].iter().enumerate() {
                if i > 0 {
                    literal.push_str(", ");
                }
                use std::fmt::Write as _;
                let _ = write!(&mut literal, "{b:#04x}");
            }
            out.push((at, take, literal));
            at += take;
        }
    }
    Some(out)
}

pub fn run_asm(args: Asm, color: ColorConfig, out: &mut dyn Write) -> Result<()> {
    if args.list {
        return list_architectures(args.json, args.output.as_deref(), color, out);
    }
    let (source_name, source) = match &args.instructions {
        Some(text) if text != "-" => ("<command-line>", text.clone()),
        _ => {
            let bytes = files::read_all(std::path::Path::new("-"))?;
            (
                "<stdin>",
                String::from_utf8(bytes).context("assembly source on stdin must be valid UTF-8")?,
            )
        }
    };
    let sequence = Sequence::parse(&source)?;
    let instructions = sequence.instructions();
    ensure!(!instructions.is_empty(), "empty assembly input");

    let base = args.base;
    let assembled = sequence.bytes_with_hints_at_source(
        source_name,
        &source,
        args.arch.as_deref(),
        true,
        true,
        &[],
        false,
        base,
    )?;
    let result = match assembled {
        Programs::One(a) => a,
        Programs::Ambiguous(choices) => {
            let names = choices
                .iter()
                .map(|(name, _)| *name)
                .collect::<Vec<_>>()
                .join(", ");
            bail!(
                "ambiguous assembly ({names}); specify the target with --arch ARCH\n\
                 hint: pass `--arch ARCH` (run `bsed asm --list` to see all supported targets)"
            );
        }
    };
    let arch = result.arch.as_deref().unwrap_or("unknown");

    let palette = if args.raw || args.json {
        Palette::disabled()
    } else {
        color.for_output(args.output.as_deref())
    };

    files::output(args.output.as_deref(), out, None, |out| {
        if args.raw {
            out.write_all(&result.bytes)?;
            return Ok(());
        }
        if args.json {
            let mut items = Vec::with_capacity(instructions.len());
            let mut pc = base;
            for insn in instructions {
                let bytes = bsed_lang::assemble_instructions_at(arch, pc, [insn.as_str()])
                    .map_err(anyhow::Error::msg)?;
                let len = bytes.len();
                items.push(json!({
                    "address": pc,
                    "length": len,
                    "hex": hex::encode(&bytes),
                    "text": insn,
                }));
                pc = pc.wrapping_add(len as u64);
            }
            let obj = json!({
                "arch": arch,
                "base": base,
                "length": result.bytes.len(),
                "hex": hex::encode(&result.bytes),
                "instructions": items,
            });
            writeln!(out, "{obj}")?;
            return Ok(());
        }
        if args.spaced {
            let mut hex_str = String::with_capacity(result.bytes.len() * 3);
            for (i, b) in result.bytes.iter().enumerate() {
                if i > 0 {
                    hex_str.push(' ');
                }
                use std::fmt::Write as _;
                let _ = write!(&mut hex_str, "{b:02x}");
            }
            writeln!(out, "{}{hex_str}{}", palette.green(), palette.reset())?;
        } else {
            writeln!(
                out,
                "{}{}{}",
                palette.green(),
                hex::encode(&result.bytes),
                palette.reset()
            )?;
        }
        Ok(())
    })
}

fn list_architectures(
    as_json: bool,
    output: Option<&std::path::Path>,
    color: ColorConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let supported = assembly_architectures();
    let groups = crate::asm_diag::grouped_architecture_summary(supported);
    let palette = if as_json {
        Palette::disabled()
    } else {
        color.for_output(output)
    };
    files::output(output, out, None, |out| {
        if as_json {
            let families: Vec<serde_json::Value> = groups
                .iter()
                .map(|(family, archs)| {
                    json!({
                        "family": family,
                        "architectures": archs,
                    })
                })
                .collect();
            let obj = json!({
                "count": supported.len(),
                "families": families,
                "architectures": supported,
            });
            writeln!(out, "{obj}")?;
            return Ok(());
        }
        if supported.is_empty() {
            writeln!(
                out,
                "No assembly architectures are registered in this build (compiled without `builtin-isa`)."
            )?;
            return Ok(());
        }
        writeln!(
            out,
            "{}Supported assembly architectures ({} profiles, {} families):{}",
            palette.bold_green(),
            supported.len(),
            groups.len(),
            palette.reset()
        )?;
        for (family, archs) in &groups {
            let suffix = if *family == "x86"
                && bsed_lang::active_backend()
                    .is_some_and(|b| b.parse_architecture("x86_16").is_some())
                && !archs.contains(&"x86_16")
            {
                " (explicit: x86_16)"
            } else {
                ""
            };
            writeln!(
                out,
                "  {}{:<16}{} {}{suffix}",
                palette.yellow(),
                family,
                palette.reset(),
                archs.join(", ")
            )?;
        }
        if !supported.contains(&"z80") {
            writeln!(out)?;
            writeln!(
                out,
                "{}17 additional opt-in ISAs (amdgpu, arc32, avr, ebc, hexagon, loongarch, mcs51, mos6502, msp430, pic, sparc, systemz, tricore, v850, w65c816, xtensa, z80) are available via `cargo install --git https://github.com/barewordlabs/bsed bsed-all-isas` (`bsed-all`).{}",
                palette.dim(),
                palette.reset()
            )?;
        }
        Ok(())
    })
}

pub fn run_disasm(args: Disasm, color: ColorConfig, out: &mut dyn Write) -> Result<()> {
    let supported = assembly_architectures();
    if supported.is_empty() {
        bail!(
            "no assembly backend is registered in this build.\n\
             hint: install prebuilt bsed (https://github.com/barewordlabs/bsed) or compile with the default `builtin-isa` feature"
        );
    }

    let (start_offset, length, section_vma, section_arch) = if let Some(sec_name) = &args.section {
        let sec = container::resolve_section_for_arch(&args.input, sec_name, args.arch.as_deref())?;
        (sec.offset, Some(sec.size), Some(sec.vma), sec.arch)
    } else {
        (
            args.range.offset.unwrap_or(0),
            args.range.length,
            None,
            None,
        )
    };

    let requested_end = length.map_or(u64::MAX, |len| start_offset.saturating_add(len));
    let mut input = WindowInput::open(&args.input, start_offset..requested_end)?;
    let size = input.length();
    if let Some(total) = size {
        ensure!(
            start_offset <= total,
            "offset {start_offset:#x} exceeds file size {total:#x}"
        );
    }

    let arch_owned = if let Some(explicit) = &args.arch {
        if bsed_lang::active_backend().is_some_and(|b| b.parse_architecture(explicit).is_none()) {
            let extra = crate::diagnostic::unknown_arch_hint(explicit, supported)
                .map(|hint| format!("\n{hint}"))
                .unwrap_or_default();
            bail!(
                "unsupported architecture `{explicit}` (available: {}){extra}",
                supported.join(", ")
            );
        }
        explicit.clone()
    } else if let Some(arch) = section_arch {
        arch.to_owned()
    } else {
        let hints = header::probe(&mut input, size, true)?;
        let range = start_offset..requested_end.min(size.unwrap_or(u64::MAX));
        let names = hints.names(range);
        match names.as_slice() {
            [only] => only.clone(),
            [] => bail!("cannot infer architecture from input; specify --arch ARCH"),
            many => bail!(
                "multiple architectures in input ({}); specify --arch ARCH",
                many.join(", ")
            ),
        }
    };

    let backend = bsed_lang::active_backend().context("no assembly backend is registered")?;
    let info = backend
        .parse_architecture(&arch_owned)
        .with_context(|| format!("unsupported architecture `{arch_owned}`"))?;

    let bytes = input.read_window(requested_end)?.unwrap_or_default();
    let display_base = if let Some(base) = args.base {
        base
    } else if let Some(vma) = section_vma {
        vma
    } else if !files::stdin_path(&args.input) {
        std::fs::read(&args.input)
            .ok()
            .and_then(|all| container::resolve_vma_for_offset(&all, start_offset))
            .unwrap_or(start_offset)
    } else {
        start_offset
    };

    let palette = if args.json {
        Palette::disabled()
    } else {
        color.for_output(args.output.as_deref())
    };
    let step = info.alignment.max(1);
    let max_insns = args.count.unwrap_or(usize::MAX);

    files::output(args.output.as_deref(), out, None, |out| {
        let mut at = 0usize;
        let mut emitted = 0usize;
        while at < bytes.len() && emitted < max_insns {
            let rest = &bytes[at..];
            let file_off = start_offset + at as u64;
            let addr = display_base.wrapping_add(at as u64);
            let (len, text, valid) = if let Some(DescribedInstruction { text, len }) =
                backend.describe_instruction(info.key, rest)
                && len > 0
                && len <= rest.len()
            {
                (len, text, true)
            } else {
                let take = step.min(rest.len());
                let mut literal = String::from(".byte ");
                for (i, b) in rest[..take].iter().enumerate() {
                    if i > 0 {
                        literal.push_str(", ");
                    }
                    use std::fmt::Write as _;
                    let _ = write!(&mut literal, "{b:#04x}");
                }
                (take, literal, false)
            };
            let raw = &rest[..len];
            let hex_bytes = hex::encode(raw);
            if args.json {
                let row = json!({
                    "arch": info.key,
                    "offset": file_off,
                    "address": addr,
                    "length": len,
                    "hex": hex_bytes,
                    "text": text,
                    "valid": valid,
                });
                writeln!(out, "{row}")?;
            } else {
                let p = palette;
                let mut spaced = String::with_capacity(len * 3);
                for (i, b) in raw.iter().enumerate() {
                    if i > 0 {
                        spaced.push(' ');
                    }
                    use std::fmt::Write as _;
                    let _ = write!(&mut spaced, "{b:02x}");
                }
                let text_style = if valid { p.green() } else { p.gray() };
                writeln!(
                    out,
                    "{}{addr:08x}{}{}:{} {}{spaced:<24}{} {}{text}{}",
                    p.cyan(),
                    p.reset(),
                    p.dim(),
                    p.reset(),
                    p.dim(),
                    p.reset(),
                    text_style,
                    p.reset()
                )?;
            }
            at += len;
            emitted += 1;
        }
        Ok(())
    })
}
