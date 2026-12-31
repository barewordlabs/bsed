//! Standalone container header inspection using `object` to break
//! assembly-dialect ties across ELF, Mach-O, PE/COFF, TE, and WebAssembly inputs.

use std::{
    collections::BTreeSet,
    fs,
    io::{self, Read, Seek, SeekFrom},
    ops::Range,
    path::Path,
};

use object::{Endianness, ReadRef};

mod fat_index;

fn mach_arch(cputype: u32, cpusubtype: u32) -> &'static str {
    use object::macho::*;
    match CpuType(cputype) {
        CPU_TYPE_X86 => "x86",
        CPU_TYPE_X86_64 => "x86_64",
        CPU_TYPE_ARM => "arm",
        CPU_TYPE_ARM64 => {
            let subtype = cpusubtype & !CPU_SUBTYPE_MASK;
            if subtype == CPU_SUBTYPE_ARM64E.0 || subtype == 12 {
                "arm64e"
            } else {
                "arm64"
            }
        }
        CPU_TYPE_POWERPC => "powerpc",
        CPU_TYPE_POWERPC64 => "powerpc64",
        _ => "unknown",
    }
}

#[derive(Default)]
pub(crate) enum Hints {
    #[default]
    Unknown,
    Single(String),
    Names(Vec<String>),
    Universal(Vec<(Range<u64>, &'static str)>),
}

impl Hints {
    pub(crate) fn names(&self, range: Range<u64>) -> Vec<String> {
        match self {
            Self::Unknown => Vec::new(),
            Self::Single(name) => vec![name.clone()],
            Self::Names(names) => names.clone(),
            Self::Universal(slices) => {
                if !range.is_empty()
                    && let Some((_, name)) = slices
                        .iter()
                        .find(|(r, _)| r.start <= range.start && range.end <= r.end)
                {
                    return vec![(*name).to_owned()];
                }
                let mut names: Vec<_> = slices.iter().map(|(_, n)| *n).collect();
                names.sort_unstable();
                names.dedup();
                names.into_iter().map(str::to_owned).collect()
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Selection<'a> {
    All,
    Offset(u64),
    Scan(&'a Range<u64>),
}

fn fat(
    input: &mut impl Read,
    header: &[u8; 8],
    size: Option<u64>,
    selected: Selection<'_>,
) -> io::Result<Hints> {
    let magic = u32::from_be_bytes(header[..4].try_into().unwrap());
    let (wide, little) = match magic {
        0xcafe_babe => (false, false),
        0xbe_ba_fe_ca => (false, true),
        0xcafe_babf => (true, false),
        0xbf_ba_fe_ca => (true, true),
        _ => return Ok(Hints::Unknown),
    };
    let read_u32 = |bytes: &[u8]| {
        if little {
            u32::from_le_bytes(bytes.try_into().unwrap())
        } else {
            u32::from_be_bytes(bytes.try_into().unwrap())
        }
    };
    let read_u64 = |bytes: &[u8]| {
        if little {
            u64::from_le_bytes(bytes.try_into().unwrap())
        } else {
            u64::from_be_bytes(bytes.try_into().unwrap())
        }
    };
    let nfat_arch = read_u32(&header[4..8]);
    if nfat_arch == 0 {
        return Ok(Hints::Unknown);
    }
    let stride: usize = if wide { 32 } else { 20 };
    let Some(directory_bytes) = u64::from(nfat_arch).checked_mul(stride as u64) else {
        return Ok(Hints::Unknown);
    };
    let Some(header_end) = directory_bytes.checked_add(8) else {
        return Ok(Hints::Unknown);
    };
    if let Some(total) = size
        && header_end > total
    {
        return Ok(Hints::Unknown);
    }

    let mut buf = [0u8; 4096];
    let mut slices = Vec::new();
    let mut cpus = BTreeSet::new();
    let mut disk =
        (!matches!(selected, Selection::All) && nfat_arch > 4096).then(fat_index::Index::default);
    let mut names = BTreeSet::new();
    let mut enclosing = None;
    let mut index = 0u32;
    while index < nfat_arch {
        let count = ((nfat_arch - index) as usize).min(buf.len() / stride);
        let batch = &mut buf[..count * stride];
        input.read_exact(batch)?;
        for record in batch.chunks_exact(stride) {
            index += 1;
            let cpu_type = read_u32(&record[0..4]);
            let cpu_subtype = read_u32(&record[4..8]);
            let (offset, member_size) = if wide {
                (read_u64(&record[8..16]), read_u64(&record[16..24]))
            } else {
                (
                    u64::from(read_u32(&record[8..12])),
                    u64::from(read_u32(&record[12..16])),
                )
            };
            let Some(end) = offset.checked_add(member_size) else {
                return Ok(Hints::Unknown);
            };
            if offset < header_end {
                return Ok(Hints::Unknown);
            }
            if let Some(total) = size
                && end > total
            {
                return Ok(Hints::Unknown);
            }
            let range = offset..end;
            let arch = mach_arch(cpu_type, cpu_subtype);
            if arch == "unknown" {
                continue;
            }
            if let Some(index) = &mut disk {
                index.insert(cpu_type as i32, cpu_subtype as i32, &range)?;
                match selected {
                    Selection::Scan(scan) => {
                        if !scan.is_empty() && range.start <= scan.start && scan.end <= range.end {
                            enclosing = Some(arch);
                        }
                        names.insert(arch);
                        continue;
                    }
                    Selection::Offset(at) if !range.contains(&at) && range.end != at => continue,
                    _ => {}
                }
                if slices.len() == 2 {
                    return Ok(Hints::Unknown);
                }
            } else if !cpus.insert((cpu_type, cpu_subtype)) {
                return Ok(Hints::Unknown);
            }
            slices.push((range, arch));
        }
    }
    if let Some(index) = disk
        && !index.valid()?
    {
        return Ok(Hints::Unknown);
    }
    if !names.is_empty() {
        return Ok(enclosing.map_or_else(
            || Hints::Names(names.into_iter().map(str::to_owned).collect()),
            |name| Hints::Single(name.to_owned()),
        ));
    }
    if slices.is_empty() {
        return Ok(Hints::Unknown);
    }
    slices.sort_unstable_by_key(|(range, _)| range.start);
    if slices
        .windows(2)
        .any(|pair| pair[1].0.start < pair[0].0.end)
    {
        return Ok(Hints::Unknown);
    }
    Ok(Hints::Universal(slices))
}

fn elf_arch(header: &[u8]) -> Hints {
    use object::elf::*;
    if header.len() < 16 || header[..4] != ELFMAG {
        return Hints::Unknown;
    }
    let endian = match DataEncoding(header[5]) {
        ELFDATA2LSB => Endianness::Little,
        ELFDATA2MSB => Endianness::Big,
        _ => return Hints::Unknown,
    };
    let (machine, flags) = match FileClass(header[4]) {
        ELFCLASS32 => {
            let Ok(h) = header.read_at::<FileHeader32<Endianness>>(0) else {
                return Hints::Unknown;
            };
            (h.e_machine.get(endian), h.e_flags.get(endian))
        }
        ELFCLASS64 => {
            let Ok(h) = header.read_at::<FileHeader64<Endianness>>(0) else {
                return Hints::Unknown;
            };
            (h.e_machine.get(endian), h.e_flags.get(endian))
        }
        _ => return Hints::Unknown,
    };
    let name = match machine {
        EM_386 => "x86",
        EM_X86_64 => "x86_64",
        EM_ARM => match endian {
            Endianness::Big => "arm32eb",
            Endianness::Little => "arm32",
        },
        EM_AARCH64 => "arm64",
        EM_RISCV => match FileClass(header[4]) {
            ELFCLASS64 => "riscv64",
            _ => "riscv32",
        },
        EM_MIPS => {
            // Inspect ELF e_flags for MIPS R6, microMIPS, and MIPS16 ASEs.
            let raw_flags = flags.0;
            let mips_arch = raw_flags & 0xf000_0000;
            let is_r6 = mips_arch == 0x9000_0000 || mips_arch == 0xa000_0000;
            let is_micromips = raw_flags & 0x0200_0000 != 0;
            let is_mips16 = raw_flags & 0x0400_0000 != 0;
            let is_64 = FileClass(header[4]) == ELFCLASS64;
            match (is_64, endian, is_r6, is_micromips, is_mips16) {
                (true, Endianness::Big, true, _, _) => "mips64r6",
                (true, Endianness::Little, true, _, _) => "mips64r6el",
                (false, Endianness::Big, true, _, _) => "mips32r6",
                (false, Endianness::Little, true, _, _) => "mips32r6el",
                (true, Endianness::Big, false, true, _) => "micromips64",
                (true, Endianness::Little, false, true, _) => "micromips64el",
                (false, Endianness::Big, false, true, _) => "micromips32",
                (false, Endianness::Little, false, true, _) => "micromips32el",
                (true, Endianness::Big, false, false, true) => "mips16-64",
                (true, Endianness::Little, false, false, true) => "mips16-64el",
                (false, Endianness::Big, false, false, true) => "mips16",
                (false, Endianness::Little, false, false, true) => "mips16el",
                (true, Endianness::Big, false, false, false) => "mips64",
                (true, Endianness::Little, false, false, false) => "mips64el",
                (false, Endianness::Big, false, false, false) => "mips32",
                (false, Endianness::Little, false, false, false) => "mips32el",
            }
        }
        EM_PPC => match endian {
            Endianness::Little => "powerpc32le",
            Endianness::Big => "powerpc32",
        },
        EM_PPC64 => match endian {
            Endianness::Little => "powerpc64le",
            Endianness::Big => "powerpc64",
        },
        Machine(164) => "hexagon",
        EM_ARC | EM_ARC_COMPACT | EM_ARC_COMPACT2 | Machine(251) | Machine(252) => {
            if endian == Endianness::Big {
                "arc32be"
            } else {
                "arc32"
            }
        }
        EM_LOONGARCH => match FileClass(header[4]) {
            ELFCLASS64 => "loongarch64",
            _ => "loongarch32",
        },
        EM_TRICORE => "tricore",
        EM_V850 | Machine(0x9080) => {
            let _ = flags;
            "v850"
        }
        EM_S390 => "systemz",
        EM_SPARC | EM_SPARC32PLUS => match endian {
            Endianness::Little => "sparc32le",
            Endianness::Big => "sparc32",
        },
        EM_SPARCV9 => match endian {
            Endianness::Little => "sparc64le",
            Endianness::Big => "sparc64",
        },
        EM_68K => "m68k",
        EM_SH => "superh",
        EM_AVR => "avr",
        EM_BPF => match endian {
            Endianness::Big => "bpfeb",
            Endianness::Little => "bpfel",
        },
        EM_XTENSA => match endian {
            Endianness::Big => "xtensaeb",
            Endianness::Little => "xtensa",
        },
        EM_MSP430 => "msp430",
        Machine(224) => "amdgpu",
        _ => return Hints::Unknown,
    };
    Hints::Single(name.to_owned())
}

fn pe_machine_name(machine: u16) -> Option<&'static str> {
    use object::pe::*;
    Some(match Machine(machine) {
        IMAGE_FILE_MACHINE_I386 => "x86",
        IMAGE_FILE_MACHINE_AMD64 => "x86_64",
        IMAGE_FILE_MACHINE_ARM => "arm32",
        IMAGE_FILE_MACHINE_THUMB | IMAGE_FILE_MACHINE_ARMNT => "thumb",
        IMAGE_FILE_MACHINE_ARM64 | Machine(0xa641) => "arm64",
        IMAGE_FILE_MACHINE_EBC => "ebc",
        IMAGE_FILE_MACHINE_RISCV32 => "riscv32",
        IMAGE_FILE_MACHINE_RISCV64 => "riscv64",
        Machine(0x6232) => "loongarch32",
        Machine(0x6264) => "loongarch64",
        IMAGE_FILE_MACHINE_IA64 => "ia64",
        _ => return None,
    })
}

fn read_byte(input: &mut impl Read) -> io::Result<u8> {
    let mut byte = [0u8; 1];
    input.read_exact(&mut byte)?;
    Ok(byte[0])
}

fn read_leb_u32(input: &mut impl Read) -> io::Result<u32> {
    let mut value = 0u32;
    let mut shift = 0u32;
    for _ in 0..5 {
        let byte = read_byte(input)?;
        value |= u32::from(byte & 0x7f) << shift;
        if byte & 0x80 == 0 {
            return Ok(value);
        }
        shift += 7;
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidData,
        "overflowing LEB128",
    ))
}

fn read_leb_u64(input: &mut impl Read) -> io::Result<u64> {
    let mut value = 0u64;
    let mut shift = 0u32;
    for _ in 0..10 {
        let byte = read_byte(input)?;
        value |= u64::from(byte & 0x7f) << shift;
        if byte & 0x80 == 0 {
            return Ok(value);
        }
        shift += 7;
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidData,
        "overflowing LEB128",
    ))
}

fn skip_sleb_i33(input: &mut impl Read) -> io::Result<()> {
    for _ in 0..5 {
        if read_byte(input)? & 0x80 == 0 {
            return Ok(());
        }
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidData,
        "overflowing SLEB128",
    ))
}

fn skip_wasm_name<R: Read + Seek>(section: &mut io::Take<&mut R>) -> io::Result<bool> {
    let len = read_leb_u32(section)?;
    let len64 = u64::from(len);
    if len64 > section.limit() {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "truncated wasm name",
        ));
    }
    if len64 > 0 {
        section.get_mut().seek_relative(i64::from(len))?;
        section.set_limit(section.limit() - len64);
    }
    Ok(len == 0)
}

fn skip_wasm_valtype_with_first(first: u8, input: &mut impl Read) -> io::Result<()> {
    match first {
        0x63 | 0x64 => skip_sleb_i33(input),
        0x7f | 0x7e | 0x7d | 0x7c | 0x7b | 0x70 | 0x6f | 0x73 | 0x72 | 0x71 | 0x6e | 0x6d
        | 0x6c | 0x6b | 0x6a | 0x69 | 0x68 | 0x67 | 0x66 | 0x65 => Ok(()),
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid wasm valtype",
        )),
    }
}

fn skip_wasm_valtype(input: &mut impl Read) -> io::Result<()> {
    let first = read_byte(input)?;
    skip_wasm_valtype_with_first(first, input)
}

fn wide_wasm_limits(input: &mut impl Read) -> io::Result<bool> {
    let flags = read_byte(input)?;
    let _initial = read_leb_u64(input)?;
    if flags & 0x01 != 0 {
        let _max = read_leb_u64(input)?;
    }
    if flags & 0x08 != 0 {
        let _page_size = read_leb_u32(input)?;
    }
    Ok(flags & 0x04 != 0)
}

fn wide_wasm_table_type(input: &mut impl Read) -> io::Result<bool> {
    skip_wasm_valtype(input)?;
    wide_wasm_limits(input)
}

fn wide_wasm_type_ref(kind: u8, input: &mut impl Read) -> io::Result<bool> {
    match kind {
        0x00 => {
            let _type_index = read_leb_u32(input)?;
            Ok(false)
        }
        0x01 => wide_wasm_table_type(input),
        0x02 => wide_wasm_limits(input),
        0x03 => {
            skip_wasm_valtype(input)?;
            let _mutability = read_byte(input)?;
            Ok(false)
        }
        0x04 => {
            let _attribute = read_byte(input)?;
            let _type_index = read_leb_u32(input)?;
            Ok(false)
        }
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid wasm import kind",
        )),
    }
}

fn wide_wasm_import<R: Read + Seek>(section: &mut io::Take<&mut R>) -> io::Result<bool> {
    skip_wasm_name(section)?;
    let empty = skip_wasm_name(section)?;
    let first = read_byte(section)?;
    if empty && matches!(first, 0x7e | 0x7f) {
        let common = first == 0x7e;
        let common_wide = if common {
            let kind = read_byte(section)?;
            wide_wasm_type_ref(kind, section)?
        } else {
            false
        };
        let count = read_leb_u32(section)?;
        if common_wide && count != 0 {
            return Ok(true);
        }
        for _ in 0..count {
            skip_wasm_name(section)?;
            if !common {
                let kind = read_byte(section)?;
                if wide_wasm_type_ref(kind, section)? {
                    return Ok(true);
                }
            }
        }
        return Ok(false);
    }
    wide_wasm_type_ref(first, section)
}

fn skip_wasm_const_expr(input: &mut impl Read) -> io::Result<()> {
    loop {
        match read_byte(input)? {
            0x0b => return Ok(()),
            0x41 => skip_sleb_i33(input)?,
            0x42 => {
                for _ in 0..10 {
                    if read_byte(input)? & 0x80 == 0 {
                        break;
                    }
                }
            }
            0x43 => {
                let mut f32_bytes = [0u8; 4];
                input.read_exact(&mut f32_bytes)?;
            }
            0x44 => {
                let mut f64_bytes = [0u8; 8];
                input.read_exact(&mut f64_bytes)?;
            }
            0xfd => {
                // v128.const (0xfd, 0x0c, 16-byte lane payload)
                let sub = read_leb_u32(input)?;
                if sub != 0x0c {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "invalid wasm vector constant expression",
                    ));
                }
                let mut v128 = [0u8; 16];
                input.read_exact(&mut v128)?;
            }
            // Extended constant expressions: i32/i64 add/sub/mul
            0x6a..=0x6c | 0x7c..=0x7e => {}
            0xd0 => skip_sleb_i33(input)?,
            0xd1 => {}
            0xd2 | 0x23 => {
                let _ = read_leb_u32(input)?;
            }
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "invalid wasm table initializer",
                ));
            }
        }
    }
}

fn wide_wasm_table(input: &mut impl Read) -> io::Result<bool> {
    let first = read_byte(input)?;
    let initialized = first == 0x40;
    let wide = if initialized {
        if read_byte(input)? != 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid table initializer",
            ));
        }
        wide_wasm_table_type(input)?
    } else {
        skip_wasm_valtype_with_first(first, input)?;
        wide_wasm_limits(input)?
    };
    if wide {
        return Ok(true);
    }
    if initialized {
        skip_wasm_const_expr(input)?;
    }
    Ok(false)
}

fn wide_wasm_declarations(
    input: &mut (impl Read + Seek),
    size: u32,
    id: u8,
) -> io::Result<Option<bool>> {
    let mut section = input.take(u64::from(size));
    let count = read_leb_u32(&mut section)?;
    for _ in 0..count {
        let wide = match id {
            2 => wide_wasm_import(&mut section)?,
            4 => wide_wasm_table(&mut section)?,
            5 => wide_wasm_limits(&mut section)?,
            _ => unreachable!(),
        };
        if wide {
            return Ok(Some(true));
        }
    }
    Ok((section.limit() == 0).then_some(false))
}

fn read_wasm_arch(
    preamble: &[u8; 8],
    input: &mut (impl Read + Seek),
    file_len: Option<u64>,
    distinguish_width: bool,
) -> io::Result<Hints> {
    if &preamble[..4] != b"\0asm" || preamble[4..8] != [1, 0, 0, 0] {
        return Ok(Hints::Unknown);
    }
    if !distinguish_width {
        return Ok(Hints::Single("wasm32".into()));
    }
    // Check memory64/table64 flags in Import (2), Table (4), and Memory (5) sections,
    // stopping as soon as any wide declaration settles wasm64 without reading ahead.
    let mut section = [0u8; 1];
    let mut last_standard = 0u8;
    loop {
        let n = match input.read(&mut section) {
            Ok(n) => n,
            Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
            Err(err) => return Err(err),
        };
        if n == 0 {
            break;
        }
        let id = section[0];
        if id > 13 || (id != 0 && id <= last_standard) {
            return Ok(Hints::Unknown);
        }
        if id >= 6 {
            break;
        }
        if id != 0 {
            last_standard = id;
        }
        let size = read_leb_u32(input)?;
        let at = input.stream_position()?;
        if file_len.is_some_and(|n| at > n || u64::from(size) > n - at) {
            return Ok(Hints::Unknown);
        }
        if matches!(id, 2 | 4 | 5) {
            match wide_wasm_declarations(input, size, id)? {
                Some(true) => return Ok(Hints::Single("wasm64".into())),
                Some(false) => {}
                None => return Ok(Hints::Unknown),
            }
            if id == 5 {
                break;
            }
        } else {
            input.seek_relative(i64::from(size))?;
        }
    }
    Ok(Hints::Single("wasm32".into()))
}

fn possible_magic(prefix: &[u8]) -> bool {
    let signatures: &[&[u8]] = &[
        b"MZ",
        b"VZ",
        b"\x7fELF",
        b"\0asm",
        b"\0\0\xff\xff",
        b"\xfe\xed\xfa\xce",
        b"\xce\xfa\xed\xfe",
        b"\xfe\xed\xfa\xcf",
        b"\xcf\xfa\xed\xfe",
        b"\xca\xfe\xba\xbe",
        b"\xbe\xba\xfe\xca",
        b"\xca\xfe\xba\xbf",
        b"\xbf\xba\xfe\xca",
    ];
    if signatures
        .iter()
        .any(|s| s.starts_with(prefix) || prefix.starts_with(s))
    {
        return true;
    }
    let is_machine = |hi| pe_machine_name(u16::from_le_bytes([prefix[0], hi])).is_some();
    prefix
        .get(1)
        .map_or_else(|| (0..=255).any(is_machine), |&hi| is_machine(hi))
}

pub(crate) fn probe(
    input: &mut (impl Read + Seek),
    size: Option<u64>,
    distinguish_wasm_width: bool,
) -> io::Result<Hints> {
    probe_for_offset(input, size, distinguish_wasm_width, None)
}

pub(crate) fn probe_for_offset(
    input: &mut (impl Read + Seek),
    size: Option<u64>,
    distinguish_wasm_width: bool,
    selected: Option<u64>,
) -> io::Result<Hints> {
    probe_selected(
        input,
        size,
        distinguish_wasm_width,
        selected.map_or(Selection::All, Selection::Offset),
    )
}

pub(crate) fn probe_range(
    input: &mut (impl Read + Seek),
    size: u64,
    range: &Range<u64>,
) -> io::Result<Hints> {
    probe_selected(input, Some(size), true, Selection::Scan(range))
}

/// Best-effort container header probe for a regular file before compiling assembly.
/// Never reads stdin or non-regular files (such as pipes) and never fails early on I/O errors.
pub(crate) fn probe_file_hints(
    path: &Path,
    offset: Option<u64>,
    length: Option<u64>,
) -> Vec<String> {
    if crate::files::stdin_path(path) {
        return Vec::new();
    }
    let Ok(meta) = fs::metadata(path) else {
        return Vec::new();
    };
    if !meta.is_file() {
        return Vec::new();
    }
    let Ok(mut file) = fs::File::open(path) else {
        return Vec::new();
    };
    let size = meta.len();
    let start = offset.unwrap_or(0);
    let end = length.map_or(size, |len| start.saturating_add(len).min(size));
    let range = start.min(size)..end.min(size);
    probe_range(&mut file, size, &range)
        .map(|hints| hints.names(range))
        .unwrap_or_default()
}

/// Best-effort container header probe at an edit offset for a regular file.
/// Returns the candidate architecture names and whether the container is a Universal binary
/// (which requires keeping slice-boundary checks active in `Programs::at_offset`).
pub(crate) fn probe_file_offset_hints(path: &Path, offset: u64) -> (Vec<String>, bool) {
    if crate::files::stdin_path(path) {
        return (Vec::new(), false);
    }
    let Ok(meta) = fs::metadata(path) else {
        return (Vec::new(), false);
    };
    if !meta.is_file() {
        return (Vec::new(), false);
    }
    let Ok(mut file) = fs::File::open(path) else {
        return (Vec::new(), false);
    };
    let size = meta.len();
    match probe_for_offset(&mut file, Some(size), true, Some(offset)) {
        Ok(hints) => {
            let universal = matches!(hints, Hints::Universal(_));
            let names = hints.names(offset..offset.saturating_add(1));
            (names, universal)
        }
        Err(_) => (Vec::new(), false),
    }
}

fn probe_selected(
    input: &mut (impl Read + Seek),
    size: Option<u64>,
    distinguish_wasm_width: bool,
    selected: Selection<'_>,
) -> io::Result<Hints> {
    match read_header(input, size, distinguish_wasm_width, selected) {
        Err(e)
            if matches!(
                e.kind(),
                io::ErrorKind::UnexpectedEof | io::ErrorKind::InvalidData
            ) =>
        {
            Ok(Hints::Unknown)
        }
        result => result,
    }
}

fn read_header(
    input: &mut (impl Read + Seek),
    size: Option<u64>,
    distinguish_wasm_width: bool,
    selected: Selection<'_>,
) -> io::Result<Hints> {
    let mut header = [0u8; 64];
    let mut used = 0;
    while used < 4 {
        let n = match input.read(&mut header[used..4]) {
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            other => other?,
        };
        if n == 0 {
            return Ok(Hints::Unknown);
        }
        used += n;
        if used < 4 && !possible_magic(&header[..used]) {
            return Ok(Hints::Unknown);
        }
    }
    let magic: [u8; 4] = header[..4].try_into().unwrap();
    if &magic == b"\x7fELF" {
        input.read_exact(&mut header[4..5])?;
        let len = match object::elf::FileClass(header[4]) {
            object::elf::ELFCLASS32 => size_of::<object::elf::FileHeader32<Endianness>>(),
            object::elf::ELFCLASS64 => size_of::<object::elf::FileHeader64<Endianness>>(),
            _ => return Ok(Hints::Unknown),
        };
        input.read_exact(&mut header[5..len])?;
        return Ok(elf_arch(&header[..len]));
    }
    if matches!(
        u32::from_be_bytes(magic),
        0xfeed_face | 0xcefa_edfe | 0xfeed_facf | 0xcffa_edfe
    ) {
        let (endian, is_64) = match u32::from_be_bytes(magic) {
            0xfeed_face => (Endianness::Big, false),
            0xcefa_edfe => (Endianness::Little, false),
            0xfeed_facf => (Endianness::Big, true),
            0xcffa_edfe => (Endianness::Little, true),
            _ => unreachable!(),
        };
        let len = if is_64 { 32 } else { 28 };
        input.read_exact(&mut header[4..len])?;
        let cputype = if endian == Endianness::Little {
            u32::from_le_bytes(header[4..8].try_into().unwrap())
        } else {
            u32::from_be_bytes(header[4..8].try_into().unwrap())
        };
        let cpusubtype = if endian == Endianness::Little {
            u32::from_le_bytes(header[8..12].try_into().unwrap())
        } else {
            u32::from_be_bytes(header[8..12].try_into().unwrap())
        };
        let name = mach_arch(cputype, cpusubtype);
        return Ok(if name == "unknown" {
            Hints::Unknown
        } else {
            Hints::Single(name.to_owned())
        });
    }
    if matches!(
        u32::from_be_bytes(magic),
        0xcafe_babe | 0xbeba_feca | 0xcafe_babf | 0xbfba_feca
    ) {
        input.read_exact(&mut header[4..8])?;
        return fat(input, &header[..8].try_into().unwrap(), size, selected);
    }
    if &magic == b"\0asm" {
        input.read_exact(&mut header[4..8])?;
        return read_wasm_arch(
            &header[..8].try_into().unwrap(),
            input,
            size,
            distinguish_wasm_width,
        );
    }
    if magic.starts_with(b"MZ") {
        input.read_exact(&mut header[4..])?;
        let offset = u32::from_le_bytes(header[60..64].try_into().unwrap());
        let mut signature = [0u8; 24];
        let offset = u64::from(offset);
        let overlap = (64u64.saturating_sub(offset)).min(signature.len() as u64) as usize;
        if overlap > 0 {
            signature[..overlap]
                .copy_from_slice(&header[offset as usize..offset as usize + overlap]);
        } else if offset > 64 {
            input.seek(SeekFrom::Start(offset))?;
        }
        input.read_exact(&mut signature[overlap..])?;
        if &signature[..4] != b"PE\0\0" {
            return Ok(Hints::Unknown);
        }
        let machine = u16::from_le_bytes(signature[4..6].try_into().unwrap());
        return Ok(pe_machine_name(machine).map_or(Hints::Unknown, |n| Hints::Single(n.to_owned())));
    }
    if magic.starts_with(b"VZ") {
        input.read_exact(&mut header[4..40])?;
        let num_sections = header[4];
        let stripped_size = u16::from_le_bytes([header[6], header[7]]);
        if num_sections == 0 || stripped_size < 40 {
            return Ok(Hints::Unknown);
        }
        let machine = u16::from_le_bytes(header[2..4].try_into().unwrap());
        return Ok(pe_machine_name(machine).map_or(Hints::Unknown, |n| Hints::Single(n.to_owned())));
    }
    const BIGOBJ_CLASS_ID: [u8; 16] = [
        0xc7, 0xa1, 0xba, 0xd1, 0xee, 0xba, 0xa9, 0x4b, 0xaf, 0x20, 0xfa, 0xf6, 0x6a, 0xa4, 0xdc,
        0xb8,
    ];
    if magic == [0, 0, 0xff, 0xff] {
        input.read_exact(&mut header[4..56])?;
        let version = u16::from_le_bytes(header[4..6].try_into().unwrap());
        if version < 2 || header[12..28] != BIGOBJ_CLASS_ID {
            return Ok(Hints::Unknown);
        }
        let machine = u16::from_le_bytes(header[6..8].try_into().unwrap());
        return Ok(pe_machine_name(machine).map_or(Hints::Unknown, |n| Hints::Single(n.to_owned())));
    }
    if pe_machine_name(u16::from_le_bytes([magic[0], magic[1]])).is_some() {
        input.read_exact(&mut header[4..20])?;
        let machine = u16::from_le_bytes([magic[0], magic[1]]);
        let num_sections = u16::from_le_bytes([header[2], header[3]]);
        let ptr_to_symtab = u32::from_le_bytes(header[8..12].try_into().unwrap());
        let num_symbols = u32::from_le_bytes(header[12..16].try_into().unwrap());
        let opt_hdr_size = u16::from_le_bytes(header[16..18].try_into().unwrap());
        if num_sections == 0
            || num_sections > 4096
            || opt_hdr_size > 4096
            || (opt_hdr_size != 0 && opt_hdr_size < 28)
            || (ptr_to_symtab != 0 && ptr_to_symtab < 20)
        {
            return Ok(Hints::Unknown);
        }
        let min_size = 20u64
            .saturating_add(u64::from(opt_hdr_size))
            .saturating_add(u64::from(num_sections) * 40);
        if let Some(total) = size {
            if min_size > total {
                return Ok(Hints::Unknown);
            }
            if ptr_to_symtab != 0 {
                let sym_end = u64::from(ptr_to_symtab).checked_add(u64::from(num_symbols) * 18);
                if sym_end.is_none_or(|end| end > total) {
                    return Ok(Hints::Unknown);
                }
            }
        }
        return Ok(pe_machine_name(machine).map_or(Hints::Unknown, |n| Hints::Single(n.to_owned())));
    }
    Ok(Hints::Unknown)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn probes_elf_headers_without_rest_of_image() {
        let mut elf64 = vec![0u8; 64];
        elf64[..4].copy_from_slice(b"\x7fELF");
        elf64[4] = object::elf::ELFCLASS64.0;
        elf64[5] = object::elf::ELFDATA2LSB.0;
        elf64[18..20].copy_from_slice(&object::elf::EM_X86_64.0.to_le_bytes());

        let hints = probe(&mut Cursor::new(&elf64), Some(elf64.len() as u64), true).unwrap();
        assert_eq!(hints.names(0..0), vec!["x86_64"]);

        let truncated = probe(&mut Cursor::new(&elf64[..32]), Some(32), true).unwrap();
        assert!(truncated.names(0..0).is_empty());
    }

    #[test]
    fn probes_pe_headers_without_rest_of_image() {
        let mut pe = vec![0u8; 128];
        pe[..2].copy_from_slice(b"MZ");
        pe[60..64].copy_from_slice(&64u32.to_le_bytes());
        pe[64..68].copy_from_slice(b"PE\0\0");
        pe[68..70].copy_from_slice(&object::pe::IMAGE_FILE_MACHINE_AMD64.0.to_le_bytes());

        let hints = probe(&mut Cursor::new(&pe), Some(pe.len() as u64), true).unwrap();
        assert_eq!(hints.names(0..0), vec!["x86_64"]);

        let truncated = probe(&mut Cursor::new(&pe[..80]), Some(80), true).unwrap();
        assert!(truncated.names(0..0).is_empty());
    }

    #[test]
    fn probes_macho_and_fat_headers() {
        let mut macho = vec![0u8; 32];
        macho[..4].copy_from_slice(&0xcffa_edfe_u32.to_be_bytes());
        macho[4..8].copy_from_slice(&object::macho::CPU_TYPE_ARM64.0.to_le_bytes());
        macho[8..12].copy_from_slice(&0u32.to_le_bytes());

        let hints = probe(&mut Cursor::new(&macho), Some(macho.len() as u64), true).unwrap();
        assert_eq!(hints.names(0..0), vec!["arm64"]);

        // Universal FAT header with 2 slices (x86_64 @ 4096..8192, arm64 @ 8192..12288)
        let mut fat = vec![0u8; 8 + 40];
        fat[..4].copy_from_slice(&0xcafe_babe_u32.to_be_bytes());
        fat[4..8].copy_from_slice(&2u32.to_be_bytes());
        fat[8..12].copy_from_slice(&object::macho::CPU_TYPE_X86_64.0.to_be_bytes());
        fat[16..20].copy_from_slice(&4096u32.to_be_bytes());
        fat[20..24].copy_from_slice(&4096u32.to_be_bytes());
        fat[28..32].copy_from_slice(&object::macho::CPU_TYPE_ARM64.0.to_be_bytes());
        fat[36..40].copy_from_slice(&8192u32.to_be_bytes());
        fat[40..44].copy_from_slice(&4096u32.to_be_bytes());

        let hints = probe(&mut Cursor::new(&fat), Some(16384), true).unwrap();
        assert_eq!(hints.names(0..0), vec!["arm64", "x86_64"]);
        assert_eq!(hints.names(8192..8200), vec!["arm64"]);

        let truncated = probe(&mut Cursor::new(&fat[..20]), Some(20), true).unwrap();
        assert!(truncated.names(0..0).is_empty());
    }

    #[test]
    fn probes_wasm_32_and_64_headers() {
        let wasm32 = b"\0asm\x01\0\0\0\x05\x03\x01\x00\x01";
        let hints32 = probe(&mut Cursor::new(wasm32), Some(wasm32.len() as u64), true).unwrap();
        assert_eq!(hints32.names(0..0), vec!["wasm32"]);

        let wasm64 = b"\0asm\x01\0\0\0\x05\x03\x01\x04\x01";
        let hints64 = probe(&mut Cursor::new(wasm64), Some(wasm64.len() as u64), true).unwrap();
        assert_eq!(hints64.names(0..0), vec!["wasm64"]);
    }

    #[test]
    fn probes_coff_and_elf_mips_subtypes_without_false_positives() {
        // ASCII text starting with `2P` (0x5032 = RISCV32) or `dP` (0x5064 = RISCV64) is NOT COFF.
        for text in [
            b"2P hello world plain text payload!".as_slice(),
            b"dP another plain ASCII text payload!".as_slice(),
        ] {
            let hints = probe(&mut Cursor::new(text), Some(text.len() as u64), true).unwrap();
            assert!(
                hints.names(0..0).is_empty(),
                "false positive on ASCII text: {:?}",
                hints.names(0..0)
            );
        }

        // Valid minimal COFF object (20-byte header + 1 * 40-byte section header = 60 bytes).
        let mut coff = vec![0u8; 64];
        coff[0..2].copy_from_slice(&object::pe::IMAGE_FILE_MACHINE_AMD64.0.to_le_bytes());
        coff[2..4].copy_from_slice(&1u16.to_le_bytes()); // NumberOfSections = 1
        let hints = probe(&mut Cursor::new(&coff), Some(coff.len() as u64), true).unwrap();
        assert_eq!(hints.names(0..0), vec!["x86_64"]);

        // ELF32 MIPS e_flags subtypes: R6, microMIPS, MIPS16.
        for (flags, expected) in [
            (0x9000_0000u32, "mips32r6el"),
            (0x0200_0000u32, "micromips32el"),
            (0x0400_0000u32, "mips16el"),
        ] {
            let mut elf = vec![0u8; 52];
            elf[..4].copy_from_slice(b"\x7fELF");
            elf[4] = object::elf::ELFCLASS32.0;
            elf[5] = object::elf::ELFDATA2LSB.0;
            elf[18..20].copy_from_slice(&object::elf::EM_MIPS.0.to_le_bytes());
            elf[36..40].copy_from_slice(&flags.to_le_bytes());
            let hints = probe(&mut Cursor::new(&elf), Some(elf.len() as u64), true).unwrap();
            assert_eq!(hints.names(0..0), vec![expected]);
        }

        // Universal Mach-O containing an unknown slice alongside a valid ARM64 slice.
        let mut fat = vec![0u8; 8 + 40];
        fat[..4].copy_from_slice(&0xcafe_babe_u32.to_be_bytes());
        fat[4..8].copy_from_slice(&2u32.to_be_bytes());
        fat[8..12].copy_from_slice(&0x0000_0099_u32.to_be_bytes()); // unknown cpu
        fat[16..20].copy_from_slice(&4096u32.to_be_bytes());
        fat[20..24].copy_from_slice(&4096u32.to_be_bytes());
        fat[28..32].copy_from_slice(&object::macho::CPU_TYPE_ARM64.0.to_be_bytes());
        fat[36..40].copy_from_slice(&8192u32.to_be_bytes());
        fat[40..44].copy_from_slice(&4096u32.to_be_bytes());
        let hints = probe(&mut Cursor::new(&fat), Some(16384), true).unwrap();
        assert_eq!(hints.names(8192..8200), vec!["arm64"]);
    }
}
