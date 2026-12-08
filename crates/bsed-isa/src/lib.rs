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
    fn parse(name: &str) -> Option<Self> {
        let lower = name.trim().to_ascii_lowercase();
        match lower.as_str() {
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
            "arm64e" => Some(Self::Arm64e),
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
    ) -> Option<u64> {
        match position {
            TemplatePosition::Fixed => None,
            TemplatePosition::Relative { .. } => fixed::target(position, address, value),
            _ => {
                #[cfg(feature = "x86")]
                if let Some(target) = x86::target(position, address, value) {
                    return Some(target);
                }
                #[cfg(feature = "arm64")]
                if let Some(target) = arm64::target(position, address, value) {
                    return Some(target);
                }
                #[cfg(feature = "arm32")]
                if let Some(target) = arm32::target(position, address, value) {
                    return Some(target);
                }
                let _ = (address, value);
                None
            }
        }
    }

    fn template_value_for_target(
        &self,
        position: TemplatePosition,
        address: u64,
        target: u64,
    ) -> Option<i128> {
        match position {
            TemplatePosition::Fixed => None,
            TemplatePosition::Relative { .. } => fixed::value_for_target(position, address, target),
            _ => {
                #[cfg(feature = "x86")]
                if let Some(value) = x86::value_for_target(position, address, target) {
                    return Some(value);
                }
                #[cfg(feature = "arm64")]
                if let Some(value) = arm64::value_for_target(position, address, target) {
                    return Some(value);
                }
                #[cfg(feature = "arm32")]
                if let Some(value) = arm32::value_for_target(position, address, target) {
                    return Some(value);
                }
                let _ = (address, target);
                None
            }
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
        let arch = Arch::parse(arch_key)?;
        match arch {
            #[cfg(feature = "x86")]
            Arch::X86_16 | Arch::X86 | Arch::X86_64 => x86::describe(arch.key(), bytes),
            #[cfg(feature = "arm32")]
            Arch::Arm32 => arm32::describe(arm32::Mode::Arm, arm32::Endian::Little, bytes),
            #[cfg(feature = "arm32")]
            Arch::Arm32Be => arm32::describe(arm32::Mode::Arm, arm32::Endian::Big, bytes),
            #[cfg(feature = "arm32")]
            Arch::Thumb => arm32::describe(arm32::Mode::Thumb, arm32::Endian::Little, bytes),
            #[cfg(feature = "arm32")]
            Arch::ThumbBe => arm32::describe(arm32::Mode::Thumb, arm32::Endian::Big, bytes),
            #[cfg(feature = "arm64")]
            Arch::Arm64 | Arch::Arm64e => arm64::describe(bytes),
            #[cfg(feature = "wasm")]
            Arch::Wasm32 => wasm::describe(false, bytes),
            #[cfg(feature = "wasm")]
            Arch::Wasm64 => wasm::describe(true, bytes),
            Arch::Fixed(_, profile) => profile.describe(bytes, 0),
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
}
