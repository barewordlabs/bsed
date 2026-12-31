//! Read-only ELF, Mach-O, PE, and WebAssembly container awareness (`--section`,
//! `--vma`, `--symbol`, `bsed info`, `LC_DATA_IN_CODE`, VMA mapping, and symbol
//! resolution) powered by `object::ReadCache` over bounded `Read + Seek` handles
//! with zero full-file reads and zero format mutation.
use std::{
    collections::{BTreeMap, HashMap},
    ops::Range,
    path::Path,
};

use anyhow::{Context, Result, bail, ensure};
use bsed_lang::relocation::{RelocationArchitecture, RelocationIntent};
use object::{
    Architecture, Endianness, ExportTarget, NameOrOrdinal, Object, ObjectSection, ObjectSegment,
    ObjectSymbol, ReadCache, ReadRef, SectionFlags, SymbolKind, elf, macho,
    read::{
        elf::{ElfFile32, ElfFile64, FileHeader as _, ProgramHeader as _},
        macho::{
            FatArch, MachHeader as _, MachOFatFile32, MachOFatFile64, MachOFile32, MachOFile64,
            Section as _, Segment as _,
        },
        pe::{PeFile32, PeFile64},
    },
};
use sha2::{Digest, Sha256};

use crate::files::{self, PreparedInput};

pub fn relocation_arch_name(arch: RelocationArchitecture) -> &'static str {
    match arch {
        RelocationArchitecture::X86_64 => "x86_64",
        RelocationArchitecture::Arm64 => "arm64",
    }
}

#[derive(Clone, Debug)]
struct PendingSliceHeader {
    offset: u64,
    end: u64,
    buf: Vec<u8>,
}

/// Lightweight map of validated `(file_start, file_end, vma)` section ranges
/// and per-slice architectures across a container (including all slices of a
/// universal Mach-O) for O(1)-RAM VMA and `--disasm` resolution without `--section`.
#[derive(Clone, Debug, Default)]
pub struct VmaMap {
    ranges: Vec<(u64, u64, u64)>,
    slices: Vec<(u64, u64, &'static str, &'static str)>,
    pending_macho_slices: Vec<PendingSliceHeader>,
}

impl VmaMap {
    pub fn resolve(&self, offset: u64) -> Option<u64> {
        self.ranges.iter().find_map(|&(start, end, vma)| {
            (offset >= start && offset < end).then(|| vma.checked_add(offset - start))?
        })
    }

    pub fn arch_at(&self, offset: u64) -> Option<&'static str> {
        self.slices
            .iter()
            .find_map(|&(start, end, arch, _)| (offset >= start && offset < end).then_some(arch))
    }

    /// Return the file-offset range `start..end` of the mapped section/segment
    /// enclosing `offset`, if any.
    pub fn section_range_at(&self, offset: u64) -> Option<Range<u64>> {
        self.ranges
            .iter()
            .find_map(|&(start, end, _)| (offset >= start && offset < end).then_some(start..end))
    }

    pub fn has_pending_slices(&self) -> bool {
        !self.pending_macho_slices.is_empty()
    }

    /// Observe streamed bytes at `chunk_offset..chunk_offset + chunk.len()` in
    /// O(1) RAM so fat Mach-O slices starting past the initial 256 KiB pipe
    /// prefix parse their Mach-O load commands as soon as the stream reaches them.
    pub fn ingest_stream_bytes(&mut self, chunk_offset: u64, chunk: &[u8]) {
        if self.pending_macho_slices.is_empty() || chunk.is_empty() {
            return;
        }
        let chunk_end = chunk_offset.saturating_add(chunk.len() as u64);
        let mut ranges = std::mem::take(&mut self.ranges);
        self.pending_macho_slices.retain_mut(|pending| {
            let cap = pending
                .end
                .saturating_sub(pending.offset)
                .min(crate::input::PIPE_HEADER_PREFIX_BYTES as u64) as usize;
            if cap == 0 {
                return false;
            }
            let want_off = pending.offset.saturating_add(pending.buf.len() as u64);
            let cap_end = pending.offset.saturating_add(cap as u64);
            if want_off >= chunk_offset && want_off < chunk_end && want_off < cap_end {
                let src_start = (want_off - chunk_offset) as usize;
                let take = (chunk_end.min(cap_end) - want_off) as usize;
                pending
                    .buf
                    .extend_from_slice(&chunk[src_start..src_start + take]);
            }
            if let Some(needed) = macho_header_total_bytes(&pending.buf) {
                if needed == 0 {
                    pending.buf = Vec::new();
                    return false;
                }
                if pending.buf.len() >= needed || pending.buf.len() >= cap {
                    collect_thin_macho_header_vmas(&pending.buf, pending.offset, &mut ranges);
                    pending.buf = Vec::new();
                    return false;
                }
            } else if pending.buf.len() >= cap {
                pending.buf = Vec::new();
                return false;
            }
            true
        });
        self.ranges = ranges;
    }
}

fn macho_header_total_bytes(bytes: &[u8]) -> Option<usize> {
    let head = bytes.get(..4)?;
    let magic = u32::from_be_bytes([head[0], head[1], head[2], head[3]]);
    match magic {
        0xfeed_face | 0xcefa_edfe => {
            if bytes.len() < std::mem::size_of::<macho::MachHeader32<Endianness>>() {
                return None;
            }
            let Ok(hdr) = macho::MachHeader32::<Endianness>::parse(bytes, 0) else {
                return Some(0);
            };
            let Ok(endian) = hdr.endian() else {
                return Some(0);
            };
            Some(
                std::mem::size_of::<macho::MachHeader32<Endianness>>()
                    .saturating_add(hdr.sizeofcmds(endian) as usize),
            )
        }
        0xfeed_facf | 0xcffa_edfe => {
            if bytes.len() < std::mem::size_of::<macho::MachHeader64<Endianness>>() {
                return None;
            }
            let Ok(hdr) = macho::MachHeader64::<Endianness>::parse(bytes, 0) else {
                return Some(0);
            };
            let Ok(endian) = hdr.endian() else {
                return Some(0);
            };
            Some(
                std::mem::size_of::<macho::MachHeader64<Endianness>>()
                    .saturating_add(hdr.sizeofcmds(endian) as usize),
            )
        }
        _ => Some(0),
    }
}

fn fat_cputype_arch(
    cputype: macho::CpuType,
    cpusubtype: macho::CpuSubtype,
) -> Option<&'static str> {
    use object::macho::*;
    Some(match cputype {
        CPU_TYPE_X86 => "x86",
        CPU_TYPE_X86_64 => "x86_64",
        CPU_TYPE_ARM => "arm32",
        CPU_TYPE_ARM64 => {
            let subtype = cpusubtype.0 & !CPU_SUBTYPE_MASK;
            if subtype == CPU_SUBTYPE_ARM64E.0 || subtype == 12 {
                "arm64e"
            } else {
                "arm64"
            }
        }
        CPU_TYPE_POWERPC => "powerpc32",
        CPU_TYPE_POWERPC64 => "powerpc64",
        _ => return None,
    })
}

fn fat_cputype_slice_label(
    cputype: macho::CpuType,
    cpusubtype: macho::CpuSubtype,
) -> Option<&'static str> {
    use object::macho::*;
    if cputype == CPU_TYPE_ARM64 {
        let subtype = cpusubtype.0 & !CPU_SUBTYPE_MASK;
        return Some(match subtype {
            0 | 1 => "arm64",
            2 => "arm64e",
            12 => "arm64e.x1",
            _ => "arm64",
        });
    }
    fat_cputype_arch(cputype, cpusubtype)
}

fn macho_arch_compat(slice_arch: Option<&str>, want: &str) -> bool {
    matches!(
        (slice_arch, want),
        (
            Some("arm64" | "arm64e" | "arm64e.x1"),
            "arm64" | "arm64e" | "arm64e.x1"
        )
    )
}

fn macho64_slice_label<'a, R: ReadRef<'a>>(
    file: &MachOFile64<'a, Endianness, R>,
) -> Option<&'static str> {
    let endian = file.endian();
    let hdr = file.macho_header();
    if hdr.cputype(endian) == macho::CPU_TYPE_ARM64 {
        return fat_cputype_slice_label(hdr.cputype(endian), hdr.cpusubtype(endian));
    }
    arch_name_of(file)
}

fn macho64_arch_name<'a, R: ReadRef<'a>>(
    file: &MachOFile64<'a, Endianness, R>,
) -> Option<&'static str> {
    let endian = file.endian();
    let hdr = file.macho_header();
    if hdr.cputype(endian) == macho::CPU_TYPE_ARM64 {
        return fat_cputype_arch(hdr.cputype(endian), hdr.cpusubtype(endian));
    }
    arch_name_of(file)
}

fn macho_slice_display_name<'a, R: ReadRef<'a>>(c: &ParsedContainer<'a, R>) -> String {
    if let ParsedContainer::MachO64 { file, .. } = c {
        let endian = file.endian();
        let hdr = file.macho_header();
        if hdr.cputype(endian) == macho::CPU_TYPE_ARM64 {
            let subtype = hdr.cpusubtype(endian).0 & !macho::CPU_SUBTYPE_MASK;
            return match subtype {
                0 | 1 => "arm64".to_owned(),
                2 => "arm64e".to_owned(),
                12 => "arm64e.x1".to_owned(),
                other => format!("arm64 (subtype {other})"),
            };
        }
    }
    c.arch_name().unwrap_or("unknown").to_owned()
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct SectionInfo {
    pub name: String,
    pub offset: u64,
    pub size: u64,
    pub vma: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arch: Option<&'static str>,
    #[serde(skip)]
    pub mapped: bool,
}

/// Embedded data-in-code range (e.g. Mach-O `LC_DATA_IN_CODE` jump tables inside `__TEXT,__text`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DataInCodeRange {
    pub file_start: u64,
    pub file_end: u64,
    pub unit: usize,
    pub label: &'static str,
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct SliceInfo {
    pub arch: String,
    pub offset: u64,
    pub size: u64,
}

fn serialize_opt_arc_str<S: serde::Serializer>(
    v: &Option<std::sync::Arc<str>>,
    s: S,
) -> std::result::Result<S::Ok, S::Error> {
    match v {
        Some(arc) => s.serialize_str(arc.as_ref()),
        None => s.serialize_none(),
    }
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct SymbolInfo {
    pub name: String,
    pub address: u64,
    pub size: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_offset: Option<u64>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "serialize_opt_arc_str"
    )]
    pub section: Option<std::sync::Arc<str>>,
    pub kind: &'static str,
    pub global: bool,
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct ImportInfo {
    pub name: String,
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "serialize_opt_arc_str"
    )]
    pub library: Option<std::sync::Arc<str>>,
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct ExportInfo {
    pub name: String,
    pub address: u64,
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct BinaryInfo {
    pub format: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arch: Option<&'static str>,
    pub endian: &'static str,
    pub file_size: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry: Option<u64>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub slices: Vec<SliceInfo>,
    pub sections: Vec<SectionInfo>,
    pub symbols: Vec<SymbolInfo>,
    pub imports: Vec<ImportInfo>,
    pub exports: Vec<ExportInfo>,
    pub data_in_code_count: usize,
}

#[derive(Clone, Debug)]
pub struct ResolvedVma {
    pub file_offset: u64,
    pub remaining: u64,
    pub vma: u64,
    pub arch: Option<&'static str>,
}

#[derive(Clone, Debug)]
pub struct ResolvedSymbol {
    pub file_offset: u64,
    pub size: Option<u64>,
    pub vma: u64,
    pub arch: Option<&'static str>,
}

#[derive(Clone, Debug, Default)]
pub struct DisasmSymbols {
    names: String,
    ranges: HashMap<u64, (u32, u32)>,
}

impl DisasmSymbols {
    pub fn is_empty(&self) -> bool {
        self.ranges.is_empty()
    }

    pub fn get(&self, addr: u64) -> Option<&str> {
        let &(start, len) = self.ranges.get(&addr)?;
        self.names
            .get(start as usize..start as usize + len as usize)
    }

    pub fn sorted_addrs(&self) -> Vec<u64> {
        let mut addrs: Vec<u64> = self.ranges.keys().copied().collect();
        addrs.sort_unstable();
        addrs
    }

    fn insert_name(&mut self, addr: u64, name: &str, replace_dollar: bool) {
        if let Some(slot) = self.ranges.get_mut(&addr) {
            if replace_dollar
                && self
                    .names
                    .get(slot.0 as usize..slot.0 as usize + slot.1 as usize)
                    .is_some_and(|existing| existing.starts_with('$'))
            {
                let start = self.names.len() as u32;
                self.names.push_str(name);
                *slot = (start, name.len() as u32);
            }
        } else {
            let start = self.names.len() as u32;
            self.names.push_str(name);
            self.ranges.insert(addr, (start, name.len() as u32));
        }
    }
}

/// Apply optional section-relative `--offset` and `--length` bounds to a
/// resolved section, returning `(abs_file_offset, effective_len, effective_vma)`.
pub fn apply_section_range(
    sec: &SectionInfo,
    rel_offset: u64,
    length: Option<u64>,
) -> Result<(u64, u64, u64)> {
    ensure!(
        rel_offset <= sec.size,
        "offset {rel_offset:#x} exceeds section `{}` size {:#x}",
        sec.name,
        sec.size
    );
    let abs_offset = sec
        .offset
        .checked_add(rel_offset)
        .context("section offset overflow")?;
    let remaining = sec.size - rel_offset;
    let effective_len = length.map_or(remaining, |l| l.min(remaining));
    let effective_vma = sec.vma.wrapping_add(rel_offset);
    Ok((abs_offset, effective_len, effective_vma))
}

#[derive(Clone, Copy)]
struct SliceRef<R> {
    inner: R,
    base: u64,
    len: u64,
}

impl<'a, R: ReadRef<'a>> ReadRef<'a> for SliceRef<R> {
    fn len(self) -> std::result::Result<u64, ()> {
        Ok(self.len)
    }

    fn read_bytes_at(self, offset: u64, size: u64) -> std::result::Result<&'a [u8], ()> {
        let end = offset.checked_add(size).ok_or(())?;
        if end > self.len {
            return Err(());
        }
        let abs = self.base.checked_add(offset).ok_or(())?;
        self.inner.read_bytes_at(abs, size)
    }

    fn read_bytes_at_until(
        self,
        range: Range<u64>,
        delimiter: u8,
    ) -> std::result::Result<&'a [u8], ()> {
        if range.start > range.end || range.end > self.len {
            return Err(());
        }
        let start = self.base.checked_add(range.start).ok_or(())?;
        let end = self.base.checked_add(range.end).ok_or(())?;
        self.inner.read_bytes_at_until(start..end, delimiter)
    }
}

/// Parsed function body inside a spec-compliant WebAssembly `code` section
/// (`vec(code)`), pointing directly to the function's instruction `expr` bytes
/// past `body_size` and `vec(locals)` framing.
#[derive(Clone, Debug)]
pub struct WasmCodeBody {
    pub func_index: u32,
    pub name: Option<String>,
    pub expr_offset: u64,
    pub end_offset: u64,
    pub local_count: u32,
}

struct WasmModule {
    arch: &'static str,
    sections: Vec<SectionInfo>,
    imports: Vec<ImportInfo>,
    exports: Vec<ExportInfo>,
    code_bodies: Vec<WasmCodeBody>,
}

fn read_uleb_u32<'a, R: ReadRef<'a>>(data: R, off: &mut u64, end: u64) -> Option<u32> {
    let mut val = 0u32;
    let mut shift = 0u32;
    for _ in 0..5 {
        if *off >= end {
            return None;
        }
        let b = data.read_bytes_at(*off, 1).ok()?[0];
        *off += 1;
        if shift == 28 && (b & 0xf0) != 0 {
            return None;
        }
        val |= u32::from(b & 0x7f) << shift;
        if b & 0x80 == 0 {
            return Some(val);
        }
        shift += 7;
    }
    None
}

fn read_uleb_u64<'a, R: ReadRef<'a>>(data: R, off: &mut u64, end: u64) -> Option<u64> {
    let mut val = 0u64;
    let mut shift = 0u32;
    for _ in 0..10 {
        if *off >= end {
            return None;
        }
        let b = data.read_bytes_at(*off, 1).ok()?[0];
        *off += 1;
        if shift == 63 && b > 0x01 {
            return None;
        }
        val |= u64::from(b & 0x7f) << shift;
        if b & 0x80 == 0 {
            return Some(val);
        }
        shift += 7;
    }
    None
}

fn skip_sleb_i33<'a, R: ReadRef<'a>>(data: R, off: &mut u64, end: u64) -> Option<()> {
    for _ in 0..5 {
        if *off >= end {
            return None;
        }
        let b = data.read_bytes_at(*off, 1).ok()?[0];
        *off += 1;
        if b & 0x80 == 0 {
            return Some(());
        }
    }
    None
}

fn read_wasm_byte<'a, R: ReadRef<'a>>(data: R, off: &mut u64, end: u64) -> Option<u8> {
    if *off >= end {
        return None;
    }
    let b = data.read_bytes_at(*off, 1).ok()?[0];
    *off += 1;
    Some(b)
}

fn skip_wasm_valtype_with_first<'a, R: ReadRef<'a>>(
    first: u8,
    data: R,
    off: &mut u64,
    end: u64,
) -> Option<()> {
    match first {
        0x63 | 0x64 => skip_sleb_i33(data, off, end),
        0x7f | 0x7e | 0x7d | 0x7c | 0x7b | 0x70 | 0x6f | 0x73 | 0x72 | 0x71 | 0x6e | 0x6d
        | 0x6c | 0x6b | 0x6a | 0x69 | 0x68 | 0x67 | 0x66 | 0x65 => Some(()),
        _ => None,
    }
}

fn skip_wasm_valtype<'a, R: ReadRef<'a>>(data: R, off: &mut u64, end: u64) -> Option<()> {
    let first = read_wasm_byte(data, off, end)?;
    skip_wasm_valtype_with_first(first, data, off, end)
}

fn read_wasm_limits<'a, R: ReadRef<'a>>(data: R, off: &mut u64, end: u64) -> Option<bool> {
    let flags = read_wasm_byte(data, off, end)?;
    let is_64 = (flags & 0x04) != 0;
    if is_64 {
        read_uleb_u64(data, off, end)?;
        if (flags & 0x01) != 0 {
            read_uleb_u64(data, off, end)?;
        }
    } else {
        read_uleb_u32(data, off, end)?;
        if (flags & 0x01) != 0 {
            read_uleb_u32(data, off, end)?;
        }
    }
    if (flags & 0x08) != 0 {
        read_uleb_u32(data, off, end)?;
    }
    Some(is_64)
}

fn read_wasm_import_desc<'a, R: ReadRef<'a>>(
    kind: u8,
    data: R,
    off: &mut u64,
    end: u64,
) -> Option<bool> {
    match kind {
        0x00 => {
            read_uleb_u32(data, off, end)?;
            Some(false)
        }
        0x01 => {
            skip_wasm_valtype(data, off, end)?;
            read_wasm_limits(data, off, end)
        }
        0x02 => read_wasm_limits(data, off, end),
        0x03 => {
            skip_wasm_valtype(data, off, end)?;
            let _mutability = read_wasm_byte(data, off, end)?;
            Some(false)
        }
        0x04 => {
            let _attribute = read_wasm_byte(data, off, end)?;
            read_uleb_u32(data, off, end)?;
            Some(false)
        }
        _ => None,
    }
}

fn skip_wasm_const_expr<'a, R: ReadRef<'a>>(data: R, off: &mut u64, end: u64) -> Option<()> {
    loop {
        match read_wasm_byte(data, off, end)? {
            0x0b => return Some(()),
            0x41 => skip_sleb_i33(data, off, end)?,
            0x42 => {
                let mut done = false;
                for _ in 0..10 {
                    if read_wasm_byte(data, off, end)? & 0x80 == 0 {
                        done = true;
                        break;
                    }
                }
                if !done {
                    return None;
                }
            }
            0x43 => {
                *off = off.checked_add(4)?;
                if *off > end {
                    return None;
                }
            }
            0x44 => {
                *off = off.checked_add(8)?;
                if *off > end {
                    return None;
                }
            }
            0xfd => {
                if read_uleb_u32(data, off, end)? != 0x0c {
                    return None;
                }
                *off = off.checked_add(16)?;
                if *off > end {
                    return None;
                }
            }
            0x6a..=0x6c | 0x7c..=0x7e => {}
            0xd0 => skip_sleb_i33(data, off, end)?,
            0xd1 => {}
            0xd2 | 0x23 => {
                read_uleb_u32(data, off, end)?;
            }
            _ => return None,
        }
    }
}

fn read_wasm_table_entry<'a, R: ReadRef<'a>>(data: R, off: &mut u64, end: u64) -> Option<bool> {
    let first = read_wasm_byte(data, off, end)?;
    let initialized = first == 0x40;
    let is_64 = if initialized {
        if read_wasm_byte(data, off, end)? != 0 {
            return None;
        }
        skip_wasm_valtype(data, off, end)?;
        read_wasm_limits(data, off, end)?
    } else {
        skip_wasm_valtype_with_first(first, data, off, end)?;
        read_wasm_limits(data, off, end)?
    };
    if initialized {
        skip_wasm_const_expr(data, off, end)?;
    }
    Some(is_64)
}

fn skip_wasm_string<'a, R: ReadRef<'a>>(data: R, off: &mut u64, end: u64) -> Option<u64> {
    let len = u64::from(read_uleb_u32(data, off, end)?);
    let str_end = off.checked_add(len)?;
    if str_end > end {
        return None;
    }
    *off = str_end;
    Some(len)
}

fn read_wasm_string<'a, R: ReadRef<'a>>(data: R, off: &mut u64, end: u64) -> Option<String> {
    let len = u64::from(read_uleb_u32(data, off, end)?);
    let str_end = off.checked_add(len)?;
    if str_end > end {
        return None;
    }
    let bytes = data.read_bytes_at(*off, len).ok()?;
    *off = str_end;
    Some(String::from_utf8_lossy(bytes).into_owned())
}

fn parse_wasm_code_bodies<'a, R: ReadRef<'a>>(
    data: R,
    payload_start: u64,
    payload_end: u64,
    imported_func_count: u32,
    export_func_names: &HashMap<u32, String>,
) -> Option<Vec<WasmCodeBody>> {
    let mut cur = payload_start;
    let func_count = read_uleb_u32(data, &mut cur, payload_end)?;
    if func_count > 1_000_000 {
        return None;
    }
    let mut bodies = Vec::with_capacity((func_count as usize).min(256));
    for i in 0..func_count {
        let body_size = read_uleb_u32(data, &mut cur, payload_end)?;
        let body_start = cur;
        let body_end = body_start.checked_add(u64::from(body_size))?;
        if body_size == 0 || body_end > payload_end {
            return None;
        }
        let local_decl_count = read_uleb_u32(data, &mut cur, body_end)?;
        let mut local_count = 0u32;
        for _ in 0..local_decl_count {
            let n = read_uleb_u32(data, &mut cur, body_end)?;
            local_count = local_count.saturating_add(n);
            skip_wasm_valtype(data, &mut cur, body_end)?;
        }
        if cur >= body_end {
            return None;
        }
        // Every spec-valid WebAssembly function expression terminates with `0x0b` (`end`).
        if data.read_bytes_at(body_end - 1, 1).ok()?[0] != 0x0b {
            return None;
        }
        let func_index = imported_func_count.checked_add(i)?;
        bodies.push(WasmCodeBody {
            func_index,
            name: export_func_names.get(&func_index).cloned(),
            expr_offset: cur,
            end_offset: body_end,
            local_count,
        });
        cur = body_end;
    }
    if cur != payload_end {
        return None;
    }
    Some(bodies)
}

fn parse_wasm<'a, R: ReadRef<'a>>(data: R) -> Option<WasmModule> {
    let total = data.len().ok()?;
    if total < 8 {
        return None;
    }
    let hdr = data.read_bytes_at(0, 8).ok()?;
    if hdr != b"\0asm\x01\x00\x00\x00" {
        return None;
    }
    let mut off = 8u64;
    let mut raw_sections: Vec<(String, u64, u64)> = Vec::new();
    let mut is_wasm64 = false;
    let mut imports = Vec::new();
    let mut exports = Vec::new();
    let mut imported_func_count = 0u32;
    let mut export_func_names: HashMap<u32, String> = HashMap::new();
    let mut code_range: Option<(u64, u64)> = None;
    while off < total {
        let id = data.read_bytes_at(off, 1).ok()?[0];
        off += 1;
        let size = u64::from(read_uleb_u32(data, &mut off, total)?);
        let payload_start = off;
        let payload_end = payload_start.checked_add(size)?;
        if payload_end > total {
            return None;
        }
        let name = match id {
            0 => {
                let mut cur = payload_start;
                let custom = read_wasm_string(data, &mut cur, payload_end)?;
                if !custom.is_empty() {
                    format!("custom:{custom}")
                } else {
                    "custom".to_owned()
                }
            }
            1 => "type".to_owned(),
            2 => {
                let mut cur = payload_start;
                let count = read_uleb_u32(data, &mut cur, payload_end)?;
                for _ in 0..count {
                    let collect = imports.len() < 4096;
                    let (module, field_empty, field_opt) = if collect {
                        let module = read_wasm_string(data, &mut cur, payload_end)?;
                        let field = read_wasm_string(data, &mut cur, payload_end)?;
                        let empty = field.is_empty();
                        (Some(module), empty, Some(field))
                    } else {
                        skip_wasm_string(data, &mut cur, payload_end)?;
                        let field_len = skip_wasm_string(data, &mut cur, payload_end)?;
                        (None, field_len == 0, None)
                    };
                    let first = read_wasm_byte(data, &mut cur, payload_end)?;
                    if field_empty && matches!(first, 0x7e | 0x7f) {
                        let common = first == 0x7e;
                        let mut common_is_func = false;
                        let common_wide = if common {
                            let kind = read_wasm_byte(data, &mut cur, payload_end)?;
                            common_is_func = kind == 0x00;
                            read_wasm_import_desc(kind, data, &mut cur, payload_end)?
                        } else {
                            false
                        };
                        let group_count = read_uleb_u32(data, &mut cur, payload_end)?;
                        if common_wide && group_count != 0 {
                            is_wasm64 = true;
                        }
                        for _ in 0..group_count {
                            let member_opt = if imports.len() < 4096 {
                                Some(read_wasm_string(data, &mut cur, payload_end)?)
                            } else {
                                skip_wasm_string(data, &mut cur, payload_end)?;
                                None
                            };
                            let is_func = if !common {
                                let kind = read_wasm_byte(data, &mut cur, payload_end)?;
                                if read_wasm_import_desc(kind, data, &mut cur, payload_end)? {
                                    is_wasm64 = true;
                                }
                                kind == 0x00
                            } else {
                                common_is_func
                            };
                            if is_func {
                                imported_func_count = imported_func_count.saturating_add(1);
                            }
                            if let (Some(member), Some(module_name)) = (member_opt, module.as_ref())
                                && imports.len() < 4096
                            {
                                imports.push(ImportInfo {
                                    name: member,
                                    library: Some(std::sync::Arc::from(module_name.as_str())),
                                });
                            }
                        }
                    } else {
                        if first == 0x00 {
                            imported_func_count = imported_func_count.saturating_add(1);
                        }
                        if read_wasm_import_desc(first, data, &mut cur, payload_end)? {
                            is_wasm64 = true;
                        }
                        if let (Some(module_name), Some(field_name)) = (module, field_opt)
                            && imports.len() < 4096
                        {
                            imports.push(ImportInfo {
                                name: field_name,
                                library: Some(std::sync::Arc::from(module_name)),
                            });
                        }
                    }
                }
                if cur != payload_end {
                    return None;
                }
                "import".to_owned()
            }
            3 => "function".to_owned(),
            4 => {
                let mut cur = payload_start;
                let count = read_uleb_u32(data, &mut cur, payload_end)?;
                for _ in 0..count {
                    if read_wasm_table_entry(data, &mut cur, payload_end)? {
                        is_wasm64 = true;
                    }
                }
                if cur != payload_end {
                    return None;
                }
                "table".to_owned()
            }
            5 => {
                let mut cur = payload_start;
                let count = read_uleb_u32(data, &mut cur, payload_end)?;
                for _ in 0..count {
                    if read_wasm_limits(data, &mut cur, payload_end)? {
                        is_wasm64 = true;
                    }
                }
                if cur != payload_end {
                    return None;
                }
                "memory".to_owned()
            }
            6 => "global".to_owned(),
            7 => {
                let mut cur = payload_start;
                let count = read_uleb_u32(data, &mut cur, payload_end)?;
                for _ in 0..count {
                    let name_pos = cur;
                    skip_wasm_string(data, &mut cur, payload_end)?;
                    let kind = read_wasm_byte(data, &mut cur, payload_end)?;
                    let idx = read_uleb_u32(data, &mut cur, payload_end)?;
                    let need_export = exports.len() < 4096;
                    let need_func_name = kind == 0x00 && !export_func_names.contains_key(&idx);
                    if need_export || need_func_name {
                        let mut name_cur = name_pos;
                        let name = read_wasm_string(data, &mut name_cur, payload_end)?;
                        if need_func_name {
                            export_func_names.insert(idx, name.clone());
                        }
                        if need_export {
                            exports.push(ExportInfo {
                                name,
                                address: u64::from(idx),
                            });
                        }
                    }
                }
                if cur != payload_end {
                    return None;
                }
                "export".to_owned()
            }
            8 => "start".to_owned(),
            9 => "element".to_owned(),
            10 => {
                code_range = Some((payload_start, payload_end));
                "code".to_owned()
            }
            11 => "data".to_owned(),
            12 => "data_count".to_owned(),
            13 => "tag".to_owned(),
            other => format!("section_{other}"),
        };
        raw_sections.push((name, payload_start, size));
        off = payload_end;
    }
    let code_bodies = match code_range {
        Some((s, e)) => {
            parse_wasm_code_bodies(data, s, e, imported_func_count, &export_func_names)?
        }
        None => Vec::new(),
    };
    let arch = if is_wasm64 { "wasm64" } else { "wasm32" };
    let sections = raw_sections
        .into_iter()
        .map(|(name, offset, size)| SectionInfo {
            name,
            offset,
            size,
            vma: offset,
            arch: Some(arch),
            mapped: true,
        })
        .collect();
    Some(WasmModule {
        arch,
        sections,
        imports,
        exports,
        code_bodies,
    })
}

enum ParsedContainer<'a, R: ReadRef<'a>> {
    Elf32(ElfFile32<'a, Endianness, R>),
    Elf64(ElfFile64<'a, Endianness, R>),
    MachO32 {
        file: MachOFile32<'a, Endianness, SliceRef<R>>,
        slice_offset: u64,
        slice_len: u64,
    },
    MachO64 {
        file: MachOFile64<'a, Endianness, SliceRef<R>>,
        slice_offset: u64,
        slice_len: u64,
    },
    Pe32(PeFile32<'a, R>),
    Pe64(PeFile64<'a, R>),
    Wasm(WasmModule),
}

fn arch_name_of<'a>(obj: &impl Object<'a>) -> Option<&'static str> {
    let endian = obj.endianness();
    Some(match obj.architecture() {
        Architecture::I386 => "x86",
        Architecture::X86_64 => "x86_64",
        Architecture::Arm => match endian {
            Endianness::Big => "arm32eb",
            Endianness::Little => "arm32",
        },
        Architecture::Aarch64 => "arm64",
        Architecture::Riscv32 => "riscv32",
        Architecture::Riscv64 => "riscv64",
        Architecture::Mips => match endian {
            Endianness::Big => "mips32",
            Endianness::Little => "mips32el",
        },
        Architecture::Mips64 => match endian {
            Endianness::Big => "mips64",
            Endianness::Little => "mips64el",
        },
        Architecture::PowerPc => match endian {
            Endianness::Big => "powerpc32",
            Endianness::Little => "powerpc32le",
        },
        Architecture::PowerPc64 => match endian {
            Endianness::Big => "powerpc64",
            Endianness::Little => "powerpc64le",
        },
        Architecture::Bpf => match endian {
            Endianness::Big => "bpfeb",
            Endianness::Little => "bpfel",
        },
        Architecture::LoongArch32 => "loongarch32",
        Architecture::LoongArch64 => "loongarch64",
        Architecture::Sparc | Architecture::Sparc32Plus => match endian {
            Endianness::Big => "sparc32",
            Endianness::Little => "sparc32le",
        },
        Architecture::Sparc64 => match endian {
            Endianness::Big => "sparc64",
            Endianness::Little => "sparc64le",
        },
        Architecture::S390x => "systemz",
        Architecture::Hexagon => "hexagon",
        Architecture::Avr => "avr",
        Architecture::Msp430 => "msp430",
        Architecture::Xtensa => match endian {
            Endianness::Big => "xtensaeb",
            Endianness::Little => "xtensa",
        },
        _ => return None,
    })
}

fn collect_sections<'a>(
    obj: &impl Object<'a>,
    is_macho: bool,
    slice_offset: u64,
    arch: Option<&'static str>,
) -> Vec<SectionInfo> {
    let arch = arch.or_else(|| arch_name_of(obj));
    let mut out = Vec::new();
    for section in obj.sections() {
        let Ok(name) = section.name() else {
            continue;
        };
        if name.is_empty() {
            continue;
        }
        let Some((offset, size)) = section.file_range() else {
            continue;
        };
        let Some(abs_offset) = slice_offset.checked_add(offset) else {
            continue;
        };
        let display_name = if is_macho && let Ok(Some(seg)) = section.segment_name() {
            format!("{seg},{name}")
        } else {
            name.to_owned()
        };
        let mapped = match section.flags() {
            SectionFlags::Elf { sh_flags, .. } => {
                (sh_flags & elf::SHF_ALLOC) != elf::SectionFlags(0)
            }
            SectionFlags::MachO { flags, .. } => {
                (flags & macho::S_ATTR_DEBUG) == macho::SectionFlags(0)
            }
            _ => true,
        };
        out.push(SectionInfo {
            name: display_name,
            offset: abs_offset,
            size,
            vma: section.address(),
            arch,
            mapped,
        });
    }
    out
}

fn collect_symbols<'a>(
    obj: &impl Object<'a>,
    intents: &[RelocationIntent],
    out: &mut BTreeMap<(RelocationIntent, String), (u64, String)>,
) {
    for sym in obj.symbols().chain(obj.dynamic_symbols()) {
        if sym.address() == 0 {
            continue;
        }
        let Ok(name) = sym.name() else {
            continue;
        };
        if name.is_empty() {
            continue;
        }
        let addr = sym.address();
        let digest = hex::encode(Sha256::digest(
            format!("container:{name}={addr:#x}").as_bytes(),
        ));
        for &intent in intents {
            out.entry((intent, name.to_owned()))
                .or_insert_with(|| (addr, digest.clone()));
        }
    }
}

fn normalize_container_arch_hint(hint: &str) -> Option<&'static str> {
    let normalized = hint.to_ascii_lowercase().replace('-', "_");
    if matches!(normalized.as_str(), "arm64e.x1" | "arm64e_x1") {
        return Some("arm64e.x1");
    }
    if let Some(key) = bsed_lang::active_backend()
        .and_then(|b| b.parse_architecture(hint))
        .map(|info| info.key)
    {
        return Some(key);
    }
    Some(match normalized.as_str() {
        "arm64" | "aarch64" | "a64" => "arm64",
        "arm64e" => "arm64e",
        "x86_64" | "amd64" | "x64" => "x86_64",
        "x86" | "x86_32" | "i386" | "i686" | "ia32" => "x86",
        "x86_16" | "i8086" | "8086" | "real" => "x86_16",
        "arm" | "arm32" | "a32" | "aarch32" | "armv7" | "armv7a" => "arm32",
        "arm32eb" | "armeb" => "arm32eb",
        "thumb" | "thumb2" | "t32" | "t16" => "thumb",
        "thumbeb" | "thumb2eb" => "thumbeb",
        "riscv32" | "rv32" => "riscv32",
        "riscv64" | "rv64" => "riscv64",
        "mips32" | "mips" => "mips32",
        "mips32el" | "mipsel" => "mips32el",
        "mips64" => "mips64",
        "mips64el" => "mips64el",
        "ppc" | "ppc32" | "powerpc" | "powerpc32" => "powerpc32",
        "ppcle" | "ppc32le" | "powerpc32le" => "powerpc32le",
        "ppc64" | "powerpc64" => "powerpc64",
        "ppc64le" | "powerpc64le" => "powerpc64le",
        "bpf" | "ebpf" | "bpfel" | "ebpfel" => "bpfel",
        "bpfeb" | "ebpfeb" => "bpfeb",
        "wasm" | "wasm32" => "wasm32",
        "wasm64" => "wasm64",
        _ => return None,
    })
}

fn container_arch_compat(actual: Option<&str>, want: &str) -> bool {
    let Some(actual) = actual else {
        return false;
    };
    if actual == want {
        return true;
    }
    matches!(
        (actual, want),
        (
            "arm64" | "arm64e" | "arm64e.x1",
            "arm64" | "arm64e" | "arm64e.x1"
        ) | ("arm32" | "thumb", "arm32" | "thumb")
            | ("arm32eb" | "thumbeb", "arm32eb" | "thumbeb")
            | ("x86", "x86_16")
    )
}

fn macho_entry_vma<'a, H, R>(header: &H, endian: Endianness, data: R, fallback: u64) -> u64
where
    H: object::read::macho::MachHeader<Endian = Endianness>,
    R: ReadRef<'a>,
{
    let Ok(mut cmds) = header.load_commands(endian, data, 0) else {
        return fallback;
    };
    let mut text_vmaddr: Option<u64> = None;
    let mut main_entryoff: Option<u64> = None;
    while let Ok(Some(cmd)) = cmds.next() {
        match cmd.cmd() {
            macho::LC_MAIN => {
                if let Ok(ep) = cmd.data::<macho::EntryPointCommand<Endianness>>() {
                    main_entryoff = Some(ep.entryoff.get(endian));
                }
            }
            macho::LC_SEGMENT => {
                if let Ok(Some((seg, _))) = cmd.segment_32()
                    && seg.name() == b"__TEXT"
                {
                    text_vmaddr = Some(u64::from(seg.vmaddr(endian)));
                }
            }
            macho::LC_SEGMENT_64 => {
                if let Ok(Some((seg, _))) = cmd.segment_64()
                    && seg.name() == b"__TEXT"
                {
                    text_vmaddr = Some(seg.vmaddr(endian));
                }
            }
            _ => {}
        }
    }
    if let (Some(vmaddr), Some(entryoff)) = (text_vmaddr, main_entryoff)
        && entryoff != 0
    {
        return vmaddr.checked_add(entryoff).unwrap_or(fallback);
    }
    fallback
}

fn normalize_macho_arch_hint(hint: &str) -> Option<&'static str> {
    let normalized = hint.to_ascii_lowercase().replace('-', "_");
    if matches!(normalized.as_str(), "arm64e.x1" | "arm64e_x1") {
        return Some("arm64e.x1");
    }
    if let Some(key) = bsed_lang::active_backend()
        .and_then(|b| b.parse_architecture(hint))
        .map(|info| info.key)
    {
        return Some(match key {
            "arm64" => "arm64",
            "arm64e" => "arm64e",
            "x86_64" => "x86_64",
            "x86" => "x86",
            "arm32" | "thumb" => "arm32",
            "arm32eb" | "thumbeb" => "arm32eb",
            "powerpc32" => "powerpc32",
            "powerpc64" => "powerpc64",
            _ => return None,
        });
    }
    Some(match normalized.as_str() {
        "arm64" | "aarch64" | "a64" => "arm64",
        "arm64e" => "arm64e",
        "x86_64" | "amd64" | "x64" => "x86_64",
        "x86" | "x86_32" | "i386" | "i686" | "ia32" => "x86",
        "arm" | "arm32" | "a32" | "aarch32" | "armv7" | "armv7a" | "thumb" | "thumb2" | "t32"
        | "t16" => "arm32",
        "arm32eb" | "armeb" | "thumbeb" | "thumb2eb" => "arm32eb",
        "ppc" | "ppc32" | "powerpc" | "powerpc32" => "powerpc32",
        "ppc64" | "powerpc64" => "powerpc64",
        _ => return None,
    })
}

fn host_macho_arch() -> &'static str {
    if cfg!(target_arch = "aarch64") {
        "arm64"
    } else if cfg!(target_arch = "x86_64") {
        "x86_64"
    } else if cfg!(target_arch = "x86") {
        "x86"
    } else if cfg!(target_arch = "arm") {
        "arm32"
    } else {
        ""
    }
}

fn validate_macho_header<'a, R: ReadRef<'a>>(
    slice: SliceRef<R>,
    slice_len: u64,
    is_64: bool,
    big_endian: bool,
) -> Option<()> {
    let header_size: u64 = if is_64 { 32 } else { 28 };
    if slice_len < header_size {
        return None;
    }
    let hdr = slice.read_bytes_at(0, header_size).ok()?;
    let read_u32 = |off: usize| -> u32 {
        let bytes = [hdr[off], hdr[off + 1], hdr[off + 2], hdr[off + 3]];
        if big_endian {
            u32::from_be_bytes(bytes)
        } else {
            u32::from_le_bytes(bytes)
        }
    };
    let ncmds = u64::from(read_u32(16));
    let sizeofcmds = u64::from(read_u32(20));
    let cmds_end = header_size.checked_add(sizeofcmds)?;
    if cmds_end > slice_len || ncmds > sizeofcmds / 8 {
        return None;
    }
    let mut pos = header_size;
    for _ in 0..ncmds {
        if pos.checked_add(8)? > cmds_end {
            return None;
        }
        let lc = slice.read_bytes_at(pos, 8).ok()?;
        let cmdsize = u64::from(if big_endian {
            u32::from_be_bytes([lc[4], lc[5], lc[6], lc[7]])
        } else {
            u32::from_le_bytes([lc[4], lc[5], lc[6], lc[7]])
        });
        let next = pos.checked_add(cmdsize)?;
        if cmdsize < 8 || next > cmds_end {
            return None;
        }
        pos = next;
    }
    Some(())
}

fn parse_thin_macho<'a, R: ReadRef<'a>>(
    data: R,
    slice_offset: u64,
    slice_len: u64,
) -> Option<ParsedContainer<'a, R>> {
    let slice = SliceRef {
        inner: data,
        base: slice_offset,
        len: slice_len,
    };
    let head = slice.read_bytes_at(0, 4).ok()?;
    let magic = u32::from_be_bytes([head[0], head[1], head[2], head[3]]);
    match magic {
        0xfeed_face | 0xcefa_edfe => {
            validate_macho_header(slice, slice_len, false, magic == 0xfeed_face)?;
            MachOFile32::parse(slice)
                .ok()
                .map(|file| ParsedContainer::MachO32 {
                    file,
                    slice_offset,
                    slice_len,
                })
        }
        0xfeed_facf | 0xcffa_edfe => {
            validate_macho_header(slice, slice_len, true, magic == 0xfeed_facf)?;
            MachOFile64::parse(slice)
                .ok()
                .map(|file| ParsedContainer::MachO64 {
                    file,
                    slice_offset,
                    slice_len,
                })
        }
        _ => None,
    }
}

fn extract_fat_slices<'a, R: ReadRef<'a>>(
    data: R,
) -> Option<Vec<(u64, u64, ParsedContainer<'a, R>)>> {
    let head = data.read_bytes_at(0, 4).ok()?;
    let total_len = data.len().ok()?;
    let magic = u32::from_be_bytes([head[0], head[1], head[2], head[3]]);
    let mut slices = Vec::new();
    match magic {
        0xcafe_babe | 0xbeba_feca => {
            let fat = MachOFatFile32::parse(data).ok()?;
            for arch in fat.arches() {
                let off = u64::from(arch.offset());
                let size = u64::from(arch.size());
                if off.checked_add(size).is_none_or(|end| end > total_len) {
                    continue;
                }
                if let Some(parsed) = parse_thin_macho(data, off, size) {
                    slices.push((off, size, parsed));
                }
            }
        }
        0xcafe_babf | 0xbfba_feca => {
            let fat = MachOFatFile64::parse(data).ok()?;
            for arch in fat.arches() {
                let off = arch.offset();
                let size = arch.size();
                if off.checked_add(size).is_none_or(|end| end > total_len) {
                    continue;
                }
                if let Some(parsed) = parse_thin_macho(data, off, size) {
                    slices.push((off, size, parsed));
                }
            }
        }
        _ => return None,
    }
    (!slices.is_empty()).then_some(slices)
}

impl<'a, R: ReadRef<'a>> ParsedContainer<'a, R> {
    fn arch_name(&self) -> Option<&'static str> {
        match self {
            Self::Elf32(f) => arch_name_of(f),
            Self::Elf64(f) => arch_name_of(f),
            Self::MachO32 { file, .. } => arch_name_of(file),
            Self::MachO64 { file, .. } => macho64_arch_name(file),
            Self::Pe32(f) => arch_name_of(f),
            Self::Pe64(f) => arch_name_of(f),
            Self::Wasm(w) => Some(w.arch),
        }
    }

    fn slice_label(&self) -> Option<&'static str> {
        match self {
            Self::MachO64 { file, .. } => macho64_slice_label(file),
            _ => self.arch_name(),
        }
    }

    fn format_name(&self) -> &'static str {
        match self {
            Self::Elf32(_) => "ELF32",
            Self::Elf64(_) => "ELF64",
            Self::MachO32 { .. } => "Mach-O 32-bit",
            Self::MachO64 { .. } => "Mach-O 64-bit",
            Self::Pe32(_) => "PE32",
            Self::Pe64(_) => "PE32+",
            Self::Wasm(_) => "WebAssembly",
        }
    }

    fn endian_name(&self) -> &'static str {
        let e = match self {
            Self::Elf32(f) => f.endianness(),
            Self::Elf64(f) => f.endianness(),
            Self::MachO32 { file, .. } => file.endianness(),
            Self::MachO64 { file, .. } => file.endianness(),
            Self::Pe32(f) => f.endianness(),
            Self::Pe64(f) => f.endianness(),
            Self::Wasm(_) => Endianness::Little,
        };
        match e {
            Endianness::Little => "little",
            Endianness::Big => "big",
        }
    }

    fn entry(&self) -> Option<u64> {
        let addr = match self {
            Self::Elf32(f) => f.entry(),
            Self::Elf64(f) => f.entry(),
            Self::MachO32 { file, .. } => macho_entry_vma(
                file.macho_header(),
                file.endian(),
                file.data(),
                file.entry(),
            ),
            Self::MachO64 { file, .. } => macho_entry_vma(
                file.macho_header(),
                file.endian(),
                file.data(),
                file.entry(),
            ),
            Self::Pe32(f) => f.entry(),
            Self::Pe64(f) => f.entry(),
            Self::Wasm(_) => 0,
        };
        (addr != 0).then_some(addr)
    }

    fn validate_arch_hint(&self, path: &Path, hint: &str) -> Result<()> {
        let actual = self.slice_label().or(self.arch_name());
        let Some(want) = normalize_container_arch_hint(hint) else {
            bail!(
                "{}: unknown architecture `{hint}` (binary is {} {})",
                path.display(),
                self.format_name(),
                actual.unwrap_or("unknown")
            );
        };
        if !container_arch_compat(actual, want) {
            bail!(
                "{}: {} binary has architecture `{}`, not `{hint}`",
                path.display(),
                self.format_name(),
                actual.unwrap_or("unknown")
            );
        }
        Ok(())
    }

    fn parse_for_arch(data: R, path: &Path, arch_hint: Option<&str>) -> Result<Self> {
        if let Some(slices) = extract_fat_slices(data) {
            if let Some(hint) = arch_hint {
                let want = normalize_macho_arch_hint(hint);
                if let Some(want) = want {
                    let mut compat = None;
                    for (_, _, c) in slices {
                        if c.slice_label() == Some(want) {
                            return Ok(c);
                        }
                        if compat.is_none()
                            && (c.arch_name() == Some(want)
                                || macho_arch_compat(c.slice_label().or(c.arch_name()), want))
                        {
                            compat = Some(c);
                        }
                    }
                    if let Some(found) = compat {
                        return Ok(found);
                    }
                }
                let mut avail: Vec<String> = Vec::new();
                for (_, _, c) in extract_fat_slices(data).unwrap_or_default() {
                    let label = macho_slice_display_name(&c);
                    if !avail.contains(&label) {
                        avail.push(label);
                    }
                }
                bail!(
                    "{}: universal Mach-O has no `{hint}` slice (available: {})",
                    path.display(),
                    avail.join(", ")
                );
            }
            let host = host_macho_arch();
            let mut compat = None;
            let mut fallback = None;
            for (_, _, container) in slices {
                if container.slice_label() == Some(host) {
                    return Ok(container);
                }
                if compat.is_none()
                    && (container.arch_name() == Some(host)
                        || macho_arch_compat(
                            container.slice_label().or(container.arch_name()),
                            host,
                        ))
                {
                    compat = Some(container);
                } else if fallback.is_none() {
                    fallback = Some(container);
                }
            }
            if let Some(found) = compat.or(fallback) {
                return Ok(found);
            }
        }
        let container = Self::parse(data, arch_hint).with_context(|| {
            format!(
                "{}: requires an ELF, Mach-O, PE, or WebAssembly binary",
                path.display()
            )
        })?;
        if let Some(hint) = arch_hint {
            container.validate_arch_hint(path, hint)?;
        }
        Ok(container)
    }

    fn parse_for_offset(data: R, offset: u64, arch_hint: Option<&str>) -> Option<Self> {
        if let Some(slices) = extract_fat_slices(data)
            && let Some((_, _, found)) = slices
                .into_iter()
                .find(|(off, size, _)| offset >= *off && offset < off.saturating_add(*size))
        {
            return Some(found);
        }
        Self::parse(data, arch_hint)
    }

    fn parse(data: R, arch_hint: Option<&str>) -> Option<Self> {
        let head = data.read_bytes_at(0, 4).ok()?;
        let total_len = data.len().ok()?;
        if head == b"\x7fELF" {
            let class = data.read_bytes_at(4, 1).ok()?[0];
            return match class {
                1 => ElfFile32::parse(data).ok().map(Self::Elf32),
                2 => ElfFile64::parse(data).ok().map(Self::Elf64),
                _ => None,
            };
        }
        if head == b"\0asm" {
            return parse_wasm(data).map(Self::Wasm);
        }
        if let Some(thin) = parse_thin_macho(data, 0, total_len) {
            return Some(thin);
        }
        if let Some(slices) = extract_fat_slices(data) {
            if let Some(hint) = arch_hint {
                let want = normalize_macho_arch_hint(hint)?;
                let mut compat = None;
                for (_, _, c) in slices {
                    if c.slice_label() == Some(want) {
                        return Some(c);
                    }
                    if compat.is_none()
                        && (c.arch_name() == Some(want)
                            || macho_arch_compat(c.slice_label().or(c.arch_name()), want))
                    {
                        compat = Some(c);
                    }
                }
                return compat;
            }
            let host = host_macho_arch();
            let mut compat = None;
            let mut fallback = None;
            for (_, _, container) in slices {
                if container.slice_label() == Some(host) {
                    return Some(container);
                }
                if compat.is_none()
                    && (container.arch_name() == Some(host)
                        || macho_arch_compat(
                            container.slice_label().or(container.arch_name()),
                            host,
                        ))
                {
                    compat = Some(container);
                } else if fallback.is_none() {
                    fallback = Some(container);
                }
            }
            return compat.or(fallback);
        }
        if &head[..2] == b"MZ" {
            if let Ok(pe) = PeFile64::parse(data) {
                return Some(Self::Pe64(pe));
            }
            if let Ok(pe) = PeFile32::parse(data) {
                return Some(Self::Pe32(pe));
            }
        }
        None
    }

    fn is_macho(&self) -> bool {
        matches!(self, Self::MachO32 { .. } | Self::MachO64 { .. })
    }

    fn byte_bounds(&self, total_len: u64) -> Range<u64> {
        match self {
            Self::MachO32 {
                slice_offset,
                slice_len,
                ..
            }
            | Self::MachO64 {
                slice_offset,
                slice_len,
                ..
            } => {
                let end = slice_offset.saturating_add(*slice_len).min(total_len);
                (*slice_offset).min(end)..end
            }
            _ => 0..total_len,
        }
    }

    fn elf_load_segments(&self, total_len: u64) -> Vec<(u64, u64, u64)> {
        let mut out = Vec::new();
        let mut push_seg = |off: u64, size: u64, vma: u64| {
            if size == 0 {
                return;
            }
            if let Some(end) = off.checked_add(size)
                && end <= total_len
            {
                out.push((off, end, vma));
            }
        };
        match self {
            Self::Elf32(f) => {
                for seg in f.segments() {
                    let (off, size) = seg.file_range();
                    push_seg(off, size, seg.address());
                }
            }
            Self::Elf64(f) => {
                for seg in f.segments() {
                    let (off, size) = seg.file_range();
                    push_seg(off, size, seg.address());
                }
            }
            _ => {}
        }
        out
    }

    fn sections(&self) -> Vec<SectionInfo> {
        let arch = self.arch_name();
        match self {
            Self::Elf32(f) => collect_sections(f, false, 0, arch),
            Self::Elf64(f) => collect_sections(f, false, 0, arch),
            Self::MachO32 {
                file, slice_offset, ..
            } => collect_sections(file, true, *slice_offset, arch),
            Self::MachO64 {
                file, slice_offset, ..
            } => collect_sections(file, true, *slice_offset, arch),
            Self::Pe32(f) => collect_sections(f, false, 0, arch),
            Self::Pe64(f) => collect_sections(f, false, 0, arch),
            Self::Wasm(w) => w.sections.clone(),
        }
    }

    fn data_in_code(&self) -> Vec<DataInCodeRange> {
        match self {
            Self::MachO32 {
                file, slice_offset, ..
            } => collect_macho_data_in_code(
                file.macho_header(),
                file.endian(),
                file.data(),
                *slice_offset,
            ),
            Self::MachO64 {
                file, slice_offset, ..
            } => collect_macho_data_in_code(
                file.macho_header(),
                file.endian(),
                file.data(),
                *slice_offset,
            ),
            _ => Vec::new(),
        }
    }

    fn detailed_symbols(&self, sections: &[SectionInfo]) -> Vec<SymbolInfo> {
        match self {
            Self::Elf32(f) => collect_detailed_symbols(f, sections),
            Self::Elf64(f) => collect_detailed_symbols(f, sections),
            Self::MachO32 { file, .. } => collect_detailed_symbols(file, sections),
            Self::MachO64 { file, .. } => collect_detailed_symbols(file, sections),
            Self::Pe32(f) => collect_detailed_symbols(f, sections),
            Self::Pe64(f) => collect_detailed_symbols(f, sections),
            Self::Wasm(w) => {
                let code_sec: std::sync::Arc<str> = std::sync::Arc::from("code");
                w.code_bodies
                    .iter()
                    .map(|body| SymbolInfo {
                        name: body
                            .name
                            .clone()
                            .unwrap_or_else(|| format!("func[{}]", body.func_index)),
                        address: body.expr_offset,
                        size: body.end_offset.saturating_sub(body.expr_offset),
                        file_offset: Some(body.expr_offset),
                        section: Some(std::sync::Arc::clone(&code_sec)),
                        kind: "func",
                        global: body.name.is_some(),
                    })
                    .collect()
            }
        }
    }

    fn imports_list(&self) -> Vec<ImportInfo> {
        match self {
            Self::Elf32(f) => collect_imports(f),
            Self::Elf64(f) => collect_imports(f),
            Self::MachO32 { file, .. } => collect_imports(file),
            Self::MachO64 { file, .. } => collect_imports(file),
            Self::Pe32(f) => collect_imports(f),
            Self::Pe64(f) => collect_imports(f),
            Self::Wasm(w) => w.imports.clone(),
        }
    }

    fn exports_list(&self) -> Vec<ExportInfo> {
        match self {
            Self::Elf32(f) => collect_exports(f),
            Self::Elf64(f) => collect_exports(f),
            Self::MachO32 { file, .. } => collect_exports(file),
            Self::MachO64 { file, .. } => collect_exports(file),
            Self::Pe32(f) => collect_exports(f),
            Self::Pe64(f) => collect_exports(f),
            Self::Wasm(w) => w.exports.clone(),
        }
    }

    fn symbols(&self) -> BTreeMap<(RelocationIntent, String), (u64, String)> {
        let mut out = BTreeMap::new();
        match self {
            Self::Elf32(f) => collect_symbols(
                f,
                &[
                    RelocationIntent::ElfDirect,
                    RelocationIntent::ElfPage,
                    RelocationIntent::Absolute,
                ],
                &mut out,
            ),
            Self::Elf64(f) => collect_symbols(
                f,
                &[
                    RelocationIntent::ElfDirect,
                    RelocationIntent::ElfPage,
                    RelocationIntent::Absolute,
                ],
                &mut out,
            ),
            Self::MachO32 { file, .. } => collect_symbols(
                file,
                &[
                    RelocationIntent::MachoDirect,
                    RelocationIntent::MachoPage,
                    RelocationIntent::Absolute,
                ],
                &mut out,
            ),
            Self::MachO64 { file, .. } => collect_symbols(
                file,
                &[
                    RelocationIntent::MachoDirect,
                    RelocationIntent::MachoPage,
                    RelocationIntent::Absolute,
                ],
                &mut out,
            ),
            Self::Pe32(f) => collect_symbols(
                f,
                &[
                    RelocationIntent::PeDirect,
                    RelocationIntent::PePage,
                    RelocationIntent::PeImageRelative,
                    RelocationIntent::Absolute,
                ],
                &mut out,
            ),
            Self::Pe64(f) => collect_symbols(
                f,
                &[
                    RelocationIntent::PeDirect,
                    RelocationIntent::PePage,
                    RelocationIntent::PeImageRelative,
                    RelocationIntent::Absolute,
                ],
                &mut out,
            ),
            Self::Wasm(_) => {}
        }
        out
    }
}

fn collect_macho_data_in_code<'a, H, R>(
    header: &H,
    endian: Endianness,
    data: R,
    slice_offset: u64,
) -> Vec<DataInCodeRange>
where
    H: object::read::macho::MachHeader<Endian = Endianness>,
    R: ReadRef<'a>,
{
    let mut out = Vec::new();
    let Ok(mut cmds) = header.load_commands(endian, data, 0) else {
        return out;
    };
    while let Ok(Some(cmd)) = cmds.next() {
        if cmd.cmd() != macho::LC_DATA_IN_CODE {
            continue;
        }
        let Ok(link) = cmd.data::<macho::LinkeditDataCommand<Endianness>>() else {
            continue;
        };
        let off = u64::from(link.dataoff.get(endian));
        let size = u64::from(link.datasize.get(endian));
        let count = (size / 8) as usize;
        let Ok(entries) = data.read_slice_at::<macho::DataInCodeEntry<Endianness>>(off, count)
        else {
            continue;
        };
        for entry in entries {
            let rel_off = u64::from(entry.offset.get(endian));
            let len = u64::from(entry.length.get(endian));
            if len == 0 {
                continue;
            }
            let Some(file_start) = slice_offset.checked_add(rel_off) else {
                continue;
            };
            let Some(file_end) = file_start.checked_add(len) else {
                continue;
            };
            let kind = entry.kind.get(endian);
            let (unit, label) = match kind {
                macho::DICE_KIND_JUMP_TABLE32 => (4, "jump table 32"),
                macho::DICE_KIND_ABS_JUMP_TABLE32 => (4, "abs jump table 32"),
                macho::DICE_KIND_JUMP_TABLE16 => (2, "jump table 16"),
                macho::DICE_KIND_JUMP_TABLE8 => (1, "jump table 8"),
                _ => (4, "data in code"),
            };
            out.push(DataInCodeRange {
                file_start,
                file_end,
                unit,
                label,
            });
        }
    }
    out.sort_unstable_by_key(|r| (r.file_start, r.file_end));
    out
}

fn symbol_kind_label(kind: SymbolKind) -> &'static str {
    match kind {
        SymbolKind::Text => "func",
        SymbolKind::Data => "data",
        SymbolKind::Section => "section",
        SymbolKind::File => "file",
        SymbolKind::Label => "label",
        SymbolKind::Tls => "tls",
        _ => "other",
    }
}

fn section_for_vma(sections: &[SectionInfo], vma: u64) -> Option<(u64, &SectionInfo)> {
    sections.iter().find_map(|s| {
        if !s.mapped || s.size == 0 {
            return None;
        }
        let end = s.vma.checked_add(s.size)?;
        (vma >= s.vma && vma < end)
            .then(|| (s.offset.checked_add(vma - s.vma), s))
            .and_then(|(off, s)| off.map(|o| (o, s)))
    })
}

fn collect_detailed_symbols<'a>(
    obj: &impl Object<'a>,
    sections: &[SectionInfo],
) -> Vec<SymbolInfo> {
    let sec_names: Vec<std::sync::Arc<str>> = sections
        .iter()
        .map(|s| std::sync::Arc::from(s.name.as_str()))
        .collect();
    let mut out = Vec::new();
    for sym in obj.symbols().chain(obj.dynamic_symbols()) {
        let addr = sym.address();
        if addr == 0 {
            continue;
        }
        let Ok(name) = sym.name() else {
            continue;
        };
        if name.is_empty() {
            continue;
        }
        let (file_offset, section) = sections
            .iter()
            .enumerate()
            .find_map(|(idx, s)| {
                if !s.mapped || s.size == 0 {
                    return None;
                }
                let end = s.vma.checked_add(s.size)?;
                if addr >= s.vma && addr < end {
                    let off = s.offset.checked_add(addr - s.vma)?;
                    Some((Some(off), Some(std::sync::Arc::clone(&sec_names[idx]))))
                } else {
                    None
                }
            })
            .unwrap_or((None, None));
        out.push(SymbolInfo {
            name: name.to_owned(),
            address: addr,
            size: sym.size(),
            file_offset,
            section,
            kind: symbol_kind_label(sym.kind()),
            global: sym.is_global(),
        });
    }
    out.sort_unstable_by(|a, b| a.address.cmp(&b.address).then_with(|| a.name.cmp(&b.name)));
    out.dedup_by(|a, b| a.address == b.address && a.name == b.name);
    out
}

fn fill_disasm_symbols_obj<'a>(obj: &impl Object<'a>, syms: &mut DisasmSymbols) {
    for sym in obj.symbols().chain(obj.dynamic_symbols()) {
        let addr = sym.address();
        if addr == 0 {
            continue;
        }
        let kind = symbol_kind_label(sym.kind());
        if kind == "file" || kind == "section" {
            continue;
        }
        let Ok(name) = sym.name() else {
            continue;
        };
        if name.is_empty() {
            continue;
        }
        syms.insert_name(addr, name, sym.is_global() && kind == "func");
    }
    if let Ok(iter) = obj.exports() {
        for exp in iter.flatten() {
            let addr = match exp.target() {
                ExportTarget::Address { address } => address,
                ExportTarget::Absolute { value } => value,
                _ => 0,
            };
            if addr == 0 || syms.ranges.contains_key(&addr) {
                continue;
            }
            match exp.name() {
                NameOrOrdinal::Name(b) => {
                    let s = String::from_utf8_lossy(b);
                    syms.insert_name(addr, &s, false);
                }
                NameOrOrdinal::Ordinal(o) => {
                    let s = format!("ordinal#{o}");
                    syms.insert_name(addr, &s, false);
                }
            }
        }
    }
}

fn collect_imports<'a>(obj: &impl Object<'a>) -> Vec<ImportInfo> {
    let Ok(iter) = obj.imports() else {
        return Vec::new();
    };
    let mut libs: Vec<std::sync::Arc<str>> = Vec::new();
    let mut out = Vec::new();
    for imp in iter.flatten() {
        let name = match imp.name() {
            NameOrOrdinal::Name(b) => String::from_utf8_lossy(b).into_owned(),
            NameOrOrdinal::Ordinal(o) => format!("ordinal#{o}"),
        };
        let lib = imp.library();
        let library = if lib.is_empty() {
            None
        } else {
            let s = String::from_utf8_lossy(lib);
            if let Some(existing) = libs.iter().find(|l| l.as_ref() == s.as_ref()) {
                Some(std::sync::Arc::clone(existing))
            } else {
                let arc: std::sync::Arc<str> = std::sync::Arc::from(s.as_ref());
                libs.push(std::sync::Arc::clone(&arc));
                Some(arc)
            }
        };
        out.push(ImportInfo { name, library });
    }
    out
}

fn collect_exports<'a>(obj: &impl Object<'a>) -> Vec<ExportInfo> {
    let Ok(iter) = obj.exports() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for exp in iter.flatten() {
        let address = match exp.target() {
            ExportTarget::Address { address } => address,
            ExportTarget::Absolute { value } => value,
            _ => 0,
        };
        let name = match exp.into_name() {
            NameOrOrdinal::Name(std::borrow::Cow::Owned(v)) => String::from_utf8(v)
                .unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned()),
            NameOrOrdinal::Name(std::borrow::Cow::Borrowed(b)) => {
                String::from_utf8_lossy(b).into_owned()
            }
            NameOrOrdinal::Ordinal(o) => format!("ordinal#{o}"),
        };
        out.push(ExportInfo { name, address });
    }
    out.sort_unstable_by(|a, b| a.address.cmp(&b.address).then_with(|| a.name.cmp(&b.name)));
    out
}

fn match_section<'a>(
    sections: &'a [SectionInfo],
    requested: &str,
    is_macho: bool,
) -> Option<&'a SectionInfo> {
    if let Some(found) = sections.iter().find(|s| s.name == requested) {
        return Some(found);
    }
    if is_macho {
        if let Some(found) = sections.iter().find(|s| {
            s.name
                .split_once(',')
                .is_some_and(|(_, sec)| sec == requested)
        }) {
            return Some(found);
        }
        let alias = match requested {
            ".text" => Some("__text"),
            ".rodata" => Some("__const"),
            ".data" => Some("__data"),
            ".cstring" => Some("__cstring"),
            _ => None,
        };
        if let Some(short) = alias
            && let Some(found) = sections
                .iter()
                .find(|s| s.name.split_once(',').is_some_and(|(_, sec)| sec == short))
        {
            return Some(found);
        }
    }
    None
}

fn resolve_section_ref<'a, R: ReadRef<'a>>(
    data: R,
    path: &Path,
    section_name: &str,
    arch_hint: Option<&str>,
) -> Result<SectionInfo> {
    let total_len = data.len().ok();
    let container = ParsedContainer::parse_for_arch(data, path, arch_hint)?;
    let sections = container.sections();
    if let Some(found) = match_section(&sections, section_name, container.is_macho()) {
        if let Some(total) = total_len {
            let bounds = container.byte_bounds(total);
            let valid = found.offset >= bounds.start
                && found
                    .offset
                    .checked_add(found.size)
                    .is_some_and(|end| end <= bounds.end);
            ensure!(
                valid,
                "{}: section `{}` range {:#x}..+{:#x} exceeds container bounds {:#x}..{:#x} (file size {:#x})",
                path.display(),
                found.name,
                found.offset,
                found.size,
                bounds.start,
                bounds.end,
                total
            );
        }
        return Ok(found.clone());
    }
    let available: Vec<&str> = sections.iter().map(|s| s.name.as_str()).take(16).collect();
    let suffix = if sections.len() > available.len() {
        format!(", ... ({} total)", sections.len())
    } else {
        String::new()
    };
    bail!(
        "{}: section `{section_name}` not found (available: {}{suffix})",
        path.display(),
        available.join(", ")
    );
}

/// Resolve a named section from an already-prepared seekable input handle using
/// bounded header reads (`O(header_size)` RAM).
pub fn resolve_section_input(
    input: &PreparedInput,
    path: &Path,
    section_name: &str,
    arch_hint: Option<&str>,
) -> Result<SectionInfo> {
    let cache = ReadCache::new(input.region_reader()?);
    resolve_section_ref(&cache, path, section_name, arch_hint)
}

/// Resolve a named section from already-loaded binary bytes.
#[cfg(test)]
pub fn resolve_section_bytes(bytes: &[u8], path: &Path, section_name: &str) -> Result<SectionInfo> {
    resolve_section_bytes_for_arch(bytes, path, section_name, None)
}

/// Resolve a named section from already-loaded binary bytes, selecting `arch_hint` for universal Mach-O.
#[cfg(test)]
pub fn resolve_section_bytes_for_arch(
    bytes: &[u8],
    path: &Path,
    section_name: &str,
    arch_hint: Option<&str>,
) -> Result<SectionInfo> {
    resolve_section_ref(bytes, path, section_name, arch_hint)
}

fn build_vma_map_ref<'a, R: ReadRef<'a>>(data: R) -> Option<VmaMap> {
    let total_len = data.len().ok()?;
    let mut ranges = Vec::new();
    let mut slices_out = Vec::new();
    if let Some(slices) = extract_fat_slices(data) {
        for (slice_off, slice_len, container) in slices {
            let slice_end = slice_off.checked_add(slice_len)?.min(total_len);
            if let Some(arch) = container.arch_name() {
                let label = container.slice_label().unwrap_or(arch);
                slices_out.push((slice_off, slice_end, arch, label));
            }
            for section in container.sections() {
                if !section.mapped {
                    continue;
                }
                let Some(end) = section.offset.checked_add(section.size) else {
                    continue;
                };
                if section.size == 0 || section.offset < slice_off || end > slice_end {
                    continue;
                }
                ranges.push((section.offset, end, section.vma));
            }
        }
        return (!ranges.is_empty() || !slices_out.is_empty()).then_some(VmaMap {
            ranges,
            slices: slices_out,
            pending_macho_slices: Vec::new(),
        });
    }
    let container = ParsedContainer::parse(data, None)?;
    if let Some(arch) = container.arch_name() {
        let label = container.slice_label().unwrap_or(arch);
        slices_out.push((0, total_len, arch, label));
    }
    for section in container.sections() {
        if !section.mapped {
            continue;
        }
        let Some(end) = section.offset.checked_add(section.size) else {
            continue;
        };
        if section.size == 0 || end > total_len {
            continue;
        }
        ranges.push((section.offset, end, section.vma));
    }
    ranges.extend(container.elf_load_segments(total_len));
    (!ranges.is_empty() || !slices_out.is_empty()).then_some(VmaMap {
        ranges,
        slices: slices_out,
        pending_macho_slices: Vec::new(),
    })
}

fn resolve_vma_ref<'a, R: ReadRef<'a>>(data: R, offset: u64) -> Option<u64> {
    build_vma_map_ref(data)?.resolve(offset)
}

/// Build a lightweight [`VmaMap`] from an in-memory container byte slice.
pub fn load_vma_map_bytes(bytes: &[u8]) -> Option<VmaMap> {
    build_vma_map_ref(bytes)
}

/// Build a lightweight [`VmaMap`] from a prepared seekable container input
/// using bounded header reads (`O(header_size)` RAM).
pub fn load_vma_map_input(input: &PreparedInput) -> Option<VmaMap> {
    let cache = ReadCache::new(input.region_reader().ok()?);
    build_vma_map_ref(&cache)
}

/// Build a lightweight [`VmaMap`] from a seekable binary file on disk.
pub fn load_vma_map_file(path: &Path) -> Option<VmaMap> {
    if files::stdin_path(path) {
        return None;
    }
    let prepared = files::prepare_seekable(path).ok()?;
    load_vma_map_input(&prepared)
}

fn collect_thin_macho_header_vmas(
    bytes: &[u8],
    slice_offset: u64,
    ranges: &mut Vec<(u64, u64, u64)>,
) -> Option<&'static str> {
    let head = bytes.get(..4)?;
    let magic = u32::from_be_bytes([head[0], head[1], head[2], head[3]]);
    match magic {
        0xfeed_face | 0xcefa_edfe => {
            let hdr = macho::MachHeader32::<Endianness>::parse(bytes, 0).ok()?;
            let endian = hdr.endian().ok()?;
            let arch = fat_cputype_arch(hdr.cputype(endian), hdr.cpusubtype(endian));
            if let Ok(mut cmds) = hdr.load_commands(endian, bytes, 0) {
                while let Ok(Some(cmd)) = cmds.next() {
                    if let Ok(Some((seg, sec_data))) = cmd.segment_32()
                        && let Ok(secs) = seg.sections(endian, sec_data)
                    {
                        for sec in secs {
                            if (sec.flags(endian) & macho::S_ATTR_DEBUG) != macho::SectionFlags(0) {
                                continue;
                            }
                            let Some(size) = sec.file_size(endian).filter(|&s| s > 0) else {
                                continue;
                            };
                            let raw_off = u64::from(sec.offset(endian));
                            if raw_off == 0 {
                                continue;
                            }
                            let off = slice_offset.saturating_add(raw_off);
                            if let Some(end) = off.checked_add(size) {
                                ranges.push((off, end, u64::from(sec.addr(endian))));
                            }
                        }
                    }
                }
            }
            arch
        }
        0xfeed_facf | 0xcffa_edfe => {
            let hdr = macho::MachHeader64::<Endianness>::parse(bytes, 0).ok()?;
            let endian = hdr.endian().ok()?;
            let arch = fat_cputype_arch(hdr.cputype(endian), hdr.cpusubtype(endian));
            if let Ok(mut cmds) = hdr.load_commands(endian, bytes, 0) {
                while let Ok(Some(cmd)) = cmds.next() {
                    if let Ok(Some((seg, sec_data))) = cmd.segment_64()
                        && let Ok(secs) = seg.sections(endian, sec_data)
                    {
                        for sec in secs {
                            if (sec.flags(endian) & macho::S_ATTR_DEBUG) != macho::SectionFlags(0) {
                                continue;
                            }
                            let Some(size) = sec.file_size(endian).filter(|&s| s > 0) else {
                                continue;
                            };
                            let raw_off = u64::from(sec.offset(endian));
                            if raw_off == 0 {
                                continue;
                            }
                            let off = slice_offset.saturating_add(raw_off);
                            if let Some(end) = off.checked_add(size) {
                                ranges.push((off, end, sec.addr(endian)));
                            }
                        }
                    }
                }
            }
            arch
        }
        _ => None,
    }
}

/// Build a [`VmaMap`] from a bounded header prefix buffered off a non-seekable
/// pipe. When `complete` is true (stream EOF fit in the prefix), full container
/// bounds validation runs; when false, ELF `PT_LOAD`, Mach-O load commands
/// (thin & fat slices, including slice architectures past the prefix), and PE
/// section headers are parsed without clipping to `prefix.len()`.
fn elf_arch_from_machine(
    machine: elf::Machine,
    is_64: bool,
    endian: Endianness,
) -> Option<&'static str> {
    Some(match machine {
        elf::EM_386 => "x86",
        elf::EM_X86_64 => "x86_64",
        elf::EM_ARM => match endian {
            Endianness::Big => "arm32eb",
            Endianness::Little => "arm32",
        },
        elf::EM_AARCH64 => "arm64",
        elf::EM_RISCV => {
            if is_64 {
                "riscv64"
            } else {
                "riscv32"
            }
        }
        elf::EM_MIPS => match (is_64, endian) {
            (false, Endianness::Big) => "mips32",
            (false, Endianness::Little) => "mips32el",
            (true, Endianness::Big) => "mips64",
            (true, Endianness::Little) => "mips64el",
        },
        elf::EM_PPC => match endian {
            Endianness::Big => "powerpc32",
            Endianness::Little => "powerpc32le",
        },
        elf::EM_PPC64 => match endian {
            Endianness::Big => "powerpc64",
            Endianness::Little => "powerpc64le",
        },
        elf::EM_BPF => match endian {
            Endianness::Big => "bpfeb",
            Endianness::Little => "bpfel",
        },
        elf::EM_LOONGARCH => {
            if is_64 {
                "loongarch64"
            } else {
                "loongarch32"
            }
        }
        elf::EM_SPARC | elf::EM_SPARC32PLUS => match endian {
            Endianness::Big => "sparc32",
            Endianness::Little => "sparc32le",
        },
        elf::EM_SPARCV9 => match endian {
            Endianness::Big => "sparc64",
            Endianness::Little => "sparc64le",
        },
        elf::EM_S390 => "systemz",
        elf::EM_HEXAGON => "hexagon",
        elf::EM_AVR => "avr",
        elf::EM_MSP430 => "msp430",
        elf::EM_XTENSA => match endian {
            Endianness::Big => "xtensaeb",
            Endianness::Little => "xtensa",
        },
        _ => return None,
    })
}

pub fn load_vma_map_prefix(prefix: &[u8], complete: bool) -> Option<VmaMap> {
    if complete {
        return build_vma_map_ref(prefix);
    }
    let head = prefix.get(..4)?;
    let mut ranges = Vec::new();
    let mut slices = Vec::new();
    let mut pending_macho_slices = Vec::new();
    if head == b"\x7fELF" {
        match *prefix.get(4)? {
            1 => {
                let hdr = elf::FileHeader32::<Endianness>::parse(prefix).ok()?;
                let endian = hdr.endian().ok()?;
                if let Some(arch) = elf_arch_from_machine(hdr.e_machine(endian), false, endian) {
                    slices.push((0, u64::MAX, arch, arch));
                }
                let phdrs = hdr.program_headers(endian, prefix).ok()?;
                for ph in phdrs {
                    if ph.p_type(endian) != elf::PT_LOAD {
                        continue;
                    }
                    let size = u64::from(ph.p_filesz(endian));
                    if size == 0 {
                        continue;
                    }
                    let off = u64::from(ph.p_offset(endian));
                    if let Some(end) = off.checked_add(size) {
                        ranges.push((off, end, u64::from(ph.p_vaddr(endian))));
                    }
                }
            }
            2 => {
                let hdr = elf::FileHeader64::<Endianness>::parse(prefix).ok()?;
                let endian = hdr.endian().ok()?;
                if let Some(arch) = elf_arch_from_machine(hdr.e_machine(endian), true, endian) {
                    slices.push((0, u64::MAX, arch, arch));
                }
                let phdrs = hdr.program_headers(endian, prefix).ok()?;
                for ph in phdrs {
                    if ph.p_type(endian) != elf::PT_LOAD {
                        continue;
                    }
                    let size = ph.p_filesz(endian);
                    if size == 0 {
                        continue;
                    }
                    let off = ph.p_offset(endian);
                    if let Some(end) = off.checked_add(size) {
                        ranges.push((off, end, ph.p_vaddr(endian)));
                    }
                }
            }
            _ => return None,
        }
        return (!ranges.is_empty() || !slices.is_empty()).then_some(VmaMap {
            ranges,
            slices,
            pending_macho_slices,
        });
    }
    let magic = u32::from_be_bytes([head[0], head[1], head[2], head[3]]);
    match magic {
        0xfeed_face | 0xcefa_edfe | 0xfeed_facf | 0xcffa_edfe => {
            if let Some(arch) = collect_thin_macho_header_vmas(prefix, 0, &mut ranges) {
                slices.push((0, u64::MAX, arch, arch));
            }
            return (!ranges.is_empty() || !slices.is_empty()).then_some(VmaMap {
                ranges,
                slices,
                pending_macho_slices,
            });
        }
        0xcafe_babe | 0xbeba_feca => {
            let fat = MachOFatFile32::parse(prefix).ok()?;
            for arch in fat.arches() {
                let off = u64::from(arch.offset());
                let size = u64::from(arch.size());
                let end = off.checked_add(size);
                if let (Some(end), Some(name)) =
                    (end, fat_cputype_arch(arch.cputype(), arch.cpusubtype()))
                {
                    let label =
                        fat_cputype_slice_label(arch.cputype(), arch.cpusubtype()).unwrap_or(name);
                    slices.push((off, end, name, label));
                }
                if let Some(o) = usize::try_from(off).ok().filter(|&o| o < prefix.len()) {
                    let bound = end
                        .and_then(|e| usize::try_from(e).ok())
                        .map_or(prefix.len(), |e| e.min(prefix.len()));
                    let slice = &prefix[o..bound];
                    if macho_header_total_bytes(slice)
                        .is_some_and(|needed| needed > 0 && slice.len() >= needed)
                    {
                        collect_thin_macho_header_vmas(slice, off, &mut ranges);
                    } else if let Some(end) = end {
                        pending_macho_slices.push(PendingSliceHeader {
                            offset: off,
                            end,
                            buf: slice.to_vec(),
                        });
                    }
                } else if let Some(end) = end {
                    pending_macho_slices.push(PendingSliceHeader {
                        offset: off,
                        end,
                        buf: Vec::new(),
                    });
                }
            }
            return (!ranges.is_empty() || !slices.is_empty()).then_some(VmaMap {
                ranges,
                slices,
                pending_macho_slices,
            });
        }
        0xcafe_babf | 0xbfba_feca => {
            let fat = MachOFatFile64::parse(prefix).ok()?;
            for arch in fat.arches() {
                let off = arch.offset();
                let size = arch.size();
                let end = off.checked_add(size);
                if let (Some(end), Some(name)) =
                    (end, fat_cputype_arch(arch.cputype(), arch.cpusubtype()))
                {
                    let label =
                        fat_cputype_slice_label(arch.cputype(), arch.cpusubtype()).unwrap_or(name);
                    slices.push((off, end, name, label));
                }
                if let Some(o) = usize::try_from(off).ok().filter(|&o| o < prefix.len()) {
                    let bound = end
                        .and_then(|e| usize::try_from(e).ok())
                        .map_or(prefix.len(), |e| e.min(prefix.len()));
                    let slice = &prefix[o..bound];
                    if macho_header_total_bytes(slice)
                        .is_some_and(|needed| needed > 0 && slice.len() >= needed)
                    {
                        collect_thin_macho_header_vmas(slice, off, &mut ranges);
                    } else if let Some(end) = end {
                        pending_macho_slices.push(PendingSliceHeader {
                            offset: off,
                            end,
                            buf: slice.to_vec(),
                        });
                    }
                } else if let Some(end) = end {
                    pending_macho_slices.push(PendingSliceHeader {
                        offset: off,
                        end,
                        buf: Vec::new(),
                    });
                }
            }
            return (!ranges.is_empty() || !slices.is_empty()).then_some(VmaMap {
                ranges,
                slices,
                pending_macho_slices,
            });
        }
        _ => {}
    }
    if &head[..2] == b"MZ" {
        let (sections, arch) = if let Ok(pe) = PeFile64::parse(prefix) {
            let arch = arch_name_of(&pe);
            (collect_sections(&pe, false, 0, arch), arch)
        } else if let Ok(pe) = PeFile32::parse(prefix) {
            let arch = arch_name_of(&pe);
            (collect_sections(&pe, false, 0, arch), arch)
        } else {
            return None;
        };
        if let Some(arch) = arch {
            slices.push((0, u64::MAX, arch, arch));
        }
        for section in sections {
            if section.size == 0 {
                continue;
            }
            if let Some(end) = section.offset.checked_add(section.size) {
                ranges.push((section.offset, end, section.vma));
            }
        }
        return (!ranges.is_empty() || !slices.is_empty()).then_some(VmaMap {
            ranges,
            slices,
            pending_macho_slices,
        });
    }
    None
}

/// Map a file offset inside a prepared seekable container input to its virtual memory address.
pub fn resolve_vma_for_offset_input(input: &PreparedInput, offset: u64) -> Option<u64> {
    let cache = ReadCache::new(input.region_reader().ok()?);
    resolve_vma_ref(&cache, offset)
}

/// Map a file offset inside an ELF, Mach-O (thin or universal/fat), or PE binary to its virtual memory address.
#[cfg(test)]
pub fn resolve_vma_for_offset(bytes: &[u8], offset: u64) -> Option<u64> {
    resolve_vma_ref(bytes, offset)
}

/// Load existing defined symbols from in-memory container bytes as read-only
/// fallback entries for checked replay (honoring `arch_hint` on universal Mach-O).
pub fn load_symbols_bytes_for_arch(
    bytes: &[u8],
    arch_hint: Option<&str>,
) -> BTreeMap<(RelocationIntent, String), (u64, String)> {
    ParsedContainer::parse(bytes, arch_hint)
        .map(|container| container.symbols())
        .unwrap_or_default()
}

/// Load existing defined symbols from a seekable container input as read-only
/// fallback entries for relocation rules (honoring `arch_hint` on universal Mach-O).
pub fn load_symbols_input(
    input: &PreparedInput,
    arch_hint: Option<&str>,
) -> BTreeMap<(RelocationIntent, String), (u64, String)> {
    let Ok(reader) = input.region_reader() else {
        return BTreeMap::new();
    };
    let cache = ReadCache::new(reader);
    let Some(container) = ParsedContainer::parse(&cache, arch_hint) else {
        return BTreeMap::new();
    };
    container.symbols()
}

/// Load existing defined symbols from an ELF, Mach-O, or PE file on disk using
/// bounded reads (honoring `arch_hint` on universal Mach-O).
pub fn load_symbols_for_arch(
    path: &Path,
    arch_hint: Option<&str>,
) -> BTreeMap<(RelocationIntent, String), (u64, String)> {
    if files::stdin_path(path) {
        return BTreeMap::new();
    }
    let Ok(prepared) = files::prepare_seekable(path) else {
        return BTreeMap::new();
    };
    load_symbols_input(&prepared, arch_hint)
}

/// Resolve a virtual memory address to its file offset and remaining section size.
pub fn resolve_vma_input(
    input: &PreparedInput,
    path: &Path,
    vma: u64,
    arch_hint: Option<&str>,
) -> Result<ResolvedVma> {
    let cache = ReadCache::new(input.region_reader()?);
    let container = ParsedContainer::parse_for_arch(&cache, path, arch_hint)?;
    let total_len = cache.len().unwrap_or(0);
    let bounds = container.byte_bounds(total_len);
    let mut ranges = Vec::new();
    for section in container.sections() {
        if !section.mapped {
            continue;
        }
        let Some(end) = section.offset.checked_add(section.size) else {
            continue;
        };
        if section.size == 0 || section.offset < bounds.start || end > bounds.end {
            continue;
        }
        ranges.push((section.offset, end, section.vma));
    }
    ranges.extend(container.elf_load_segments(total_len));
    let arch = container.arch_name();
    let hit = ranges.iter().find_map(|&(start, end, sec_vma)| {
        let len = end.saturating_sub(start);
        let vma_end = sec_vma.checked_add(len)?;
        (vma >= sec_vma && vma < vma_end).then(|| {
            let delta = vma - sec_vma;
            (start + delta, len - delta)
        })
    });
    let Some((file_offset, remaining)) = hit else {
        let mut range_labels: Vec<String> = ranges
            .iter()
            .take(8)
            .map(|&(s, e, base)| format!("{base:#x}..{:#x}", base.wrapping_add(e - s)))
            .collect();
        range_labels.dedup();
        bail!(
            "{}: virtual address {vma:#x} is not mapped in any file-backed section (mapped VMAs: {})",
            path.display(),
            if range_labels.is_empty() {
                "none".to_owned()
            } else {
                range_labels.join(", ")
            }
        );
    };
    Ok(ResolvedVma {
        file_offset,
        remaining,
        vma,
        arch,
    })
}

/// Load Mach-O `LC_DATA_IN_CODE` ranges for the container slice enclosing
/// `offset` (falling back to `arch_hint`; empty on non-Mach-O binaries).
pub fn load_data_in_code_for_offset_input(
    input: &PreparedInput,
    offset: u64,
    arch_hint: Option<&str>,
) -> Vec<DataInCodeRange> {
    let Ok(reader) = input.region_reader() else {
        return Vec::new();
    };
    let cache = ReadCache::new(reader);
    ParsedContainer::parse_for_offset(&cache, offset, arch_hint)
        .map(|c| c.data_in_code())
        .unwrap_or_default()
}

fn fill_disasm_symbols_ref<'a, R: ReadRef<'a>>(
    data: R,
    offset: u64,
    arch_hint: Option<&str>,
) -> DisasmSymbols {
    let Some(container) = ParsedContainer::parse_for_offset(data, offset, arch_hint) else {
        return DisasmSymbols::default();
    };
    let mut syms = DisasmSymbols::default();
    match &container {
        ParsedContainer::Elf32(f) => fill_disasm_symbols_obj(f, &mut syms),
        ParsedContainer::Elf64(f) => fill_disasm_symbols_obj(f, &mut syms),
        ParsedContainer::MachO32 { file, .. } => fill_disasm_symbols_obj(file, &mut syms),
        ParsedContainer::MachO64 { file, .. } => fill_disasm_symbols_obj(file, &mut syms),
        ParsedContainer::Pe32(f) => fill_disasm_symbols_obj(f, &mut syms),
        ParsedContainer::Pe64(f) => fill_disasm_symbols_obj(f, &mut syms),
        ParsedContainer::Wasm(w) => {
            for body in &w.code_bodies {
                if body.expr_offset != 0 && !syms.ranges.contains_key(&body.expr_offset) {
                    if let Some(name) = &body.name {
                        syms.insert_name(body.expr_offset, name, false);
                    } else {
                        let fallback = format!("func[{}]", body.func_index);
                        syms.insert_name(body.expr_offset, &fallback, false);
                    }
                }
            }
        }
    }
    syms
}

const SLICE_FAST_PARSE_MAX: u64 = 8 * 1024 * 1024;

/// Load symbol-by-VMA lookup map for `bsed disasm` labels and branch target
/// annotations from the container slice enclosing `offset` (falling back to `arch_hint`).
pub fn load_disasm_symbols_for_offset_input(
    input: &PreparedInput,
    offset: u64,
    arch_hint: Option<&str>,
) -> DisasmSymbols {
    if input.len <= SLICE_FAST_PARSE_MAX
        && let Ok(len) = usize::try_from(input.len)
    {
        let mut buf = vec![0u8; len];
        if crate::platform::io::read_exact_at(&input.file, input.origin, &mut buf).is_ok() {
            return fill_disasm_symbols_ref(buf.as_slice(), offset, arch_hint);
        }
    }
    let Ok(reader) = input.region_reader() else {
        return DisasmSymbols::default();
    };
    let cache = ReadCache::new(reader);
    fill_disasm_symbols_ref(&cache, offset, arch_hint)
}

/// Load parsed function instruction body ranges (`expr_offset..end_offset`) for
/// a spec-compliant WebAssembly `code` section (`vec(code)`), returning an empty
/// vector for non-Wasm binaries or non-spec raw payloads.
pub fn load_wasm_code_bodies_input(input: &PreparedInput) -> Vec<WasmCodeBody> {
    let Ok(reader) = input.region_reader() else {
        return Vec::new();
    };
    let cache = ReadCache::new(reader);
    match ParsedContainer::parse(&cache, None) {
        Some(ParsedContainer::Wasm(w)) => w.code_bodies,
        _ => Vec::new(),
    }
}

/// Resolve a named symbol (function or data) to its file offset, VMA, and size.
/// On Mach-O binaries, falls back to `_{name}` if exact `name` is not found
/// (so `--symbol main` resolves `_main`). When a symbol carries size 0 (common
/// on Mach-O), estimates its span up to the next symbol in the same section.
pub fn resolve_symbol_input(
    input: &PreparedInput,
    path: &Path,
    symbol_name: &str,
    arch_hint: Option<&str>,
) -> Result<ResolvedSymbol> {
    let cache = ReadCache::new(input.region_reader()?);
    let container = ParsedContainer::parse_for_arch(&cache, path, arch_hint)?;
    let sections = container.sections();
    let mut syms = container.detailed_symbols(&sections);
    // Also merge exports with non-zero addresses that map into a section
    // (skipping WebAssembly exports whose `address` field stores a typed index
    // and whose function exports are already populated in `detailed_symbols`).
    if !matches!(container, ParsedContainer::Wasm(_)) {
        for exp in container.exports_list() {
            if exp.address != 0
                && !syms
                    .iter()
                    .any(|s| s.name == exp.name && s.address == exp.address)
                && let Some((off, sec)) = section_for_vma(&sections, exp.address)
            {
                syms.push(SymbolInfo {
                    name: exp.name,
                    address: exp.address,
                    size: 0,
                    file_offset: Some(off),
                    section: Some(std::sync::Arc::from(sec.name.as_str())),
                    kind: "func",
                    global: true,
                });
            }
        }
    }
    syms.sort_unstable_by_key(|s| s.address);

    let macho_prefixed = container.is_macho().then(|| format!("_{symbol_name}"));
    let found = syms
        .iter()
        .find(|s| s.name == symbol_name && s.file_offset.is_some())
        .or_else(|| {
            macho_prefixed.as_deref().and_then(|pref| {
                syms.iter()
                    .find(|s| s.name == pref && s.file_offset.is_some())
            })
        })
        .or_else(|| syms.iter().find(|s| s.name == symbol_name));

    let Some(sym) = found else {
        let mut suggestions: Vec<&str> = syms
            .iter()
            .filter(|s| {
                s.name
                    .to_ascii_lowercase()
                    .contains(&symbol_name.to_ascii_lowercase())
            })
            .map(|s| s.name.as_str())
            .take(6)
            .collect();
        suggestions.dedup();
        let hint = if !suggestions.is_empty() {
            format!(" (similar: {})", suggestions.join(", "))
        } else if syms.is_empty() {
            " (binary has no symbol table; it may be stripped)".to_owned()
        } else {
            String::new()
        };
        bail!("{}: symbol `{symbol_name}` not found{hint}", path.display());
    };

    let file_offset = sym.file_offset.with_context(|| {
        format!(
            "{}: symbol `{}` at {:#x} does not map to a file-backed section",
            path.display(),
            sym.name,
            sym.address
        )
    })?;
    let sec = sections.iter().find(|s| {
        s.mapped && s.size > 0 && sym.address >= s.vma && sym.address < s.vma.saturating_add(s.size)
    });
    let max_remaining = sec.map(|s| s.vma.saturating_add(s.size) - sym.address);
    let size = if sym.size > 0 {
        Some(match max_remaining {
            Some(rem) => sym.size.min(rem),
            None => sym.size,
        })
    } else {
        // Estimate span to the next higher defined symbol in the same section.
        let next_addr = syms
            .iter()
            .filter(|other| other.address > sym.address && other.section == sym.section)
            .map(|other| other.address)
            .min();
        match (next_addr, max_remaining) {
            (Some(next), Some(rem)) => Some((next - sym.address).min(rem)),
            (Some(next), None) => Some(next - sym.address),
            (None, rem) => rem,
        }
    };

    Ok(ResolvedSymbol {
        file_offset,
        size,
        vma: sym.address,
        arch: container.arch_name(),
    })
}

#[derive(Clone, Copy)]
pub struct InspectOptions {
    pub symbols: bool,
    pub imports: bool,
    pub exports: bool,
}

/// Inspect a binary container (ELF, Mach-O, Universal Mach-O, PE, or WebAssembly)
/// in bounded header reads for `bsed info`.
pub fn inspect_input(
    input: &PreparedInput,
    path: &Path,
    arch_hint: Option<&str>,
    opts: InspectOptions,
) -> Result<BinaryInfo> {
    if input.len <= SLICE_FAST_PARSE_MAX
        && let Ok(len) = usize::try_from(input.len)
    {
        let mut buf = vec![0u8; len];
        if crate::platform::io::read_exact_at(&input.file, input.origin, &mut buf).is_ok() {
            return inspect_ref(buf.as_slice(), path, input.len, arch_hint, opts);
        }
    }
    let cache = ReadCache::new(input.region_reader()?);
    inspect_ref(&cache, path, input.len, arch_hint, opts)
}

fn inspect_ref<'a, R: ReadRef<'a>>(
    data: R,
    path: &Path,
    file_size: u64,
    arch_hint: Option<&str>,
    opts: InspectOptions,
) -> Result<BinaryInfo> {
    let fat_slices = extract_fat_slices(data);
    let slices: Vec<SliceInfo> = fat_slices
        .as_ref()
        .map(|list| {
            list.iter()
                .map(|(off, size, c)| SliceInfo {
                    arch: macho_slice_display_name(c),
                    offset: *off,
                    size: *size,
                })
                .collect()
        })
        .unwrap_or_default();
    let is_universal = !slices.is_empty();
    let container = ParsedContainer::parse_for_arch(data, path, arch_hint)?;
    let sections = container.sections();
    let symbols = if opts.symbols {
        container.detailed_symbols(&sections)
    } else {
        Vec::new()
    };
    let imports = if opts.imports {
        container.imports_list()
    } else {
        Vec::new()
    };
    let exports = if opts.exports {
        container.exports_list()
    } else {
        Vec::new()
    };
    let data_in_code_count = container.data_in_code().len();
    let format = if is_universal {
        "Universal Mach-O"
    } else {
        container.format_name()
    };
    Ok(BinaryInfo {
        format,
        arch: container.arch_name(),
        endian: container.endian_name(),
        file_size,
        entry: container.entry(),
        slices,
        sections,
        symbols,
        imports,
        exports,
        data_in_code_count,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn minimal_macho64(cputype: u32, cpusubtype: u32, text_bytes: &[u8], vmaddr: u64) -> Vec<u8> {
        let header_size: u32 = 32;
        let seg_cmd_size: u32 = 72 + 80;
        let fileoff: u32 = header_size + seg_cmd_size;
        let text_len = text_bytes.len() as u64;
        let total_size = fileoff as usize + text_bytes.len();
        let mut buf = Vec::with_capacity(total_size);
        buf.extend_from_slice(&0xfeed_facf_u32.to_le_bytes());
        buf.extend_from_slice(&cputype.to_le_bytes());
        buf.extend_from_slice(&cpusubtype.to_le_bytes());
        buf.extend_from_slice(&2u32.to_le_bytes());
        buf.extend_from_slice(&1u32.to_le_bytes());
        buf.extend_from_slice(&seg_cmd_size.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&0x19u32.to_le_bytes());
        buf.extend_from_slice(&seg_cmd_size.to_le_bytes());
        let mut segname = [0u8; 16];
        segname[..6].copy_from_slice(b"__TEXT");
        buf.extend_from_slice(&segname);
        buf.extend_from_slice(&vmaddr.to_le_bytes());
        buf.extend_from_slice(&(fileoff as u64 + text_len).to_le_bytes());
        buf.extend_from_slice(&0u64.to_le_bytes());
        buf.extend_from_slice(&(fileoff as u64 + text_len).to_le_bytes());
        buf.extend_from_slice(&5u32.to_le_bytes());
        buf.extend_from_slice(&5u32.to_le_bytes());
        buf.extend_from_slice(&1u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        let mut sectname = [0u8; 16];
        sectname[..6].copy_from_slice(b"__text");
        buf.extend_from_slice(&sectname);
        buf.extend_from_slice(&segname);
        buf.extend_from_slice(&(vmaddr + u64::from(fileoff)).to_le_bytes());
        buf.extend_from_slice(&text_len.to_le_bytes());
        buf.extend_from_slice(&fileoff.to_le_bytes());
        buf.extend_from_slice(&2u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&0x8000_0400u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(text_bytes);
        buf
    }

    fn universal_macho(slices: &[(u32, u32, &[u8])]) -> Vec<u8> {
        let mut buf = Vec::new();
        buf.extend_from_slice(&0xcafe_babe_u32.to_be_bytes());
        buf.extend_from_slice(&(slices.len() as u32).to_be_bytes());
        let mut cur_off: u32 = 0x1000;
        let mut offsets = Vec::new();
        for &(cputype, cpusubtype, data) in slices {
            buf.extend_from_slice(&cputype.to_be_bytes());
            buf.extend_from_slice(&cpusubtype.to_be_bytes());
            buf.extend_from_slice(&cur_off.to_be_bytes());
            buf.extend_from_slice(&(data.len() as u32).to_be_bytes());
            buf.extend_from_slice(&12u32.to_be_bytes());
            offsets.push((cur_off as usize, data));
            cur_off += (data.len() as u32).div_ceil(0x1000).max(1) * 0x1000;
        }
        for (off, data) in offsets {
            buf.resize(off, 0);
            buf.extend_from_slice(data);
        }
        buf
    }

    #[test]
    fn universal_macho_resolves_sections_and_vma_by_arch() {
        let x64_slice = minimal_macho64(0x0100_0007, 3, &[0x90, 0xc3], 0x1_0000_0000);
        let arm_slice = minimal_macho64(0x0100_000c, 0, &[0xc0, 0x03, 0x5f, 0xd6], 0x1_0000_0000);
        let fat = universal_macho(&[(0x0100_0007, 3, &x64_slice), (0x0100_000c, 0, &arm_slice)]);
        let path = Path::new("universal.bin");

        let x64_sec = resolve_section_bytes_for_arch(&fat, path, ".text", Some("x86_64")).unwrap();
        assert_eq!(x64_sec.arch, Some("x86_64"));
        assert_eq!(x64_sec.offset, 0x1000 + 184);
        assert_eq!(x64_sec.size, 2);
        assert_eq!(
            &fat[x64_sec.offset as usize..(x64_sec.offset + x64_sec.size) as usize],
            &[0x90, 0xc3]
        );

        let arm_sec =
            resolve_section_bytes_for_arch(&fat, path, "__TEXT,__text", Some("arm64")).unwrap();
        assert_eq!(arm_sec.arch, Some("arm64"));
        assert_eq!(arm_sec.offset, 0x2000 + 184);
        assert_eq!(arm_sec.size, 4);
        assert_eq!(
            &fat[arm_sec.offset as usize..(arm_sec.offset + arm_sec.size) as usize],
            &[0xc0, 0x03, 0x5f, 0xd6]
        );

        let def_sec = resolve_section_bytes(&fat, path, ".text").unwrap();
        if cfg!(target_arch = "aarch64") {
            assert_eq!(def_sec.arch, Some("arm64"));
        } else if cfg!(target_arch = "x86_64") {
            assert_eq!(def_sec.arch, Some("x86_64"));
        }

        let err = resolve_section_bytes_for_arch(&fat, path, ".text", Some("riscv64"))
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("no `riscv64` slice") && err.contains("x86_64") && err.contains("arm64")
        );

        assert_eq!(
            resolve_vma_for_offset(&fat, x64_sec.offset),
            Some(0x1_0000_0000 + 184)
        );
        assert_eq!(
            resolve_vma_for_offset(&fat, arm_sec.offset),
            Some(0x1_0000_0000 + 184)
        );

        // Verify ReadCache path matches slice path identically.
        let cache = ReadCache::new(std::io::Cursor::new(&fat));
        let cached_x64 = resolve_section_ref(&cache, path, ".text", Some("x86_64")).unwrap();
        assert_eq!(cached_x64.offset, x64_sec.offset);
        assert_eq!(cached_x64.vma, x64_sec.vma);
        assert_eq!(
            resolve_vma_ref(&cache, arm_sec.offset),
            Some(0x1_0000_0000 + 184)
        );

        // Section-relative offset and length clamping.
        let (off, len, vma) = apply_section_range(&arm_sec, 2, Some(10)).unwrap();
        assert_eq!(off, arm_sec.offset + 2);
        assert_eq!(len, 2);
        assert_eq!(vma, arm_sec.vma + 2);
        assert!(apply_section_range(&arm_sec, 5, None).is_err());

        // Malformed slice 0 claiming a section extending past slice 0 into slice 1 must fail closed.
        let mut bleed = fat.clone();
        // Overwrite section_64.size inside slice 0 (slice at 0x1000, LC_SEGMENT_64 at +32, section_64 at +104, size at +144)
        bleed[0x1000 + 104 + 40..0x1000 + 104 + 48].copy_from_slice(&0x1010u64.to_le_bytes());
        let bleed_err = resolve_section_bytes_for_arch(&bleed, path, ".text", Some("x86_64"))
            .unwrap_err()
            .to_string();
        assert!(
            bleed_err.contains("exceeds container bounds"),
            "cross-slice section bleed must fail closed: {bleed_err}"
        );
        // Out-of-slice section in slice 0 must also never resolve VMA for offsets in slice 1.
        assert_eq!(
            resolve_vma_for_offset(&bleed, arm_sec.offset),
            Some(0x1_0000_0000 + 184)
        );
    }
}
