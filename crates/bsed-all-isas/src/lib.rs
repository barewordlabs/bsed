//! Extended 25-family assembly backend (`bsed-isa` mainstream 8 + 17 opt-in ISAs).
use std::{io::Read, sync::Arc};

use bsed_isa::{
    fixed,
    stream::{BufferedInstructionReader, UnsupportedInstructionReader},
};
use bsed_lang::{
    ArchitectureInfo, AssemblyBackend, BackendTemplateError, ClassInfo, CompiledTemplate,
    DescribedInstruction, InstructionDecodeOutcome, InstructionStreamReader, TemplatePosition,
    register_assembly_backend,
};

mod catalog;

static ALL_ISA_BACKEND: AllIsaBackend = AllIsaBackend;

/// Register all 25 processor families (8 mainstream + 17 opt-in) with `bsed-lang`.
pub fn register() {
    register_assembly_backend(&ALL_ISA_BACKEND);
}

struct AllIsaBackend;

impl AllIsaBackend {
    fn resolve_extra(arch: &str) -> Option<(&'static str, fixed::CodecProfile)> {
        let trimmed = arch.trim();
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
        catalog::resolve(lower)
    }
}

impl AssemblyBackend for AllIsaBackend {
    fn target_names(&self) -> Vec<&'static str> {
        let mut names = bsed_isa::backend().target_names();
        catalog::target_names(&mut names);
        names
    }

    fn parse_architecture(&self, name: &str) -> Option<ArchitectureInfo> {
        if let Some(info) = bsed_isa::backend().parse_architecture(name) {
            return Some(info);
        }
        let (key, profile) = Self::resolve_extra(name)?;
        Some(ArchitectureInfo {
            key,
            family: key,
            alignment: profile.alignment(),
            is_a64: false,
            is_wasm: false,
            is_x86_64: false,
        })
    }

    fn template_classes(&self, arch_key: &str) -> &'static [&'static str] {
        let base = bsed_isa::backend().template_classes(arch_key);
        if !base.is_empty() {
            return base;
        }
        Self::resolve_extra(arch_key).map_or(&[], |(_, profile)| profile.classes())
    }

    fn template_class_info(&self, arch_key: &str, class: &str) -> Option<ClassInfo> {
        if let Some(info) = bsed_isa::backend().template_class_info(arch_key, class) {
            return Some(info);
        }
        Self::resolve_extra(arch_key).and_then(|(_, profile)| profile.class_info(class))
    }

    fn format_template_value(&self, arch_key: &str, class: &str, value: i128) -> Option<String> {
        if let Some(val) = bsed_isa::backend().format_template_value(arch_key, class, value) {
            return Some(val);
        }
        Self::resolve_extra(arch_key).and_then(|(_, profile)| profile.format_value(class, value))
    }

    fn format_template_value_into(
        &self,
        arch_key: &str,
        class: &str,
        value: i128,
        out: &mut String,
    ) -> bool {
        if bsed_isa::backend().parse_architecture(arch_key).is_some() {
            return bsed_isa::backend().format_template_value_into(arch_key, class, value, out);
        }
        out.clear();
        if let Some(val) = Self::resolve_extra(arch_key)
            .and_then(|(_, profile)| profile.format_value(class, value))
        {
            out.push_str(&val);
            true
        } else {
            false
        }
    }

    fn parse_template_value(&self, arch_key: &str, class: &str, text: &str) -> Option<i128> {
        if let Some(val) = bsed_isa::backend().parse_template_value(arch_key, class, text) {
            return Some(val);
        }
        Self::resolve_extra(arch_key).and_then(|(_, profile)| profile.parse_value(class, text))
    }

    fn template_target(
        &self,
        position: TemplatePosition,
        address: u64,
        value: i128,
    ) -> Option<i128> {
        bsed_isa::backend().template_target(position, address, value)
    }

    fn template_value_for_target(
        &self,
        position: TemplatePosition,
        address: u64,
        target: i128,
    ) -> Option<i128> {
        bsed_isa::backend().template_value_for_target(position, address, target)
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
        if bsed_isa::backend().parse_architecture(arch_key).is_some() {
            return bsed_isa::backend().parse_template_at(arch_key, text, address);
        }
        let (_, profile) = Self::resolve_extra(arch_key).ok_or_else(|| BackendTemplateError {
            message: format!("unknown assembly architecture `{arch_key}`"),
            nearest_mnemonics: Vec::new(),
        })?;
        profile.parse_template_at(text, address)
    }

    fn template_instruction_len(&self, arch_key: &str, bytes: &[u8]) -> InstructionDecodeOutcome {
        if bsed_isa::backend().parse_architecture(arch_key).is_some() {
            return bsed_isa::backend().template_instruction_len(arch_key, bytes);
        }
        let Some((_, profile)) = Self::resolve_extra(arch_key) else {
            return InstructionDecodeOutcome::Unsupported;
        };
        profile.instruction_len(bytes)
    }

    fn new_instruction_reader<'a>(
        &self,
        arch_key: &str,
        input: Box<dyn Read + 'a>,
    ) -> Box<dyn InstructionStreamReader + 'a> {
        if bsed_isa::backend().parse_architecture(arch_key).is_some() {
            return bsed_isa::backend().new_instruction_reader(arch_key, input);
        }
        let Some((key, _)) = Self::resolve_extra(arch_key) else {
            return Box::new(UnsupportedInstructionReader);
        };
        Box::new(BufferedInstructionReader::new(
            &ALL_ISA_BACKEND,
            key,
            false,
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
        if bsed_isa::backend().parse_architecture(arch_key).is_some() {
            return bsed_isa::backend().describe_instruction_at(arch_key, bytes, address);
        }
        Self::resolve_extra(arch_key).and_then(|(_, profile)| profile.describe(bytes, address))
    }

    fn describe_instruction_at_into(
        &self,
        arch_key: &str,
        bytes: &[u8],
        address: u64,
        out: &mut String,
    ) -> Option<usize> {
        if bsed_isa::backend().parse_architecture(arch_key).is_some() {
            return bsed_isa::backend().describe_instruction_at_into(arch_key, bytes, address, out);
        }
        Self::resolve_extra(arch_key)
            .and_then(|(_, profile)| profile.describe_into(bytes, address, out))
    }

    fn convert_template_value(
        &self,
        arch_key: &str,
        from: Option<&str>,
        value: i128,
        to: &str,
    ) -> Option<Option<i128>> {
        bsed_isa::backend().convert_template_value(arch_key, from, value, to)
    }

    fn encode_nop(&self, arch_key: &str, count: usize) -> Result<Vec<u8>, String> {
        if bsed_isa::backend().parse_architecture(arch_key).is_some() {
            return bsed_isa::backend().encode_nop(arch_key, count);
        }
        let (_, profile) = Self::resolve_extra(arch_key)
            .ok_or_else(|| format!("unknown architecture `{arch_key}`"))?;
        profile.encode_nop(count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_all_advertised_aliases_and_rejects_unknown_stream() {
        register();
        let mut reader = ALL_ISA_BACKEND.new_instruction_reader(
            "nonexistent_arch",
            Box::new(std::io::Cursor::new([0x90u8; 4])),
        );
        assert!(matches!(
            reader.next_len().unwrap(),
            InstructionDecodeOutcome::Unsupported
        ));

        for alias in [
            #[cfg(feature = "xtensa")]
            "esp32",
            #[cfg(feature = "xtensa")]
            "esp32s2",
            #[cfg(feature = "xtensa")]
            "esp32s3",
            #[cfg(feature = "xtensa")]
            "esp8266",
            #[cfg(feature = "pic")]
            "pic",
            #[cfg(feature = "v850")]
            "rh850",
            #[cfg(feature = "hexagon")]
            "q6",
            #[cfg(feature = "arc")]
            "arcompact",
            #[cfg(feature = "mcs51")]
            "i8051",
            #[cfg(feature = "loongarch")]
            "loongarch64",
            #[cfg(feature = "sparc")]
            "sparcv8",
        ] {
            assert!(
                ALL_ISA_BACKEND.parse_architecture(alias).is_some(),
                "expected alias `{alias}` to resolve"
            );
        }

        #[cfg(feature = "xtensa")]
        {
            // Density/windowed instructions unlocked on esp32 and default xtensa.
            let bytes = bsed_lang::assemble_instructions("esp32", ["nop.n"]).unwrap();
            assert_eq!(bytes.len(), 2);
            let generic = bsed_lang::assemble_instructions("xtensa", ["nop.n"]).unwrap();
            assert_eq!(generic, bytes);
        }

        #[cfg(feature = "loongarch")]
        {
            // FPU/LSX instructions unlocked on default loongarch64.
            let fp =
                bsed_lang::assemble_instructions("loongarch64", ["fadd.s $f0, $f1, $f2"]).unwrap();
            assert_eq!(fp.len(), 4);
        }

        #[cfg(feature = "mos6502")]
        {
            // 6502 `$1234` and `#$ff` literals pass through bsed-lang's template scanner.
            let imm = bsed_lang::assemble_instructions("mos6502", ["lda #$ff"]).unwrap();
            assert_eq!(imm, [0xa9, 0xff]);
            let abs = bsed_lang::assemble_instructions("mos6502", ["lda $1234"]).unwrap();
            assert_eq!(abs, [0xad, 0x34, 0x12]);
        }

        #[cfg(feature = "arc")]
        {
            // Verify repacked ARC32 LE & BE binary tables load and round-trip cleanly.
            for arch in ["arc32", "arc32be"] {
                let nop = bsed_lang::assemble_instructions(arch, ["nop_s"]).unwrap();
                assert_eq!(nop.len(), 2, "{arch} nop_s length");
                let desc = ALL_ISA_BACKEND
                    .describe_instruction(arch, &nop)
                    .expect("arc32 nop_s should disassemble");
                assert_eq!(desc.len, 2);
            }
        }

        #[cfg(feature = "amdgpu")]
        {
            // Verify repacked AMDGPU binary tables load and round-trip cleanly.
            let nop = bsed_lang::assemble_instructions("amdgpu", ["s_nop 0"]).unwrap();
            assert_eq!(nop.len(), 4);
            let desc = ALL_ISA_BACKEND
                .describe_instruction("amdgpu", &nop)
                .expect("amdgpu s_nop 0 should disassemble");
            assert_eq!(desc.len, 4);
            assert!(desc.text.contains("s_nop"), "{}", desc.text);
            let mut buf = String::new();
            let into_len = ALL_ISA_BACKEND
                .describe_instruction_at_into("amdgpu", &nop, 0, &mut buf)
                .expect("amdgpu describe_into should succeed");
            assert_eq!(into_len, desc.len);
            assert_eq!(buf, desc.text);
        }

        // Verify `convert_template_value` delegates built-in ARM64 fast conversions.
        assert_eq!(
            ALL_ISA_BACKEND.convert_template_value("arm64", Some("gpr64"), 1, "gpr64sp"),
            Some(Some(1))
        );
        assert_eq!(
            ALL_ISA_BACKEND.convert_template_value("arm64", Some("gpr64"), 31, "gpr64sp"),
            Some(None)
        );
    }
}
