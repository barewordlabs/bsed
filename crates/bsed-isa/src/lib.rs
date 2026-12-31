//! Open-source multi-ISA assembly backend for [`bsed_lang`].
//!
//! Powered by focused, zero-dependency template-only instruction codecs,
//! enabling 8 mainstream processor families by default (x86/x86-16/x86-64,
//! ARM32/Thumb-2, ARM64/ARM64e, RISC-V, WebAssembly, MIPS, PowerPC, and eBPF)
//! without semantic lifting or runtime dependencies. For all 25 processor
//! families (adding SPARC, LoongArch, SystemZ, Hexagon, Xtensa, TriCore, V850,
//! ARC, EBC, AVR, MSP430, MCS-51, PIC/dsPIC, MOS 6502, WDC 65C816, Z80/GBZ80,
//! and AMDGPU), use the companion `bsed-all-isas` crate (and its `bsed-all`
//! binary).

#[cfg(feature = "arm32")]
mod arm32;
#[cfg(feature = "arm64")]
mod arm64;
mod catalog;
#[doc(hidden)]
pub mod fixed;
#[doc(hidden)]
pub mod stream;
#[cfg(feature = "wasm")]
mod wasm;
#[cfg(feature = "x86")]
mod x86;

use std::{io, sync::Arc};

use bsed_lang::{
    ArchitectureInfo, AssemblyBackend, BackendTemplateError, ClassInfo, CompiledTemplate,
    DescribedInstruction, InstructionDecodeOutcome, InstructionStreamReader, TemplatePosition,
    register_assembly_backend,
};

static OPEN_ISA_BACKEND: OpenIsaBackend = OpenIsaBackend;

/// Register `bsed`'s built-in open-source assembly backend with `bsed-lang`.
/// Safe to call multiple times; the first registered backend remains active.
pub fn register() {
    register_assembly_backend(&OPEN_ISA_BACKEND);
}

/// Return a static reference to `bsed`'s default 8-family assembly backend.
pub fn backend() -> &'static dyn AssemblyBackend {
    &OPEN_ISA_BACKEND
}

#[derive(Clone, Copy, Debug)]
enum Arch {
    #[cfg(feature = "x86")]
    X86_16,
    #[cfg(feature = "x86")]
    X86,
    #[cfg(feature = "x86")]
    X86_64,
    #[cfg(feature = "arm32")]
    Arm32,
    #[cfg(feature = "arm32")]
    Arm32Be,
    #[cfg(feature = "arm32")]
    Thumb,
    #[cfg(feature = "arm32")]
    ThumbBe,
    #[cfg(feature = "arm64")]
    Arm64,
    #[cfg(feature = "arm64")]
    Arm64e,
    #[cfg(feature = "wasm")]
    Wasm32,
    #[cfg(feature = "wasm")]
    Wasm64,
    Fixed(&'static str, fixed::CodecProfile),
}

impl Arch {
    #[inline]
    fn parse(name: &str) -> Option<Self> {
        match name {
            #[cfg(feature = "arm64")]
            "arm64" => return Some(Self::Arm64),
            #[cfg(feature = "arm64")]
            "arm64e" => return Some(Self::Arm64e),
            #[cfg(feature = "x86")]
            "x86_64" => return Some(Self::X86_64),
            #[cfg(feature = "x86")]
            "x86" => return Some(Self::X86),
            #[cfg(feature = "x86")]
            "x86_16" => return Some(Self::X86_16),
            #[cfg(feature = "arm32")]
            "arm32" => return Some(Self::Arm32),
            #[cfg(feature = "arm32")]
            "thumb" => return Some(Self::Thumb),
            #[cfg(feature = "wasm")]
            "wasm32" => return Some(Self::Wasm32),
            #[cfg(feature = "wasm")]
            "wasm64" => return Some(Self::Wasm64),
            _ => {}
        }
        Self::parse_slow(name)
    }

    fn parse_slow(name: &str) -> Option<Self> {
        let trimmed = name.trim();
        let mut stack_buf = [0u8; 32];
        let lower: &str = if !trimmed.bytes().any(|b| b.is_ascii_uppercase()) {
            trimmed
        } else if trimmed.len() <= stack_buf.len() {
            for (dst, src) in stack_buf.iter_mut().zip(trimmed.bytes()) {
                *dst = src.to_ascii_lowercase();
            }
            std::str::from_utf8(&stack_buf[..trimmed.len()]).ok()?
        } else {
            return None;
        };
        match lower {
            #[cfg(feature = "x86")]
            "x86_16" | "x86-16" | "i8086" | "8086" | "real" => Some(Self::X86_16),
            #[cfg(feature = "x86")]
            "x86" | "i386" | "i686" | "x86_32" | "x86-32" => Some(Self::X86),
            #[cfg(feature = "x86")]
            "x86_64" | "x86-64" | "amd64" | "x64" => Some(Self::X86_64),
            #[cfg(feature = "arm32")]
            "arm" | "arm32" | "a32" | "aarch32" | "armv7" | "armv7a" | "armel" => Some(Self::Arm32),
            #[cfg(feature = "arm32")]
            "armeb" | "arm32eb" | "a32eb" | "armbe" | "arm32be" => Some(Self::Arm32Be),
            #[cfg(feature = "arm32")]
            "thumb" | "thumb2" | "t32" | "t16" | "thumbel" => Some(Self::Thumb),
            #[cfg(feature = "arm32")]
            "thumbeb" | "thumb2eb" | "t32eb" | "thumbbe" => Some(Self::ThumbBe),
            #[cfg(feature = "arm64")]
            "arm64" | "aarch64" => Some(Self::Arm64),
            #[cfg(feature = "arm64")]
            "arm64e" | "arm64e.x1" | "arm64e-x1" | "arm64e_x1" => Some(Self::Arm64e),
            #[cfg(feature = "wasm")]
            "wasm32" | "wasm" | "webassembly" | "webassembly32" => Some(Self::Wasm32),
            #[cfg(feature = "wasm")]
            "wasm64" | "webassembly64" => Some(Self::Wasm64),
            other => catalog::resolve(other).map(|(key, profile)| Self::Fixed(key, profile)),
        }
    }

    fn key(self) -> &'static str {
        match self {
            #[cfg(feature = "x86")]
            Self::X86_16 => "x86_16",
            #[cfg(feature = "x86")]
            Self::X86 => "x86",
            #[cfg(feature = "x86")]
            Self::X86_64 => "x86_64",
            #[cfg(feature = "arm32")]
            Self::Arm32 => "arm32",
            #[cfg(feature = "arm32")]
            Self::Arm32Be => "arm32eb",
            #[cfg(feature = "arm32")]
            Self::Thumb => "thumb",
            #[cfg(feature = "arm32")]
            Self::ThumbBe => "thumbeb",
            #[cfg(feature = "arm64")]
            Self::Arm64 => "arm64",
            #[cfg(feature = "arm64")]
            Self::Arm64e => "arm64e",
            #[cfg(feature = "wasm")]
            Self::Wasm32 => "wasm32",
            #[cfg(feature = "wasm")]
            Self::Wasm64 => "wasm64",
            Self::Fixed(key, _) => key,
        }
    }

    fn info(self) -> ArchitectureInfo {
        let key = self.key();
        match self {
            #[cfg(feature = "x86")]
            Self::X86_16 | Self::X86 => ArchitectureInfo {
                key,
                family: "x86",
                alignment: 1,
                is_a64: false,
                is_wasm: false,
                is_x86_64: false,
            },
            #[cfg(feature = "x86")]
            Self::X86_64 => ArchitectureInfo {
                key,
                family: "x86_64",
                alignment: 1,
                is_a64: false,
                is_wasm: false,
                is_x86_64: true,
            },
            #[cfg(feature = "arm32")]
            Self::Arm32 | Self::Arm32Be => ArchitectureInfo {
                key,
                family: "arm32",
                alignment: 4,
                is_a64: false,
                is_wasm: false,
                is_x86_64: false,
            },
            #[cfg(feature = "arm32")]
            Self::Thumb | Self::ThumbBe => ArchitectureInfo {
                key,
                family: "thumb",
                alignment: 2,
                is_a64: false,
                is_wasm: false,
                is_x86_64: false,
            },
            #[cfg(feature = "arm64")]
            Self::Arm64 | Self::Arm64e => ArchitectureInfo {
                key,
                family: "arm64",
                alignment: 4,
                is_a64: true,
                is_wasm: false,
                is_x86_64: false,
            },
            #[cfg(feature = "wasm")]
            Self::Wasm32 | Self::Wasm64 => ArchitectureInfo {
                key,
                family: key,
                alignment: 1,
                is_a64: false,
                is_wasm: true,
                is_x86_64: false,
            },
            Self::Fixed(k, profile) => ArchitectureInfo {
                key,
                family: k,
                alignment: profile.alignment(),
                is_a64: false,
                is_wasm: false,
                is_x86_64: false,
            },
        }
    }
}

struct OpenIsaBackend;

impl AssemblyBackend for OpenIsaBackend {
    fn target_names(&self) -> Vec<&'static str> {
        let mut names = Vec::new();
        #[cfg(feature = "x86")]
        names.extend(["x86", "x86_64"]);
        #[cfg(feature = "arm32")]
        names.extend(["arm32", "arm32eb", "thumb", "thumbeb"]);
        #[cfg(feature = "arm64")]
        names.extend(["arm64", "arm64e"]);
        #[cfg(feature = "wasm")]
        names.extend(["wasm32", "wasm64"]);
        catalog::target_names(&mut names);
        names
    }

    fn parse_architecture(&self, name: &str) -> Option<ArchitectureInfo> {
        Arch::parse(name).map(Arch::info)
    }

    fn template_classes(&self, arch_key: &str) -> &'static [&'static str] {
        let Some(arch) = Arch::parse(arch_key) else {
            return &[];
        };
        match arch {
            #[cfg(feature = "x86")]
            Arch::X86_16 | Arch::X86 | Arch::X86_64 => x86::classes(),
            #[cfg(feature = "arm32")]
            Arch::Arm32 | Arch::Arm32Be | Arch::Thumb | Arch::ThumbBe => arm32::classes(),
            #[cfg(feature = "arm64")]
            Arch::Arm64 | Arch::Arm64e => arm64::classes(),
            #[cfg(feature = "wasm")]
            Arch::Wasm32 | Arch::Wasm64 => wasm::classes(),
            Arch::Fixed(_, profile) => profile.classes(),
        }
    }

    fn template_class_info(&self, arch_key: &str, class: &str) -> Option<ClassInfo> {
        match Arch::parse(arch_key)? {
            #[cfg(feature = "x86")]
            Arch::X86_16 | Arch::X86 | Arch::X86_64 => x86::class_info(class),
            #[cfg(feature = "arm32")]
            Arch::Arm32 | Arch::Arm32Be | Arch::Thumb | Arch::ThumbBe => arm32::class_info(class),
            #[cfg(feature = "arm64")]
            Arch::Arm64 | Arch::Arm64e => arm64::class_info(class),
            #[cfg(feature = "wasm")]
            Arch::Wasm32 | Arch::Wasm64 => wasm::class_info(class),
            Arch::Fixed(_, profile) => profile.class_info(class),
        }
    }

    fn format_template_value(&self, arch_key: &str, class: &str, value: i128) -> Option<String> {
        match Arch::parse(arch_key)? {
            #[cfg(feature = "x86")]
            Arch::X86_16 | Arch::X86 | Arch::X86_64 => x86::format_value(class, value),
            #[cfg(feature = "arm32")]
            Arch::Arm32 | Arch::Arm32Be | Arch::Thumb | Arch::ThumbBe => {
                arm32::format_value(class, value)
            }
            #[cfg(feature = "arm64")]
            Arch::Arm64 | Arch::Arm64e => arm64::format_value(class, value),
            #[cfg(feature = "wasm")]
            Arch::Wasm32 | Arch::Wasm64 => wasm::format_value(class, value),
            Arch::Fixed(_, profile) => profile.format_value(class, value),
        }
    }

    fn format_template_value_into(
        &self,
        arch_key: &str,
        class: &str,
        value: i128,
        out: &mut String,
    ) -> bool {
        use std::fmt::Write as _;
        out.clear();
        let Some(arch) = Arch::parse(arch_key) else {
            return false;
        };
        match arch {
            #[cfg(feature = "arm64")]
            Arch::Arm64 | Arch::Arm64e => match (class, usize::try_from(value)) {
                ("gpr64", Ok(n @ 0..=30)) => {
                    let _ = write!(out, "x{n}");
                    return true;
                }
                ("gpr64", Ok(31)) => {
                    out.push_str("xzr");
                    return true;
                }
                ("gpr64sp", Ok(n @ 0..=30)) => {
                    let _ = write!(out, "x{n}");
                    return true;
                }
                ("gpr64sp", Ok(31)) => {
                    out.push_str("sp");
                    return true;
                }
                ("gpr32", Ok(n @ 0..=30)) => {
                    let _ = write!(out, "w{n}");
                    return true;
                }
                ("gpr32", Ok(31)) => {
                    out.push_str("wzr");
                    return true;
                }
                ("gpr32sp", Ok(n @ 0..=30)) => {
                    let _ = write!(out, "w{n}");
                    return true;
                }
                ("gpr32sp", Ok(31)) => {
                    out.push_str("wsp");
                    return true;
                }
                _ => {}
            },
            #[cfg(feature = "x86")]
            Arch::X86_16 | Arch::X86 | Arch::X86_64 => {
                const GPR64: [&str; 16] = [
                    "rax", "rcx", "rdx", "rbx", "rsp", "rbp", "rsi", "rdi", "r8", "r9", "r10",
                    "r11", "r12", "r13", "r14", "r15",
                ];
                const GPR32: [&str; 16] = [
                    "eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi", "r8d", "r9d", "r10d",
                    "r11d", "r12d", "r13d", "r14d", "r15d",
                ];
                const GPR16: [&str; 16] = [
                    "ax", "cx", "dx", "bx", "sp", "bp", "si", "di", "r8w", "r9w", "r10w", "r11w",
                    "r12w", "r13w", "r14w", "r15w",
                ];
                match (class, usize::try_from(value)) {
                    ("gpr64", Ok(n)) if n < 16 => {
                        out.push_str(GPR64[n]);
                        return true;
                    }
                    ("gpr32", Ok(n)) if n < 16 => {
                        out.push_str(GPR32[n]);
                        return true;
                    }
                    ("gpr16", Ok(n)) if n < 16 => {
                        out.push_str(GPR16[n]);
                        return true;
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        if let Some(text) = self.format_template_value(arch_key, class, value) {
            out.push_str(&text);
            true
        } else {
            false
        }
    }

    fn parse_template_value(&self, arch_key: &str, class: &str, text: &str) -> Option<i128> {
        match Arch::parse(arch_key)? {
            #[cfg(feature = "x86")]
            Arch::X86_16 | Arch::X86 | Arch::X86_64 => x86::parse_value(class, text),
            #[cfg(feature = "arm32")]
            Arch::Arm32 | Arch::Arm32Be | Arch::Thumb | Arch::ThumbBe => {
                arm32::parse_value(class, text)
            }
            #[cfg(feature = "arm64")]
            Arch::Arm64 | Arch::Arm64e => arm64::parse_value(class, text),
            #[cfg(feature = "wasm")]
            Arch::Wasm32 | Arch::Wasm64 => wasm::parse_value(class, text),
            Arch::Fixed(_, profile) => profile.parse_value(class, text),
        }
    }

    fn template_target(
        &self,
        position: TemplatePosition,
        address: u64,
        value: i128,
    ) -> Option<i128> {
        match position {
            TemplatePosition::Fixed => None,
            TemplatePosition::InstructionRelative => i128::from(address).checked_add(value),
            TemplatePosition::PageRelative { shift } => {
                let mask = (shift < 64).then(|| (1u64 << shift) - 1)?;
                i128::from(address & !mask).checked_add(value)
            }
            TemplatePosition::WrappingInstructionRelative { bits } => {
                if !(1..=64).contains(&bits) {
                    return None;
                }
                if bits < 32 {
                    let mask = (1u64 << bits) - 1;
                    Some(i128::from(address.wrapping_add(value as u64) & mask))
                } else {
                    i128::from(address).checked_add(value)
                }
            }
            TemplatePosition::Relative { .. } => fixed::target(position, address, value),
        }
    }

    fn template_value_for_target(
        &self,
        position: TemplatePosition,
        address: u64,
        target: i128,
    ) -> Option<i128> {
        match position {
            TemplatePosition::Fixed => None,
            TemplatePosition::InstructionRelative => target.checked_sub(i128::from(address)),
            TemplatePosition::PageRelative { shift } => {
                let mask = (shift < 64).then(|| (1u64 << shift) - 1)?;
                (target & i128::from(mask) == 0)
                    .then(|| target.checked_sub(i128::from(address & !mask)))
                    .flatten()
            }
            TemplatePosition::WrappingInstructionRelative { bits } => {
                if !(1..=64).contains(&bits) {
                    return None;
                }
                if bits < 32 {
                    let mask = (1u64 << bits) - 1;
                    let target_u64 = u64::try_from(target).ok()?;
                    if target_u64 & !mask != 0 {
                        return None;
                    }
                    let delta = target_u64.wrapping_sub(address) & mask;
                    let shift = 64 - u32::from(bits);
                    Some((((delta << shift) as i64) >> shift) as i128)
                } else {
                    target.checked_sub(i128::from(address))
                }
            }
            TemplatePosition::Relative { .. } => fixed::value_for_target(position, address, target),
        }
    }

    fn parse_template(
        &self,
        arch_key: &str,
        text: &str,
    ) -> Result<Arc<dyn CompiledTemplate>, BackendTemplateError> {
        self.parse_template_at(arch_key, text, 0)
    }

    fn parse_template_at(
        &self,
        arch_key: &str,
        text: &str,
        address: u64,
    ) -> Result<Arc<dyn CompiledTemplate>, BackendTemplateError> {
        let Some(arch) = Arch::parse(arch_key) else {
            return Err(BackendTemplateError {
                message: format!("unknown assembly architecture `{arch_key}`"),
                nearest_mnemonics: Vec::new(),
            });
        };
        #[allow(unused_variables)]
        let key = arch.key();
        match arch {
            #[cfg(feature = "x86")]
            Arch::X86_16 | Arch::X86 | Arch::X86_64 => x86::parse_template_at(key, text, address),
            #[cfg(feature = "arm32")]
            Arch::Arm32 => arm32::parse_template_at(
                key,
                arm32::Mode::Arm,
                arm32::Endian::Little,
                text,
                address,
            ),
            #[cfg(feature = "arm32")]
            Arch::Arm32Be => {
                arm32::parse_template_at(key, arm32::Mode::Arm, arm32::Endian::Big, text, address)
            }
            #[cfg(feature = "arm32")]
            Arch::Thumb => arm32::parse_template_at(
                key,
                arm32::Mode::Thumb,
                arm32::Endian::Little,
                text,
                address,
            ),
            #[cfg(feature = "arm32")]
            Arch::ThumbBe => {
                arm32::parse_template_at(key, arm32::Mode::Thumb, arm32::Endian::Big, text, address)
            }
            #[cfg(feature = "arm64")]
            Arch::Arm64 | Arch::Arm64e => arm64::parse_template_at(key, text, address),
            #[cfg(feature = "wasm")]
            Arch::Wasm32 => wasm::parse_template(false, text),
            #[cfg(feature = "wasm")]
            Arch::Wasm64 => wasm::parse_template(true, text),
            Arch::Fixed(_, profile) => profile.parse_template_at(text, address),
        }
    }

    fn template_instruction_len(&self, arch_key: &str, bytes: &[u8]) -> InstructionDecodeOutcome {
        let Some(arch) = Arch::parse(arch_key) else {
            return InstructionDecodeOutcome::Unsupported;
        };
        match arch {
            #[cfg(feature = "x86")]
            Arch::X86_16 | Arch::X86 | Arch::X86_64 => x86::instruction_len(arch.key(), bytes),
            #[cfg(feature = "arm32")]
            Arch::Arm32 => arm32::instruction_len(arm32::Mode::Arm, arm32::Endian::Little, bytes),
            #[cfg(feature = "arm32")]
            Arch::Arm32Be => arm32::instruction_len(arm32::Mode::Arm, arm32::Endian::Big, bytes),
            #[cfg(feature = "arm32")]
            Arch::Thumb => arm32::instruction_len(arm32::Mode::Thumb, arm32::Endian::Little, bytes),
            #[cfg(feature = "arm32")]
            Arch::ThumbBe => arm32::instruction_len(arm32::Mode::Thumb, arm32::Endian::Big, bytes),
            #[cfg(feature = "arm64")]
            Arch::Arm64 | Arch::Arm64e => arm64::instruction_len(bytes),
            #[cfg(feature = "wasm")]
            Arch::Wasm32 => wasm::instruction_len(false, bytes),
            #[cfg(feature = "wasm")]
            Arch::Wasm64 => wasm::instruction_len(true, bytes),
            Arch::Fixed(_, profile) => profile.instruction_len(bytes),
        }
    }

    fn new_instruction_reader<'a>(
        &self,
        arch_key: &str,
        input: Box<dyn io::Read + 'a>,
    ) -> Box<dyn InstructionStreamReader + 'a> {
        let Some(arch) = Arch::parse(arch_key) else {
            return Box::new(stream::UnsupportedInstructionReader);
        };
        let info = arch.info();
        Box::new(stream::BufferedInstructionReader::new(
            &OPEN_ISA_BACKEND,
            info.key,
            info.is_wasm,
            input,
        ))
    }

    fn describe_instruction(&self, arch_key: &str, bytes: &[u8]) -> Option<DescribedInstruction> {
        self.describe_instruction_at(arch_key, bytes, 0)
    }

    fn describe_instruction_at(
        &self,
        arch_key: &str,
        bytes: &[u8],
        address: u64,
    ) -> Option<DescribedInstruction> {
        let arch = Arch::parse(arch_key)?;
        match arch {
            #[cfg(feature = "x86")]
            Arch::X86_16 | Arch::X86 | Arch::X86_64 => x86::describe_at(arch.key(), bytes, address),
            #[cfg(feature = "arm32")]
            Arch::Arm32 => {
                arm32::describe_at(arm32::Mode::Arm, arm32::Endian::Little, bytes, address)
            }
            #[cfg(feature = "arm32")]
            Arch::Arm32Be => {
                arm32::describe_at(arm32::Mode::Arm, arm32::Endian::Big, bytes, address)
            }
            #[cfg(feature = "arm32")]
            Arch::Thumb => {
                arm32::describe_at(arm32::Mode::Thumb, arm32::Endian::Little, bytes, address)
            }
            #[cfg(feature = "arm32")]
            Arch::ThumbBe => {
                arm32::describe_at(arm32::Mode::Thumb, arm32::Endian::Big, bytes, address)
            }
            #[cfg(feature = "arm64")]
            Arch::Arm64 | Arch::Arm64e => arm64::describe_at(bytes, address),
            #[cfg(feature = "wasm")]
            Arch::Wasm32 => wasm::describe(false, bytes),
            #[cfg(feature = "wasm")]
            Arch::Wasm64 => wasm::describe(true, bytes),
            Arch::Fixed(_, profile) => profile.describe(bytes, address),
        }
    }

    fn describe_instruction_at_into(
        &self,
        arch_key: &str,
        bytes: &[u8],
        address: u64,
        out: &mut String,
    ) -> Option<usize> {
        let arch = Arch::parse(arch_key)?;
        match arch {
            #[cfg(feature = "arm64")]
            Arch::Arm64 | Arch::Arm64e => arm64::describe_at_into(bytes, address, out),
            #[cfg(feature = "x86")]
            Arch::X86_16 | Arch::X86 | Arch::X86_64 => {
                x86::describe_at_into(arch.key(), bytes, address, out)
            }
            #[cfg(feature = "arm32")]
            Arch::Arm32 => arm32::describe_at_into(
                arm32::Mode::Arm,
                arm32::Endian::Little,
                bytes,
                address,
                out,
            ),
            #[cfg(feature = "arm32")]
            Arch::Arm32Be => {
                arm32::describe_at_into(arm32::Mode::Arm, arm32::Endian::Big, bytes, address, out)
            }
            #[cfg(feature = "arm32")]
            Arch::Thumb => arm32::describe_at_into(
                arm32::Mode::Thumb,
                arm32::Endian::Little,
                bytes,
                address,
                out,
            ),
            #[cfg(feature = "arm32")]
            Arch::ThumbBe => {
                arm32::describe_at_into(arm32::Mode::Thumb, arm32::Endian::Big, bytes, address, out)
            }
            #[cfg(feature = "wasm")]
            Arch::Wasm32 => wasm::describe_into(false, bytes, out),
            #[cfg(feature = "wasm")]
            Arch::Wasm64 => wasm::describe_into(true, bytes, out),
            Arch::Fixed(_, profile) => profile.describe_into(bytes, address, out),
        }
    }

    fn convert_template_value(
        &self,
        arch_key: &str,
        from: Option<&str>,
        value: i128,
        to: &str,
    ) -> Option<Option<i128>> {
        let arch = Arch::parse(arch_key)?;
        match arch {
            #[cfg(feature = "x86")]
            Arch::X86_16 | Arch::X86 | Arch::X86_64 => match (from, to) {
                (
                    Some(
                        "gpr64" | "gpr32" | "gpr16" | "gpr8" | "gpr8_high" | "xmm" | "ymm" | "zmm"
                        | "mask" | "mmx" | "bound" | "segment" | "control" | "debug" | "x87",
                    ),
                    _,
                ) => Some(None),
                (
                    None | Some("immediate" | "relative" | "displacement"),
                    "immediate" | "relative" | "displacement",
                ) => Some(Some(value)),
                _ => None,
            },
            #[cfg(feature = "arm32")]
            Arch::Arm32 | Arch::Arm32Be | Arch::Thumb | Arch::ThumbBe => match (from, to) {
                (Some("gpr" | "sreg" | "dreg" | "qreg" | "coproc" | "creg"), _) => Some(None),
                (None | Some("imm" | "label"), "imm" | "label") => Some(Some(value)),
                _ => None,
            },
            #[cfg(feature = "arm64")]
            Arch::Arm64 | Arch::Arm64e => match (from, to) {
                (Some("gpr64"), "gpr64sp")
                | (Some("gpr64sp"), "gpr64")
                | (Some("gpr32"), "gpr32sp")
                | (Some("gpr32sp"), "gpr32") => Some((0..=30).contains(&value).then_some(value)),
                (None | Some("imm" | "imm_hex" | "label"), "imm" | "imm_hex" | "label") => {
                    Some(Some(value))
                }
                // Disjoint register/control/sysreg banks never share spellings with
                // any other ARM64 operand class.
                (
                    Some(
                        "gpr32" | "gpr32sp" | "gpr64" | "gpr64sp" | "simdb" | "simdh" | "simds"
                        | "simdd" | "simdq" | "simdvec" | "svez" | "svep" | "svepn" | "smetile"
                        | "creg" | "sysreg",
                    ),
                    _,
                ) => Some(None),
                _ => None,
            },
            _ => None,
        }
    }

    fn encode_nop(&self, arch_key: &str, count: usize) -> Result<Vec<u8>, String> {
        let Some(arch) = Arch::parse(arch_key) else {
            return Err(format!("unknown architecture `{arch_key}`"));
        };
        match arch {
            #[cfg(feature = "x86")]
            Arch::X86_16 | Arch::X86 | Arch::X86_64 => x86::encode_nop(count),
            #[cfg(feature = "arm32")]
            Arch::Arm32 => arm32::encode_nop(arm32::Mode::Arm, arm32::Endian::Little, count),
            #[cfg(feature = "arm32")]
            Arch::Arm32Be => arm32::encode_nop(arm32::Mode::Arm, arm32::Endian::Big, count),
            #[cfg(feature = "arm32")]
            Arch::Thumb => arm32::encode_nop(arm32::Mode::Thumb, arm32::Endian::Little, count),
            #[cfg(feature = "arm32")]
            Arch::ThumbBe => arm32::encode_nop(arm32::Mode::Thumb, arm32::Endian::Big, count),
            #[cfg(feature = "arm64")]
            Arch::Arm64 | Arch::Arm64e => arm64::encode_nop(count),
            #[cfg(feature = "wasm")]
            Arch::Wasm32 | Arch::Wasm64 => wasm::encode_nop(count),
            Arch::Fixed(_, profile) => profile.encode_nop(count),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_and_assembles_enabled_processor_families() {
        register();
        let arches = bsed_lang::assembly_architectures();
        let expected: Vec<&str> = vec![
            #[cfg(feature = "x86")]
            "x86",
            #[cfg(feature = "x86")]
            "x86_64",
            #[cfg(feature = "arm32")]
            "arm32",
            #[cfg(feature = "arm32")]
            "arm32eb",
            #[cfg(feature = "arm32")]
            "thumb",
            #[cfg(feature = "arm32")]
            "thumbeb",
            #[cfg(feature = "arm64")]
            "arm64",
            #[cfg(feature = "arm64")]
            "arm64e",
            #[cfg(feature = "riscv")]
            "riscv32",
            #[cfg(feature = "riscv")]
            "riscv64",
            #[cfg(feature = "wasm")]
            "wasm32",
            #[cfg(feature = "wasm")]
            "wasm64",
            #[cfg(feature = "powerpc")]
            "powerpc64",
            #[cfg(feature = "powerpc")]
            "powerpc64le",
            #[cfg(feature = "mips")]
            "mips32",
            #[cfg(feature = "mips")]
            "mips32el",
            #[cfg(feature = "ebpf")]
            "bpfel",
            #[cfg(feature = "ebpf")]
            "bpfeb",
        ];
        for name in expected {
            assert!(arches.contains(&name), "missing {name} in {arches:?}");
        }

        let cases: Vec<(&str, &str)> = vec![
            #[cfg(feature = "x86")]
            ("x86_64", "nop"),
            #[cfg(feature = "arm32")]
            ("arm32", "add r0, r1, #4"),
            #[cfg(feature = "arm32")]
            ("arm32eb", "bx lr"),
            #[cfg(feature = "arm32")]
            ("thumb", "push {r4, lr}"),
            #[cfg(feature = "arm32")]
            ("thumbeb", "nop"),
            #[cfg(feature = "arm64")]
            ("arm64", "add x1, x1, #1"),
            #[cfg(feature = "riscv")]
            ("riscv64", "addi a0, a0, 1"),
            #[cfg(feature = "wasm")]
            ("wasm32", "i32.const 42"),
            #[cfg(feature = "powerpc")]
            ("powerpc64", "nop"),
            #[cfg(feature = "powerpc")]
            ("powerpc64le", "nop"),
            #[cfg(feature = "mips")]
            ("mips32", "nop"),
            #[cfg(feature = "mips")]
            ("mips32el", "nop"),
            #[cfg(feature = "ebpf")]
            ("bpfel", "exit"),
            #[cfg(feature = "ebpf")]
            ("bpfeb", "exit"),
        ];

        for (arch, asm) in cases {
            let bytes = bsed_lang::assemble_instructions(arch, [asm])
                .unwrap_or_else(|err| panic!("failed to assemble `{asm}` on {arch}: {err}"));
            assert!(
                !bytes.is_empty(),
                "{arch} assembled empty bytes for `{asm}`"
            );
        }

        // Verify endian byte-swapping on PowerPC64 LE vs BE.
        #[cfg(feature = "powerpc")]
        {
            let ppc_be = bsed_lang::assemble_instructions("powerpc64", ["nop"]).unwrap();
            let ppc_le = bsed_lang::assemble_instructions("powerpc64le", ["nop"]).unwrap();
            assert_eq!(ppc_be, [0x60, 0x00, 0x00, 0x00]);
            assert_eq!(ppc_le, [0x00, 0x00, 0x00, 0x60]);
        }
    }

    #[test]
    fn unknown_arch_reader_reports_unsupported_instead_of_x86() {
        let mut reader = backend().new_instruction_reader(
            "nonexistent_arch",
            Box::new(std::io::Cursor::new([0x90u8; 4])),
        );
        assert!(matches!(
            reader.next_len().unwrap(),
            InstructionDecodeOutcome::Unsupported
        ));
    }

    #[cfg(feature = "x86")]
    #[test]
    fn x86_16_and_describe_aliases_work() {
        register();
        let real_mode = bsed_lang::assemble_instructions("x86_16", ["mov ax, bx"]).unwrap();
        let mode64 = bsed_lang::assemble_instructions("x86_64", ["mov ax, bx"]).unwrap();
        assert_eq!(real_mode, [0x89, 0xd8]);
        assert_eq!(mode64, [0x66, 0x89, 0xd8]);
        assert_eq!(
            backend().parse_architecture("i8086").map(|i| i.key),
            Some("x86_16")
        );
        let desc = backend()
            .describe_instruction("amd64", &[0x90])
            .expect("alias amd64 should describe x86_64 instruction");
        assert_eq!(desc.len, 1);
        assert!(desc.text.to_ascii_lowercase().contains("nop"));
    }

    #[cfg(feature = "mips")]
    #[test]
    fn mips_registers_r2_rewrites_and_swapped_first_bytes_work() {
        register();
        // Numeric, special, and ABI register names assemble identically.
        let sp_num = bsed_lang::assemble_instructions("mips32", ["addiu $29, $29, -16"]).unwrap();
        let sp_abi = bsed_lang::assemble_instructions("mips32", ["addiu $sp, $sp, -16"]).unwrap();
        assert_eq!(sp_num, sp_abi);

        let add_num = bsed_lang::assemble_instructions("mips32", ["addu $2, $4, $5"]).unwrap();
        let add_abi = bsed_lang::assemble_instructions("mips32", ["addu $v0, $a0, $a1"]).unwrap();
        assert_eq!(add_num, add_abi);

        // MIPS32r2 instructions are enabled by default.
        let seb = bsed_lang::assemble_instructions("mips32", ["seb $v0, $a0"]).unwrap();
        assert_eq!(seb.len(), 4);

        // End-to-end pattern match + predicate + rewrite with ABI registers and captures.
        assert_eq!(
            backend().parse_template_value("mips32", "GPR32Opnd", "$a0"),
            Some(4)
        );
        let engine = bsed_lang::BsedEngine::stock();
        let rule_src = bsed_lang::SourceText::new(
            "<mips>",
            b"`addiu $v0, $src, $imm` where { src.value == 4 } => `addiu $v0, $src, 0`".to_vec(),
        )
        .unwrap();
        let schema = engine
            .rule_schema(
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Some("mips32"),
            )
            .unwrap();
        let compiled = engine.compile_rule(rule_src, &schema, None, None).unwrap();
        let input_bytes =
            bsed_lang::assemble_instructions("mips32", ["addiu $v0, $a0, 7"]).unwrap();
        let expected_bytes =
            bsed_lang::assemble_instructions("mips32", ["addiu $v0, $a0, 0"]).unwrap();
        let snap = engine.snapshot(input_bytes).unwrap();
        let region = engine.region(&snap, 0, 4, None).unwrap();
        let req = bsed_lang::RewriteRequest::new(
            compiled,
            region,
            engine.cardinality(1, Some(1)).unwrap(),
            bsed_lang::WidthPolicy::Preserve,
            Default::default(),
            None,
        )
        .unwrap();
        let out = engine.rewrite(&req).unwrap();
        assert_eq!(out.output().bytes(), expected_bytes.as_slice());

        // Swapped mips32el first_bytes filters the funct byte instead of returning all-ones.
        let tpl = backend()
            .parse_template("mips32el", "subu $dst, $src, $rt")
            .unwrap();
        assert_ne!(tpl.first_bytes(), [u64::MAX; 4]);
        // subu R-type funct byte is 0x23 (canonical byte 3 -> LE wire byte 0).
        assert_eq!(tpl.first_bytes(), [1u64 << 0x23, 0, 0, 0]);
    }

    #[cfg(feature = "powerpc")]
    #[test]
    fn powerpc_features_and_swapped_first_bytes_work() {
        register();
        // 64-bit, FPU, AltiVec, and VSX instructions are unlocked.
        for asm in [
            "addi r3, r3, 1",
            "ld r3, 8(r1)",
            "fadd 1, 2, 3",
            "lvx 1, 2, 3",
            "lxvd2x 0, 3, 4",
        ] {
            let bytes = bsed_lang::assemble_instructions("powerpc64le", [asm])
                .unwrap_or_else(|e| panic!("powerpc64le failed to assemble `{asm}`: {e}"));
            assert_eq!(bytes.len(), 4);
        }
        // SwapWords StartFilter computes exact wire byte 0 (0x00 for LE nop 00 00 00 60).
        let tpl = backend().parse_template("powerpc64le", "nop").unwrap();
        assert_eq!(tpl.first_bytes(), [1u64, 0, 0, 0]);
    }

    #[cfg(feature = "riscv")]
    #[test]
    fn riscv_vector_extension_enabled_by_default() {
        register();
        let vec_insn = bsed_lang::assemble_instructions("riscv64", ["vadd.vv v1, v2, v3"]).unwrap();
        assert_eq!(vec_insn.len(), 4);
    }

    #[cfg(feature = "ebpf")]
    #[test]
    fn bpfeb_keeps_exact_first_byte_filter() {
        let tpl = backend().parse_template("bpfeb", "exit").unwrap();
        let bits = tpl.first_bytes();
        assert_ne!(bits, [u64::MAX; 4]);
        // eBPF exit opcode is 0x95.
        assert_ne!(bits[0x95 / 64] & (1u64 << (0x95 % 64)), 0);
    }

    #[cfg(feature = "arm32")]
    #[test]
    fn arm32_and_thumb_end_to_end_matching_rewriting_and_big_endian() {
        register();
        // A32 assemble, describe, NOP fill, and template hole capture + rewrite.
        let a32_add = bsed_lang::assemble_instructions("arm32", ["add r2, r3, #4"]).unwrap();
        assert_eq!(a32_add, [0x04, 0x20, 0x83, 0xe2]);
        let a32_be = bsed_lang::assemble_instructions("arm32eb", ["add r2, r3, #4"]).unwrap();
        assert_eq!(a32_be, [0xe2, 0x83, 0x20, 0x04]);
        let a32_desc = backend().describe_instruction("arm32", &a32_add).unwrap();
        assert_eq!(a32_desc.len, 4);
        assert!(a32_desc.text.contains("add") && a32_desc.text.contains("r2"));
        assert_eq!(
            backend().encode_nop("arm32", 4).unwrap(),
            [0x00, 0xf0, 0x20, 0xe3]
        );
        assert_eq!(
            backend().encode_nop("arm32eb", 4).unwrap(),
            [0xe3, 0x20, 0xf0, 0x00]
        );

        // Thumb-16 + Thumb-32 mixed stream assemble, describe, and NOP fill.
        let thumb_seq =
            bsed_lang::assemble_instructions("thumb", ["push {r4, lr}", "bl .+16", "pop {r4, pc}"])
                .unwrap();
        assert_eq!(thumb_seq.len(), 2 + 4 + 2);
        assert_eq!(&thumb_seq[0..2], &[0x10, 0xb5]);
        assert_eq!(&thumb_seq[6..8], &[0x10, 0xbd]);
        assert_eq!(backend().encode_nop("thumb", 2).unwrap(), [0x00, 0xbf]);
        assert_eq!(backend().encode_nop("thumbeb", 2).unwrap(), [0xbf, 0x00]);
        let d_push = backend()
            .describe_instruction("thumb", &thumb_seq[0..2])
            .unwrap();
        assert_eq!(d_push.len, 2);
        assert!(d_push.text.contains("push"));
        let d_bl = backend()
            .describe_instruction("thumb", &thumb_seq[2..6])
            .unwrap();
        assert_eq!(d_bl.len, 4);
        assert!(d_bl.text.starts_with("bl"));

        // Rewrite with captured registers through bsed-lang's compiler & rewriter.
        let engine = bsed_lang::BsedEngine::stock();
        let rule_src = bsed_lang::SourceText::new(
            "<arm32>",
            b"`add $dst, $src, #4` => `add $dst, $src, #8`".to_vec(),
        )
        .unwrap();
        let schema = engine
            .rule_schema(
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Some("arm32"),
            )
            .unwrap();
        let compiled = engine.compile_rule(rule_src, &schema, None, None).unwrap();
        let snap = engine.snapshot(a32_add).unwrap();
        let region = engine.region(&snap, 0, 4, None).unwrap();
        let req = bsed_lang::RewriteRequest::new(
            compiled,
            region,
            engine.cardinality(1, Some(1)).unwrap(),
            bsed_lang::WidthPolicy::Preserve,
            Default::default(),
            None,
        )
        .unwrap();
        let rewritten = engine.rewrite(&req).unwrap();
        let expected = bsed_lang::assemble_instructions("arm32", ["add r2, r3, #8"]).unwrap();
        assert_eq!(rewritten.output().bytes(), expected.as_slice());
    }

    #[test]
    fn describe_instruction_at_renders_pc_relative_targets_and_lowercase_arm64() {
        register();
        let base = 0x401000u64;
        let cases: &[(&str, &str, &str)] = &[
            #[cfg(feature = "arm64")]
            ("arm64", "bl .+16", "bl 0x401010"),
            #[cfg(feature = "x86")]
            ("x86_64", "call .+0x10", "call 0x401010"),
            #[cfg(feature = "arm32")]
            ("arm32", "bl .+16", "bl #0x401010"),
            #[cfg(feature = "arm32")]
            ("thumb", "bl .+16", "bl #0x401010"),
            #[cfg(feature = "riscv")]
            ("riscv64", "jal x0, 0x401010", "0x401010"),
            #[cfg(feature = "powerpc")]
            ("powerpc64", "bl 0x401010", "0x401010"),
            #[cfg(feature = "mips")]
            ("mips32", "beq $4, $5, 0x401010", "0x401010"),
        ];
        for &(arch, asm, expect) in cases {
            let bytes = bsed_lang::assemble_instructions_at(arch, base, [asm]).unwrap();
            let desc = backend()
                .describe_instruction_at(arch, &bytes, base)
                .unwrap_or_else(|| panic!("{arch} failed to describe `{asm}`"));
            assert!(
                desc.text.contains(expect),
                "{arch} at {base:#x} rendered `{}` (expected `{expect}`)",
                desc.text
            );
        }

        #[cfg(feature = "arm64")]
        {
            let add_bytes = bsed_lang::assemble_instructions("arm64", ["add x1, x1, #1"]).unwrap();
            let desc = backend()
                .describe_instruction_at("arm64", &add_bytes, base)
                .unwrap();
            assert!(
                desc.text.starts_with("add "),
                "arm64 mnemonic should be lowercase, got `{}`",
                desc.text
            );

            // AUD-03: Zero-alloc `describe_instruction_at_into` must match `bsed_isa_arm64::describe_at`
            // across both non-PC-relative and PC-relative ARM64 instructions.
            let mut reused = String::with_capacity(64);
            for insn in [
                "nop",
                "ret",
                "add x1, x1, #1",
                "sub sp, sp, #32",
                "stp x29, x30, [sp, #-16]!",
                "mov x0, x1",
                "bl .+16",
                "b .-8",
                "b.eq .+12",
                "cbz x0, .+20",
                "tbz w1, #3, .+16",
                "tbz x1, #40, .+16",
                "adr x2, .+32",
            ] {
                let raw = bsed_lang::assemble_instructions_at("arm64", base, [insn]).unwrap();
                let len = backend()
                    .describe_instruction_at_into("arm64", &raw, base, &mut reused)
                    .unwrap_or_else(|| panic!("describe_instruction_at_into failed for `{insn}`"));
                assert_eq!(len, 4);
                let word = u32::from_le_bytes(raw[..4].try_into().unwrap());
                let mut ref_text = bsed_isa_arm64::describe_at(word, base).unwrap().text;
                let end = ref_text.find(char::is_whitespace).unwrap_or(ref_text.len());
                ref_text[..end].make_ascii_lowercase();
                assert_eq!(
                    reused, ref_text,
                    "arm64 describe_instruction_at_into diverged for `{insn}`"
                );
            }
        }

        #[cfg(feature = "x86")]
        {
            // AUD-EFF-01: Zero-alloc x86_64 `describe_instruction_at_into` must match
            // `bsed_isa_x86::describe_in_mode_at` across concrete, memory, and PC-relative forms.
            let mut reused = String::with_capacity(64);
            for insn in [
                "nop",
                "ret",
                "push rbp",
                "mov rbp, rsp",
                "add r8d, 1",
                "lea rax, [rip + 0x1234]",
                "mov eax, dword ptr [rsp + rcx*4 + 0x10]",
                "call .+0x10",
                "jne .+0x20",
            ] {
                let raw = bsed_lang::assemble_instructions_at("x86_64", base, [insn]).unwrap();
                let len = backend()
                    .describe_instruction_at_into("x86_64", &raw, base, &mut reused)
                    .unwrap_or_else(|| {
                        panic!("x86_64 describe_instruction_at_into failed for `{insn}`")
                    });
                assert_eq!(len, raw.len());
                let ref_desc =
                    bsed_isa_x86::describe_in_mode_at(&raw, bsed_isa_x86::Mode::Mode64, base)
                        .unwrap();
                assert_eq!(
                    reused, ref_desc.text,
                    "x86_64 describe_instruction_at_into diverged for `{insn}`"
                );
            }
        }
    }

    #[cfg(feature = "arm64")]
    #[test]
    fn arm64_gpr64_and_gpr32_restrictions_work_on_sp_slots_and_filter_byte3() {
        register();
        // `$r:gpr64` matches x0..x30 on `add` (gpr64sp slot) and excludes `sp`.
        let tpl = backend()
            .parse_template("arm64", "add $r:gpr64, $r, #1")
            .unwrap();
        let (off, set, min_len) = tpl.start_byte_filter();
        assert_eq!(min_len, 4);
        assert_eq!(
            off, 3,
            "arm64 add $r:gpr64, $r, #1 should filter opcode byte 3"
        );
        let pop: u32 = set.iter().map(|w| w.count_ones()).sum();
        assert_eq!(pop, 1, "add $r:gpr64, $r, #1 fixes byte 3 to 0x91");

        let add_x5 = bsed_lang::assemble_instructions("arm64", ["add x5, x5, #1"]).unwrap();
        let add_sp = bsed_lang::assemble_instructions("arm64", ["add sp, sp, #1"]).unwrap();
        let mut out = Vec::new();
        assert_eq!(tpl.matches(&add_x5, &mut out), Some(4));
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].class, "gpr64");
        assert_eq!(out[0].value, 5);
        assert_eq!(tpl.matches(&add_sp, &mut out), None);

        // Encoding x5 works; encoding xzr (31) into a gpr64sp slot is rejected.
        let enc_x5 = tpl
            .encode(&[bsed_lang::EncodeOperand {
                class: "gpr64",
                value: 5,
                position: TemplatePosition::Fixed,
            }])
            .unwrap();
        assert!(enc_x5.contains(&add_x5));
        assert!(
            tpl.encode(&[bsed_lang::EncodeOperand {
                class: "gpr64",
                value: 31,
                position: TemplatePosition::Fixed,
            }])
            .is_err()
        );

        // 32-bit counterpart `$r:gpr32` matches w0..w30 and excludes wsp.
        let tpl32 = backend()
            .parse_template("arm64", "add $r:gpr32, $r, #1")
            .unwrap();
        let add_w5 = bsed_lang::assemble_instructions("arm64", ["add w5, w5, #1"]).unwrap();
        let add_wsp = bsed_lang::assemble_instructions("arm64", ["add wsp, wsp, #1"]).unwrap();
        assert_eq!(tpl32.matches(&add_w5, &mut out), Some(4));
        assert_eq!(out[0].class, "gpr32");
        assert_eq!(out[0].value, 5);
        assert_eq!(tpl32.matches(&add_wsp, &mut out), None);
    }

    #[cfg(feature = "ebpf")]
    #[test]
    fn ebpf_fixed_template_encode_preserves_bound_operand_classes() {
        register();
        for arch in ["bpfel", "bpfeb"] {
            // `$d = 2` with `$d:GPR = 0` must encode `r0 = 2`, never `w0 = 2`.
            let mov_imm = backend().parse_template(arch, "$d = 2").unwrap();
            let enc_r0 = mov_imm
                .encode(&[bsed_lang::EncodeOperand {
                    class: "GPR",
                    value: 0,
                    position: TemplatePosition::Fixed,
                }])
                .unwrap();
            let expect_r0 = bsed_lang::assemble_instructions(arch, ["r0 = 2"]).unwrap();
            let expect_w0 = bsed_lang::assemble_instructions(arch, ["w0 = 2"]).unwrap();
            assert_eq!(enc_r0, vec![expect_r0], "{arch} GPR=0 mis-encoded");
            let enc_w0 = mov_imm
                .encode(&[bsed_lang::EncodeOperand {
                    class: "GPR32",
                    value: 0,
                    position: TemplatePosition::Fixed,
                }])
                .unwrap();
            assert_eq!(enc_w0, vec![expect_w0], "{arch} GPR32=0 mis-encoded");

            // `$d = $s` with `(GPR, 0)` and `(GPR, 1)` must encode `r0 = r1`, never `w0 = 1`.
            let mov_any = backend().parse_template(arch, "$d = $s").unwrap();
            let enc_rr = mov_any
                .encode(&[
                    bsed_lang::EncodeOperand {
                        class: "GPR",
                        value: 0,
                        position: TemplatePosition::Fixed,
                    },
                    bsed_lang::EncodeOperand {
                        class: "GPR",
                        value: 1,
                        position: TemplatePosition::Fixed,
                    },
                ])
                .unwrap();
            let expect_rr = bsed_lang::assemble_instructions(arch, ["r0 = r1"]).unwrap();
            assert_eq!(enc_rr, vec![expect_rr], "{arch} GPR=GPR mis-encoded");

            // `w0 = w1` (`GPR32 = GPR32`) encodes cleanly and captures both operands as `GPR32`.
            let expect_ww = bsed_lang::assemble_instructions(arch, ["w0 = w1"]).unwrap();
            let mut matched = Vec::new();
            assert_eq!(mov_any.matches(&expect_ww, &mut matched), Some(8));
            assert_eq!(matched.len(), 2);
            assert_eq!(matched[0].class, "GPR32", "{arch} w0=w1 dst class");
            assert_eq!(matched[1].class, "GPR32", "{arch} w0=w1 src class");
            assert!(
                backend().parse_template_value(arch, "GPR", "w1").is_none(),
                "{arch} GPR must not accept 32-bit w1"
            );
            assert!(
                backend()
                    .parse_template_value(arch, "GPR32", "r1")
                    .is_none(),
                "{arch} GPR32 must not accept 64-bit r1"
            );
            let enc_ww = mov_any
                .encode(&[
                    bsed_lang::EncodeOperand {
                        class: "GPR32",
                        value: 0,
                        position: TemplatePosition::Fixed,
                    },
                    bsed_lang::EncodeOperand {
                        class: "GPR32",
                        value: 1,
                        position: TemplatePosition::Fixed,
                    },
                ])
                .unwrap();
            assert_eq!(enc_ww, vec![expect_ww], "{arch} GPR32=GPR32 mis-encoded");

            // Incompatible class mixes (`r0 = w1`, `w0 = r1`, `r0 += w1`) have no legal encoding and must fail closed.
            assert!(
                mov_any
                    .encode(&[
                        bsed_lang::EncodeOperand {
                            class: "GPR",
                            value: 0,
                            position: TemplatePosition::Fixed,
                        },
                        bsed_lang::EncodeOperand {
                            class: "GPR32",
                            value: 1,
                            position: TemplatePosition::Fixed,
                        },
                    ])
                    .is_err(),
                "{arch} GPR=GPR32 must fail closed"
            );
            assert!(
                mov_any
                    .encode(&[
                        bsed_lang::EncodeOperand {
                            class: "GPR32",
                            value: 0,
                            position: TemplatePosition::Fixed,
                        },
                        bsed_lang::EncodeOperand {
                            class: "GPR",
                            value: 1,
                            position: TemplatePosition::Fixed,
                        },
                    ])
                    .is_err(),
                "{arch} GPR32=GPR must fail closed"
            );
            let add_any = backend().parse_template(arch, "$d += $s").unwrap();
            assert!(
                add_any
                    .encode(&[
                        bsed_lang::EncodeOperand {
                            class: "GPR",
                            value: 0,
                            position: TemplatePosition::Fixed,
                        },
                        bsed_lang::EncodeOperand {
                            class: "GPR32",
                            value: 1,
                            position: TemplatePosition::Fixed,
                        },
                    ])
                    .is_err(),
                "{arch} GPR+=GPR32 must fail closed"
            );
        }
    }

    #[cfg(feature = "x86")]
    #[test]
    fn x86_32_prefers_native_rel32_over_16bit_override_below_64k() {
        register();
        let call = bsed_lang::assemble_instructions_at("x86", 0x1000, ["call 0x1020"]).unwrap();
        assert_eq!(call, vec![0xe8, 0x1b, 0x00, 0x00, 0x00]);
        let jmp = bsed_lang::assemble_instructions_at("x86", 0x1000, ["jmp 0x1120"]).unwrap();
        assert_eq!(jmp, vec![0xe9, 0x1b, 0x01, 0x00, 0x00]);
        let je = bsed_lang::assemble_instructions_at("x86", 0x1000, ["je 0x1120"]).unwrap();
        assert_eq!(je, vec![0x0f, 0x84, 0x1a, 0x01, 0x00, 0x00]);
        // Short 8-bit jump stays 2 bytes.
        let jmp_short = bsed_lang::assemble_instructions_at("x86", 0x1000, ["jmp 0x1010"]).unwrap();
        assert_eq!(jmp_short, vec![0xeb, 0x0e]);
        // 16-bit mode still uses native 3-byte `e8` rel16.
        let call16 =
            bsed_lang::assemble_instructions_at("x86_16", 0x1000, ["call 0x1020"]).unwrap();
        assert_eq!(call16, vec![0xe8, 0x1d, 0x00]);
    }

    #[cfg(feature = "x86")]
    #[test]
    fn x86_first_bytes_excludes_unselected_mnemonic_opcodes() {
        register();
        let has_byte = |set: [u64; 4], b: u8| ((set[b as usize / 64] >> (b % 64)) & 1) == 1;

        let add_gpr32 = backend()
            .parse_template("x86_64", "add $r:gpr32, 1")
            .unwrap();
        let fb = add_gpr32.first_bytes();
        for rejected in [0x00u8, 0x01, 0x02, 0x03, 0x04, 0x80] {
            assert!(
                !has_byte(fb, rejected),
                "add $r:gpr32, 1 first_bytes must not include {rejected:#04x}"
            );
        }
        for accepted in [0x05u8, 0x81, 0x83] {
            assert!(
                has_byte(fb, accepted),
                "add $r:gpr32, 1 first_bytes must include {accepted:#04x}"
            );
        }
        let mut out = Vec::new();
        for asm in ["add eax, 1", "add ecx, 1", "add r8d, 1"] {
            let bytes = bsed_lang::assemble_instructions("x86_64", [asm]).unwrap();
            assert!(has_byte(fb, bytes[0]), "first_bytes rejected `{asm}`");
            assert_eq!(add_gpr32.matches(&bytes, &mut out), Some(bytes.len()));
        }

        let add_ecx = backend().parse_template("x86_64", "add ecx, 1").unwrap();
        let fb_ecx = add_ecx.first_bytes();
        assert!(!has_byte(fb_ecx, 0x00));
        assert!(!has_byte(fb_ecx, 0x05));
        assert!(has_byte(fb_ecx, 0x83));

        // Self-XCHG alias (`0x90` == `xchg rax, rax`) must still be admitted.
        let xchg_any = backend().parse_template("x86_64", "xchg $r, $r").unwrap();
        assert!(has_byte(xchg_any.first_bytes(), 0x90));
        assert_eq!(xchg_any.matches(&[0x90], &mut out), Some(1));
    }

    #[cfg(feature = "wasm")]
    #[test]
    fn wasm_wat_memarg_and_v128_round_trip_and_canonical_still_works() {
        register();
        // `i32.load align=2 offset=8` -> align_exp = 1 (2^1 = 2 bytes), offset = 8 -> [0x28, 0x01, 0x08]
        let load_a2 =
            bsed_lang::assemble_instructions("wasm32", ["i32.load align=2 offset=8"]).unwrap();
        assert_eq!(load_a2, vec![0x28, 0x01, 0x08]);
        assert_eq!(
            backend()
                .describe_instruction("wasm32", &load_a2)
                .unwrap()
                .text,
            "i32.load offset=8 align=2"
        );
        // Natural alignment (`align=4` -> exp=2) omits redundant align in WAT output and round-trips.
        let load_nat =
            bsed_lang::assemble_instructions("wasm32", ["i32.load offset=8 align=4"]).unwrap();
        assert_eq!(load_nat, vec![0x28, 0x02, 0x08]);
        let canon = bsed_lang::assemble_instructions("wasm32", ["i32.load [[2,8,0]]"]).unwrap();
        assert_eq!(load_nat, canon);
        assert_eq!(
            backend()
                .describe_instruction("wasm32", &load_nat)
                .unwrap()
                .text,
            "i32.load offset=8"
        );
        // Bare `i32.load` uses natural alignment (4 bytes -> exp=2) and offset 0.
        let load_bare = bsed_lang::assemble_instructions("wasm32", ["i32.load"]).unwrap();
        assert_eq!(load_bare, vec![0x28, 0x02, 0x00]);
        assert_eq!(
            backend()
                .describe_instruction("wasm32", &load_bare)
                .unwrap()
                .text,
            "i32.load"
        );
        // Non-power-of-two alignment is rejected cleanly.
        assert!(bsed_lang::assemble_instructions("wasm32", ["i32.load align=3"]).is_err());

        // `v128.const` single-bracket, WAT lane-typed, and canonical forms produce identical bytes.
        let v_single = bsed_lang::assemble_instructions(
            "wasm32",
            ["v128.const [0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15]"],
        )
        .unwrap();
        let v_wat = bsed_lang::assemble_instructions(
            "wasm32",
            ["v128.const i8x16 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15"],
        )
        .unwrap();
        let v_canon = bsed_lang::assemble_instructions(
            "wasm32",
            ["v128.const [[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15]]"],
        )
        .unwrap();
        assert_eq!(v_single, v_wat);
        assert_eq!(v_wat, v_canon);
        assert_eq!(
            backend()
                .describe_instruction("wasm32", &v_wat)
                .unwrap()
                .text,
            "v128.const i8x16 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15"
        );
        // `i32.const 42` disassembles as idiomatic WAT `i32.const 42` (no `[42]`).
        let c42 = bsed_lang::assemble_instructions("wasm32", ["i32.const 42"]).unwrap();
        assert_eq!(
            backend().describe_instruction("wasm32", &c42).unwrap().text,
            "i32.const 42"
        );

        // Multi-memory WAT round-trips `disasm -> asm` cleanly even when offset=0 and natural align.
        for (raw, expected_wat) in [
            (&[0x28u8, 0x42, 0x01, 0x00][..], "i32.load 1"),
            (
                &[0xfd, 0x54, 0x40, 0x01, 0x00, 0x03][..],
                "v128.load8_lane 1 3",
            ),
        ] {
            let desc = backend().describe_instruction("wasm32", raw).unwrap();
            assert_eq!(desc.text, expected_wat);
            let reencoded =
                bsed_lang::assemble_instructions("wasm32", [desc.text.as_str()]).unwrap();
            assert_eq!(reencoded, raw, "WAT round-trip failed for `{expected_wat}`");
        }

        // Float lane shapes in `v128.const` (`f32x4`, `f64x2`).
        let f32s =
            bsed_lang::assemble_instructions("wasm32", ["v128.const f32x4 1.0 0.0 -1.0 2.0"])
                .unwrap();
        assert_eq!(f32s.len(), 18);
        assert_eq!(&f32s[2..6], &1.0f32.to_le_bytes());

        // Exhaustive check across ALL 111 WebAssembly `memarg` opcodes against spec natural alignment.
        let mut memarg_count = 0usize;
        for op in bsed_isa_wasm::wasm32::OPCODES {
            if !op.fields.first().is_some_and(|f| f.kind == "memarg") {
                continue;
            }
            memarg_count += 1;
            let spec_exp: u64 = match op.mnemonic {
                "v128.load" | "v128.store" => 4,
                "v128.load8x8_s"
                | "v128.load8x8_u"
                | "v128.load16x4_s"
                | "v128.load16x4_u"
                | "v128.load32x2_s"
                | "v128.load32x2_u"
                | "v128.load64_splat"
                | "v128.load64_lane"
                | "v128.store64_lane"
                | "v128.load64_zero"
                | "memory.atomic.wait64" => 3,
                "memory.atomic.notify" | "memory.atomic.wait32" => 2,
                m if m.contains("8_s")
                    || m.contains("8_u")
                    || m.contains("8_splat")
                    || m.contains("8_lane")
                    || m.ends_with("store8")
                    || m.contains("rmw8.") =>
                {
                    0
                }
                m if m.contains("16_s")
                    || m.contains("16_u")
                    || m.contains("16_splat")
                    || m.contains("16_lane")
                    || m.ends_with("store16")
                    || m.contains("rmw16.") =>
                {
                    1
                }
                m if m.contains("32_s")
                    || m.contains("32_u")
                    || m.contains("32_splat")
                    || m.contains("32_lane")
                    || m.contains("32_zero")
                    || m.ends_with("store32")
                    || m.contains("rmw32.")
                    || m.starts_with("i32.")
                    || m.starts_with("f32.") =>
                {
                    2
                }
                m if m.starts_with("i64.") || m.starts_with("f64.") => 3,
                other => panic!("unexpected memarg opcode in exhaustive table: {other}"),
            };
            let (bare, canon) = if op.fields.len() == 1 {
                (
                    op.mnemonic.to_owned(),
                    format!("{} [[{spec_exp},0,0]]", op.mnemonic),
                )
            } else {
                (
                    format!("{} 0", op.mnemonic),
                    format!("{} [[{spec_exp},0,0],0]", op.mnemonic),
                )
            };
            let bare_bytes = bsed_lang::assemble_instructions("wasm32", [bare.as_str()])
                .unwrap_or_else(|e| panic!("bare `{bare}` failed: {e}"));
            let canon_bytes = bsed_lang::assemble_instructions("wasm32", [canon.as_str()])
                .unwrap_or_else(|e| panic!("canon `{canon}` failed: {e}"));
            assert_eq!(
                bare_bytes, canon_bytes,
                "natural alignment mismatch for `{}` (expected exp {spec_exp})",
                op.mnemonic
            );
            let desc = backend()
                .describe_instruction("wasm32", &bare_bytes)
                .unwrap_or_else(|| panic!("describe failed for `{}`", op.mnemonic));
            assert!(
                !desc.text.contains("align="),
                "spec-natural `{}` should omit align= in disasm, got `{}`",
                op.mnemonic,
                desc.text
            );
            assert_eq!(
                desc.text, bare,
                "bare `{}` disasm did not round-trip cleanly",
                op.mnemonic
            );
        }
        assert_eq!(memarg_count, 111);
    }

    #[test]
    fn isa_start_byte_filters_never_prefer_zero_over_small_nonzero_opcode_sets() {
        register();
        let has_zero = |set: [u64; 4]| (set[0] & 1) != 0;
        for (arch, tpl) in [
            ("bpfel", "$d = $s"),
            ("bpfeb", "$d = $s"),
            ("arm64", "add $d, $n, #1"),
            ("riscv64", "mv $d, $s"),
            ("mips32", "subu $d, $s, $t"),
            ("arm32", "add $d, $n, #1"),
        ] {
            let compiled = backend().parse_template(arch, tpl).unwrap();
            let (off, set, min_len) = compiled.start_byte_filter();
            assert!(min_len >= 4 && off < min_len, "{arch} `{tpl}` bad filter");
            assert!(
                !has_zero(set),
                "{arch} `{tpl}` selected a zero-admitting byte at offset {off} instead of a rare non-zero opcode byte"
            );
        }
    }

    #[test]
    fn format_template_value_into_matches_format_template_value() {
        let mut buf = String::new();
        #[cfg(feature = "arm64")]
        for class in ["gpr64", "gpr64sp", "gpr32", "gpr32sp"] {
            for v in 0..=31i128 {
                let expected = backend().format_template_value("arm64", class, v).unwrap();
                assert!(backend().format_template_value_into("arm64", class, v, &mut buf));
                assert_eq!(buf, expected, "arm64 {class} {v}");
            }
        }
        #[cfg(feature = "x86")]
        for class in ["gpr64", "gpr32", "gpr16"] {
            for v in 0..=15i128 {
                let expected = backend().format_template_value("x86_64", class, v).unwrap();
                assert!(backend().format_template_value_into("x86_64", class, v, &mut buf));
                assert_eq!(buf, expected, "x86_64 {class} {v}");
            }
        }
    }
}
