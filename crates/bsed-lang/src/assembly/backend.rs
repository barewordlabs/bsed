//! Pluggable instruction-template and disassembly backend for `bsed-lang`.
//!
//! Standalone Apache-2.0 `bsed-lang` ships with zero ISA dependencies
//! linked. Hosts that support backtick assembly patterns register an
//! [`AssemblyBackend`] implementation via [`register_assembly_backend`].

use std::{
    fmt, io,
    sync::{Arc, OnceLock},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ArchitectureInfo {
    pub key: &'static str,
    pub family: &'static str,
    pub alignment: usize,
    pub is_a64: bool,
    pub is_wasm: bool,
    pub is_x86_64: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClassKind {
    Register,
    Integer,
    Other,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ClassInfo {
    pub name: &'static str,
    pub kind: ClassKind,
    pub summary: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum TemplatePosition {
    Fixed,
    InstructionRelative,
    WrappingInstructionRelative {
        bits: u8,
    },
    Relative {
        bias: i128,
        pre_align_bias: i128,
        align_bits: u32,
        region_bits: u32,
        wrap_bits: u32,
        low_wrap_bits: u32,
        bank_bits: u32,
    },
    PageRelative {
        shift: u8,
    },
}

impl TemplatePosition {
    #[must_use]
    pub fn is_position_dependent(self) -> bool {
        self != Self::Fixed
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct TemplateDomain {
    pub min: i128,
    pub max: i128,
    pub step: i128,
    pub exact: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct TemplateClassDomain {
    pub class: &'static str,
    pub domain: TemplateDomain,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TemplateHoleSpec {
    pub name: String,
    pub classes: Vec<&'static str>,
    pub position: Option<TemplatePosition>,
    pub domains: Vec<TemplateClassDomain>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MatchedOperand {
    pub class: &'static str,
    pub value: i128,
    pub position: TemplatePosition,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EncodeOperand {
    pub class: &'static str,
    pub value: i128,
    pub position: TemplatePosition,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DescribedInstruction {
    pub text: String,
    pub len: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum InstructionDecodeOutcome {
    Decoded(u64),
    Truncated,
    Unknown(String),
    Unsupported,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BackendTemplateError {
    pub message: String,
    pub nearest_mnemonics: Vec<String>,
}

pub trait CompiledTemplate: Send + Sync + fmt::Debug {
    fn holes(&self) -> &[TemplateHoleSpec];
    fn encode(&self, values: &[EncodeOperand]) -> Result<Vec<Vec<u8>>, BackendTemplateError>;
    /// Zero-allocation fast path appending the shortest, lexicographically
    /// smallest encoding (matching `sorted_forms(encode(values))[0]`) directly
    /// into `out`. Returns `Ok(false)` when no encoding matched.
    fn encode_first_into(
        &self,
        values: &[EncodeOperand],
        out: &mut Vec<u8>,
    ) -> Result<bool, BackendTemplateError> {
        let encodings = self.encode(values)?;
        let Some(best) = encodings
            .iter()
            .min_by(|a, b| a.len().cmp(&b.len()).then_with(|| a.cmp(b)))
        else {
            return Ok(false);
        };
        out.extend_from_slice(best);
        Ok(true)
    }
    fn matches(&self, input: &[u8], out: &mut Vec<MatchedOperand>) -> Option<usize>;
    /// Match without extracting operand values (for capture-free span scans).
    fn matches_only(&self, input: &[u8]) -> Option<usize> {
        let mut scratch = Vec::new();
        self.matches(input, &mut scratch)
    }
    fn could_match(&self, bytes: &[u8]) -> bool;
    fn first_bytes(&self) -> [u64; 4];
    /// Most selective fixed-offset byte filter across matching instructions:
    /// `(offset, allowed_bytes, min_len)` where every matching instruction has
    /// length `>= min_len` and `bytes[offset]` in `allowed_bytes` (`offset < min_len`).
    fn start_byte_filter(&self) -> (usize, [u64; 4], usize) {
        (0, self.first_bytes(), 1)
    }
    fn wasm_address_width_independent(&self) -> bool;
}

pub trait InstructionStreamReader {
    fn next_len(&mut self) -> io::Result<InstructionDecodeOutcome>;
    fn wildcard_table_len(
        &mut self,
        check: &mut dyn FnMut(&[u8]) -> bool,
    ) -> io::Result<Option<u64>>;
}

pub trait AssemblyBackend: Send + Sync {
    fn target_names(&self) -> Vec<&'static str>;
    fn parse_architecture(&self, name: &str) -> Option<ArchitectureInfo>;
    fn template_classes(&self, arch_key: &str) -> &'static [&'static str];
    fn template_class_info(&self, arch_key: &str, class: &str) -> Option<ClassInfo>;
    fn format_template_value(&self, arch_key: &str, class: &str, value: i128) -> Option<String>;
    /// Zero-allocation variant of [`Self::format_template_value`] writing into
    /// a reusable caller buffer `out`. Returns `true` when `value` formatted.
    fn format_template_value_into(
        &self,
        arch_key: &str,
        class: &str,
        value: i128,
        out: &mut String,
    ) -> bool {
        out.clear();
        if let Some(text) = self.format_template_value(arch_key, class, value) {
            out.push_str(&text);
            true
        } else {
            false
        }
    }
    fn parse_template_value(&self, arch_key: &str, class: &str, text: &str) -> Option<i128>;
    fn template_target(
        &self,
        position: TemplatePosition,
        address: u64,
        value: i128,
    ) -> Option<i128>;
    fn template_value_for_target(
        &self,
        position: TemplatePosition,
        address: u64,
        target: i128,
    ) -> Option<i128>;
    fn parse_template(
        &self,
        arch_key: &str,
        text: &str,
    ) -> Result<Arc<dyn CompiledTemplate>, BackendTemplateError>;
    fn parse_template_at(
        &self,
        arch_key: &str,
        text: &str,
        address: u64,
    ) -> Result<Arc<dyn CompiledTemplate>, BackendTemplateError>;
    fn template_instruction_len(&self, arch_key: &str, bytes: &[u8]) -> InstructionDecodeOutcome;
    fn new_instruction_reader<'a>(
        &self,
        arch_key: &str,
        input: Box<dyn io::Read + 'a>,
    ) -> Box<dyn InstructionStreamReader + 'a>;
    fn describe_instruction(&self, arch_key: &str, bytes: &[u8]) -> Option<DescribedInstruction>;
    /// Disassemble one instruction located at virtual address `address` so
    /// PC-relative branch and load targets format in `address` coordinates.
    fn describe_instruction_at(
        &self,
        arch_key: &str,
        bytes: &[u8],
        address: u64,
    ) -> Option<DescribedInstruction> {
        let _ = address;
        self.describe_instruction(arch_key, bytes)
    }
    /// Disassemble one instruction at `address` into a reusable caller buffer
    /// `out`, returning the consumed byte length without per-instruction heap
    /// allocations when the backend supports buffered formatting.
    fn describe_instruction_at_into(
        &self,
        arch_key: &str,
        bytes: &[u8],
        address: u64,
        out: &mut String,
    ) -> Option<usize> {
        out.clear();
        let described = self.describe_instruction_at(arch_key, bytes, address)?;
        out.push_str(&described.text);
        Some(described.len)
    }

    /// Zero-allocation fast path for converting a bound operand `value` from
    /// class `from` (or plain integer when `None`) to class `to` on `arch_key`.
    /// Returns `Some(result)` when decided directly without string formatting,
    /// or `None` to fall back to format+parse equivalence.
    fn convert_template_value(
        &self,
        _arch_key: &str,
        _from: Option<&str>,
        _value: i128,
        _to: &str,
    ) -> Option<Option<i128>> {
        None
    }

    fn encode_nop(&self, arch_key: &str, count: usize) -> Result<Vec<u8>, String>;
}

static BACKEND: OnceLock<&'static dyn AssemblyBackend> = OnceLock::new();

/// Register the global assembly backend used for backtick assembly atoms.
/// Safe to call multiple times; the first registered backend remains active.
pub fn register_assembly_backend(backend: &'static dyn AssemblyBackend) {
    let _ = BACKEND.set(backend);
}

/// Register the global assembly backend, returning `Err(existing)` if another
/// backend was already registered.
pub fn try_register_assembly_backend(
    backend: &'static dyn AssemblyBackend,
) -> Result<(), &'static dyn AssemblyBackend> {
    BACKEND.set(backend).map_err(|_| *BACKEND.get().unwrap())
}

#[must_use]
pub fn active_backend() -> Option<&'static dyn AssemblyBackend> {
    BACKEND.get().copied()
}
