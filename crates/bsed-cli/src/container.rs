//! Read-only ELF, Mach-O, and PE container awareness (`--section`, VMA mapping,
//! and existing symbol resolution) powered by `object` with zero format mutation.
use std::{collections::BTreeMap, path::Path};

use anyhow::{Context, Result, bail};
use bsed_lang::relocation::RelocationIntent;
use object::{
    Architecture, Endianness, Object, ObjectSection, ObjectSymbol,
    read::{
        elf::{ElfFile32, ElfFile64},
        macho::{FatArch, MachOFatFile32, MachOFatFile64, MachOFile32, MachOFile64},
        pe::{PeFile32, PeFile64},
    },
};
use sha2::{Digest, Sha256};

use crate::files;

#[derive(Clone, Debug)]
pub struct SectionInfo {
    pub name: String,
    pub offset: u64,
    pub size: u64,
    pub vma: u64,
    pub arch: Option<&'static str>,
}

enum ParsedContainer<'a> {
    Elf32(ElfFile32<'a>),
    Elf64(ElfFile64<'a>),
    MachO32 {
        file: MachOFile32<'a>,
        slice_offset: u64,
    },
    MachO64 {
        file: MachOFile64<'a>,
        slice_offset: u64,
    },
    Pe32(PeFile32<'a>),
    Pe64(PeFile64<'a>),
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
) -> Vec<SectionInfo> {
    let arch = arch_name_of(obj);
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
        out.push(SectionInfo {
            name: display_name,
            offset: abs_offset,
            size,
            vma: section.address(),
            arch,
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

fn normalize_macho_arch_hint(hint: &str) -> Option<&'static str> {
    Some(match hint.to_ascii_lowercase().as_str() {
        "arm64" | "arm64e" | "aarch64" => "arm64",
        "x86_64" | "amd64" | "x64" => "x86_64",
        "x86" | "i386" | "i686" => "x86",
        "arm" | "arm32" | "armv7" | "thumb" => "arm32",
        "arm32eb" | "thumbeb" => "arm32eb",
        "ppc" | "powerpc" | "powerpc32" => "powerpc32",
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

fn parse_thin_macho<'a>(bytes: &'a [u8], slice_offset: u64) -> Option<ParsedContainer<'a>> {
    if bytes.len() < 4 {
        return None;
    }
    let magic = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    match magic {
        0xfeed_face | 0xcefa_edfe => MachOFile32::parse(bytes)
            .ok()
            .map(|file| ParsedContainer::MachO32 { file, slice_offset }),
        0xfeed_facf | 0xcffa_edfe => MachOFile64::parse(bytes)
            .ok()
            .map(|file| ParsedContainer::MachO64 { file, slice_offset }),
        _ => None,
    }
}

fn extract_fat_slices<'a>(bytes: &'a [u8]) -> Option<Vec<(u64, u64, ParsedContainer<'a>)>> {
    if bytes.len() < 4 {
        return None;
    }
    let magic = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    let mut slices = Vec::new();
    match magic {
        0xcafe_babe | 0xbeba_feca => {
            let fat = MachOFatFile32::parse(bytes).ok()?;
            for arch in fat.arches() {
                let Ok(slice_bytes) = arch.data(bytes) else {
                    continue;
                };
                let off = u64::from(arch.offset());
                let size = u64::from(arch.size());
                if let Some(parsed) = parse_thin_macho(slice_bytes, off) {
                    slices.push((off, size, parsed));
                }
            }
        }
        0xcafe_babf | 0xbfba_feca => {
            let fat = MachOFatFile64::parse(bytes).ok()?;
            for arch in fat.arches() {
                let Ok(slice_bytes) = arch.data(bytes) else {
                    continue;
                };
                let off = arch.offset();
                let size = arch.size();
                if let Some(parsed) = parse_thin_macho(slice_bytes, off) {
                    slices.push((off, size, parsed));
                }
            }
        }
        _ => return None,
    }
    (!slices.is_empty()).then_some(slices)
}

impl<'a> ParsedContainer<'a> {
    fn arch_name(&self) -> Option<&'static str> {
        match self {
            Self::Elf32(f) => arch_name_of(f),
            Self::Elf64(f) => arch_name_of(f),
            Self::MachO32 { file, .. } => arch_name_of(file),
            Self::MachO64 { file, .. } => arch_name_of(file),
            Self::Pe32(f) => arch_name_of(f),
            Self::Pe64(f) => arch_name_of(f),
        }
    }

    fn parse_for_arch(bytes: &'a [u8], path: &Path, arch_hint: Option<&str>) -> Result<Self> {
        if let Some(slices) = extract_fat_slices(bytes) {
            if let Some(hint) = arch_hint {
                let want = normalize_macho_arch_hint(hint);
                if let Some(want) = want
                    && let Some((_, _, found)) = slices
                        .into_iter()
                        .find(|(_, _, c)| c.arch_name() == Some(want))
                {
                    return Ok(found);
                }
                // Re-extract names for the error message.
                let avail: Vec<&str> = extract_fat_slices(bytes)
                    .unwrap_or_default()
                    .into_iter()
                    .filter_map(|(_, _, c)| c.arch_name())
                    .collect();
                bail!(
                    "{}: universal Mach-O has no `{hint}` slice (available: {})",
                    path.display(),
                    avail.join(", ")
                );
            }
            let host = host_macho_arch();
            let mut fallback = None;
            for (_, _, container) in slices {
                if container.arch_name() == Some(host) {
                    return Ok(container);
                }
                if fallback.is_none() {
                    fallback = Some(container);
                }
            }
            if let Some(first) = fallback {
                return Ok(first);
            }
        }
        Self::parse(bytes).with_context(|| {
            format!(
                "{}: --section requires an ELF, Mach-O, or PE binary",
                path.display()
            )
        })
    }

    fn parse(bytes: &'a [u8]) -> Option<Self> {
        if bytes.starts_with(b"\x7fELF") {
            return match bytes.get(4).copied() {
                Some(1) => ElfFile32::parse(bytes).ok().map(Self::Elf32),
                Some(2) => ElfFile64::parse(bytes).ok().map(Self::Elf64),
                _ => None,
            };
        }
        if let Some(thin) = parse_thin_macho(bytes, 0) {
            return Some(thin);
        }
        if let Some(slices) = extract_fat_slices(bytes) {
            let host = host_macho_arch();
            let mut fallback = None;
            for (_, _, container) in slices {
                if container.arch_name() == Some(host) {
                    return Some(container);
                }
                if fallback.is_none() {
                    fallback = Some(container);
                }
            }
            return fallback;
        }
        if bytes.starts_with(b"MZ") {
            if let Ok(pe) = PeFile64::parse(bytes) {
                return Some(Self::Pe64(pe));
            }
            if let Ok(pe) = PeFile32::parse(bytes) {
                return Some(Self::Pe32(pe));
            }
        }
        None
    }

    fn is_macho(&self) -> bool {
        matches!(self, Self::MachO32 { .. } | Self::MachO64 { .. })
    }

    fn sections(&self) -> Vec<SectionInfo> {
        match self {
            Self::Elf32(f) => collect_sections(f, false, 0),
            Self::Elf64(f) => collect_sections(f, false, 0),
            Self::MachO32 { file, slice_offset } => collect_sections(file, true, *slice_offset),
            Self::MachO64 { file, slice_offset } => collect_sections(file, true, *slice_offset),
            Self::Pe32(f) => collect_sections(f, false, 0),
            Self::Pe64(f) => collect_sections(f, false, 0),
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
        }
        out
    }
}

fn match_section<'a>(
    sections: &'a [SectionInfo],
    requested: &str,
    is_macho: bool,
) -> Option<&'a SectionInfo> {
    // 1. Exact match on full name (e.g. `.text`, `__TEXT,__text`)
    if let Some(found) = sections.iter().find(|s| s.name == requested) {
        return Some(found);
    }
    // 2. Mach-O short section name match (`__text` matches `__TEXT,__text`)
    if is_macho {
        if let Some(found) = sections.iter().find(|s| {
            s.name
                .split_once(',')
                .is_some_and(|(_, sec)| sec == requested)
        }) {
            return Some(found);
        }
        // Convenient ELF-style aliases on Mach-O binaries.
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

/// Resolve a named section in an ELF, Mach-O (thin or universal/fat), or PE binary file.
pub fn resolve_section(path: &Path, section_name: &str) -> Result<SectionInfo> {
    resolve_section_for_arch(path, section_name, None)
}

/// Resolve a named section, selecting the matching slice when `path` is a universal/fat Mach-O.
pub fn resolve_section_for_arch(
    path: &Path,
    section_name: &str,
    arch_hint: Option<&str>,
) -> Result<SectionInfo> {
    let bytes = files::read_all(path)?;
    resolve_section_bytes_for_arch(&bytes, path, section_name, arch_hint)
}

/// Resolve a named section from already-loaded binary bytes.
#[cfg(test)]
pub fn resolve_section_bytes(bytes: &[u8], path: &Path, section_name: &str) -> Result<SectionInfo> {
    resolve_section_bytes_for_arch(bytes, path, section_name, None)
}

/// Resolve a named section from already-loaded binary bytes, selecting `arch_hint` for universal Mach-O.
pub fn resolve_section_bytes_for_arch(
    bytes: &[u8],
    path: &Path,
    section_name: &str,
    arch_hint: Option<&str>,
) -> Result<SectionInfo> {
    let container = ParsedContainer::parse_for_arch(bytes, path, arch_hint)?;
    let sections = container.sections();
    if let Some(found) = match_section(&sections, section_name, container.is_macho()) {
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

/// Map a file offset inside an ELF, Mach-O (thin or universal/fat), or PE binary to its virtual memory address.
pub fn resolve_vma_for_offset(bytes: &[u8], offset: u64) -> Option<u64> {
    if let Some(slices) = extract_fat_slices(bytes) {
        for (slice_off, slice_len, container) in slices {
            let slice_end = slice_off.saturating_add(slice_len);
            if offset >= slice_off && offset < slice_end {
                for section in container.sections() {
                    let end = section.offset.saturating_add(section.size);
                    if offset >= section.offset && offset < end {
                        return section.vma.checked_add(offset - section.offset);
                    }
                }
            }
        }
        return None;
    }
    let container = ParsedContainer::parse(bytes)?;
    for section in container.sections() {
        let end = section.offset.saturating_add(section.size);
        if offset >= section.offset && offset < end {
            return section.vma.checked_add(offset - section.offset);
        }
    }
    None
}

/// Load existing defined symbols from an ELF, Mach-O, or PE file as read-only
/// fallback entries for relocation rules (explicit `--symbol` overrides these).
pub fn load_symbols(path: &Path) -> BTreeMap<(RelocationIntent, String), (u64, String)> {
    if files::stdin_path(path) {
        return BTreeMap::new();
    }
    let Ok(bytes) = std::fs::read(path) else {
        return BTreeMap::new();
    };
    let Some(container) = ParsedContainer::parse(&bytes) else {
        return BTreeMap::new();
    };
    container.symbols()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn minimal_macho64(cputype: u32, cpusubtype: u32, text_bytes: &[u8], vmaddr: u64) -> Vec<u8> {
        // 32-byte mach_header_64 + 72-byte LC_SEGMENT_64 + 80-byte section_64 = 184 bytes header
        let header_size: u32 = 32;
        let seg_cmd_size: u32 = 72 + 80;
        let fileoff: u32 = header_size + seg_cmd_size;
        let text_len = text_bytes.len() as u64;
        let total_size = fileoff as usize + text_bytes.len();
        let mut buf = Vec::with_capacity(total_size);
        // mach_header_64 (little-endian MH_MAGIC_64)
        buf.extend_from_slice(&0xfeed_facf_u32.to_le_bytes());
        buf.extend_from_slice(&cputype.to_le_bytes());
        buf.extend_from_slice(&cpusubtype.to_le_bytes());
        buf.extend_from_slice(&2u32.to_le_bytes()); // MH_EXECUTE
        buf.extend_from_slice(&1u32.to_le_bytes()); // ncmds
        buf.extend_from_slice(&seg_cmd_size.to_le_bytes()); // sizeofcmds
        buf.extend_from_slice(&0u32.to_le_bytes()); // flags
        buf.extend_from_slice(&0u32.to_le_bytes()); // reserved
        // segment_command_64 (LC_SEGMENT_64 = 0x19)
        buf.extend_from_slice(&0x19u32.to_le_bytes());
        buf.extend_from_slice(&seg_cmd_size.to_le_bytes());
        let mut segname = [0u8; 16];
        segname[..6].copy_from_slice(b"__TEXT");
        buf.extend_from_slice(&segname);
        buf.extend_from_slice(&vmaddr.to_le_bytes());
        buf.extend_from_slice(&(fileoff as u64 + text_len).to_le_bytes()); // vmsize
        buf.extend_from_slice(&0u64.to_le_bytes()); // fileoff
        buf.extend_from_slice(&(fileoff as u64 + text_len).to_le_bytes()); // filesize
        buf.extend_from_slice(&5u32.to_le_bytes()); // maxprot
        buf.extend_from_slice(&5u32.to_le_bytes()); // initprot
        buf.extend_from_slice(&1u32.to_le_bytes()); // nsects
        buf.extend_from_slice(&0u32.to_le_bytes()); // flags
        // section_64
        let mut sectname = [0u8; 16];
        sectname[..6].copy_from_slice(b"__text");
        buf.extend_from_slice(&sectname);
        buf.extend_from_slice(&segname);
        buf.extend_from_slice(&(vmaddr + u64::from(fileoff)).to_le_bytes()); // addr
        buf.extend_from_slice(&text_len.to_le_bytes()); // size
        buf.extend_from_slice(&fileoff.to_le_bytes()); // offset
        buf.extend_from_slice(&2u32.to_le_bytes()); // align
        buf.extend_from_slice(&0u32.to_le_bytes()); // reloff
        buf.extend_from_slice(&0u32.to_le_bytes()); // nreloc
        buf.extend_from_slice(&0x8000_0400u32.to_le_bytes()); // flags
        buf.extend_from_slice(&0u32.to_le_bytes()); // reserved1
        buf.extend_from_slice(&0u32.to_le_bytes()); // reserved2
        buf.extend_from_slice(&0u32.to_le_bytes()); // reserved3
        buf.extend_from_slice(text_bytes);
        buf
    }

    fn universal_macho(slices: &[(u32, u32, &[u8])]) -> Vec<u8> {
        let mut buf = Vec::new();
        // fat_header (big-endian)
        buf.extend_from_slice(&0xcafe_babe_u32.to_be_bytes());
        buf.extend_from_slice(&(slices.len() as u32).to_be_bytes());
        let mut cur_off: u32 = 0x1000;
        let mut offsets = Vec::new();
        for &(cputype, cpusubtype, data) in slices {
            buf.extend_from_slice(&cputype.to_be_bytes());
            buf.extend_from_slice(&cpusubtype.to_be_bytes());
            buf.extend_from_slice(&cur_off.to_be_bytes());
            buf.extend_from_slice(&(data.len() as u32).to_be_bytes());
            buf.extend_from_slice(&12u32.to_be_bytes()); // align 2^12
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

        // Default (no --arch) succeeds and picks host slice when present.
        let def_sec = resolve_section_bytes(&fat, path, ".text").unwrap();
        if cfg!(target_arch = "aarch64") {
            assert_eq!(def_sec.arch, Some("arm64"));
        } else if cfg!(target_arch = "x86_64") {
            assert_eq!(def_sec.arch, Some("x86_64"));
        }

        // Requesting an architecture not present in the universal binary gives an actionable error.
        let err = resolve_section_bytes_for_arch(&fat, path, ".text", Some("riscv64"))
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("no `riscv64` slice") && err.contains("x86_64") && err.contains("arm64")
        );

        // VMA lookup works across both slices.
        assert_eq!(
            resolve_vma_for_offset(&fat, x64_sec.offset),
            Some(0x1_0000_0000 + 184)
        );
        assert_eq!(
            resolve_vma_for_offset(&fat, arm_sec.offset),
            Some(0x1_0000_0000 + 184)
        );
    }
}
