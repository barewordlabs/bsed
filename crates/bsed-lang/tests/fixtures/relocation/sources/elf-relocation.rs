//! ELF-owned relocation and dynamic-linkage policy.

use serde::{Deserialize, Serialize};

use crate::{ElfClass, ElfType, Endian, Error, ErrorCode, Result};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RelocationKind {
    DataAbs32Le,
    DataAbs64Le,
    DataAbs32Be,
    DataAbs64Be,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum PointerTarget {
    Address { address: u64 },
    Import { name: String },
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PointerEncoding {
    ElfRelative,
    ElfAbsolute,
    ElfBind,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct LogicPointer {
    pub address: u64,
    pub width: u8,
    pub encoding: PointerEncoding,
    pub target: PointerTarget,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct LogicPointers {
    pub pointers: Vec<LogicPointer>,
    pub truncated: bool,
    pub limitations: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum LogicPltSymbols {
    Available {
        symbols: Vec<(String, u64)>,
        truncated: bool,
    },
    Unsupported {
        detail: String,
    },
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ObjectRelocationRecord {
    pub section: String,
    pub section_offset: u64,
    pub field_offset: u64,
    pub symbol: String,
    pub symbol_index: u64,
    pub relocation_type: u64,
    pub relocation_type_name: String,
    pub explicit_addend: Option<i64>,
}

#[derive(Clone, Debug)]
struct SectionHeader {
    name: String,
    section_type: u32,
    flags: u64,
    address: u64,
    offset: u64,
    size: u64,
    link: u32,
    entry_size: u64,
}

#[derive(Clone, Debug)]
struct TableSymbol {
    index: u64,
    name: String,
    section_index: u16,
    value: u64,
}

#[derive(Clone, Copy, Debug)]
struct RelocationEntry {
    place: u64,
    symbol_index: u64,
    relocation_type: u64,
    addend: Option<i64>,
}

#[derive(Clone, Debug)]
pub struct RelocationImage {
    pub file_type: ElfType,
    pub class: ElfClass,
    pub endian: Endian,
    pub machine: u16,
    sections: Vec<SectionHeader>,
}

const SHT_SYMTAB: u32 = 2;
const SHT_STRTAB: u32 = 3;
const SHT_RELA: u32 = 4;
const SHT_NOBITS: u32 = 8;
const SHT_REL: u32 = 9;
const SHT_DYNSYM: u32 = 11;

const R_X86_64_64: u64 = 1;
const R_X86_64_GLOB_DAT: u64 = 6;
const R_X86_64_JUMP_SLOT: u64 = 7;
const R_X86_64_RELATIVE: u64 = 8;
const R_X86_64_32: u64 = 10;
const R_AARCH64_ABS64: u64 = 257;
const R_AARCH64_ABS32: u64 = 258;
const R_AARCH64_GLOB_DAT: u64 = 1025;
const R_AARCH64_JUMP_SLOT: u64 = 1026;
const R_AARCH64_RELATIVE: u64 = 1027;

const X86_64_PLT_HEADER: u64 = 16;
const AARCH64_PLT_HEADER: u64 = 32;
const PLT_ENTRY: u64 = 16;

impl RelocationImage {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        let raw = crate::inspect::RawHeader::parse(bytes)?;
        let class = raw.class;
        let endian = raw.endian;
        let (shoff, shentsize, mut shnum, mut shstrndx) = match class {
            ElfClass::Elf64 => (
                read_u64(bytes, 40, endian)?,
                read_u16(bytes, 58, endian)?,
                read_u16(bytes, 60, endian)? as u64,
                read_u16(bytes, 62, endian)? as u64,
            ),
            ElfClass::Elf32 => (
                read_u32(bytes, 32, endian)? as u64,
                read_u16(bytes, 46, endian)?,
                read_u16(bytes, 48, endian)? as u64,
                read_u16(bytes, 50, endian)? as u64,
            ),
        };
        let width = match class {
            ElfClass::Elf64 => 64_u64,
            ElfClass::Elf32 => 40,
        };
        if shentsize as u64 != width || shoff == 0 {
            return Err(Error::malformed(
                "ELF relocation view requires a valid section table",
            ));
        }
        if shnum == 0 || shstrndx == 0xffff {
            let zero = usize::try_from(shoff)
                .map_err(|_| Error::malformed("section table exceeds host"))?;
            if shnum == 0 {
                shnum = match class {
                    ElfClass::Elf64 => read_u64(bytes, zero + 32, endian)?,
                    ElfClass::Elf32 => read_u32(bytes, zero + 20, endian)? as u64,
                };
            }
            if shstrndx == 0xffff {
                shstrndx = match class {
                    ElfClass::Elf64 => read_u32(bytes, zero + 40, endian)? as u64,
                    ElfClass::Elf32 => read_u32(bytes, zero + 24, endian)? as u64,
                };
            }
        }
        if shnum == 0 || shnum > 1_000_000 {
            return Err(Error::new(
                ErrorCode::BudgetExhausted,
                format!("invalid or excessive section count {shnum}"),
            ));
        }
        let table =
            usize::try_from(shoff).map_err(|_| Error::malformed("section table exceeds host"))?;
        require_table(bytes, table, shnum as usize, width as usize)?;
        let mut raw_sections = Vec::with_capacity(shnum as usize);
        for index in 0..shnum as usize {
            let at = table + index * width as usize;
            let values = match class {
                ElfClass::Elf64 => (
                    read_u32(bytes, at, endian)?,
                    read_u32(bytes, at + 4, endian)?,
                    read_u64(bytes, at + 8, endian)?,
                    read_u64(bytes, at + 16, endian)?,
                    read_u64(bytes, at + 24, endian)?,
                    read_u64(bytes, at + 32, endian)?,
                    read_u32(bytes, at + 40, endian)?,
                    read_u64(bytes, at + 48, endian)?,
                    read_u64(bytes, at + 56, endian)?,
                ),
                ElfClass::Elf32 => (
                    read_u32(bytes, at, endian)?,
                    read_u32(bytes, at + 4, endian)?,
                    read_u32(bytes, at + 8, endian)? as u64,
                    read_u32(bytes, at + 12, endian)? as u64,
                    read_u32(bytes, at + 16, endian)? as u64,
                    read_u32(bytes, at + 20, endian)? as u64,
                    read_u32(bytes, at + 24, endian)?,
                    read_u32(bytes, at + 32, endian)? as u64,
                    read_u32(bytes, at + 36, endian)? as u64,
                ),
            };
            if values.1 != SHT_NOBITS {
                require_u64(bytes, values.4, values.5)?;
            }
            raw_sections.push(values);
        }
        let names_header = raw_sections
            .get(shstrndx as usize)
            .ok_or_else(|| Error::malformed("section-name table index is invalid"))?;
        if names_header.1 != SHT_STRTAB {
            return Err(Error::malformed("section-name table is not a string table"));
        }
        let names = slice_u64(bytes, names_header.4, names_header.5)?;
        let sections = raw_sections
            .into_iter()
            .map(|entry| {
                Ok(SectionHeader {
                    name: c_string(names, entry.0 as usize)?,
                    section_type: entry.1,
                    flags: entry.2,
                    address: entry.3,
                    offset: entry.4,
                    size: entry.5,
                    link: entry.6,
                    entry_size: entry.8,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(Self {
            file_type: raw.file_type,
            class,
            endian,
            machine: raw.machine,
            sections,
        })
    }

    pub fn query_plt_symbols(&self, bytes: &[u8], scan_limit: u64) -> Result<LogicPltSymbols> {
        if scan_limit == 0 {
            return Ok(LogicPltSymbols::Available {
                symbols: Vec::new(),
                truncated: self.sections.iter().any(|section| {
                    matches!(section.name.as_str(), ".rela.plt" | ".rel.plt") && section.size > 0
                }),
            });
        }
        if !matches!(self.file_type, ElfType::Executable | ElfType::SharedObject) {
            return Ok(LogicPltSymbols::Available {
                symbols: Vec::new(),
                truncated: false,
            });
        }
        if !matches!(self.machine, 62 | 183) {
            return Ok(LogicPltSymbols::Unsupported {
                detail: format!(
                    "ELF machine {} has no admitted PLT import-binding profile",
                    self.machine
                ),
            });
        }
        let has_plt = self.section(".plt").is_some();
        let has_relocations = self
            .section(".rela.plt")
            .or_else(|| self.section(".rel.plt"))
            .is_some();
        if !has_plt && !has_relocations {
            return Ok(LogicPltSymbols::Available {
                symbols: Vec::new(),
                truncated: false,
            });
        }
        if has_plt != has_relocations {
            return Err(Error::malformed(
                "PLT code and relocation tables must either both be present or both be absent",
            ));
        }
        let symbols = self.plt_symbols(bytes)?;
        let retained = symbols.len().min(scan_limit as usize);
        Ok(LogicPltSymbols::Available {
            truncated: retained < symbols.len(),
            symbols: symbols.into_iter().take(retained).collect(),
        })
    }

    pub fn logic_pointers(&self, bytes: &[u8], limit: u64) -> Result<LogicPointers> {
        if self.file_type == ElfType::Relocatable || self.class != ElfClass::Elf64 {
            return Ok(LogicPointers {
                pointers: Vec::new(),
                truncated: false,
                limitations: Vec::new(),
            });
        }
        let (relative, absolute, glob_dat, jump_slot) = match self.machine {
            62 => (
                R_X86_64_RELATIVE,
                R_X86_64_64,
                R_X86_64_GLOB_DAT,
                R_X86_64_JUMP_SLOT,
            ),
            183 => (
                R_AARCH64_RELATIVE,
                R_AARCH64_ABS64,
                R_AARCH64_GLOB_DAT,
                R_AARCH64_JUMP_SLOT,
            ),
            other => {
                return Ok(LogicPointers {
                    pointers: Vec::new(),
                    truncated: false,
                    limitations: vec![format!(
                        "ELF machine {other} has no admitted pointer relocation vocabulary"
                    )],
                });
            }
        };
        let limit = usize::try_from(limit).unwrap_or(usize::MAX);
        let mut pointers = Vec::new();
        let mut truncated = false;
        for table in self
            .sections
            .iter()
            .filter(|section| matches!(section.section_type, SHT_RELA | SHT_REL))
        {
            let symbols = self
                .sections
                .get(table.link as usize)
                .filter(|section| matches!(section.section_type, SHT_SYMTAB | SHT_DYNSYM))
                .map(|section| self.symbols(bytes, section))
                .transpose()?
                .unwrap_or_default();
            for relocation in self.relocations(bytes, table)? {
                let (encoding, target) = if relocation.relocation_type == relative {
                    let Some(addend) = relocation
                        .addend
                        .or(self.implicit_pointer_addend(bytes, relocation.place)?)
                    else {
                        continue;
                    };
                    let Some(address) = add_signed(0, addend) else {
                        continue;
                    };
                    (
                        PointerEncoding::ElfRelative,
                        PointerTarget::Address { address },
                    )
                } else if relocation.relocation_type == absolute {
                    let Some(symbol) = symbols.iter().find(|symbol| {
                        symbol.index == relocation.symbol_index && symbol.section_index != 0
                    }) else {
                        continue;
                    };
                    let Some(addend) = relocation
                        .addend
                        .or(self.implicit_pointer_addend(bytes, relocation.place)?)
                    else {
                        continue;
                    };
                    let Some(address) = add_signed(symbol.value, addend) else {
                        continue;
                    };
                    (
                        PointerEncoding::ElfAbsolute,
                        PointerTarget::Address { address },
                    )
                } else if relocation.relocation_type == glob_dat
                    || relocation.relocation_type == jump_slot
                {
                    let Some(symbol) = symbols.iter().find(|symbol| {
                        symbol.index == relocation.symbol_index && !symbol.name.is_empty()
                    }) else {
                        continue;
                    };
                    (
                        PointerEncoding::ElfBind,
                        PointerTarget::Import {
                            name: symbol.name.clone(),
                        },
                    )
                } else {
                    continue;
                };
                if pointers.len() == limit {
                    truncated = true;
                } else {
                    pointers.push(LogicPointer {
                        address: relocation.place,
                        width: 8,
                        encoding,
                        target,
                    });
                }
            }
        }
        Ok(LogicPointers {
            pointers,
            truncated,
            limitations: Vec::new(),
        })
    }

    pub fn resolve_got(&self, bytes: &[u8], symbol: &str) -> Result<u64> {
        let relocation = match self.machine {
            62 => R_X86_64_GLOB_DAT,
            183 => R_AARCH64_GLOB_DAT,
            _ => return Err(Error::unsupported("ELF GOT machine is unsupported")),
        };
        unique_address(
            self.linkage_slots(bytes, relocation, symbol)?,
            "GOT",
            symbol,
        )
    }

    pub fn resolve_plt(&self, bytes: &[u8], symbol: &str) -> Result<u64> {
        let matches = self
            .plt_symbols(bytes)?
            .into_iter()
            .filter_map(|(name, address)| (name == symbol).then_some(address))
            .collect::<Vec<_>>();
        unique_address(matches, "PLT", symbol)
    }

    pub fn resolve_object(
        &self,
        bytes: &[u8],
        symbol: &str,
        kind: RelocationKind,
        field_offset: u64,
        addend: i64,
    ) -> Result<ObjectRelocationRecord> {
        if self.file_type != ElfType::Relocatable {
            return Err(Error::unsupported("object relocation requires ET_REL"));
        }
        let (relocation_type, relocation_type_name) = match (self.machine, kind) {
            (62, RelocationKind::DataAbs64Le) => (R_X86_64_64, "R_X86_64_64"),
            (62, RelocationKind::DataAbs32Le) => (R_X86_64_32, "R_X86_64_32"),
            (183, RelocationKind::DataAbs64Le | RelocationKind::DataAbs64Be) => {
                (R_AARCH64_ABS64, "R_AARCH64_ABS64")
            }
            (183, RelocationKind::DataAbs32Le | RelocationKind::DataAbs32Be) => {
                (R_AARCH64_ABS32, "R_AARCH64_ABS32")
            }
            _ => {
                return Err(Error::unsupported(
                    "ELF object relocation kind is not admitted for the selected machine",
                ));
            }
        };
        let section = self
            .sections
            .iter()
            .find(|section| {
                section.section_type != SHT_NOBITS
                    && section.offset <= field_offset
                    && field_offset < section.offset.saturating_add(section.size)
            })
            .ok_or_else(|| {
                Error::malformed("object relocation field is outside every admitted section")
            })?;
        if section.flags & 2 == 0 {
            return Err(Error::malformed(
                "ELF object relocation requires an allocated target section",
            ));
        }
        let table = self
            .sections
            .iter()
            .find(|section| section.section_type == SHT_SYMTAB)
            .ok_or_else(|| Error::malformed("object has no symbol table"))?;
        let matches = self
            .symbols(bytes, table)?
            .into_iter()
            .filter(|candidate| candidate.index != 0 && candidate.name == symbol)
            .collect::<Vec<_>>();
        if matches.is_empty() {
            return Err(Error::new(
                ErrorCode::Malformed,
                format!("ELF object symbol `{symbol}` was not found"),
            ));
        }
        if matches.len() != 1 {
            return Err(Error::new(
                ErrorCode::Ambiguous,
                format!("ELF object symbol `{symbol}` is ambiguous"),
            ));
        }
        let resolved = &matches[0];
        if (0xff00..=0xffff).contains(&resolved.section_index) {
            return Err(Error::unsupported(
                "special symbol section index is unsupported",
            ));
        }
        Ok(ObjectRelocationRecord {
            section: section.name.clone(),
            section_offset: field_offset - section.offset,
            field_offset,
            symbol: symbol.into(),
            symbol_index: resolved.index,
            relocation_type,
            relocation_type_name: relocation_type_name.into(),
            explicit_addend: Some(addend),
        })
    }

    fn section(&self, name: &str) -> Option<&SectionHeader> {
        self.sections.iter().find(|section| section.name == name)
    }

    fn symbols(&self, bytes: &[u8], table: &SectionHeader) -> Result<Vec<TableSymbol>> {
        if !matches!(table.section_type, SHT_SYMTAB | SHT_DYNSYM) {
            return Err(Error::malformed("relocation link is not a symbol table"));
        }
        let width = if self.class == ElfClass::Elf64 {
            24
        } else {
            16
        };
        if table.entry_size != width || !table.size.is_multiple_of(width) {
            return Err(Error::malformed("invalid symbol-table entry size"));
        }
        let strings_header = self
            .sections
            .get(table.link as usize)
            .ok_or_else(|| Error::malformed("symbol string table is absent"))?;
        if strings_header.section_type != SHT_STRTAB {
            return Err(Error::malformed("symbol link is not a string table"));
        }
        let strings = slice_u64(bytes, strings_header.offset, strings_header.size)?;
        let count = table.size / width;
        if count > 10_000_000 {
            return Err(Error::new(
                ErrorCode::BudgetExhausted,
                "symbol limit exceeded",
            ));
        }
        let start = table.offset as usize;
        (0..count)
            .map(|index| {
                let at = start + (index * width) as usize;
                let name = read_u32(bytes, at, self.endian)? as usize;
                let (section_index, value) = match self.class {
                    ElfClass::Elf64 => (
                        read_u16(bytes, at + 6, self.endian)?,
                        read_u64(bytes, at + 8, self.endian)?,
                    ),
                    ElfClass::Elf32 => (
                        read_u16(bytes, at + 14, self.endian)?,
                        read_u32(bytes, at + 4, self.endian)? as u64,
                    ),
                };
                Ok(TableSymbol {
                    index,
                    name: c_string(strings, name)?,
                    section_index,
                    value,
                })
            })
            .collect()
    }

    fn relocations(&self, bytes: &[u8], table: &SectionHeader) -> Result<Vec<RelocationEntry>> {
        let explicit = match table.section_type {
            SHT_RELA => true,
            SHT_REL => false,
            _ => return Err(Error::malformed("invalid relocation section type")),
        };
        let width = match (self.class, explicit) {
            (ElfClass::Elf64, true) => 24,
            (ElfClass::Elf64, false) => 16,
            (ElfClass::Elf32, true) => 12,
            (ElfClass::Elf32, false) => 8,
        };
        if table.entry_size != width || !table.size.is_multiple_of(width) {
            return Err(Error::malformed("invalid relocation entry size"));
        }
        let count = table.size / width;
        if count > 100_000_000 {
            return Err(Error::new(
                ErrorCode::BudgetExhausted,
                "relocation limit exceeded",
            ));
        }
        let start = table.offset as usize;
        (0..count)
            .map(|index| {
                let at = start + (index * width) as usize;
                let (place, info) = match self.class {
                    ElfClass::Elf64 => (
                        read_u64(bytes, at, self.endian)?,
                        read_u64(bytes, at + 8, self.endian)?,
                    ),
                    ElfClass::Elf32 => (
                        read_u32(bytes, at, self.endian)? as u64,
                        read_u32(bytes, at + 4, self.endian)? as u64,
                    ),
                };
                let (symbol_index, relocation_type) = match self.class {
                    ElfClass::Elf64 => (info >> 32, info & 0xffff_ffff),
                    ElfClass::Elf32 => (info >> 8, info & 0xff),
                };
                let addend = if explicit {
                    Some(match self.class {
                        ElfClass::Elf64 => read_u64(bytes, at + 16, self.endian)? as i64,
                        ElfClass::Elf32 => read_u32(bytes, at + 8, self.endian)? as i32 as i64,
                    })
                } else {
                    None
                };
                Ok(RelocationEntry {
                    place,
                    symbol_index,
                    relocation_type,
                    addend,
                })
            })
            .collect()
    }

    fn implicit_pointer_addend(&self, bytes: &[u8], address: u64) -> Result<Option<i64>> {
        let Some(file) = self.sections.iter().find_map(|section| {
            let relative = address.checked_sub(section.address)?;
            (relative.checked_add(8)? <= section.size).then_some(section.offset + relative)
        }) else {
            return Ok(None);
        };
        Ok(Some(read_u64(bytes, file as usize, self.endian)? as i64))
    }

    fn plt_symbols(&self, bytes: &[u8]) -> Result<Vec<(String, u64)>> {
        let plt = self
            .section(".plt")
            .ok_or_else(|| Error::malformed("PLT section is absent"))?;
        let (relocation_type, header) = match self.machine {
            62 => (R_X86_64_JUMP_SLOT, X86_64_PLT_HEADER),
            183 => (R_AARCH64_JUMP_SLOT, AARCH64_PLT_HEADER),
            _ => return Err(Error::unsupported("PLT machine is unsupported")),
        };
        let ordered = self.jump_slot_order(bytes, relocation_type)?;
        let required = header
            .checked_add(ordered.len() as u64 * PLT_ENTRY)
            .ok_or_else(|| Error::malformed("PLT size overflows"))?;
        if required != plt.size {
            return Err(Error::malformed(format!(
                "ELF `.plt` size {} does not match {} admitted entries",
                plt.size,
                ordered.len()
            )));
        }
        ordered
            .into_iter()
            .enumerate()
            .map(|(index, name)| {
                let address = plt
                    .address
                    .checked_add(header + index as u64 * PLT_ENTRY)
                    .ok_or_else(|| Error::malformed("PLT address overflows"))?;
                Ok((name, address))
            })
            .collect()
    }

    fn linkage_slots(&self, bytes: &[u8], kind: u64, symbol: &str) -> Result<Vec<u64>> {
        let mut matches = Vec::new();
        for table in self
            .sections
            .iter()
            .filter(|section| matches!(section.section_type, SHT_RELA | SHT_REL))
        {
            let Some(symbol_table) = self.sections.get(table.link as usize) else {
                return Err(Error::malformed("relocation symbol table is absent"));
            };
            if symbol_table.section_type != SHT_DYNSYM {
                continue;
            }
            let symbols = self.symbols(bytes, symbol_table)?;
            for relocation in self.relocations(bytes, table)? {
                if relocation.relocation_type != kind {
                    continue;
                }
                let named = symbols
                    .iter()
                    .find(|candidate| candidate.index == relocation.symbol_index)
                    .ok_or_else(|| Error::malformed("relocation names an absent symbol"))?;
                if named.name == symbol {
                    matches.push(relocation.place);
                }
            }
        }
        Ok(matches)
    }

    fn jump_slot_order(&self, bytes: &[u8], kind: u64) -> Result<Vec<String>> {
        let table = self
            .section(".rela.plt")
            .or_else(|| self.section(".rel.plt"))
            .ok_or_else(|| Error::malformed("PLT relocation table is absent"))?;
        let symbol_table = self
            .sections
            .get(table.link as usize)
            .ok_or_else(|| Error::malformed("PLT symbol table is absent"))?;
        if symbol_table.section_type != SHT_DYNSYM {
            return Err(Error::malformed("PLT does not link a dynamic symbol table"));
        }
        let symbols = self.symbols(bytes, symbol_table)?;
        self.relocations(bytes, table)?
            .into_iter()
            .map(|relocation| {
                if relocation.relocation_type != kind {
                    return Err(Error::malformed(
                        "PLT table contains a non jump-slot relocation",
                    ));
                }
                symbols
                    .iter()
                    .find(|symbol| symbol.index == relocation.symbol_index)
                    .map(|symbol| symbol.name.clone())
                    .ok_or_else(|| Error::malformed("PLT relocation names an absent symbol"))
            })
            .collect()
    }
}

fn unique_address(mut matches: Vec<u64>, kind: &str, symbol: &str) -> Result<u64> {
    match matches.len() {
        1 => Ok(matches.remove(0)),
        0 => Err(Error::malformed(format!(
            "ELF {kind} entry for `{symbol}` was not found"
        ))),
        _ => Err(Error::new(
            ErrorCode::Ambiguous,
            format!("ELF {kind} entry for `{symbol}` is ambiguous"),
        )),
    }
}

fn add_signed(value: u64, addend: i64) -> Option<u64> {
    if addend >= 0 {
        value.checked_add(addend as u64)
    } else {
        value.checked_sub(addend.unsigned_abs())
    }
}

fn c_string(bytes: &[u8], offset: usize) -> Result<String> {
    let tail = bytes
        .get(offset..)
        .ok_or_else(|| Error::malformed("string offset exceeds table"))?;
    let end = tail
        .iter()
        .position(|byte| *byte == 0)
        .ok_or_else(|| Error::malformed("unterminated ELF string"))?;
    std::str::from_utf8(&tail[..end])
        .map(ToOwned::to_owned)
        .map_err(|_| Error::malformed("ELF string is not UTF-8"))
}

fn slice_u64(bytes: &[u8], offset: u64, size: u64) -> Result<&[u8]> {
    let start = usize::try_from(offset).map_err(|_| Error::malformed("offset exceeds host"))?;
    let size = usize::try_from(size).map_err(|_| Error::malformed("size exceeds host"))?;
    bytes
        .get(start..start.saturating_add(size))
        .ok_or_else(|| Error::malformed("range exceeds input"))
}

fn require_u64(bytes: &[u8], offset: u64, size: u64) -> Result<()> {
    slice_u64(bytes, offset, size).map(|_| ())
}

fn require_table(bytes: &[u8], offset: usize, count: usize, width: usize) -> Result<()> {
    let size = count
        .checked_mul(width)
        .ok_or_else(|| Error::malformed("table size overflows"))?;
    bytes
        .get(offset..offset.saturating_add(size))
        .map(|_| ())
        .ok_or_else(|| Error::malformed("table exceeds input"))
}

fn read_u16(bytes: &[u8], offset: usize, endian: Endian) -> Result<u16> {
    let value = bytes
        .get(offset..offset + 2)
        .ok_or_else(|| Error::malformed("u16 exceeds input"))?;
    Ok(match endian {
        Endian::Little => u16::from_le_bytes(value.try_into().expect("two bytes")),
        Endian::Big => u16::from_be_bytes(value.try_into().expect("two bytes")),
    })
}

fn read_u32(bytes: &[u8], offset: usize, endian: Endian) -> Result<u32> {
    let value = bytes
        .get(offset..offset + 4)
        .ok_or_else(|| Error::malformed("u32 exceeds input"))?;
    Ok(match endian {
        Endian::Little => u32::from_le_bytes(value.try_into().expect("four bytes")),
        Endian::Big => u32::from_be_bytes(value.try_into().expect("four bytes")),
    })
}

fn read_u64(bytes: &[u8], offset: usize, endian: Endian) -> Result<u64> {
    let value = bytes
        .get(offset..offset + 8)
        .ok_or_else(|| Error::malformed("u64 exceeds input"))?;
    Ok(match endian {
        Endian::Little => u64::from_le_bytes(value.try_into().expect("eight bytes")),
        Endian::Big => u64::from_be_bytes(value.try_into().expect("eight bytes")),
    })
}
