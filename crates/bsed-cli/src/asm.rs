//! Standalone `bsed asm` (assemble) and `bsed disasm` (disassemble) commands,
//! plus shared disassembly formatting for `search --disasm`.
use std::io::Write;

use anyhow::{Context, Result, bail, ensure};
use bsed_lang::{ClassKind, DescribedInstruction, assembly_architectures};
use serde_json::json;

use crate::{
    args::{Asm, Disasm},
    assembly::{Programs, Sequence, header},
    color::{ColorConfig, Palette},
    container, files,
    input::WindowInput,
};

/// Zero-allocation streaming disassembly of `bytes` starting at `base_address`
/// under `arch`, writing either `; `-joined text (`json_array == false`) or a
/// JSON string array (`json_array == true`) directly to `out`.
/// Returns `Ok(false)` when `arch` is unsupported or no backend is registered.
pub fn write_disasm_slice(
    arch: &str,
    bytes: &[u8],
    base_address: u64,
    json_array: bool,
    scratch: &mut String,
    out: &mut dyn Write,
) -> std::io::Result<bool> {
    let Some(backend) = bsed_lang::active_backend() else {
        return Ok(false);
    };
    let Some(info) = backend.parse_architecture(arch) else {
        return Ok(false);
    };
    let step = info.alignment.max(1);
    if json_array {
        out.write_all(b"[")?;
    }
    let mut at = 0usize;
    let mut first = true;
    while at < bytes.len() {
        let rest = &bytes[at..];
        let addr = base_address.wrapping_add(at as u64);
        scratch.clear();
        let consumed = if let Some(len) =
            backend.describe_instruction_at_into(info.key, rest, addr, scratch)
            && len > 0
            && len <= rest.len()
        {
            len
        } else {
            let take = step.min(rest.len());
            scratch.clear();
            scratch.push_str(".byte ");
            for (i, b) in rest[..take].iter().enumerate() {
                if i > 0 {
                    scratch.push_str(", ");
                }
                use std::fmt::Write as _;
                let _ = write!(scratch, "{b:#04x}");
            }
            take
        };
        if !first {
            out.write_all(if json_array { b"," } else { b"; " })?;
        }
        first = false;
        if json_array {
            write_json_escaped(out, scratch)?;
        } else {
            out.write_all(scratch.as_bytes())?;
        }
        at += consumed;
    }
    if json_array {
        out.write_all(b"]")?;
    }
    Ok(true)
}

fn write_json_escaped(out: &mut dyn Write, text: &str) -> std::io::Result<()> {
    out.write_all(b"\"")?;
    let mut last = 0usize;
    for (i, b) in text.bytes().enumerate() {
        let esc = match b {
            b'"' => Some(b"\\\"".as_slice()),
            b'\\' => Some(b"\\\\".as_slice()),
            b'\n' => Some(b"\\n".as_slice()),
            b'\r' => Some(b"\\r".as_slice()),
            b'\t' => Some(b"\\t".as_slice()),
            0..=0x1f => {
                if i > last {
                    out.write_all(&text.as_bytes()[last..i])?;
                }
                write!(out, "\\u{b:04x}")?;
                last = i + 1;
                continue;
            }
            _ => None,
        };
        if let Some(esc) = esc {
            if i > last {
                out.write_all(&text.as_bytes()[last..i])?;
            }
            out.write_all(esc)?;
            last = i + 1;
        }
    }
    if last < text.len() {
        out.write_all(&text.as_bytes()[last..])?;
    }
    out.write_all(b"\"")
}

/// Disassemble all instructions spanning `bytes` starting at `base_address`
/// under `arch`, resynchronizing over undecodable bytes by emitting `.byte 0x..`.
pub fn disassemble_slice(
    arch: &str,
    bytes: &[u8],
    base_address: u64,
) -> Option<Vec<(usize, usize, String)>> {
    let backend = bsed_lang::active_backend()?;
    let info = backend.parse_architecture(arch)?;
    let step = info.alignment.max(1);
    let mut out = Vec::new();
    let mut at = 0usize;
    while at < bytes.len() {
        let rest = &bytes[at..];
        let addr = base_address.wrapping_add(at as u64);
        if let Some(DescribedInstruction { text, len }) =
            backend.describe_instruction_at(info.key, rest, addr)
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
    if args.classes {
        return list_classes(&args, color, out);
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
            let explicit_arches: Vec<&'static str> = if bsed_lang::active_backend()
                .is_some_and(|b| b.parse_architecture("x86_16").is_some())
                && !supported.contains(&"x86_16")
            {
                vec!["x86_16"]
            } else {
                Vec::new()
            };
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
                "explicit_architectures": explicit_arches,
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

fn class_kind_str(kind: ClassKind) -> &'static str {
    match kind {
        ClassKind::Register => "register",
        ClassKind::Integer => "integer",
        ClassKind::Other => "other",
    }
}

fn sample_values_for_class(
    backend: &dyn bsed_lang::AssemblyBackend,
    arch: &str,
    class: &str,
) -> Vec<String> {
    let probes: &[i128] = if class == "fpimm" {
        &[
            0.0_f64.to_bits() as i128,
            0.5_f64.to_bits() as i128,
            1.0_f64.to_bits() as i128,
            2.0_f64.to_bits() as i128,
        ]
    } else {
        &[0, 1, 2, 7, 15, 31]
    };
    let mut samples = Vec::new();
    for &probe in probes {
        if let Some(text) = backend.format_template_value(arch, class, probe)
            && !text.trim().is_empty()
            && !text.contains("**")
            && text.len() <= 24
            && !samples.contains(&text)
        {
            samples.push(text);
            if samples.len() >= 4 {
                break;
            }
        }
    }
    samples
}

fn list_classes(args: &Asm, color: ColorConfig, out: &mut dyn Write) -> Result<()> {
    let supported = assembly_architectures();
    if supported.is_empty() {
        bail!(
            "no assembly backend is registered in this build.\n\
             hint: compile with the default `builtin-isa` feature"
        );
    }
    let backend = bsed_lang::active_backend().context("no assembly backend is registered")?;
    let arch_arg = args.arch.as_deref().with_context(|| {
        "specify `--arch ARCH` with `--classes` (run `bsed asm --list` to see available targets)"
    })?;
    let info = backend.parse_architecture(arch_arg).with_context(|| {
        let extra = crate::diagnostic::unknown_arch_hint(arch_arg, supported)
            .map(|h| format!("\n{h}"))
            .unwrap_or_default();
        format!(
            "unsupported architecture `{arch_arg}` (available: {}){extra}",
            supported.join(", ")
        )
    })?;

    let palette = if args.json {
        Palette::disabled()
    } else {
        color.for_output(args.output.as_deref())
    };

    if let Some(text) = args.instructions.as_deref() {
        let seq = Sequence::parse(text)?;
        let insns = seq.instructions();
        ensure!(!insns.is_empty(), "empty assembly template");
        let mut compiled = Vec::with_capacity(insns.len());
        for insn in insns {
            let tpl = backend
                .parse_template_at(info.key, insn, args.base)
                .map_err(|e| anyhow::anyhow!("`{insn}`: {}", e.message))?;
            compiled.push((insn.as_str(), tpl));
        }
        return files::output(args.output.as_deref(), out, None, |out| {
            if args.json {
                let items: Vec<serde_json::Value> = compiled
                    .iter()
                    .map(|(insn, tpl)| {
                        let holes: Vec<serde_json::Value> = tpl
                            .holes()
                            .iter()
                            .map(|h| {
                                let domains: Vec<serde_json::Value> = h
                                    .domains
                                    .iter()
                                    .map(|d| {
                                        json!({
                                            "class": d.class,
                                            "min": d.domain.min.to_string(),
                                            "max": d.domain.max.to_string(),
                                            "step": d.domain.step.to_string(),
                                            "exact": d.domain.exact,
                                        })
                                    })
                                    .collect();
                                json!({
                                    "name": h.name,
                                    "classes": h.classes,
                                    "domains": domains,
                                })
                            })
                            .collect();
                        json!({
                            "instruction": insn,
                            "holes": holes,
                        })
                    })
                    .collect();
                writeln!(
                    out,
                    "{}",
                    serde_json::to_string_pretty(&json!({
                        "arch": info.key,
                        "templates": items,
                    }))?
                )?;
                return Ok(());
            }
            let p = palette;
            writeln!(
                out,
                "{}Template hole inspection ({}):{}",
                p.bold_green(),
                info.key,
                p.reset()
            )?;
            for (insn, tpl) in &compiled {
                writeln!(out, "  {}{insn}{}", p.yellow(), p.reset())?;
                if tpl.holes().is_empty() {
                    writeln!(out, "    {}(no capture holes){}", p.dim(), p.reset())?;
                }
                for hole in tpl.holes() {
                    writeln!(
                        out,
                        "    {}${}{}  classes: {}{}{}",
                        p.cyan(),
                        hole.name,
                        p.reset(),
                        p.green(),
                        hole.classes.join(", "),
                        p.reset()
                    )?;
                    for dom in &hole.domains {
                        writeln!(
                            out,
                            "      {}{}:{} {}..={} (step {}{})",
                            p.dim(),
                            dom.class,
                            p.reset(),
                            dom.domain.min,
                            dom.domain.max,
                            dom.domain.step,
                            if dom.domain.exact { "" } else { ", bound" }
                        )?;
                    }
                }
            }
            Ok(())
        });
    }

    let classes = backend.template_classes(info.key);
    files::output(args.output.as_deref(), out, None, |out| {
        if args.json {
            let entries: Vec<serde_json::Value> = classes
                .iter()
                .map(|&name| {
                    let meta = backend.template_class_info(info.key, name);
                    let samples = sample_values_for_class(backend, info.key, name);
                    json!({
                        "name": name,
                        "kind": meta.as_ref().map(|m| class_kind_str(m.kind)).unwrap_or("other"),
                        "summary": meta.as_ref().map(|m| m.summary).unwrap_or(""),
                        "examples": samples,
                    })
                })
                .collect();
            writeln!(
                out,
                "{}",
                serde_json::to_string_pretty(&json!({
                    "arch": info.key,
                    "alignment": info.alignment,
                    "count": classes.len(),
                    "classes": entries,
                }))?
            )?;
            return Ok(());
        }
        let p = palette;
        writeln!(
            out,
            "{}Operand classes for {} ({} classes, align {}):{}",
            p.bold_green(),
            info.key,
            classes.len(),
            info.alignment,
            p.reset()
        )?;
        writeln!(
            out,
            "  {}{:<22} {:<10} {:<24} SUMMARY{}",
            p.dim(),
            "CLASS",
            "KIND",
            "EXAMPLES",
            p.reset()
        )?;
        for &name in classes {
            let meta = backend.template_class_info(info.key, name);
            let kind = meta
                .as_ref()
                .map(|m| class_kind_str(m.kind))
                .unwrap_or("other");
            let summary = meta.as_ref().map(|m| m.summary).unwrap_or("");
            let samples = sample_values_for_class(backend, info.key, name).join(", ");
            writeln!(
                out,
                "  {}{:<22}{} {}{:<10}{} {}{:<24}{} {}",
                p.yellow(),
                name,
                p.reset(),
                p.cyan(),
                kind,
                p.reset(),
                p.green(),
                samples,
                p.reset(),
                summary
            )?;
        }
        Ok(())
    })
}

fn find_data_in_code(
    ranges: &[container::DataInCodeRange],
    offset: u64,
) -> Option<container::DataInCodeRange> {
    let idx = ranges.partition_point(|r| r.file_end <= offset);
    let r = ranges.get(idx)?;
    (offset >= r.file_start && offset < r.file_end).then_some(*r)
}

fn extract_hex_target(text: &str) -> Option<u64> {
    let mut parts = text.split_whitespace();
    let mnem = parts.next()?;
    let is_addr_insn = mnem.eq_ignore_ascii_case("b")
        || mnem.eq_ignore_ascii_case("bl")
        || mnem.eq_ignore_ascii_case("br")
        || mnem.eq_ignore_ascii_case("bc")
        || mnem.eq_ignore_ascii_case("beq")
        || mnem.eq_ignore_ascii_case("bne")
        || mnem.eq_ignore_ascii_case("blt")
        || mnem.eq_ignore_ascii_case("bge")
        || mnem.eq_ignore_ascii_case("ble")
        || mnem.eq_ignore_ascii_case("bgt")
        || mnem.eq_ignore_ascii_case("bltu")
        || mnem.eq_ignore_ascii_case("bgeu")
        || mnem.eq_ignore_ascii_case("blez")
        || mnem.eq_ignore_ascii_case("bgtz")
        || mnem.eq_ignore_ascii_case("bltz")
        || mnem.eq_ignore_ascii_case("bgez")
        || mnem.eq_ignore_ascii_case("adr")
        || mnem.eq_ignore_ascii_case("adrp")
        || mnem.eq_ignore_ascii_case("call")
        || mnem.eq_ignore_ascii_case("jmp")
        || mnem.eq_ignore_ascii_case("lea")
        || mnem.eq_ignore_ascii_case("jal")
        || mnem.eq_ignore_ascii_case("j")
        || mnem.eq_ignore_ascii_case("cbz")
        || mnem.eq_ignore_ascii_case("cbnz")
        || mnem.eq_ignore_ascii_case("tbz")
        || mnem.eq_ignore_ascii_case("tbnz")
        || mnem.get(..2).is_some_and(|p| p.eq_ignore_ascii_case("b."))
        || (mnem.len() <= 5
            && mnem
                .as_bytes()
                .first()
                .is_some_and(|&b| b == b'j' || b == b'J'));
    if !is_addr_insn {
        return None;
    }
    for tok in parts {
        let cleaned = tok.trim_matches(|c: char| matches!(c, ',' | '#' | '[' | ']' | '(' | ')'));
        if let Some(hex_digits) = cleaned
            .strip_prefix("0x")
            .or_else(|| cleaned.strip_prefix("0X"))
            && let Ok(val) = u64::from_str_radix(hex_digits, 16)
            && val >= 0x100
        {
            return Some(val);
        }
    }
    None
}

/// Validate an explicit `--arch` argument against the registered assembly
/// backend, returning its canonical architecture key or an actionable error.
pub fn validate_arch_arg(explicit: &str) -> Result<&'static str> {
    let supported = assembly_architectures();
    let Some(backend) = bsed_lang::active_backend() else {
        bail!(
            "no assembly backend is registered in this build.\n\
             hint: install prebuilt bsed (https://github.com/barewordlabs/bsed) or compile with the default `builtin-isa` feature"
        );
    };
    if let Some(info) = backend.parse_architecture(explicit) {
        return Ok(info.key);
    }
    let extra = crate::diagnostic::unknown_arch_hint(explicit, supported)
        .map(|hint| format!("\n{hint}"))
        .unwrap_or_default();
    bail!(
        "unsupported architecture `{explicit}` (available: {}){extra}",
        supported.join(", ")
    );
}

pub fn run_disasm(args: Disasm, color: ColorConfig, out: &mut dyn Write) -> Result<()> {
    let supported = assembly_architectures();
    if supported.is_empty() {
        bail!(
            "no assembly backend is registered in this build.\n\
             hint: install prebuilt bsed (https://github.com/barewordlabs/bsed) or compile with the default `builtin-isa` feature"
        );
    }

    let (start_offset, length, section_vma, section_arch, prepared) =
        if let Some(sec_name) = &args.section {
            let prepared = files::prepare_seekable(&args.input)?;
            let sec = container::resolve_section_input(
                &prepared,
                &args.input,
                sec_name,
                args.arch.as_deref(),
            )?;
            let (abs_offset, eff_len, eff_vma) = container::apply_section_range(
                &sec,
                args.range.offset.unwrap_or(0),
                args.range.length,
            )?;
            (
                abs_offset,
                Some(eff_len),
                Some(eff_vma),
                sec.arch,
                Some(prepared),
            )
        } else if let Some(vma) = args.vma {
            let prepared = files::prepare_seekable(&args.input)?;
            let resolved =
                container::resolve_vma_input(&prepared, &args.input, vma, args.arch.as_deref())?;
            let eff_len = args
                .range
                .length
                .map_or(resolved.remaining, |l| l.min(resolved.remaining));
            (
                resolved.file_offset,
                Some(eff_len),
                Some(resolved.vma),
                resolved.arch,
                Some(prepared),
            )
        } else if let Some(sym_name) = &args.symbol {
            let prepared = files::prepare_seekable(&args.input)?;
            let sym = container::resolve_symbol_input(
                &prepared,
                &args.input,
                sym_name,
                args.arch.as_deref(),
            )?;
            let eff_len = match (args.range.length, sym.size) {
                (Some(req), Some(sz)) => Some(req.min(sz)),
                (Some(req), None) => Some(req),
                (None, Some(sz)) => Some(sz),
                (None, None) => None,
            };
            (
                sym.file_offset,
                eff_len,
                Some(sym.vma),
                sym.arch,
                Some(prepared),
            )
        } else {
            (
                args.range.offset.unwrap_or(0),
                args.range.length,
                None,
                None,
                None,
            )
        };

    let requested_end = length.map_or(u64::MAX, |len| start_offset.saturating_add(len));
    let mut input = if let Some(prepared) = &prepared {
        prepared.window_input(start_offset..requested_end)?
    } else {
        WindowInput::open(&args.input, start_offset..requested_end)?
    };
    let size = input.length();
    if let Some(total) = size {
        ensure!(
            start_offset <= total,
            "offset {start_offset:#x} exceeds file size {total:#x}"
        );
    }
    let mut pipe_vma_map =
        if prepared.is_none() && args.base.is_none() && section_vma.is_none() && size.is_none() {
            let (prefix, complete) =
                input.peek_pipe_prefix(crate::input::PIPE_HEADER_PREFIX_BYTES)?;
            container::load_vma_map_prefix(prefix, complete)
        } else {
            None
        };

    let arch_owned = if let Some(explicit) = &args.arch {
        validate_arch_arg(explicit)?;
        explicit.clone()
    } else if let Some(arch) = section_arch {
        arch.to_owned()
    } else {
        let hints = header::probe(&mut input, size, true)?;
        let range = start_offset..requested_end.min(size.unwrap_or(u64::MAX));
        let mut names = hints.names(range);
        if names.len() > 1 && args.range.offset.is_some() && length.is_none() {
            let point = hints.names(start_offset..start_offset.saturating_add(1));
            if point.len() == 1 {
                names = point;
            }
        }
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

    if let Some(map) = pipe_vma_map.as_mut()
        && map.has_pending_slices()
    {
        input.advance_to_window_observing(|off, chunk| map.ingest_stream_bytes(off, chunk))?;
    }

    let owned_view = prepared
        .is_none()
        .then(|| input.try_prepared_view())
        .flatten();
    let metadata_view = prepared.as_ref().or(owned_view.as_ref());
    let display_base = if let Some(base) = args.base {
        base
    } else if let Some(vma) = section_vma {
        vma
    } else if let Some(view) = metadata_view {
        container::resolve_vma_for_offset_input(view, start_offset).unwrap_or(start_offset)
    } else if let Some(map) = &pipe_vma_map {
        map.resolve(start_offset).unwrap_or(start_offset)
    } else {
        start_offset
    };

    let data_in_code = metadata_view
        .map(|view| {
            container::load_data_in_code_for_offset_input(
                view,
                start_offset,
                args.arch.as_deref().or(Some(info.key)),
            )
        })
        .unwrap_or_default();
    let symbols = if args.no_symbols {
        container::DisasmSymbols::default()
    } else {
        metadata_view
            .map(|view| {
                container::load_disasm_symbols_for_offset_input(
                    view,
                    start_offset,
                    args.arch.as_deref().or(Some(info.key)),
                )
            })
            .unwrap_or_default()
    };

    let wasm_bodies =
        if args.section.as_deref() == Some("code") && matches!(info.key, "wasm32" | "wasm64") {
            metadata_view
                .map(container::load_wasm_code_bodies_input)
                .unwrap_or_default()
        } else {
            Vec::new()
        };

    let mut reader = input.into_window_reader(requested_end)?;
    let palette = if args.json {
        Palette::disabled()
    } else {
        color.for_output(args.output.as_deref())
    };
    let step = info.alignment.max(1);
    let max_insns = args.count.unwrap_or(usize::MAX);

    const CHUNK: usize = 64 * 1024;
    const REFILL_LOW: usize = 4096;
    let initial_target = if max_insns < usize::MAX {
        max_insns.saturating_mul(16).clamp(REFILL_LOW, CHUNK)
    } else {
        CHUNK
    };

    #[derive(serde::Serialize)]
    struct DisasmRow<'a> {
        arch: &'a str,
        offset: u64,
        address: u64,
        length: usize,
        hex: &'a str,
        text: &'a str,
        valid: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        data_in_code: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        symbol: Option<&'a str>,
        #[serde(skip_serializing_if = "Option::is_none")]
        target_symbol: Option<&'a str>,
    }
    const HEX_DIGITS: &[u8; 16] = b"0123456789abcdef";
    const OUT_FLUSH_THRESHOLD: usize = 60 * 1024;
    #[inline]
    fn push_hex_u64_min8(buf: &mut Vec<u8>, value: u64) {
        let mut digits = [b'0'; 16];
        let mut v = value;
        let mut at = 16usize;
        while v != 0 {
            at -= 1;
            digits[at] = HEX_DIGITS[(v & 0xf) as usize];
            v >>= 4;
        }
        buf.extend_from_slice(&digits[at.min(8)..]);
    }

    files::output(args.output.as_deref(), out, None, |out| {
        let mut out_buf = Vec::with_capacity(64 * 1024);
        let mut buf = Vec::with_capacity(initial_target);
        let mut text_buf = String::with_capacity(64);
        let mut hex_buf = String::with_capacity(64);
        let mut at = 0usize;
        let mut file_off = start_offset;
        let mut emitted = 0usize;
        let mut eof = false;
        let has_symbols = !symbols.is_empty();
        let has_dic = !data_in_code.is_empty();
        let has_wasm_bodies = !wasm_bodies.is_empty();
        // Sorted symbol VMAs so variable-length decoding (e.g. x86/x86_64) never
        // fuses alignment padding bytes across a known function entry point.
        let sym_addrs: Vec<u64> = if step == 1 && has_symbols {
            symbols.sorted_addrs()
        } else {
            Vec::new()
        };
        let mut sym_idx = sym_addrs.partition_point(|&s| s <= display_base);
        let mut wasm_body_idx = wasm_bodies.partition_point(|b| b.end_offset <= file_off);

        while emitted < max_insns {
            if has_wasm_bodies {
                while wasm_bodies
                    .get(wasm_body_idx)
                    .is_some_and(|b| b.end_offset <= file_off)
                {
                    wasm_body_idx += 1;
                }
                let Some(body) = wasm_bodies.get(wasm_body_idx) else {
                    break;
                };
                if file_off < body.expr_offset {
                    let mut skip = body.expr_offset - file_off;
                    let avail = (buf.len() - at) as u64;
                    if skip <= avail {
                        at += skip as usize;
                        file_off = body.expr_offset;
                    } else {
                        skip -= avail;
                        buf.clear();
                        at = 0;
                        let mut discard = [0u8; 4096];
                        while skip > 0 {
                            let want = (skip as usize).min(discard.len());
                            match reader.read(&mut discard[..want]) {
                                Ok(0) => {
                                    eof = true;
                                    break;
                                }
                                Ok(n) => skip -= n as u64,
                                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                                Err(e) => return Err(e.into()),
                            }
                        }
                        if eof && skip > 0 {
                            break;
                        }
                        file_off = body.expr_offset;
                    }
                    continue;
                }
            }
            if !eof && buf.len() - at < REFILL_LOW {
                if at > 0 {
                    let rem = buf.len() - at;
                    buf.copy_within(at.., 0);
                    buf.truncate(rem);
                    at = 0;
                }
                let fill_target = if emitted == 0 { initial_target } else { CHUNK };
                while buf.len() < fill_target {
                    let old_len = buf.len();
                    let want = fill_target - old_len;
                    buf.resize(old_len + want, 0);
                    match reader.read(&mut buf[old_len..]) {
                        Ok(0) => {
                            buf.truncate(old_len);
                            eof = true;
                            break;
                        }
                        Ok(n) => {
                            buf.truncate(old_len + n);
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {
                            buf.truncate(old_len);
                        }
                        Err(e) => return Err(e.into()),
                    }
                }
            }
            if at >= buf.len() {
                break;
            }
            let rest = &buf[at..];
            let addr = display_base.wrapping_add(file_off - start_offset);
            let sym_here = symbols.get(addr);
            while sym_addrs.get(sym_idx).is_some_and(|&s| s <= addr) {
                sym_idx += 1;
            }
            let mut decode_slice = if let Some(&next_sym) = sym_addrs.get(sym_idx) {
                let limit = usize::try_from(next_sym - addr)
                    .unwrap_or(rest.len())
                    .min(rest.len());
                &rest[..limit]
            } else {
                rest
            };
            if let Some(body) = wasm_bodies.get(wasm_body_idx) {
                let body_rem = usize::try_from(body.end_offset.saturating_sub(file_off))
                    .unwrap_or(decode_slice.len())
                    .min(decode_slice.len());
                decode_slice = &decode_slice[..body_rem];
            }

            let (len, valid, is_data_in_code) = if has_dic
                && let Some(dic) = find_data_in_code(&data_in_code, file_off)
            {
                let take = (dic.file_end - file_off)
                    .min(dic.unit as u64)
                    .min(rest.len() as u64) as usize;
                let take = take.max(1);
                text_buf.clear();
                use std::fmt::Write as _;
                match take {
                    4 => {
                        let val = u32::from_le_bytes(rest[..4].try_into().expect("4 bytes"));
                        let _ = write!(&mut text_buf, ".long {val:#010x} ; {}", dic.label);
                    }
                    2 => {
                        let val = u16::from_le_bytes(rest[..2].try_into().expect("2 bytes"));
                        let _ = write!(&mut text_buf, ".short {val:#06x} ; {}", dic.label);
                    }
                    _ => {
                        text_buf.push_str(".byte ");
                        for (i, &b) in rest[..take].iter().enumerate() {
                            if i > 0 {
                                text_buf.push_str(", ");
                            }
                            text_buf.push_str("0x");
                            text_buf.push(HEX_DIGITS[(b >> 4) as usize] as char);
                            text_buf.push(HEX_DIGITS[(b & 0x0f) as usize] as char);
                        }
                        let _ = write!(&mut text_buf, " ; {}", dic.label);
                    }
                }
                (take, false, true)
            } else if let Some(len) =
                backend.describe_instruction_at_into(info.key, decode_slice, addr, &mut text_buf)
                && len > 0
                && len <= decode_slice.len()
            {
                (len, true, false)
            } else {
                let take = step.min(rest.len());
                text_buf.clear();
                text_buf.push_str(".byte ");
                for (i, &b) in rest[..take].iter().enumerate() {
                    if i > 0 {
                        text_buf.push_str(", ");
                    }
                    text_buf.push_str("0x");
                    text_buf.push(HEX_DIGITS[(b >> 4) as usize] as char);
                    text_buf.push(HEX_DIGITS[(b & 0x0f) as usize] as char);
                }
                (take, false, false)
            };

            let target_sym = if valid && has_symbols {
                extract_hex_target(&text_buf).and_then(|target| symbols.get(target))
            } else {
                None
            };

            let raw = &rest[..len];
            if args.json {
                hex_buf.clear();
                for &b in raw {
                    hex_buf.push(HEX_DIGITS[(b >> 4) as usize] as char);
                    hex_buf.push(HEX_DIGITS[(b & 0x0f) as usize] as char);
                }
                let row = DisasmRow {
                    arch: info.key,
                    offset: file_off,
                    address: addr,
                    length: len,
                    hex: &hex_buf,
                    text: &text_buf,
                    valid,
                    data_in_code: is_data_in_code.then_some(true),
                    symbol: sym_here,
                    target_symbol: target_sym,
                };
                serde_json::to_writer(&mut out_buf, &row)?;
                out_buf.push(b'\n');
            } else {
                let p = palette;
                if let Some(sym) = sym_here {
                    if emitted > 0 {
                        out_buf.push(b'\n');
                    }
                    if let Some(locals) = wasm_bodies
                        .get(wasm_body_idx)
                        .filter(|b| b.expr_offset == file_off && b.local_count > 0)
                        .map(|b| b.local_count)
                    {
                        writeln!(
                            out_buf,
                            "{}{addr:08x}{} {}<{sym}>:{}  {}; {locals} local{}{}",
                            p.dim(),
                            p.reset(),
                            p.yellow(),
                            p.reset(),
                            p.gray(),
                            if locals == 1 { "" } else { "s" },
                            p.reset()
                        )?;
                    } else {
                        writeln!(
                            out_buf,
                            "{}{addr:08x}{} {}<{sym}>:{}",
                            p.dim(),
                            p.reset(),
                            p.yellow(),
                            p.reset()
                        )?;
                    }
                }
                if !p.enabled {
                    push_hex_u64_min8(&mut out_buf, addr);
                    out_buf.extend_from_slice(b": ");
                    let hex_start = out_buf.len();
                    for (i, &b) in raw.iter().enumerate() {
                        if i > 0 {
                            out_buf.push(b' ');
                        }
                        out_buf.push(HEX_DIGITS[(b >> 4) as usize]);
                        out_buf.push(HEX_DIGITS[(b & 0x0f) as usize]);
                    }
                    let hex_len = out_buf.len() - hex_start;
                    let pad = 24usize.saturating_sub(hex_len) + 1;
                    out_buf.resize(out_buf.len() + pad, b' ');
                    out_buf.extend_from_slice(text_buf.as_bytes());
                    if let Some(target) = target_sym {
                        out_buf.extend_from_slice(b"  ; <");
                        out_buf.extend_from_slice(target.as_bytes());
                        out_buf.push(b'>');
                    }
                    out_buf.push(b'\n');
                } else {
                    out_buf.extend_from_slice(p.cyan().as_bytes());
                    push_hex_u64_min8(&mut out_buf, addr);
                    out_buf.extend_from_slice(p.reset().as_bytes());
                    out_buf.extend_from_slice(p.dim().as_bytes());
                    out_buf.push(b':');
                    out_buf.extend_from_slice(p.reset().as_bytes());
                    out_buf.push(b' ');
                    out_buf.extend_from_slice(p.dim().as_bytes());
                    let hex_start = out_buf.len();
                    for (i, &b) in raw.iter().enumerate() {
                        if i > 0 {
                            out_buf.push(b' ');
                        }
                        out_buf.push(HEX_DIGITS[(b >> 4) as usize]);
                        out_buf.push(HEX_DIGITS[(b & 0x0f) as usize]);
                    }
                    let hex_len = out_buf.len() - hex_start;
                    let pad = 24usize.saturating_sub(hex_len);
                    out_buf.resize(out_buf.len() + pad, b' ');
                    out_buf.extend_from_slice(p.reset().as_bytes());
                    out_buf.push(b' ');
                    let text_style = if valid { p.green() } else { p.gray() };
                    out_buf.extend_from_slice(text_style.as_bytes());
                    out_buf.extend_from_slice(text_buf.as_bytes());
                    out_buf.extend_from_slice(p.reset().as_bytes());
                    if let Some(target) = target_sym {
                        out_buf.extend_from_slice(b"  ");
                        out_buf.extend_from_slice(p.gray().as_bytes());
                        out_buf.extend_from_slice(b"; <");
                        out_buf.extend_from_slice(target.as_bytes());
                        out_buf.push(b'>');
                        out_buf.extend_from_slice(p.reset().as_bytes());
                    }
                    out_buf.push(b'\n');
                }
            }
            if out_buf.len() >= OUT_FLUSH_THRESHOLD {
                out.write_all(&out_buf)?;
                out_buf.clear();
            }
            at += len;
            file_off += len as u64;
            emitted += 1;
        }
        if !out_buf.is_empty() {
            out.write_all(&out_buf)?;
        }
        Ok(())
    })
}
