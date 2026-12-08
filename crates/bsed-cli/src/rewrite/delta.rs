use anyhow::{Context, Result, ensure};
use bsed_lang::ByteSnapshot;
use sha2::{Digest, Sha256};
use std::{
    io::{BufRead, BufReader, Write},
    path::Path,
};

use super::{Change, Preview, edit};
use crate::{
    args::{Apply, Diff, number},
    color::{ColorConfig, Palette},
    files,
    language::{Host, bytes_arg},
};
#[path = "diff.rs"]
mod alignment;

pub(super) mod hex_bytes {
    use serde::{Deserialize, Deserializer, Serializer};
    pub fn serialize<S: Serializer>(bytes: &[u8], ser: S) -> Result<S::Ok, S::Error> {
        ser.serialize_str(&hex::encode(bytes))
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(de: D) -> Result<Vec<u8>, D::Error> {
        let value = String::deserialize(de)?;
        hex::decode(value).map_err(serde::de::Error::custom)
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

fn sample(data: &[u8]) -> String {
    let mut result = hex::encode(&data[..data.len().min(24)]);
    if data.len() > 24 {
        result.push('…');
    }
    result
}

pub fn diff(args: Diff, color: ColorConfig, out: &mut dyn Write) -> Result<u8> {
    ensure!(
        !(files::stdin_path(&args.before) && files::stdin_path(&args.after)),
        "only one diff input can be stdin"
    );
    if args.quiet {
        let left = BufReader::new(files::reader(&args.before, 0, None)?);
        let right = BufReader::new(files::reader(&args.after, 0, None)?);
        return Ok(u8::from(!same(left, right)?));
    }
    let old = files::read_all(&args.before)?;
    let new = files::read_all(&args.after)?;
    let edits = alignment::hunks(&old, &new, args.merge_gap);
    let palette = if args.json {
        Palette::disabled()
    } else {
        color.for_output(args.output.as_deref())
    };
    files::output(args.output.as_deref(), out, None, |out| {
        if args.json {
            let mut plan = Preview::new(
                args.before.display().to_string(),
                edits.len(),
                old.len() as u64,
                new.len() as u64,
            );
            plan.input_sha256 = Some(hex::encode(Sha256::digest(&old)));
            plan.output_sha256 = Some(hex::encode(Sha256::digest(&new)));
            for h in &edits {
                plan.change(
                    h.old.start as u64,
                    &old[h.old.clone()],
                    &new[h.new.clone()],
                    None,
                );
            }
            return plan.print(true, Palette::disabled(), out);
        }
        let p = palette;
        let removed: usize = edits.iter().map(|h| h.old.len()).sum();
        let added: usize = edits.iter().map(|h| h.new.len()).sum();
        writeln!(
            out,
            "{}{}{} {}->{} {}{}{}  {}({} -> {} bytes){}",
            p.bold(),
            args.before.display(),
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
            for h in &edits {
                writeln!(
                    out,
                    "{}-{} {}{:#010x}{} {}{:>6}{}  {}{}{}",
                    p.red(),
                    p.reset(),
                    p.cyan(),
                    h.old.start,
                    p.reset(),
                    p.dim(),
                    h.old.len(),
                    p.reset(),
                    p.red(),
                    sample(&old[h.old.clone()]),
                    p.reset(),
                )?;
                writeln!(
                    out,
                    "{}+{} {}{:#010x}{} {}{:>6}{}  {}{}{}",
                    p.green(),
                    p.reset(),
                    p.cyan(),
                    h.new.start,
                    p.reset(),
                    p.dim(),
                    h.new.len(),
                    p.reset(),
                    p.green(),
                    sample(&new[h.new.clone()]),
                    p.reset(),
                )?;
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
        before,
        after,
        arm: None,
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
        result.extend_from_slice(replacement);
        if let Some(p) = &mut preview {
            p.change(at as u64, expected, replacement, h.arm);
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
                    previews.as_deref_mut(),
                )
                .with_context(|| format!("apply step {} ({})", ordinal + 1, step.label))?;
            }
            Ok(data)
        },
    )
}
