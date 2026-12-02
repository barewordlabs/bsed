use std::{cell::RefCell, sync::Arc};

use carve_isa_arm64 as codec;
use carve_lang::{
    BackendTemplateError, ClassInfo, ClassKind, CompiledTemplate, DescribedInstruction,
    EncodeOperand, InstructionDecodeOutcome, MatchedOperand, TemplateClassDomain, TemplateDomain,
    TemplateHoleSpec, TemplatePosition,
};

fn map_position(position: codec::Position) -> TemplatePosition {
    match position {
        codec::Position::Fixed => TemplatePosition::Fixed,
        codec::Position::InstructionRelative => TemplatePosition::InstructionRelative,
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
        codec::AssembleError::UnknownMnemonic { nearest, .. } => {
            nearest.iter().map(|name| (*name).to_owned()).collect()
        }
        _ => Vec::new(),
    };
    BackendTemplateError {
        message: error.to_string(),
        nearest_mnemonics,
    }
}

pub(crate) fn classes() -> &'static [&'static str] {
    codec::OperandClass::names()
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
        TemplatePosition::PageRelative { shift } => codec::Position::PageRelative { shift },
        _ => return None,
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
        TemplatePosition::PageRelative { shift } => codec::Position::PageRelative { shift },
        _ => return None,
    };
    pos.value_for_target(address, target_addr)
}

pub(crate) fn parse_template_at(
    arch_key: &'static str,
    text: &str,
    address: u64,
) -> Result<Arc<dyn CompiledTemplate>, BackendTemplateError> {
    let template = codec::Template::parse_at(text, address).map_err(map_error)?;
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
    Ok(Arc::new(Arm64Template {
        arch_key,
        template,
        holes,
    }))
}

pub(crate) fn instruction_len(bytes: &[u8]) -> InstructionDecodeOutcome {
    let Some(raw) = bytes.get(..4) else {
        return InstructionDecodeOutcome::Truncated;
    };
    let word = u32::from_le_bytes(raw.try_into().expect("4 bytes"));
    match codec::decode(word) {
        Ok(_) => InstructionDecodeOutcome::Decoded(4),
        Err(error) => InstructionDecodeOutcome::Unknown(format!("{error:?}")),
    }
}

pub(crate) fn describe(bytes: &[u8]) -> Option<DescribedInstruction> {
    let word = u32::from_le_bytes(bytes.get(..4)?.try_into().ok()?);
    let described = codec::describe(word)?;
    Some(DescribedInstruction {
        text: described.text,
        len: 4,
    })
}

pub(crate) fn encode_nop(count: usize) -> Result<Vec<u8>, String> {
    if !count.is_multiple_of(4) {
        return Err(format!(
            "ARM64 NOP fill length ({count}) must be a multiple of 4 bytes"
        ));
    }
    let mut out = Vec::with_capacity(count);
    for _ in 0..(count / 4) {
        out.extend_from_slice(&[0x1f, 0x20, 0x03, 0xd5]);
    }
    Ok(out)
}

thread_local! {
    static SCRATCH: RefCell<Vec<codec::OperandValue>> = const { RefCell::new(Vec::new()) };
}

#[derive(Debug)]
struct Arm64Template {
    arch_key: &'static str,
    template: codec::Template,
    holes: Vec<TemplateHoleSpec>,
}

impl CompiledTemplate for Arm64Template {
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
            .into_iter()
            .map(|word| word.to_le_bytes().to_vec())
            .collect())
    }

    fn matches(&self, input: &[u8], out: &mut Vec<MatchedOperand>) -> Option<usize> {
        let word = u32::from_le_bytes(input.get(..4)?.try_into().ok()?);
        SCRATCH.with_borrow_mut(|scratch| {
            if !self.template.matches(word, scratch) {
                return None;
            }
            out.clear();
            out.extend(scratch.iter().map(|value| MatchedOperand {
                class: value.class.name(),
                value: value.value,
                position: map_position(value.position),
            }));
            Some(4)
        })
    }

    fn could_match(&self, bytes: &[u8]) -> bool {
        bytes
            .get(..4)
            .and_then(|word| word.try_into().ok())
            .is_some_and(|word| self.template.could_match(u32::from_le_bytes(word)))
    }

    fn first_bytes(&self) -> [u64; 4] {
        let mut set = [0u64; 4];
        for byte in 0..=255u32 {
            if self
                .template
                .word_filters()
                .iter()
                .any(|&(mask, value)| byte & mask & 0xff == value & 0xff)
            {
                set[byte as usize / 64] |= 1 << (byte % 64);
            }
        }
        set
    }

    fn wasm_address_width_independent(&self) -> bool {
        false
    }
}
