use std::sync::{Arc, OnceLock};

use carve_isa_wasm::{wasm32, wasm64};
use carve_lang::{
    BackendTemplateError, ClassInfo, ClassKind, CompiledTemplate, DescribedInstruction,
    EncodeOperand, InstructionDecodeOutcome, MatchedOperand, TemplateClassDomain, TemplateDomain,
    TemplateHoleSpec, TemplatePosition,
};

pub(crate) fn classes() -> &'static [&'static str] {
    static CLASSES: OnceLock<Vec<&'static str>> = OnceLock::new();
    CLASSES.get_or_init(|| {
        let mut classes: Vec<_> = wasm32::OPCODES
            .iter()
            .flat_map(|op| op.fields)
            .map(|field| field.kind)
            .filter(|kind| wasm32::scalar_domain(kind).is_some())
            .collect();
        classes.sort_unstable();
        classes.dedup();
        classes
    })
}

fn domain(class: &str) -> Option<TemplateDomain> {
    let (min, max) = wasm32::scalar_domain(class)?;
    Some(TemplateDomain {
        min,
        max,
        step: 1,
        exact: class != "lane",
    })
}

fn contains(d: TemplateDomain, value: i128) -> bool {
    d.step > 0
        && (d.min..=d.max).contains(&value)
        && (d.step == 1 || value.rem_euclid(d.step) == d.min.rem_euclid(d.step))
}

pub(crate) fn class_info(class: &str) -> Option<ClassInfo> {
    let &name = classes().iter().find(|&&c| c == class)?;
    Some(ClassInfo {
        name,
        kind: ClassKind::Integer,
        summary: "WebAssembly scalar immediate in its encoded numeric domain",
    })
}

pub(crate) fn parse_value(class: &str, text: &str) -> Option<i128> {
    let value = text.parse::<i128>().ok()?;
    contains(domain(class)?, value).then_some(value)
}

pub(crate) fn format_value(class: &str, value: i128) -> Option<String> {
    contains(domain(class)?, value).then(|| value.to_string())
}

fn err(message: impl Into<String>) -> BackendTemplateError {
    BackendTemplateError {
        message: message.into(),
        nearest_mnemonics: Vec::new(),
    }
}

#[derive(Debug)]
enum Pattern {
    Small(wasm32::Pattern),
    Large(wasm64::Pattern),
}

#[derive(Debug)]
struct WasmTemplate {
    pattern: Pattern,
    holes: Vec<TemplateHoleSpec>,
}

pub(crate) fn parse_template(
    is_wasm64: bool,
    text: &str,
) -> Result<Arc<dyn CompiledTemplate>, BackendTemplateError> {
    let pattern = if is_wasm64 {
        Pattern::Large(wasm64::Pattern::parse(text).map_err(err)?)
    } else {
        Pattern::Small(wasm32::Pattern::parse(text).map_err(err)?)
    };
    let raw_holes: Vec<(String, &'static str, Option<(i128, i128)>)> = match &pattern {
        Pattern::Small(p) => p
            .captures
            .iter()
            .map(|c| (c.name.clone(), c.field.kind, c.domain))
            .collect(),
        Pattern::Large(p) => p
            .captures
            .iter()
            .map(|c| (c.name.clone(), c.field.kind, c.domain))
            .collect(),
    };
    let mut holes = Vec::with_capacity(raw_holes.len());
    for (name, class, dom) in raw_holes {
        let (min, max) = dom.ok_or_else(|| {
            err("use a scalar capture, a wildcard, or a fixed structured operand")
        })?;
        holes.push(TemplateHoleSpec {
            name,
            classes: vec![class],
            position: Some(TemplatePosition::Fixed),
            domains: vec![TemplateClassDomain {
                class,
                domain: TemplateDomain {
                    min,
                    max,
                    step: 1,
                    exact: true,
                },
            }],
        });
    }
    Ok(Arc::new(WasmTemplate { pattern, holes }))
}

impl CompiledTemplate for WasmTemplate {
    fn holes(&self) -> &[TemplateHoleSpec] {
        &self.holes
    }

    fn encode(&self, values: &[EncodeOperand]) -> Result<Vec<Vec<u8>>, BackendTemplateError> {
        if values.len() != self.holes.len() {
            return Err(err("wrong capture count"));
        }
        match &self.pattern {
            Pattern::Small(p) => {
                let mut operands = Vec::with_capacity(values.len());
                for (h, v) in self.holes.iter().zip(values) {
                    if v.class != h.classes[0] || !contains(h.domains[0].domain, v.value) {
                        return Err(err("capture outside its operand class"));
                    }
                    operands.push(if v.value < 0 {
                        wasm32::Value::I(v.value as i64)
                    } else {
                        wasm32::Value::U(v.value as u64)
                    });
                }
                Ok(vec![p.encode(&operands).map_err(err)?])
            }
            Pattern::Large(p) => {
                let mut operands = Vec::with_capacity(values.len());
                for (h, v) in self.holes.iter().zip(values) {
                    if v.class != h.classes[0] || !contains(h.domains[0].domain, v.value) {
                        return Err(err("capture outside its operand class"));
                    }
                    operands.push(if v.value < 0 {
                        wasm64::Value::I(v.value as i64)
                    } else {
                        wasm64::Value::U(v.value as u64)
                    });
                }
                Ok(vec![p.encode(&operands).map_err(err)?])
            }
        }
    }

    fn matches(&self, input: &[u8], out: &mut Vec<MatchedOperand>) -> Option<usize> {
        out.clear();
        match &self.pattern {
            Pattern::Small(p) => {
                let (len, values) = p.matches(input)?;
                for (hole, value) in self.holes.iter().zip(values) {
                    let n = match value {
                        wasm32::Value::I(i) => i128::from(i),
                        wasm32::Value::U(u) => i128::from(u),
                        _ => return None,
                    };
                    out.push(MatchedOperand {
                        class: hole.classes[0],
                        value: n,
                        position: TemplatePosition::Fixed,
                    });
                }
                Some(len)
            }
            Pattern::Large(p) => {
                let (len, values) = p.matches(input)?;
                for (hole, value) in self.holes.iter().zip(values) {
                    let n = match value {
                        wasm64::Value::I(i) => i128::from(i),
                        wasm64::Value::U(u) => i128::from(u),
                        _ => return None,
                    };
                    out.push(MatchedOperand {
                        class: hole.classes[0],
                        value: n,
                        position: TemplatePosition::Fixed,
                    });
                }
                Some(len)
            }
        }
    }

    fn could_match(&self, bytes: &[u8]) -> bool {
        match &self.pattern {
            Pattern::Small(p) => p.could_match(bytes),
            Pattern::Large(p) => p.could_match(bytes),
        }
    }

    fn first_bytes(&self) -> [u64; 4] {
        let (prefix, code) = match &self.pattern {
            Pattern::Small(p) => (p.definition().prefix, p.definition().code),
            Pattern::Large(p) => (p.definition().prefix, p.definition().code),
        };
        let first = if prefix == 0 { code } else { prefix };
        let mut result = [0; 4];
        result[(first / 64) as usize] = 1u64 << (first % 64);
        result
    }

    fn wasm_address_width_independent(&self) -> bool {
        match &self.pattern {
            Pattern::Small(p) => p.definition().fields.iter().all(|f| f.kind != "memarg"),
            Pattern::Large(p) => p.definition().fields.iter().all(|f| f.kind != "memarg"),
        }
    }
}

pub(crate) fn instruction_len(is_wasm64: bool, bytes: &[u8]) -> InstructionDecodeOutcome {
    if is_wasm64 {
        match wasm64::decode_typed_with_fields(bytes, |_, _| {}) {
            Ok(i) => InstructionDecodeOutcome::Decoded(i.length as u64),
            Err(error) if error.truncated => InstructionDecodeOutcome::Truncated,
            Err(error) => InstructionDecodeOutcome::Unknown(error.message),
        }
    } else {
        match wasm32::decode_typed_with_fields(bytes, |_, _| {}) {
            Ok(i) => InstructionDecodeOutcome::Decoded(i.length as u64),
            Err(error) if error.truncated => InstructionDecodeOutcome::Truncated,
            Err(error) => InstructionDecodeOutcome::Unknown(error.message),
        }
    }
}

pub(crate) fn describe(is_wasm64: bool, bytes: &[u8]) -> Option<DescribedInstruction> {
    if is_wasm64 {
        let i = wasm64::decode(bytes).ok()?;
        let d = i.describe();
        Some(DescribedInstruction {
            text: d.text,
            len: i.length,
        })
    } else {
        let i = wasm32::decode(bytes).ok()?;
        let d = i.describe();
        Some(DescribedInstruction {
            text: d.text,
            len: i.length,
        })
    }
}

pub(crate) fn encode_nop(count: usize) -> Result<Vec<u8>, String> {
    let nop = wasm32::encode("Nop", &[])?;
    Ok(nop.repeat(count))
}

pub(crate) struct StreamVector {
    pub(crate) prefix_len: usize,
    pub(crate) count_len: usize,
    pub(crate) count: u32,
    pub(crate) extra_default: bool,
    pub(crate) empty: &'static [u8],
    pub(crate) single: &'static [u8],
}

pub(crate) fn stream_vector(bytes: &[u8]) -> Option<Result<StreamVector, (bool, String)>> {
    let (op, header) = wasm32::decode_opcode(bytes).ok()?;
    let kind = op.fields.last()?.kind;
    let (empty, single): (&'static [u8], &'static [u8]) = match kind {
        "br_table" => (&[0, 0], &[1, 0, 0]),
        "valtypes" => (&[0], &[1, 0x7f]),
        "try_table" => (&[0], &[1, 2, 0]),
        "resume_table" => (&[0], &[1, 0, 0, 0]),
        _ => return None,
    };
    Some((|| {
        let mut prefix_len = header;
        for field in &op.fields[..op.fields.len() - 1] {
            debug_assert_eq!(field.kind, "u32");
            prefix_len += stream_u32(&bytes[prefix_len..])?.1;
        }
        if kind == "try_table" {
            prefix_len += stream_element(&[0x02], &bytes[prefix_len..])?.length - 1;
        }
        let (count, count_len) = stream_u32(&bytes[prefix_len..])?;
        Ok(StreamVector {
            prefix_len,
            count_len,
            count,
            extra_default: kind == "br_table",
            empty,
            single,
        })
    })())
}

pub(crate) fn stream_entry(prefix: &[u8], bytes: &[u8]) -> Result<usize, (bool, String)> {
    if prefix.is_empty() {
        stream_u32(bytes).map(|(_, len)| len)
    } else {
        stream_element(prefix, bytes).map(|element| element.length - prefix.len())
    }
}

fn stream_element(prefix: &[u8], bytes: &[u8]) -> Result<wasm32::Instruction, (bool, String)> {
    let mut buffer = [0; 64];
    buffer[..prefix.len()].copy_from_slice(prefix);
    let length = bytes.len().min(buffer.len() - prefix.len());
    buffer[prefix.len()..prefix.len() + length].copy_from_slice(&bytes[..length]);
    wasm32::decode_typed_with_fields(&buffer[..prefix.len() + length], |_, _| {})
        .map_err(|error| (error.truncated, error.message))
}

fn stream_u32(bytes: &[u8]) -> Result<(u32, usize), (bool, String)> {
    if let Some(&value @ 0..=127) = bytes.first() {
        return Ok((u32::from(value), 1));
    }
    let instruction = stream_element(&[0x0c], bytes)?;
    let wasm32::Value::U(value) = instruction.operands[0] else {
        unreachable!()
    };
    Ok((value as u32, instruction.length - 1))
}
