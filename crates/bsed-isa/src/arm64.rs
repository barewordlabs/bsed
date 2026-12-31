use std::{cell::RefCell, sync::Arc};

use bsed_isa_arm64 as codec;
use bsed_lang::{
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

pub(crate) fn describe_at(bytes: &[u8], address: u64) -> Option<DescribedInstruction> {
    let mut text = String::new();
    let len = describe_at_into(bytes, address, &mut text)?;
    Some(DescribedInstruction { text, len })
}

#[inline]
fn lowercase_leading_mnemonic(text: &mut str) {
    let bytes = text.as_bytes();
    let mut mnem_end = 0;
    while mnem_end < bytes.len() && !matches!(bytes[mnem_end], b' ' | b'\t') {
        mnem_end += 1;
    }
    text[..mnem_end].make_ascii_lowercase();
}

/// Resolve any PC-relative `.+<n>` / `.-<n>` label emitted by `codec::format_into`
/// in place into an absolute `0x<hex>` target without heap allocations.
fn resolve_label_in_place(out: &mut String, address: u64) {
    let bytes = out.as_bytes();
    let mut pos = None;
    for i in (0..bytes.len().saturating_sub(2)).rev() {
        if bytes[i] == b'.'
            && matches!(bytes[i + 1], b'+' | b'-')
            && bytes[i + 2].is_ascii_digit()
            && (i == 0 || matches!(bytes[i - 1], b' ' | b',' | b'\t'))
        {
            pos = Some(i);
            break;
        }
    }
    let Some(start) = pos else {
        return;
    };
    let mut end = start + 2;
    while end < bytes.len() && bytes[end].is_ascii_digit() {
        end += 1;
    }
    let Ok(mag) = out[start + 2..end].parse::<u64>() else {
        return;
    };
    let offset = if bytes[start + 1] == b'-' {
        -i128::from(mag)
    } else {
        i128::from(mag)
    };
    let base = if out.starts_with("adrp ") {
        address & !0xfff
    } else {
        address
    };
    let Ok(target) = i128::from(base)
        .checked_add(offset)
        .and_then(|v| u64::try_from(v).ok())
        .ok_or(())
    else {
        return;
    };
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut buf = [0u8; 18];
    let mut cursor = buf.len();
    let mut val = target;
    loop {
        cursor -= 1;
        buf[cursor] = HEX[(val & 0xf) as usize];
        val >>= 4;
        if val == 0 {
            break;
        }
    }
    cursor -= 2;
    buf[cursor] = b'0';
    buf[cursor + 1] = b'x';
    if let Ok(hex_str) = std::str::from_utf8(&buf[cursor..]) {
        out.replace_range(start..end, hex_str);
    }
}

pub(crate) fn describe_at_into(bytes: &[u8], address: u64, out: &mut String) -> Option<usize> {
    out.clear();
    let word = u32::from_le_bytes(bytes.get(..4)?.try_into().ok()?);
    if codec::format_into(word, address, out).is_ok() {
        lowercase_leading_mnemonic(out);
        resolve_label_in_place(out, address);
        return Some(4);
    }
    let mut described = codec::describe_at(word, address)?;
    lowercase_leading_mnemonic(&mut described.text);
    out.push_str(&described.text);
    Some(4)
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

    fn encode_first_into(
        &self,
        values: &[EncodeOperand],
        out: &mut Vec<u8>,
    ) -> Result<bool, BackendTemplateError> {
        if values.len() <= 8 {
            let mut stack = [codec::OperandValue::new(codec::OperandClass::Imm, 0); 8];
            for (i, value) in values.iter().enumerate() {
                let class = codec::OperandClass::from_name(value.class).ok_or_else(|| {
                    BackendTemplateError {
                        message: format!(
                            "`{}` is not a {} operand class",
                            value.class, self.arch_key
                        ),
                        nearest_mnemonics: Vec::new(),
                    }
                })?;
                stack[i] = codec::OperandValue::new(class, value.value);
            }
            let word = self
                .template
                .encode_min_le(&stack[..values.len()])
                .map_err(map_error)?;
            out.extend_from_slice(&word.to_le_bytes());
            return Ok(true);
        }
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
            let word = self.template.encode_min_le(scratch).map_err(map_error)?;
            out.extend_from_slice(&word.to_le_bytes());
            Ok(true)
        })
    }

    fn matches(&self, input: &[u8], out: &mut Vec<MatchedOperand>) -> Option<usize> {
        let word = u32::from_le_bytes(input.get(..4)?.try_into().ok()?);
        let mut stack = [codec::OperandValue::new(codec::OperandClass::Imm, 0); 8];
        if let Some(matched) = self.template.matches_fast_slice(word, &mut stack) {
            let count = matched?;
            out.clear();
            for value in &stack[..count] {
                out.push(MatchedOperand {
                    class: value.class.name(),
                    value: value.value,
                    position: map_position(value.position),
                });
            }
            return Some(4);
        }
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

    fn matches_only(&self, input: &[u8]) -> Option<usize> {
        let word = u32::from_le_bytes(input.get(..4)?.try_into().ok()?);
        self.template.matches_only(word).then_some(4)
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
                .any(|&(mask, value)| byte & (mask & 0xff) == (value & 0xff))
            {
                set[byte as usize / 64] |= 1 << (byte % 64);
            }
        }
        set
    }

    fn start_byte_filter(&self) -> (usize, [u64; 4], usize) {
        self.template.start_byte_filter()
    }

    fn wasm_address_width_independent(&self) -> bool {
        false
    }
}
