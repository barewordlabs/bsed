//! Extended 24-family assembly backend (`bsed-isa` mainstream 7 + 17 opt-in ISAs).
use std::{
    io::{self, Read},
    sync::Arc,
};

use bsed_lang::{
    ArchitectureInfo, AssemblyBackend, BackendTemplateError, ClassInfo, CompiledTemplate,
    DescribedInstruction, InstructionDecodeOutcome, InstructionStreamReader, TemplatePosition,
    register_assembly_backend,
};

mod catalog;
#[path = "../../bsed-isa/src/fixed.rs"]
mod fixed;

static ALL_ISA_BACKEND: AllIsaBackend = AllIsaBackend;

/// Register all 24 processor families (7 mainstream + 17 opt-in) with `bsed-lang`.
pub fn register() {
    register_assembly_backend(&ALL_ISA_BACKEND);
}

struct AllIsaBackend;

impl AllIsaBackend {
    fn resolve_extra(arch: &str) -> Option<(&'static str, fixed::CodecProfile)> {
        catalog::resolve(&arch.trim().to_ascii_lowercase())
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
    ) -> Option<u64> {
        bsed_isa::backend().template_target(position, address, value)
    }

    fn template_value_for_target(
        &self,
        position: TemplatePosition,
        address: u64,
        target: u64,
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
        let key = Self::resolve_extra(arch_key)
            .map(|(k, _)| k)
            .unwrap_or("x86_64");
        Box::new(ExtraInstructionReader::new(key, input))
    }

    fn describe_instruction(&self, arch_key: &str, bytes: &[u8]) -> Option<DescribedInstruction> {
        if bsed_isa::backend().parse_architecture(arch_key).is_some() {
            return bsed_isa::backend().describe_instruction(arch_key, bytes);
        }
        Self::resolve_extra(arch_key).and_then(|(_, profile)| profile.describe(bytes, 0))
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

const LOOKAHEAD: usize = 64;

struct ExtraInstructionReader<'a> {
    arch_key: &'static str,
    input: Box<dyn Read + 'a>,
    buf: Box<[u8]>,
    start: usize,
    end: usize,
    eof: bool,
}

impl<'a> ExtraInstructionReader<'a> {
    fn new(arch_key: &'static str, input: Box<dyn Read + 'a>) -> Self {
        Self {
            arch_key,
            input,
            buf: vec![0; 64 * 1024].into_boxed_slice(),
            start: 0,
            end: 0,
            eof: false,
        }
    }

    fn window(&mut self) -> io::Result<&[u8]> {
        if self.end - self.start < LOOKAHEAD && !self.eof {
            self.buf.copy_within(self.start..self.end, 0);
            self.end -= self.start;
            self.start = 0;
            while self.end < LOOKAHEAD {
                match self.input.read(&mut self.buf[self.end..]) {
                    Ok(0) => {
                        self.eof = true;
                        break;
                    }
                    Ok(n) => self.end += n,
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    Err(e) => return Err(e),
                }
            }
        }
        Ok(&self.buf[self.start..self.end.min(self.start + LOOKAHEAD)])
    }
}

impl InstructionStreamReader for ExtraInstructionReader<'_> {
    fn next_len(&mut self) -> io::Result<InstructionDecodeOutcome> {
        let arch_key = self.arch_key;
        let bytes = self.window()?;
        if bytes.is_empty() {
            return Ok(InstructionDecodeOutcome::Truncated);
        }
        let outcome = ALL_ISA_BACKEND.template_instruction_len(arch_key, bytes);
        if let InstructionDecodeOutcome::Decoded(n) = outcome {
            self.start += n as usize;
        }
        Ok(outcome)
    }

    fn wildcard_table_len(
        &mut self,
        _check: &mut dyn FnMut(&[u8]) -> bool,
    ) -> io::Result<Option<u64>> {
        Ok(None)
    }
}
