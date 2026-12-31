use std::{cell::RefCell, sync::Arc};

use bsed_isa_arm as codec;
use bsed_lang::{
    BackendTemplateError, ClassInfo, ClassKind, CompiledTemplate, DescribedInstruction,
    EncodeOperand, InstructionDecodeOutcome, MatchedOperand, TemplateClassDomain, TemplateDomain,
    TemplateHoleSpec, TemplatePosition,
};

pub(crate) use codec::{Endian, Mode};

fn map_position(position: codec::Position) -> TemplatePosition {
    match position {
        codec::Position::Fixed => TemplatePosition::Fixed,
        codec::Position::InstructionRelative => TemplatePosition::InstructionRelative,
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

pub(crate) fn parse_template_at(
    arch_key: &'static str,
    mode: Mode,
    endian: Endian,
    text: &str,
    address: u64,
) -> Result<Arc<dyn CompiledTemplate>, BackendTemplateError> {
    let template = codec::Template::parse_at(text, mode, address).map_err(map_error)?;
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
    Ok(Arc::new(Arm32Template {
        arch_key,
        endian,
        template,
        holes,
    }))
}

pub(crate) fn instruction_len(
    mode: Mode,
    endian: Endian,
    bytes: &[u8],
) -> InstructionDecodeOutcome {
    match codec::decode(bytes, mode, endian) {
        Ok(decoded) => InstructionDecodeOutcome::Decoded(decoded.length as u64),
        Err(codec::DecodeError::Truncated) => InstructionDecodeOutcome::Truncated,
        Err(error) => InstructionDecodeOutcome::Unknown(format!("{error:?}")),
    }
}

pub(crate) fn describe_at(
    mode: Mode,
    endian: Endian,
    bytes: &[u8],
    address: u64,
) -> Option<DescribedInstruction> {
    let described = codec::describe_at(bytes, mode, endian, address)?;
    Some(DescribedInstruction {
        text: described.text,
        len: described.length,
    })
}

pub(crate) fn describe_at_into(
    mode: Mode,
    endian: Endian,
    bytes: &[u8],
    address: u64,
    out: &mut String,
) -> Option<usize> {
    codec::describe_at_into(bytes, mode, endian, address, out)
}

pub(crate) fn encode_nop(mode: Mode, endian: Endian, count: usize) -> Result<Vec<u8>, String> {
    let (unit, bytes): (usize, &[u8]) = match (mode, endian) {
        (Mode::Arm, Endian::Little) => (4, &[0x00, 0xf0, 0x20, 0xe3]),
        (Mode::Arm, Endian::Big) => (4, &[0xe3, 0x20, 0xf0, 0x00]),
        (Mode::Thumb, Endian::Little) => (2, &[0x00, 0xbf]),
        (Mode::Thumb, Endian::Big) => (2, &[0xbf, 0x00]),
    };
    if !count.is_multiple_of(unit) {
        return Err(format!(
            "{} NOP fill length ({count}) must be a multiple of {unit} bytes",
            match mode {
                Mode::Arm => "ARM32",
                Mode::Thumb => "Thumb",
            }
        ));
    }
    let mut out = Vec::with_capacity(count);
    for _ in 0..(count / unit) {
        out.extend_from_slice(bytes);
    }
    Ok(out)
}

thread_local! {
    static SCRATCH: RefCell<Vec<codec::OperandValue>> = const { RefCell::new(Vec::new()) };
}

#[derive(Debug)]
struct Arm32Template {
    arch_key: &'static str,
    endian: Endian,
    template: codec::Template,
    holes: Vec<TemplateHoleSpec>,
}

impl CompiledTemplate for Arm32Template {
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
        self.template
            .encode(&mapped, self.endian)
            .map_err(map_error)
    }

    fn encode_first_into(
        &self,
        values: &[EncodeOperand],
        out: &mut Vec<u8>,
    ) -> Result<bool, BackendTemplateError> {
        SCRATCH.with_borrow_mut(|scratch| {
            scratch.clear();
            for value in values {
                let class = codec::OperandClass::from_name(value.class).ok_or_else(|| {
                    BackendTemplateError {
                        message: format!(
                            "`{}` is not a {} operand class",
                            value.class, self.arch_key
                        ),
                        nearest_mnemonics: Vec::new(),
                    }
                })?;
                scratch.push(codec::OperandValue::new(class, value.value));
            }
            let (buf, len) = self
                .template
                .encode_min_bytes(scratch, self.endian)
                .map_err(map_error)?;
            out.extend_from_slice(&buf[..len]);
            Ok(true)
        })
    }

    fn matches(&self, input: &[u8], out: &mut Vec<MatchedOperand>) -> Option<usize> {
        SCRATCH.with_borrow_mut(|scratch| {
            let len = self.template.matches(input, self.endian, scratch)?;
            out.clear();
            out.extend(scratch.iter().map(|value| MatchedOperand {
                class: value.class.name(),
                value: value.value,
                position: map_position(value.position),
            }));
            Some(len)
        })
    }

    fn could_match(&self, bytes: &[u8]) -> bool {
        self.template.could_match(bytes, self.endian)
    }

    fn first_bytes(&self) -> [u64; 4] {
        self.template.first_bytes(self.endian)
    }

    fn start_byte_filter(&self) -> (usize, [u64; 4], usize) {
        self.template.start_byte_filter(self.endian)
    }

    fn wasm_address_width_independent(&self) -> bool {
        false
    }
}
