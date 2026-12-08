use std::{
    cell::RefCell,
    sync::{Arc, OnceLock},
};

use bsed_isa_x86 as codec;
use bsed_lang::{
    BackendTemplateError, ClassInfo, ClassKind, CompiledTemplate, DescribedInstruction,
    EncodeOperand, InstructionDecodeOutcome, MatchedOperand, TemplateClassDomain, TemplateDomain,
    TemplateHoleSpec, TemplatePosition,
};

pub(crate) fn mode(arch_key: &str) -> Option<codec::Mode> {
    match arch_key {
        "x86_16" => Some(codec::Mode::Mode16),
        "x86" => Some(codec::Mode::Mode32),
        "x86_64" => Some(codec::Mode::Mode64),
        _ => None,
    }
}

fn map_position(position: codec::Position) -> TemplatePosition {
    match position {
        codec::Position::Fixed => TemplatePosition::Fixed,
        codec::Position::InstructionRelative => TemplatePosition::InstructionRelative,
        codec::Position::WrappingInstructionRelative { bits } => {
            TemplatePosition::WrappingInstructionRelative { bits }
        }
        codec::Position::PageRelative { shift } => TemplatePosition::PageRelative { shift },
    }
}

fn map_domain(domain: codec::Domain) -> TemplateDomain {
    TemplateDomain {
        min: domain.min,
        max: domain.max,
        step: domain.step,
        exact: domain.exact,
    }
}

fn map_error(error: codec::AssembleError) -> BackendTemplateError {
    let nearest_mnemonics = match &error {
        codec::AssembleError::UnknownMnemonic { nearest, .. } => nearest.clone(),
        _ => Vec::new(),
    };
    BackendTemplateError {
        message: error.to_string(),
        nearest_mnemonics,
    }
}

pub(crate) fn classes() -> &'static [&'static str] {
    static NAMES: OnceLock<Vec<&'static str>> = OnceLock::new();
    NAMES.get_or_init(|| codec::OperandClass::names().collect())
}

pub(crate) fn class_info(class: &str) -> Option<ClassInfo> {
    let class = codec::OperandClass::from_name(class)?;
    let kind = if class.is_register() {
        ClassKind::Register
    } else if class.is_integer() {
        ClassKind::Integer
    } else {
        ClassKind::Other
    };
    Some(ClassInfo {
        name: class.name(),
        kind,
        summary: class.summary(),
    })
}

pub(crate) fn format_value(class: &str, value: i128) -> Option<String> {
    codec::OperandClass::from_name(class)?.format_value(value)
}

pub(crate) fn parse_value(class: &str, text: &str) -> Option<i128> {
    codec::OperandClass::from_name(class)?.parse_value(text)
}

pub(crate) fn target(position: TemplatePosition, address: u64, value: i128) -> Option<u64> {
    let pos = match position {
        TemplatePosition::Fixed => codec::Position::Fixed,
        TemplatePosition::InstructionRelative => codec::Position::InstructionRelative,
        TemplatePosition::WrappingInstructionRelative { bits } => {
            codec::Position::WrappingInstructionRelative { bits }
        }
        TemplatePosition::PageRelative { shift } => codec::Position::PageRelative { shift },
        TemplatePosition::Relative { .. } => return None,
    };
    pos.target(address, value)
}

pub(crate) fn value_for_target(
    position: TemplatePosition,
    address: u64,
    target_addr: u64,
) -> Option<i128> {
    let pos = match position {
        TemplatePosition::Fixed => codec::Position::Fixed,
        TemplatePosition::InstructionRelative => codec::Position::InstructionRelative,
        TemplatePosition::WrappingInstructionRelative { bits } => {
            codec::Position::WrappingInstructionRelative { bits }
        }
        TemplatePosition::PageRelative { shift } => codec::Position::PageRelative { shift },
        TemplatePosition::Relative { .. } => return None,
    };
    pos.value_for_target(address, target_addr)
}

pub(crate) fn parse_template_at(
    arch_key: &'static str,
    text: &str,
    address: u64,
) -> Result<Arc<dyn CompiledTemplate>, BackendTemplateError> {
    let exec_mode = mode(arch_key).ok_or_else(|| BackendTemplateError {
        message: format!("unknown x86 architecture `{arch_key}`"),
        nearest_mnemonics: Vec::new(),
    })?;
    let template =
        codec::Template::parse_at_in_mode(text, address, exec_mode).map_err(map_error)?;
    let holes = template
        .holes()
        .iter()
        .map(|hole| TemplateHoleSpec {
            name: hole.name().to_owned(),
            classes: hole.classes().iter().map(|c| c.name()).collect(),
            position: hole.position().map(map_position),
            domains: hole
                .domains()
                .iter()
                .map(|entry| TemplateClassDomain {
                    class: entry.class.name(),
                    domain: map_domain(entry.domain),
                })
                .collect(),
        })
        .collect();
    Ok(Arc::new(X86Template {
        arch_key,
        template,
        holes,
    }))
}

pub(crate) fn instruction_len(arch_key: &str, bytes: &[u8]) -> InstructionDecodeOutcome {
    let Some(exec_mode) = mode(arch_key) else {
        return InstructionDecodeOutcome::Unsupported;
    };
    match codec::decode(bytes, exec_mode) {
        Ok(decoded) => InstructionDecodeOutcome::Decoded(decoded.length as u64),
        Err(codec::DecodeError::Truncated) => InstructionDecodeOutcome::Truncated,
        Err(other) => InstructionDecodeOutcome::Unknown(format!("{other:?}")),
    }
}

pub(crate) fn describe(arch_key: &str, bytes: &[u8]) -> Option<DescribedInstruction> {
    let described = codec::describe_in_mode(bytes, mode(arch_key)?)?;
    Some(DescribedInstruction {
        text: described.text,
        len: described.len,
    })
}

pub(crate) fn encode_nop(count: usize) -> Result<Vec<u8>, String> {
    Ok(vec![0x90; count])
}

thread_local! {
    static SCRATCH: RefCell<Vec<codec::OperandValue>> = const { RefCell::new(Vec::new()) };
}

#[derive(Debug)]
struct X86Template {
    arch_key: &'static str,
    template: codec::Template,
    holes: Vec<TemplateHoleSpec>,
}

impl CompiledTemplate for X86Template {
    fn holes(&self) -> &[TemplateHoleSpec] {
        &self.holes
    }

    fn encode(&self, values: &[EncodeOperand]) -> Result<Vec<Vec<u8>>, BackendTemplateError> {
        let mapped = values
            .iter()
            .map(|value| {
                codec::OperandClass::from_name(value.class)
                    .map(|class| codec::OperandValue::new(class, value.value))
                    .ok_or_else(|| BackendTemplateError {
                        message: format!(
                            "`{}` is not a {} operand class",
                            value.class, self.arch_key
                        ),
                        nearest_mnemonics: Vec::new(),
                    })
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(self
            .template
            .encode(&mapped)
            .map_err(map_error)?
            .iter()
            .map(|encoded| encoded.bytes().to_vec())
            .collect())
    }

    fn matches(&self, input: &[u8], out: &mut Vec<MatchedOperand>) -> Option<usize> {
        SCRATCH.with_borrow_mut(|scratch| {
            let length = self.template.matches(input, scratch)?;
            out.clear();
            out.extend(scratch.iter().map(|value| MatchedOperand {
                class: value.class.name(),
                value: value.value,
                position: map_position(value.position),
            }));
            Some(length)
        })
    }

    fn could_match(&self, bytes: &[u8]) -> bool {
        self.template.could_match(bytes)
    }

    fn first_bytes(&self) -> [u64; 4] {
        self.template.first_bytes()
    }

    fn wasm_address_width_independent(&self) -> bool {
        false
    }
}
