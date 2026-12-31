use anyhow::{Context, Result, ensure};
use bsed_lang::ByteSnapshot;
use sha2::{Digest, Sha256};
use std::{
    io::{BufRead, BufReader, Read, Write},
    path::Path,
};

use super::{Change, Precondition, Preview, PreviewDisasm, edit};
use crate::{
    args::{Apply, Diff, number},
    color::{ColorConfig, Palette},
    files,
    language::{Host, bytes_arg},
};
#[path = "diff.rs"]
mod alignment;

pub(super) mod hex_bytes {
    use serde::{Deserializer, Serializer, de};

    pub fn serialize<S: Serializer>(bytes: &[u8], ser: S) -> Result<S::Ok, S::Error> {
        if bytes.len() <= 64 {
            const HEX: &[u8; 16] = b"0123456789abcdef";
            let mut buf = [0u8; 128];
            for (i, &b) in bytes.iter().enumerate() {
                buf[i * 2] = HEX[(b >> 4) as usize];
                buf[i * 2 + 1] = HEX[(b & 0x0f) as usize];
            }
            let s = std::str::from_utf8(&buf[..bytes.len() * 2]).unwrap_or("");
            ser.serialize_str(s)
        } else {
            ser.serialize_str(&hex::encode(bytes))
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(de: D) -> Result<Vec<u8>, D::Error> {
        struct HexVecVisitor;
        impl de::Visitor<'_> for HexVecVisitor {
            type Value = Vec<u8>;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("a hex-encoded byte string")
            }
            fn visit_str<E: de::Error>(self, v: &str) -> Result<Self::Value, E> {
                hex::decode(v).map_err(E::custom)
            }
        }
        de.deserialize_str(HexVecVisitor)
    }
}

pub(super) mod small_hex_bytes {
    use super::super::SmallBytes;
    use serde::{Deserializer, Serializer, de};

    pub fn serialize<S: Serializer>(bytes: &SmallBytes, ser: S) -> Result<S::Ok, S::Error> {
        super::hex_bytes::serialize(bytes.as_slice(), ser)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(de: D) -> Result<SmallBytes, D::Error> {
        struct HexVisitor;
        impl de::Visitor<'_> for HexVisitor {
            type Value = SmallBytes;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("a hex-encoded byte string")
            }
            fn visit_str<E: de::Error>(self, v: &str) -> Result<Self::Value, E> {
                SmallBytes::from_hex_str(v).map_err(E::custom)
            }
        }
        de.deserialize_str(HexVisitor)
    }
}

fn same(mut left: impl BufRead, mut right: impl BufRead) -> Result<bool> {
    loop {
        let a = left.fill_buf()?;
        let b = right.fill_buf()?;
        if a.is_empty() || b.is_empty() {
            return Ok(a.is_empty() && b.is_empty());
        }
        let count = a.len().min(b.len());
        if a[..count] != b[..count] {
            return Ok(false);
        }
        left.consume(count);
        right.consume(count);
    }
}

struct SampleHex<'a>(&'a [u8]);

impl std::fmt::Display for SampleHex<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let shown = &self.0[..self.0.len().min(24)];
        let mut buf = [0u8; 48];
        for (i, &b) in shown.iter().enumerate() {
            buf[i * 2] = HEX[(b >> 4) as usize];
            buf[i * 2 + 1] = HEX[(b & 0x0f) as usize];
        }
        let s = std::str::from_utf8(&buf[..shown.len() * 2]).unwrap_or("");
        f.write_str(s)?;
        if self.0.len() > 24 {
            f.write_str("…")?;
        }
        Ok(())
    }
}

fn sha256_section_pair(
    prep: &files::PreparedInput,
    sec_offset: u64,
    old_sec: &[u8],
    new_sec: &[u8],
) -> Result<(String, String)> {
    let mut before = Sha256::new();
    let mut after = Sha256::new();
    let mut buf = [0u8; 64 * 1024];

    let prefix_len = sec_offset.min(prep.len);
    if prefix_len > 0 {
        let mut reader = prep.reader(0, Some(prefix_len))?;
        loop {
            let n = reader.read(&mut buf)?;
            if n == 0 {
                break;
            }
            before.update(&buf[..n]);
            after.update(&buf[..n]);
        }
    }

    before.update(old_sec);
    after.update(new_sec);

    let suffix_start = prefix_len
        .saturating_add(old_sec.len() as u64)
        .min(prep.len);
    if suffix_start < prep.len {
        let mut reader = prep.reader(suffix_start, None)?;
        loop {
            let n = reader.read(&mut buf)?;
            if n == 0 {
                break;
            }
            before.update(&buf[..n]);
            after.update(&buf[..n]);
        }
    }

    Ok((
        hex::encode(before.finalize()),
        hex::encode(after.finalize()),
    ))
}

struct SectionDiffContext {
    prep_before: files::PreparedInput,
    before_offset: u64,
    after_offset: u64,
    before_vma_delta: u64,
    after_vma_delta: u64,
    before_arch: Option<&'static str>,
    after_arch: Option<&'static str>,
}

pub fn diff(args: Diff, color: ColorConfig, out: &mut dyn Write) -> Result<u8> {
    ensure!(
        !(files::stdin_path(&args.before) && files::stdin_path(&args.after)),
        "only one diff input can be stdin"
    );
    ensure!(
        args.arch.is_none() || args.section.is_some() || args.disasm,
        "--arch requires --section or --disasm"
    );
    if args.disasm
        && let Some(explicit) = args.arch.as_deref()
    {
        crate::asm::validate_arch_arg(explicit)?;
    }
    if args.quiet && args.section.is_none() {
        let left = BufReader::new(files::reader(&args.before, 0, None)?);
        let right = BufReader::new(files::reader(&args.after, 0, None)?);
        return Ok(u8::from(!same(left, right)?));
    }

    let (old, new, section_ctx) = if let Some(sec_name) = &args.section {
        let prep_before = files::prepare_seekable(&args.before)?;
        let prep_after = files::prepare_seekable(&args.after)?;
        let sec_before = crate::container::resolve_section_input(
            &prep_before,
            &args.before,
            sec_name,
            args.arch.as_deref(),
        )?;
        let sec_after = crate::container::resolve_section_input(
            &prep_after,
            &args.after,
            sec_name,
            args.arch.as_deref(),
        )?;
        let mut old_bytes = Vec::with_capacity(sec_before.size as usize);
        prep_before
            .reader(sec_before.offset, Some(sec_before.size))?
            .read_to_end(&mut old_bytes)?;
        let mut new_bytes = Vec::with_capacity(sec_after.size as usize);
        prep_after
            .reader(sec_after.offset, Some(sec_after.size))?
            .read_to_end(&mut new_bytes)?;
        let ctx = SectionDiffContext {
            prep_before,
            before_offset: sec_before.offset,
            after_offset: sec_after.offset,
            before_vma_delta: sec_before.vma.wrapping_sub(sec_before.offset),
            after_vma_delta: sec_after.vma.wrapping_sub(sec_after.offset),
            before_arch: sec_before.arch.or(sec_after.arch),
            after_arch: sec_after.arch.or(sec_before.arch),
        };
        (old_bytes, new_bytes, Some(ctx))
    } else {
        (
            files::read_all(&args.before)?,
            files::read_all(&args.after)?,
            None,
        )
    };

    if args.quiet {
        return Ok(u8::from(old != new));
    }

    let before_base = section_ctx.as_ref().map_or(0, |c| c.before_offset);
    let after_base = section_ctx.as_ref().map_or(0, |c| c.after_offset);
    let edits = alignment::hunks(&old, &new, args.merge_gap);
    let palette = if args.json {
        Palette::disabled()
    } else {
        color.for_output(args.output.as_deref())
    };
    let (before_disasm, after_disasm) = if args.disasm {
        if let Some(ctx) = &section_ctx {
            (
                Some(PreviewDisasm::for_section(
                    args.arch.as_deref().or(ctx.before_arch),
                    ctx.before_vma_delta,
                )),
                Some(PreviewDisasm::for_section(
                    args.arch.as_deref().or(ctx.after_arch),
                    ctx.after_vma_delta,
                )),
            )
        } else {
            let before_d = PreviewDisasm::for_bytes(&old, args.arch.as_deref());
            let after_d = PreviewDisasm::for_bytes(&new, args.arch.as_deref());
            let before_arch = before_d.arch.clone();
            let after_arch = after_d.arch.clone();
            (
                Some(before_d.with_fallback_arch(after_arch.as_deref())),
                Some(after_d.with_fallback_arch(before_arch.as_deref())),
            )
        }
    } else {
        (None, None)
    };

    files::output(args.output.as_deref(), out, None, |out| {
        if args.json {
            let removed: u64 = edits.iter().map(|h| h.old.len() as u64).sum();
            let added: u64 = edits.iter().map(|h| h.new.len() as u64).sum();
            let (in_size, out_size, in_sha, out_sha) = if let Some(ctx) = &section_ctx {
                let full_len = ctx.prep_before.len;
                let out_len = full_len.saturating_sub(removed).saturating_add(added);
                let (before_sha, after_sha) =
                    sha256_section_pair(&ctx.prep_before, ctx.before_offset, &old, &new)?;
                (full_len, out_len, Some(before_sha), Some(after_sha))
            } else {
                (
                    old.len() as u64,
                    new.len() as u64,
                    Some(hex::encode(Sha256::digest(&old))),
                    Some(hex::encode(Sha256::digest(&new))),
                )
            };
            let mut plan = Preview::new(
                args.before.display().to_string(),
                edits.len(),
                in_size,
                out_size,
            );
            plan.input_sha256 = in_sha;
            plan.output_sha256 = out_sha;
            for h in &edits {
                plan.change(
                    before_base + h.old.start as u64,
                    &old[h.old.clone()],
                    &new[h.new.clone()],
                    None,
                );
                if let Some(last) = plan.changes.last_mut() {
                    if let Some(d) = &before_disasm {
                        last.before_disasm = d.disassemble_hunk(before_base, &old, h.old.clone());
                    }
                    if let Some(d) = &after_disasm {
                        last.after_disasm = d.disassemble_hunk(after_base, &new, h.new.clone());
                    }
                }
            }
            return plan.print(true, None, Palette::disabled(), out);
        }
        let p = palette;
        let removed: usize = edits.iter().map(|h| h.old.len()).sum();
        let added: usize = edits.iter().map(|h| h.new.len()).sum();
        let sec_tag = args
            .section
            .as_deref()
            .map(|s| format!(" [{s}]"))
            .unwrap_or_default();
        writeln!(
            out,
            "{}{}{}{} {}->{} {}{}{}  {}({} -> {} bytes){}",
            p.bold(),
            args.before.display(),
            sec_tag,
            p.reset(),
            p.dim(),
            p.reset(),
            p.bold(),
            args.after.display(),
            p.reset(),
            p.dim(),
            old.len(),
            new.len(),
            p.reset(),
        )?;
        writeln!(
            out,
            "{}{}{} {}, {}-{removed}{} {}+{added}{} bytes",
            p.cyan(),
            edits.len(),
            p.reset(),
            if edits.len() == 1 { "hunk" } else { "hunks" },
            p.red(),
            p.reset(),
            p.green(),
            p.reset(),
        )?;
        if !args.stat {
            let mut disasm_buf = String::new();
            let before_prefix = format!("  {}          - ", p.red());
            let after_prefix = format!("  {}          + ", p.green());
            for h in &edits {
                let old_off = before_base + h.old.start as u64;
                let new_off = after_base + h.new.start as u64;
                writeln!(
                    out,
                    "{}-{} {}{old_off:#010x}{} {}{:>6}{}  {}{}{}",
                    p.red(),
                    p.reset(),
                    p.cyan(),
                    p.reset(),
                    p.dim(),
                    h.old.len(),
                    p.reset(),
                    p.red(),
                    SampleHex(&old[h.old.clone()]),
                    p.reset(),
                )?;
                if let Some(d) = &before_disasm {
                    d.write_hunk_disasm(
                        before_base,
                        &old,
                        h.old.clone(),
                        &before_prefix,
                        p.reset(),
                        &mut disasm_buf,
                        out,
                    )?;
                }
                writeln!(
                    out,
                    "{}+{} {}{new_off:#010x}{} {}{:>6}{}  {}{}{}",
                    p.green(),
                    p.reset(),
                    p.cyan(),
                    p.reset(),
                    p.dim(),
                    h.new.len(),
                    p.reset(),
                    p.green(),
                    SampleHex(&new[h.new.clone()]),
                    p.reset(),
                )?;
                if let Some(d) = &after_disasm {
                    d.write_hunk_disasm(
                        after_base,
                        &new,
                        h.new.clone(),
                        &after_prefix,
                        p.reset(),
                        &mut disasm_buf,
                        out,
                    )?;
                }
            }
        }
        Ok(())
    })?;
    Ok(u8::from(args.exit_code && !edits.is_empty()))
}

fn inline_change(text: &str) -> Result<Change> {
    let mut parts = text.split(':');
    let offset = number(parts.next().unwrap_or("")).map_err(anyhow::Error::msg)?;
    let before = bytes_arg(parts.next().context("expected OFFSET:BEFORE:AFTER")?, false)?;
    let after = bytes_arg(parts.next().context("expected OFFSET:BEFORE:AFTER")?, false)?;
    ensure!(parts.next().is_none(), "expected OFFSET:BEFORE:AFTER");
    Ok(Change {
        offset,
        before: super::SmallBytes::from_slice(&before),
        after: super::SmallBytes::from_slice(&after),
        arm: None,
        before_disasm: None,
        after_disasm: None,
    })
}

fn steps(args: &Apply) -> Result<Vec<Preview>> {
    if !args.edits.is_empty() {
        let mut changes = args
            .edits
            .iter()
            .map(|e| inline_change(e))
            .collect::<Result<Vec<_>>>()?;
        changes.sort_by_key(|h| h.offset);
        return Ok(vec![Preview {
            step: 1,
            label: "<command-line>".into(),
            matched: changes.len(),
            changes,
            input_size: None,
            output_size: None,
            input_sha256: None,
            output_sha256: None,
            precondition: None,
            reversed: false,
        }]);
    }
    let data = match &args.patch_json {
        Some(text) => text.as_bytes().to_vec(),
        None => {
            let path = args.patch.as_deref().unwrap_or(Path::new("-"));
            ensure!(
                !(files::stdin_path(path) && files::stdin_path(&args.input)),
                "stdin can supply the patch or the binary only once"
            );
            files::read_all(path)?
        }
    };
    let steps = serde_json::Deserializer::from_slice(&data)
        .into_iter::<Preview>()
        .collect::<std::result::Result<Vec<_>, _>>()
        .context("read JSON edit steps")?;
    ensure!(!steps.is_empty(), "patch contains no edit steps");
    Ok(steps)
}

fn replay(
    host: &Host,
    input: ByteSnapshot,
    step: &Preview,
    reverse: bool,
    edits_only: bool,
    disasm: bool,
    previews: Option<&mut Vec<Preview>>,
) -> Result<ByteSnapshot> {
    let (before_size, after_size, before_sha, after_sha) = if reverse {
        (
            step.output_size,
            step.input_size,
            step.output_sha256.as_deref(),
            step.input_sha256.as_deref(),
        )
    } else {
        (
            step.input_size,
            step.output_size,
            step.input_sha256.as_deref(),
            step.output_sha256.as_deref(),
        )
    };
    if let Some(size) = before_size {
        ensure!(
            size == input.len(),
            "expected input size {size}, found {}",
            input.len()
        );
    }
    if let Some(expected_sha) = before_sha {
        let actual = hex::encode(Sha256::digest(input.bytes()));
        ensure!(
            actual.eq_ignore_ascii_case(expected_sha),
            "expected input SHA-256 {expected_sha}, found {actual}"
        );
    }
    let data = input.bytes();
    let mut result = Vec::with_capacity(data.len());
    let (mut old_end, mut new_end, mut cursor) = (0usize, 0usize, 0usize);
    let mut preview = previews
        .as_ref()
        .map(|_| Preview::new(step.label.clone(), step.matched, input.len(), 0));
    let mut hunk_ranges: Vec<(std::ops::Range<usize>, std::ops::Range<usize>)> = Vec::new();
    for (index, h) in step.changes.iter().enumerate() {
        let old = usize::try_from(h.offset).context("edit offset exceeds address space")?;
        let gap = old.checked_sub(old_end).with_context(|| {
            format!(
                "edit {} is out of order or overlaps its predecessor",
                index + 1
            )
        })?;
        let new = new_end
            .checked_add(gap)
            .context("edit coordinate overflow")?;
        old_end = old
            .checked_add(h.before.len())
            .context("edit end overflow")?;
        new_end = new
            .checked_add(h.after.len())
            .context("replacement end overflow")?;
        let (at, end, expected, replacement) = if reverse {
            (new, new_end, &h.after, &h.before)
        } else {
            (old, old_end, &h.before, &h.after)
        };
        let observed = data
            .get(at..end)
            .with_context(|| format!("edit {} at {at:#x} exceeds the input", index + 1))?;
        if let Some(mismatch) = expected.iter().zip(observed).position(|(a, b)| a != b) {
            anyhow::bail!(
                "edit {} at {:#x}: expected {:02x}, found {:02x}",
                index + 1,
                at + mismatch,
                expected[mismatch],
                observed[mismatch]
            );
        }
        result.extend_from_slice(&data[cursor..at]);
        let after_start = result.len();
        result.extend_from_slice(replacement);
        let after_end = result.len();
        if let Some(p) = &mut preview {
            p.change(at as u64, expected, replacement, h.arm);
            if disasm {
                hunk_ranges.push((at..end, after_start..after_end));
            }
        }
        cursor = end;
    }
    result.extend_from_slice(&data[cursor..]);
    if let Some(size) = after_size {
        ensure!(
            size == result.len() as u64,
            "expected output size {size}, produced {}",
            result.len()
        );
    }
    if let Some(expected_sha) = after_sha {
        let actual = hex::encode(Sha256::digest(&result));
        ensure!(
            actual.eq_ignore_ascii_case(expected_sha),
            "expected output SHA-256 {expected_sha}, produced {actual}"
        );
    }
    let reversed = reverse ^ step.reversed;
    if !edits_only && let Some(check) = &step.precondition {
        let (before, after) = if reversed {
            (result.as_slice(), data)
        } else {
            (data, result.as_slice())
        };
        check.verify(before, after, step.matched)?;
    }
    if let (Some(mut p), Some(previews)) = (preview, previews) {
        if !edits_only {
            p.precondition = step.precondition.clone();
            p.reversed = p.precondition.is_some() && reversed;
        }
        p.input_sha256 = before_sha.map(str::to_owned);
        p.output_sha256 = after_sha.map(str::to_owned);
        p.output_size = Some(result.len() as u64);
        if disasm {
            let hint_arch = step.precondition.as_ref().and_then(Precondition::arch);
            let before_d = PreviewDisasm::for_bytes(data, hint_arch);
            let after_d = PreviewDisasm::for_bytes(&result, hint_arch);
            let before_arch = before_d.arch.clone();
            let after_arch = after_d.arch.clone();
            let before_d = before_d.with_fallback_arch(after_arch.as_deref());
            let after_d = after_d.with_fallback_arch(before_arch.as_deref());
            for (change, (before_range, after_range)) in p.changes.iter_mut().zip(hunk_ranges) {
                change.before_disasm = before_d.disassemble_hunk(0, data, before_range);
                change.after_disasm = after_d.disassemble_hunk(0, &result, after_range);
            }
        }
        previews.push(p);
    }
    if result == data {
        return Ok(input);
    }
    Ok(host.engine.snapshot(result)?)
}

pub fn apply(args: Apply, color: ColorConfig, out: &mut dyn Write) -> Result<()> {
    let mut steps = steps(&args)?;
    ensure!(
        !args.checked
            || steps.iter().all(|step| {
                step.precondition.is_some()
                    || (step.input_sha256.is_some() && step.output_sha256.is_some())
            }),
        "--checked requires a rule, offset, or SHA-256 precondition in every step"
    );
    if args.reverse {
        steps.reverse();
    }
    let host = Host::new(&Default::default())?;
    edit(
        &host,
        &args.input,
        &args.destination,
        color,
        out,
        |mut data, mut previews| {
            for (ordinal, step) in steps.iter().enumerate() {
                data = replay(
                    &host,
                    data,
                    step,
                    args.reverse,
                    args.edits_only,
                    args.destination.disasm,
                    previews.as_deref_mut(),
                )
                .with_context(|| format!("apply step {} ({})", ordinal + 1, step.label))?;
            }
            Ok(data)
        },
    )
}
