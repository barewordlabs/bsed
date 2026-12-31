use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
};

use crate::platform::{
    fsid, lock,
    publish::{self, Classes, Directory, OpenMode},
};
use anyhow::{Context, Result, bail, ensure};
use bsed_lang::{
    ByteSnapshot, Cardinality, CompiledRule, GuardedRewriteRequest, RewriteRequest, WidthPolicy,
    syntax::RuleBody,
};

use crate::{
    args::{Destination, Patch, RewriteOptions, RuleInput, Run},
    assembly::{Programs, Sequence},
    color::{ColorConfig, Palette},
    files,
    language::{self, Host},
    script,
    symbols::Symbols,
};

pub mod delta;
mod offset;
mod pattern;
mod recheck;
mod report;
mod source;
mod stage;
use recheck::Precondition;

/// An in-place operation pins the directory and locks the original file from
/// capture through publication. A pathname replaced while waiting is stale.
struct EditFile {
    path: PathBuf,
    requested: PathBuf,
    directory: Directory,
    file: File,
    stamp: fsid::FileStamp,
}

impl EditFile {
    fn open(path: &Path) -> Result<Self> {
        ensure!(
            !files::stdin_path(path),
            "--in-place requires a regular input file"
        );
        let absolute = fs::canonicalize(path)?;
        ensure!(
            absolute.is_file(),
            "{} is not a regular file",
            path.display()
        );
        let directory = Directory::open(files::parent(&absolute))?;
        let file = directory.open_leaf(
            absolute.file_name().context("invalid file name")?,
            OpenMode::ReadWrite,
        )?;
        lock::try_exclusive(&file).context("another writer holds the input file")?;
        let stamp = fsid::stamp(&file)?;
        let this = Self {
            path: absolute,
            requested: path.to_owned(),
            directory,
            file,
            stamp,
        };
        this.check_current()?;
        Ok(this)
    }

    fn check_current(&self) -> Result<()> {
        ensure!(
            fsid::stamp(&self.file)? == self.stamp
                && fsid::stamp_path(&self.requested)? == self.stamp,
            "{} changed since it was opened",
            self.requested.display()
        );
        Ok(())
    }

    fn stage(&self) -> Result<files::StagedFile<'_>> {
        files::StagedFile::new(&self.directory, files::parent(&self.path))
    }

    fn replace_with(&self, write: impl FnOnce(&File) -> Result<()>) -> Result<()> {
        let temp = self.stage()?;
        write(temp.file())?;
        self.publish(temp)
    }

    fn publish(&self, temp: files::StagedFile<'_>) -> Result<()> {
        self.check_current()?;
        let mut metadata = publish::snapshot(&self.file, Classes::Identity)?;
        if let Some(why) = publish::unrestorable(&metadata) {
            bail!("cannot preserve input metadata ({why}); use -o to write a new file");
        }
        metadata.modified = publish::snapshot(temp.file(), Classes::Identity)?.modified;
        publish::copy_replacement_metadata(&self.file, temp.file(), metadata)
            .context("cannot preserve input metadata; use -o to write a new file")?;
        temp.publish(
            self.path.file_name().context("invalid input name")?,
            Some(self.stamp.id),
            || self.check_current(),
        )
    }
}

#[derive(Clone, Debug)]
struct PreviewDisasm {
    arch: Option<String>,
    vma_map: Option<crate::container::VmaMap>,
    vma_delta: Option<u64>,
}

impl PreviewDisasm {
    fn for_path(path: &Path, explicit_arch: Option<&str>) -> Self {
        let vma_map = crate::container::load_vma_map_file(path);
        let arch = explicit_arch.map(str::to_owned).or_else(|| {
            if files::stdin_path(path) {
                return None;
            }
            let hints = crate::assembly::header::probe_file_hints(path, None, None);
            (hints.len() == 1).then(|| hints[0].clone())
        });
        Self {
            arch,
            vma_map,
            vma_delta: None,
        }
    }

    fn for_bytes(bytes: &[u8], explicit_arch: Option<&str>) -> Self {
        let vma_map = crate::container::load_vma_map_bytes(bytes);
        let arch = explicit_arch.map(str::to_owned).or_else(|| {
            let mut cursor = std::io::Cursor::new(bytes);
            let len = bytes.len() as u64;
            let range = 0..len;
            let hints = crate::assembly::header::probe_range(&mut cursor, len, &range).ok()?;
            let names = hints.names(range);
            (names.len() == 1).then(|| names[0].clone())
        });
        Self {
            arch,
            vma_map,
            vma_delta: None,
        }
    }

    fn for_section(arch: Option<&str>, vma_delta: u64) -> Self {
        Self {
            arch: arch.map(str::to_owned),
            vma_map: None,
            vma_delta: Some(vma_delta),
        }
    }

    fn for_prepared(
        prepared: &files::PreparedInput,
        explicit_arch: Option<&str>,
        vma_delta: Option<u64>,
    ) -> Self {
        let vma_map = if vma_delta.is_none() {
            crate::container::load_vma_map_input(prepared)
        } else {
            None
        };
        let arch = explicit_arch.map(str::to_owned).or_else(|| {
            let mut rr = prepared.region_reader().ok()?;
            let range = 0..prepared.len;
            let hints = crate::assembly::header::probe_range(&mut rr, prepared.len, &range).ok()?;
            let names = hints.names(range);
            (names.len() == 1).then(|| names[0].clone())
        });
        Self {
            arch,
            vma_map,
            vma_delta,
        }
    }

    fn for_source(
        source: &source::Source,
        explicit_arch: Option<&str>,
        vma_delta: Option<u64>,
    ) -> Self {
        let view = source
            .file
            .try_clone()
            .ok()
            .map(|f| files::PreparedInput::from_file(f, source.origin, source.len));
        let vma_map = if vma_delta.is_none() {
            view.as_ref().and_then(crate::container::load_vma_map_input)
        } else {
            None
        };
        let arch = explicit_arch.map(str::to_owned).or_else(|| {
            let v = view.as_ref()?;
            let mut rr = v.region_reader().ok()?;
            let range = 0..v.len;
            let hints = crate::assembly::header::probe_range(&mut rr, v.len, &range).ok()?;
            let names = hints.names(range);
            (names.len() == 1).then(|| names[0].clone())
        });
        Self {
            arch,
            vma_map,
            vma_delta,
        }
    }

    fn with_fallback_arch(&self, fallback: Option<&str>) -> Self {
        let mut copy = self.clone();
        if copy.arch.is_none() {
            copy.arch = fallback.map(str::to_owned);
        }
        copy
    }

    fn resolve_arch_vma(&self, offset: u64, bytes: &[u8]) -> Option<(&str, u64)> {
        if bytes.is_empty() || bytes.len() > 4096 {
            return None;
        }
        let arch = self
            .arch
            .as_deref()
            .or_else(|| self.vma_map.as_ref().and_then(|m| m.arch_at(offset)))?;
        bsed_lang::active_backend()?.parse_architecture(arch)?;
        let vma = self
            .vma_map
            .as_ref()
            .and_then(|m| m.resolve(offset))
            .or_else(|| self.vma_delta.map(|d| offset.wrapping_add(d)))
            .unwrap_or(offset);
        Some((arch, vma))
    }

    fn disassemble(&self, offset: u64, bytes: &[u8]) -> Option<Vec<String>> {
        if bytes.is_empty() || bytes.len() > 4096 {
            return None;
        }
        let arch = self
            .arch
            .as_deref()
            .or_else(|| self.vma_map.as_ref().and_then(|m| m.arch_at(offset)))?;
        let vma = self
            .vma_map
            .as_ref()
            .and_then(|m| m.resolve(offset))
            .or_else(|| self.vma_delta.map(|d| offset.wrapping_add(d)))
            .unwrap_or(offset);
        let insns = crate::asm::disassemble_slice(arch, bytes, vma)?;
        Some(insns.into_iter().map(|(_, _, text)| text).collect())
    }

    fn resolve_hunk_slice<'a>(
        &self,
        base_offset: u64,
        buf: &'a [u8],
        rel: std::ops::Range<usize>,
    ) -> Option<(&str, u64, &'a [u8])> {
        if rel.is_empty() || rel.len() > 4096 || rel.end > buf.len() {
            return None;
        }
        let first_off = base_offset + rel.start as u64;
        let arch = self
            .arch
            .as_deref()
            .or_else(|| self.vma_map.as_ref().and_then(|m| m.arch_at(first_off)))?;
        let backend = bsed_lang::active_backend()?;
        let info = backend.parse_architecture(arch)?;
        let (sec_rel_start, sec_rel_end) = self
            .vma_map
            .as_ref()
            .and_then(|m| m.section_range_at(first_off))
            .map(|r| {
                let s = usize::try_from(r.start.saturating_sub(base_offset))
                    .unwrap_or(0)
                    .min(rel.start);
                let e = usize::try_from(r.end.saturating_sub(base_offset))
                    .unwrap_or(buf.len())
                    .min(buf.len())
                    .max(rel.end);
                (s, e)
            })
            .unwrap_or((0, buf.len()));
        let (aligned_start, aligned_end) = if info.alignment > 1 {
            let a = info.alignment;
            let in_sec_start = rel.start - sec_rel_start;
            let in_sec_end = rel.end - sec_rel_start;
            let s = sec_rel_start + (in_sec_start / a) * a;
            let e = (sec_rel_start + in_sec_end.div_ceil(a).saturating_mul(a)).min(sec_rel_end);
            (s, e)
        } else {
            // Variable-length ISA (e.g. x86/x86_64): decode forward from a
            // section-clamped anchor so header/padding bytes before the section
            // can never desynchronize instruction boundaries.
            let anchor = if rel.start - sec_rel_start <= 4096 {
                sec_rel_start
            } else {
                (rel.start - 256).max(sec_rel_start)
            };
            let mut cur = anchor;
            let mut start = rel.start;
            let mut end = rel.end;
            while cur < sec_rel_end {
                let step = match backend.template_instruction_len(info.key, &buf[cur..sec_rel_end])
                {
                    bsed_lang::InstructionDecodeOutcome::Decoded(n) if n > 0 => n as usize,
                    _ => 1,
                };
                let next = (cur + step).min(sec_rel_end);
                if cur <= rel.start && rel.start < next {
                    start = cur;
                }
                if cur < rel.end && rel.end <= next {
                    end = next;
                    break;
                }
                cur = next;
            }
            (start, end)
        };
        let aligned_off = base_offset + aligned_start as u64;
        let fallback_addr = aligned_off.wrapping_add(self.vma_delta.unwrap_or(0));
        let display_addr = self
            .vma_map
            .as_ref()
            .and_then(|m| m.resolve(aligned_off))
            .unwrap_or(fallback_addr);
        Some((info.key, display_addr, &buf[aligned_start..aligned_end]))
    }

    /// Disassemble a byte-level diff hunk inside `buf` (which starts at file
    /// offset `base_offset`), expanding mid-instruction hunk bounds to the
    /// enclosing complete instruction(s) so 1-byte immediate edits render as
    /// full before/after instructions instead of raw `.byte` fragments.
    fn disassemble_hunk(
        &self,
        base_offset: u64,
        buf: &[u8],
        rel: std::ops::Range<usize>,
    ) -> Option<Vec<String>> {
        let (arch, display_addr, slice) = self.resolve_hunk_slice(base_offset, buf, rel)?;
        let insns = crate::asm::disassemble_slice(arch, slice, display_addr)?;
        (!insns.is_empty()).then(|| insns.into_iter().map(|(_, _, text)| text).collect())
    }

    /// Zero-allocation streaming disassembly of a diff hunk directly to `out`.
    fn write_hunk_disasm(
        &self,
        base_offset: u64,
        buf: &[u8],
        rel: std::ops::Range<usize>,
        prefix: &str,
        suffix: &str,
        scratch: &mut String,
        out: &mut dyn Write,
    ) -> std::io::Result<()> {
        let Some((arch, display_addr, slice)) = self.resolve_hunk_slice(base_offset, buf, rel)
        else {
            return Ok(());
        };
        if slice.is_empty() {
            return Ok(());
        }
        out.write_all(prefix.as_bytes())?;
        crate::asm::write_disasm_slice(arch, slice, display_addr, false, scratch, out)?;
        out.write_all(suffix.as_bytes())?;
        out.write_all(b"\n")
    }
}

/// Inline-first byte buffer storing up to 23 bytes inline without heap
/// allocation (same 24-byte footprint as `Vec<u8>`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum SmallBytes {
    Inline { len: u8, buf: [u8; 23] },
    Heap(Vec<u8>),
}

impl SmallBytes {
    #[inline]
    pub(super) fn from_slice(bytes: &[u8]) -> Self {
        if bytes.len() <= 23 {
            let mut buf = [0u8; 23];
            buf[..bytes.len()].copy_from_slice(bytes);
            Self::Inline {
                len: bytes.len() as u8,
                buf,
            }
        } else {
            Self::Heap(bytes.to_vec())
        }
    }

    #[inline]
    pub(super) fn from_hex_str(s: &str) -> std::result::Result<Self, hex::FromHexError> {
        let raw = s.as_bytes();
        if !raw.len().is_multiple_of(2) {
            return Err(hex::FromHexError::OddLength);
        }
        let n = raw.len() / 2;
        if n <= 23 {
            let mut buf = [0u8; 23];
            hex::decode_to_slice(raw, &mut buf[..n])?;
            Ok(Self::Inline { len: n as u8, buf })
        } else {
            Ok(Self::Heap(hex::decode(raw)?))
        }
    }

    #[inline]
    pub(super) fn as_slice(&self) -> &[u8] {
        match self {
            Self::Inline { len, buf } => &buf[..usize::from(*len)],
            Self::Heap(v) => v.as_slice(),
        }
    }
}

impl std::ops::Deref for SmallBytes {
    type Target = [u8];

    #[inline]
    fn deref(&self) -> &[u8] {
        self.as_slice()
    }
}

struct HexSlice<'a>(&'a [u8]);

impl std::fmt::Display for HexSlice<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let mut buf = [0u8; 128];
        for chunk in self.0.chunks(64) {
            for (i, &b) in chunk.iter().enumerate() {
                buf[i * 2] = HEX[(b >> 4) as usize];
                buf[i * 2 + 1] = HEX[(b & 0x0f) as usize];
            }
            let s = std::str::from_utf8(&buf[..chunk.len() * 2]).unwrap_or("");
            f.write_str(s)?;
        }
        Ok(())
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Change {
    offset: u64,
    #[serde(with = "delta::small_hex_bytes")]
    before: SmallBytes,
    #[serde(with = "delta::small_hex_bytes")]
    after: SmallBytes,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    arm: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    before_disasm: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    after_disasm: Option<Vec<String>>,
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Preview {
    step: usize,
    #[serde(rename = "source")]
    label: String,
    #[serde(rename = "matches")]
    matched: usize,
    #[serde(rename = "edits")]
    changes: Vec<Change>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    input_size: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    output_size: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    input_sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    output_sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    precondition: Option<Precondition>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    reversed: bool,
}

impl Preview {
    fn new(label: String, matched: usize, input_size: u64, output_size: u64) -> Self {
        Self {
            step: 1,
            label,
            matched,
            changes: Vec::new(),
            input_size: Some(input_size),
            output_size: Some(output_size),
            input_sha256: None,
            output_sha256: None,
            precondition: None,
            reversed: false,
        }
    }

    fn change(&mut self, offset: u64, before: &[u8], after: &[u8], arm: Option<u64>) {
        self.changes.push(Change {
            offset,
            before: SmallBytes::from_slice(before),
            after: SmallBytes::from_slice(after),
            arm,
            before_disasm: None,
            after_disasm: None,
        });
    }

    fn print(
        &mut self,
        json: bool,
        disasm: Option<&PreviewDisasm>,
        palette: Palette,
        out: &mut dyn Write,
    ) -> Result<()> {
        if json {
            if let Some(d) = disasm {
                for change in &mut self.changes {
                    if change.before_disasm.is_none() {
                        change.before_disasm = d.disassemble(change.offset, &change.before);
                    }
                    if change.after_disasm.is_none() {
                        change.after_disasm = d.disassemble(change.offset, &change.after);
                    }
                }
            }
            serde_json::to_writer(&mut *out, self).map_err(std::io::Error::from)?;
            writeln!(out)?;
            return Ok(());
        }
        let p = palette;
        writeln!(
            out,
            "{}{}{}{}:{} {}{}{} {}, {}{}{} {}",
            p.bold(),
            self.label,
            p.reset(),
            p.dim(),
            p.reset(),
            p.cyan(),
            self.matched,
            p.reset(),
            if self.matched == 1 {
                "match"
            } else {
                "matches"
            },
            p.yellow(),
            self.changes.len(),
            p.reset(),
            if self.changes.len() == 1 {
                "edit"
            } else {
                "edits"
            },
        )?;
        let mut disasm_buf = String::new();
        for change in &self.changes {
            writeln!(
                out,
                "{}{:#010x}{}{}:{} {}{}{} {}->{} {}{}{}",
                p.cyan(),
                change.offset,
                p.reset(),
                p.dim(),
                p.reset(),
                p.red(),
                HexSlice(&change.before),
                p.reset(),
                p.dim(),
                p.reset(),
                p.green(),
                HexSlice(&change.after),
                p.reset(),
            )?;
            if let Some(before) = change.before_disasm.as_deref() {
                write!(out, "  {}- ", p.red())?;
                for (i, insn) in before.iter().enumerate() {
                    if i > 0 {
                        out.write_all(b"; ")?;
                    }
                    out.write_all(insn.as_bytes())?;
                }
                writeln!(out, "{}", p.reset())?;
            } else if let Some(d) = disasm
                && let Some((arch, vma)) = d.resolve_arch_vma(change.offset, &change.before)
            {
                write!(out, "  {}- ", p.red())?;
                crate::asm::write_disasm_slice(
                    arch,
                    &change.before,
                    vma,
                    false,
                    &mut disasm_buf,
                    out,
                )?;
                writeln!(out, "{}", p.reset())?;
            }
            if let Some(after) = change.after_disasm.as_deref() {
                write!(out, "  {}+ ", p.green())?;
                for (i, insn) in after.iter().enumerate() {
                    if i > 0 {
                        out.write_all(b"; ")?;
                    }
                    out.write_all(insn.as_bytes())?;
                }
                writeln!(out, "{}", p.reset())?;
            } else if let Some(d) = disasm
                && let Some((arch, vma)) = d.resolve_arch_vma(change.offset, &change.after)
            {
                write!(out, "  {}+ ", p.green())?;
                crate::asm::write_disasm_slice(
                    arch,
                    &change.after,
                    vma,
                    false,
                    &mut disasm_buf,
                    out,
                )?;
                writeln!(out, "{}", p.reset())?;
            }
        }
        Ok(())
    }
}

fn edit(
    host: &Host,
    path: &Path,
    dest: &Destination,
    color: ColorConfig,
    out: &mut dyn Write,
    transform: impl FnOnce(ByteSnapshot, Option<&mut Vec<Preview>>) -> Result<ByteSnapshot>,
) -> Result<()> {
    let mut editing = if dest.in_place {
        Some(EditFile::open(path)?)
    } else {
        None
    };
    let bytes = if let Some(file) = &mut editing {
        let mut bytes = Vec::new();
        file.file.read_to_end(&mut bytes)?;
        file.check_current()?;
        bytes
    } else {
        files::read_all(path)?
    };
    let input = host.engine.snapshot(bytes)?;
    let mut previews = Vec::new();
    let preview = !dest.in_place && dest.output.is_none();
    let result = transform(input.clone(), preview.then_some(&mut previews))?;
    if let Some(file) = editing {
        if result.bytes() != input.bytes() {
            file.replace_with(|mut stage| Ok(stage.write_all(result.bytes())?))?;
        } else {
            file.check_current()?;
        }
    } else if let Some(output) = &dest.output {
        let permissions = if files::stdin_path(path) || files::stdin_path(output) {
            None
        } else {
            Some(output_permissions(fs::metadata(path)?.permissions()))
        };
        files::output(Some(output), out, permissions, |out| {
            Ok(out.write_all(result.bytes())?)
        })?;
    } else {
        let palette = if dest.json {
            Palette::disabled()
        } else {
            color.stdout()
        };
        let base_disasm = dest
            .disasm
            .then(|| PreviewDisasm::for_bytes(input.bytes(), None));
        for (index, step) in previews.iter_mut().enumerate() {
            step.step = index + 1;
            let step_disasm = base_disasm.as_ref().map(|d| {
                d.with_fallback_arch(step.precondition.as_ref().and_then(Precondition::arch))
            });
            step.print(dest.json, step_disasm.as_ref(), palette, out)?;
        }
    }
    Ok(())
}

fn output_permissions(mode: fs::Permissions) -> fs::Permissions {
    #[cfg(unix)]
    let mode = {
        use std::os::unix::fs::PermissionsExt;
        fs::Permissions::from_mode(mode.mode() & 0o777)
    };
    mode
}

fn check_boundaries(
    host: &Host,
    input: &ByteSnapshot,
    origin: u64,
    arch: Option<&str>,
    anchor: u64,
    start: u64,
    end: u64,
) -> Result<()> {
    let region = host
        .engine
        .file_region(input, start - origin, end - origin, origin)?
        .with_instruction_boundaries(
            arch.context("missing instruction architecture")?,
            anchor - origin,
        )?;
    ensure!(
        region.is_instruction_boundary(start - origin)
            && region.is_instruction_boundary(end - origin),
        "edit {start:#x}..{end:#x} does not span complete instructions from {anchor:#x}"
    );
    Ok(())
}

fn cardinality(host: &Host, options: &RewriteOptions) -> Result<Cardinality> {
    let value = options
        .expect
        .as_deref()
        .unwrap_or(if options.all { "1.." } else { "1" });
    script::cardinality(&host.engine, value)
}

struct Rules<'a> {
    language: &'a crate::args::Language,
    symbol_args: &'a [String],
    host: &'a Host,
    options: &'a RewriteOptions,
    expected: Cardinality,
    base: u64,
    symbols: Symbols,
    fallback_arch: Option<String>,
}

impl Rules<'_> {
    fn range(&self, length: u64) -> Result<std::ops::Range<u64>> {
        let (start, end) =
            files::checked_range(length, self.options.range.offset, self.options.range.length)?;
        Ok(start..end)
    }

    fn width(&self) -> WidthPolicy {
        if self.options.resize {
            WidthPolicy::Flexible
        } else {
            WidthPolicy::Preserve
        }
    }

    fn apply(
        &self,
        rule: CompiledRule,
        count: Option<Cardinality>,
        width: Option<WidthPolicy>,
        input: ByteSnapshot,
        previews: Option<&mut Vec<Preview>>,
    ) -> Result<ByteSnapshot> {
        let label = rule.source().path().display().to_string();
        let range = self.range(input.len())?;
        let engine = &self.host.engine;
        let mut region = engine.region(&input, range.start, range.end, None)?;
        if let Some(anchor) = self.options.code_start {
            region = region.with_instruction_boundaries(
                rule.schema()
                    .assembly_arch()
                    .context("missing instruction architecture")?,
                anchor,
            )?;
        }
        let width = width.unwrap_or(self.width());
        let expected = count.unwrap_or(self.expected);
        let precondition = if self.options.destination.json && previews.is_some() {
            Some(Precondition::for_rule(self, &rule, expected, width)?)
        } else {
            None
        };
        let bindings = self.host.bindings.rule_values();
        let target = self.host.target.clone();
        if matches!(rule.ast().body, RuleBody::Guarded { .. }) {
            let request =
                GuardedRewriteRequest::new(rule, region, expected, width, bindings, target)?;
            if previews.is_none() {
                let (_, output) = engine
                    .rewrite_guarded_bytes(&request)
                    .with_context(|| format!("execute {label}"))?;
                return Ok(engine.snapshot(output)?);
            }
            let result = engine
                .rewrite_guarded(&request)
                .with_context(|| format!("execute {label}"))?;
            if let Some(previews) = previews {
                let mut preview = Preview::new(
                    label,
                    result.candidates().len(),
                    input.len(),
                    result.output().len(),
                );
                for edit in result.edits() {
                    preview.change(
                        edit.before().range().start(),
                        edit.before().bytes(),
                        edit.after().bytes(),
                        Some(edit.arm_index()),
                    );
                }
                preview.precondition = precondition;
                previews.push(preview);
            }
            Ok(result.output().clone())
        } else {
            let relocated = rule.relocation_program().is_some();
            let request = RewriteRequest::new(rule, region, expected, width, bindings, target)?;
            if !relocated && previews.is_none() {
                let (_, output) = engine
                    .rewrite_bytes(&request)
                    .with_context(|| format!("execute {label}"))?;
                return Ok(engine.snapshot(output)?);
            }
            let result = if relocated {
                engine.rewrite_relocated(&request, self.base, Some(&self.symbols))
            } else {
                engine.rewrite(&request)
            }
            .with_context(|| format!("execute {label}"))?;
            if let Some(previews) = previews {
                let mut preview = Preview::new(
                    label,
                    result.candidates().len(),
                    input.len(),
                    result.output().len(),
                );
                for edit in result.edits() {
                    preview.change(
                        edit.before().range().start(),
                        edit.before().bytes(),
                        edit.after().bytes(),
                        None,
                    );
                }
                preview.precondition = precondition;
                previews.push(preview);
            }
            Ok(result.output().clone())
        }
    }
}

pub fn run(mut args: Run, color: ColorConfig, out: &mut dyn Write) -> Result<()> {
    ensure!(
        !args.ordered.is_empty(),
        "supply a script or an inline rule with -e"
    );
    let input = args.files.pop().unwrap_or_else(|| "-".into());
    let stdin_sources = args
        .ordered
        .iter()
        .filter(|stage| matches!(stage, RuleInput::File(path) if files::stdin_path(path)))
        .count();
    ensure!(
        stdin_sources + usize::from(files::stdin_path(&input)) <= 1,
        "stdin can supply the rules or the input bytes only once"
    );
    ensure!(
        !(args.options.destination.in_place && files::stdin_path(&input)),
        "--in-place requires a regular input file"
    );
    let host = Host::new(&args.language)?;
    let (mut prepared, editing) = if args.options.section.is_some() {
        if args.options.destination.in_place {
            (None, Some(EditFile::open(&input)?))
        } else {
            (Some(files::prepare_seekable(&input)?), None)
        }
    } else {
        (None, None)
    };
    let mut section_arch: Option<&'static str> = None;
    if let Some(sec_name) = &args.options.section {
        let sec = if let Some(prepared) = &prepared {
            crate::container::resolve_section_input(
                prepared,
                &input,
                sec_name,
                args.language.arch.as_deref(),
            )?
        } else {
            let edit = editing.as_ref().expect("in-place edit handle opened");
            let p = files::PreparedInput::from_file(edit.file.try_clone()?, 0, edit.stamp.len);
            crate::container::resolve_section_input(
                &p,
                &input,
                sec_name,
                args.language.arch.as_deref(),
            )?
        };
        let (abs_offset, eff_len, _) = crate::container::apply_section_range(
            &sec,
            args.options.range.offset.unwrap_or(0),
            args.options.range.length,
        )?;
        args.options.range.offset = Some(abs_offset);
        args.options.range.length = Some(eff_len);
        section_arch = sec.arch;
    }
    let hints = if args.asm && args.language.arch.is_none() && !args.language.syntax_only {
        if let Some(arch) = section_arch {
            vec![arch.to_owned()]
        } else if prepared.is_none() && editing.is_none() {
            crate::assembly::header::probe_file_hints(
                &input,
                args.options.range.offset,
                args.options.range.length,
            )
        } else {
            Vec::new()
        }
    } else {
        Vec::new()
    };
    let compiled = script::prepare(
        &host,
        &args.ordered,
        args.asm,
        args.options.code_start.is_some(),
        &hints,
    )?;
    ensure!(
        args.base.is_none() && args.symbols.is_empty() || compiled.has_relocation(),
        "--base and --symbol apply to relocation rules"
    );
    let mut symbols = Symbols::parse(&args.symbols)?;
    let fallback_arch = if compiled.has_relocation() {
        if prepared.is_none() && editing.is_none() && files::stdin_path(&input) {
            prepared = Some(files::prepare_seekable(&input)?);
        }
        let reloc_arch = args
            .language
            .arch
            .as_deref()
            .or_else(|| compiled.relocation_arch());
        let fallback = if let Some(prepared) = &prepared {
            crate::container::load_symbols_input(prepared, reloc_arch)
        } else if let Some(edit) = &editing {
            let p = files::PreparedInput::from_file(edit.file.try_clone()?, 0, edit.stamp.len);
            crate::container::load_symbols_input(&p, reloc_arch)
        } else {
            crate::container::load_symbols_for_arch(&input, reloc_arch)
        };
        symbols = symbols.with_fallback(fallback);
        reloc_arch.map(str::to_owned)
    } else {
        None
    };
    let rules = Rules {
        host: &host,
        options: &args.options,
        expected: cardinality(&host, &args.options)?,
        base: args.base.unwrap_or(0),
        symbols,
        fallback_arch,
        language: &args.language,
        symbol_args: &args.symbols,
    };
    pattern::run(
        &input, prepared, editing, &rules, compiled, args.asm, color, out,
    )
    .map_err(|error| {
        let display = input.display().to_string();
        if format!("{error:#}").contains(&display) {
            error
        } else {
            error.context(format!("run on {display}"))
        }
    })
}

pub fn patch(mut args: Patch, color: ColorConfig, out: &mut dyn Write) -> Result<()> {
    ensure!(
        !(args.options.destination.in_place && files::stdin_path(&args.input)),
        "--in-place requires a regular input file"
    );
    if let Some(offset) = args.at {
        offset::patch(&args, offset, None, None, None, None, None, color, out)
    } else if let Some(vma) = args.vma {
        let (prepared, editing) = if args.options.destination.in_place {
            (None, Some(EditFile::open(&args.input)?))
        } else {
            (Some(files::prepare_seekable(&args.input)?), None)
        };
        let resolved = if let Some(prepared) = &prepared {
            crate::container::resolve_vma_input(
                prepared,
                &args.input,
                vma,
                args.language.arch.as_deref(),
            )?
        } else {
            let edit = editing.as_ref().expect("in-place edit handle opened");
            let view = files::PreparedInput::from_file(edit.file.try_clone()?, 0, edit.stamp.len);
            crate::container::resolve_vma_input(
                &view,
                &args.input,
                vma,
                args.language.arch.as_deref(),
            )?
        };
        offset::patch(
            &args,
            resolved.file_offset,
            Some(resolved.vma),
            None,
            resolved.arch,
            prepared,
            editing,
            color,
            out,
        )
    } else if let Some(sym_name) = args.symbol.clone() {
        let (prepared, editing) = if args.options.destination.in_place {
            (None, Some(EditFile::open(&args.input)?))
        } else {
            (Some(files::prepare_seekable(&args.input)?), None)
        };
        let sym = if let Some(prepared) = &prepared {
            crate::container::resolve_symbol_input(
                prepared,
                &args.input,
                &sym_name,
                args.language.arch.as_deref(),
            )?
        } else {
            let edit = editing.as_ref().expect("in-place edit handle opened");
            let view = files::PreparedInput::from_file(edit.file.try_clone()?, 0, edit.stamp.len);
            crate::container::resolve_symbol_input(
                &view,
                &args.input,
                &sym_name,
                args.language.arch.as_deref(),
            )?
        };
        offset::patch(
            &args,
            sym.file_offset,
            Some(sym.vma),
            sym.size,
            sym.arch,
            prepared,
            editing,
            color,
            out,
        )
    } else {
        let (mut prepared, editing) = if args.options.section.is_some() {
            if args.options.destination.in_place {
                (None, Some(EditFile::open(&args.input)?))
            } else {
                (Some(files::prepare_seekable(&args.input)?), None)
            }
        } else {
            (None, None)
        };
        let mut section_arch: Option<&'static str> = None;
        if let Some(sec_name) = &args.options.section {
            let sec = if let Some(prepared) = &prepared {
                crate::container::resolve_section_input(
                    prepared,
                    &args.input,
                    sec_name,
                    args.language.arch.as_deref(),
                )?
            } else {
                let edit = editing.as_ref().expect("in-place edit handle opened");
                let p = files::PreparedInput::from_file(edit.file.try_clone()?, 0, edit.stamp.len);
                crate::container::resolve_section_input(
                    &p,
                    &args.input,
                    sec_name,
                    args.language.arch.as_deref(),
                )?
            };
            let (abs_offset, eff_len, _) = crate::container::apply_section_range(
                &sec,
                args.options.range.offset.unwrap_or(0),
                args.options.range.length,
            )?;
            args.options.range.offset = Some(abs_offset);
            args.options.range.length = Some(eff_len);
            section_arch = sec.arch;
        }
        if !args.asm && args.nop && args.language.arch.is_none() {
            if prepared.is_none()
                && editing.is_none()
                && files::stdin_path(&args.input)
                && !args.options.destination.in_place
            {
                prepared = Some(files::prepare_seekable(&args.input)?);
            }
            let inferred = section_arch.map(str::to_owned).or_else(|| {
                let hints = if let Some(p) = &prepared {
                    let start = args.options.range.offset.unwrap_or(0).min(p.len);
                    let end = args
                        .options
                        .range
                        .length
                        .map_or(p.len, |len| start.saturating_add(len).min(p.len));
                    p.region_reader()
                        .ok()
                        .and_then(|mut rr| {
                            crate::assembly::header::probe_range(&mut rr, p.len, &(start..end))
                                .ok()
                                .map(|h| h.names(start..end))
                        })
                        .unwrap_or_default()
                } else if let Some(edit) = &editing {
                    let start = args.options.range.offset.unwrap_or(0).min(edit.stamp.len);
                    let end = args
                        .options
                        .range
                        .length
                        .map_or(edit.stamp.len, |len| {
                            start.saturating_add(len).min(edit.stamp.len)
                        });
                    edit.file
                        .try_clone()
                        .ok()
                        .map(|f| files::PreparedInput::from_file(f, 0, edit.stamp.len))
                        .and_then(|p| p.region_reader().ok())
                        .and_then(|mut rr| {
                            crate::assembly::header::probe_range(
                                &mut rr,
                                edit.stamp.len,
                                &(start..end),
                            )
                            .ok()
                            .map(|h| h.names(start..end))
                        })
                        .unwrap_or_default()
                } else {
                    crate::assembly::header::probe_file_hints(
                        &args.input,
                        args.options.range.offset,
                        args.options.range.length,
                    )
                };
                (hints.len() == 1).then(|| hints[0].clone())
            });
            args.language.arch = Some(inferred.context(
                "--nop requires an architecture (pass --arch ARCH or target an ELF/Mach-O/PE/Wasm binary)",
            )?);
        }
        let host = Host::new(&args.language)?;
        let boundaries = args.options.code_start.is_some();
        let pattern = args.find.as_deref().context("missing match pattern")?;
        let rule = if args.asm {
            let hints = if args.language.arch.is_none() && !args.language.syntax_only {
                if let Some(arch) = section_arch {
                    vec![arch.to_owned()]
                } else if prepared.is_none() && editing.is_none() {
                    crate::assembly::header::probe_file_hints(
                        &args.input,
                        args.options.range.offset,
                        args.options.range.length,
                    )
                } else {
                    Vec::new()
                }
            } else {
                Vec::new()
            };
            if let Some(native) = &args.emit {
                let search = Sequence::parse(pattern)?.pattern()?;
                let rule = format!("{search}\n=>\n{native}");
                match host.assembly_rule_with_hints(language::inline(rule)?, boundaries, &hints) {
                    Ok(compiled) => compiled,
                    Err(native_error) => {
                        // Older commands also used --emit for a bare assembly sequence.
                        // Only attempt that fallback when `--emit` does not look like native
                        // Bsed syntax and `--find` itself is valid assembly, so LHS errors
                        // are never reported twice.
                        let looks_native = native.contains('<')
                            || native.contains('{')
                            || native.contains("case ")
                            || native.contains("=>");
                        if !looks_native
                            && host
                                .assembly_pattern_with_hints(
                                    language::inline(pattern.to_owned())?,
                                    boundaries,
                                    &hints,
                                )
                                .is_ok()
                        {
                            host.assembly_script_rule_with_hints(
                                language::inline(format!("{pattern}\n=>\n{native}"))?,
                                boundaries,
                                &hints,
                            )
                            .map_err(|asm_error| {
                                native_error.context(format!(
                                    "--emit also failed as assembly: {asm_error:#}"
                                ))
                            })?
                        } else {
                            return Err(native_error);
                        }
                    }
                }
            } else if args.nop {
                host.assembly_script_rule_with_hints(
                    language::inline(format!("{pattern}\n=>\nnop"))?,
                    boundaries,
                    &hints,
                )?
            } else {
                let replacement = args.replace.as_deref().context("missing replacement")?;
                host.assembly_script_rule_with_hints(
                    language::inline(format!("{pattern}\n=>\n{replacement}"))?,
                    boundaries,
                    &hints,
                )?
            }
        } else if args.nop {
            let pattern_src = language::pattern_arg(pattern)?;
            Programs::One(host.rule(language::inline(format!("{pattern_src}\n=>\n`nop`"))?)?)
        } else {
            let pattern = if args.text {
                language::fragment(pattern.as_bytes())
            } else {
                language::pattern_arg(pattern)?
            };
            let emission = match args.emit {
                Some(text) => text,
                None => language::fragment(&language::bytes_arg(
                    args.replace.as_deref().context("missing replacement")?,
                    args.text,
                )?),
            };
            Programs::One(host.rule(language::inline(format!("{pattern}\n=>\n{emission}"))?)?)
        };
        let mut symbols = Symbols::default();
        let fallback_arch = if let Some(prog) = rule.first().relocation_program() {
            if prepared.is_none() && editing.is_none() && files::stdin_path(&args.input) {
                prepared = Some(files::prepare_seekable(&args.input)?);
            }
            let reloc_arch = args
                .language
                .arch
                .as_deref()
                .or_else(|| Some(crate::container::relocation_arch_name(prog.architecture())));
            let fallback = if let Some(prepared) = &prepared {
                crate::container::load_symbols_input(prepared, reloc_arch)
            } else if let Some(edit) = &editing {
                let p = files::PreparedInput::from_file(edit.file.try_clone()?, 0, edit.stamp.len);
                crate::container::load_symbols_input(&p, reloc_arch)
            } else {
                crate::container::load_symbols_for_arch(&args.input, reloc_arch)
            };
            symbols = symbols.with_fallback(fallback);
            reloc_arch.map(str::to_owned)
        } else {
            None
        };
        let rules = Rules {
            host: &host,
            options: &args.options,
            expected: cardinality(&host, &args.options)?,
            base: 0,
            symbols,
            fallback_arch,
            language: &args.language,
            symbol_args: &[],
        };
        pattern::write(&args.input, prepared, editing, &rules, &rule, color, out)
    }
    .map_err(|error| {
        let display = args.input.display().to_string();
        if format!("{error:#}").contains(&display) {
            error
        } else {
            error.context(format!("patch {display}"))
        }
    })
}
