use std::{
    cell::RefCell,
    sync::{Arc, OnceLock},
};

use bsed_isa_wasm::{wasm32, wasm64};
use bsed_lang::{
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

fn enrich_wasm_error(text: &str, raw: String) -> BackendTemplateError {
    if raw == "unknown opcode or incorrect operand count"
        && let Some(mnem) = text.split_whitespace().next()
        && let Some(op) = wasm32::OPCODES.iter().find(|op| op.mnemonic == mnem)
    {
        let kinds: Vec<&str> = op.fields.iter().map(|f| f.kind).collect();
        let detail = if kinds.is_empty() {
            format!("`{mnem}` takes no operands")
        } else {
            format!(
                "`{mnem}` expects {} operand(s): {}",
                kinds.len(),
                kinds.join(", ")
            )
        };
        return err(detail);
    }
    err(raw)
}

pub(crate) fn parse_template(
    is_wasm64: bool,
    text: &str,
) -> Result<Arc<dyn CompiledTemplate>, BackendTemplateError> {
    let pattern = if is_wasm64 {
        Pattern::Large(wasm64::Pattern::parse(text).map_err(|e| enrich_wasm_error(text, e))?)
    } else {
        Pattern::Small(wasm32::Pattern::parse(text).map_err(|e| enrich_wasm_error(text, e))?)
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

thread_local! {
    static SCRATCH32: RefCell<Vec<wasm32::Value>> = const { RefCell::new(Vec::new()) };
    static SCRATCH64: RefCell<Vec<wasm64::Value>> = const { RefCell::new(Vec::new()) };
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
            Pattern::Small(p) => SCRATCH32.with_borrow_mut(|scratch| {
                let len = p.matches_into(input, scratch)?;
                for (hole, value) in self.holes.iter().zip(scratch.iter()) {
                    let n = match value {
                        wasm32::Value::I(i) => i128::from(*i),
                        wasm32::Value::U(u) => i128::from(*u),
                        _ => return None,
                    };
                    out.push(MatchedOperand {
                        class: hole.classes[0],
                        value: n,
                        position: TemplatePosition::Fixed,
                    });
                }
                Some(len)
            }),
            Pattern::Large(p) => SCRATCH64.with_borrow_mut(|scratch| {
                let len = p.matches_into(input, scratch)?;
                for (hole, value) in self.holes.iter().zip(scratch.iter()) {
                    let n = match value {
                        wasm64::Value::I(i) => i128::from(*i),
                        wasm64::Value::U(u) => i128::from(*u),
                        _ => return None,
                    };
                    out.push(MatchedOperand {
                        class: hole.classes[0],
                        value: n,
                        position: TemplatePosition::Fixed,
                    });
                }
                Some(len)
            }),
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
        Some(DescribedInstruction {
            text: i.format_wat(),
            len: i.length,
        })
    } else {
        let i = wasm32::decode(bytes).ok()?;
        Some(DescribedInstruction {
            text: i.format_wat(),
            len: i.length,
        })
    }
}

pub(crate) fn describe_into(is_wasm64: bool, bytes: &[u8], out: &mut String) -> Option<usize> {
    if is_wasm64 {
        wasm64::describe_wat_into(bytes, out)
    } else {
        wasm32::describe_wat_into(bytes, out)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wasm_describe_into_matches_decode_format_wat_across_categories() {
        let samples: &[&[u8]] = &[
            // 0-operand
            &[0x01], // nop
            &[0x0b], // end
            &[0x6a], // i32.add
            &[0x00], // unreachable
            // scalar immediates
            &[0x41, 0x2a],                         // i32.const 42
            &[0x41, 0x7f],                         // i32.const -1
            &[0x42, 0x80, 0x80, 0x04],             // i64.const
            &[0x43, 0x00, 0x00, 0x80, 0x3f],       // f32.const 1.0
            &[0x44, 0, 0, 0, 0, 0, 0, 0xf0, 0x3f], // f64.const 1.0
            &[0x20, 0x03],                         // local.get 3
            &[0x10, 0x07],                         // call 7
            &[0xfc, 0x0a, 0x00, 0x00],             // memory.copy 0 0
            // memarg (natural align, custom align, offset, multi-memory, extra lane)
            &[0x28, 0x02, 0x00],             // i32.load
            &[0x28, 0x02, 0x04],             // i32.load offset=4
            &[0x28, 0x00, 0x10],             // i32.load offset=16 align=1
            &[0x28, 0x42, 0x02, 0x10],       // i32.load 2 offset=16
            &[0x37, 0x03, 0x80, 0x02],       // i64.store offset=256
            &[0xfd, 0x54, 0x00, 0x08, 0x03], // v128.load8_lane offset=8 3
            // SIMD v128.const and i8x16.shuffle
            &[
                0xfd, 0x0c, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
            ],
            &[
                0xfd, 0x0d, 0, 1, 2, 3, 4, 5, 6, 7, 16, 17, 18, 19, 20, 21, 22, 23,
            ],
            // structured / table ops (block/loop/if/br_table fast paths + GC ref fallback)
            &[0x02, 0x40],                   // block empty
            &[0x02, 0x7f],                   // block i32
            &[0x03, 0x00],                   // loop type 0
            &[0x04, 0x7e],                   // if i64
            &[0x02, 0x63, 0x70],             // block (ref null func) -> fallback
            &[0x0e, 0x02, 0x00, 0x01, 0x02], // br_table
            &[0x0e, 0x02, 0x00, 0x01],       // truncated br_table
            &[0x02, 0x41],                   // invalid negative block type (-63)
            // invalid / truncated cases (must agree on None)
            &[],
            &[0x41],             // truncated i32.const
            &[0x28, 0x02],       // truncated i32.load
            &[0x28, 0x40, 0x00], // truncated multi-memory memarg
            &[0xfd, 0x0d, 32, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], // bad shuffle lane
            &[0xfd, 0x54, 0x00, 0x00, 16], // bad v128.load8_lane lane
            &[0xfc, 0x0a, 0x01, 0x00], // bad zero byte
            &[0xff],             // unknown opcode
        ];

        for &is_wasm64 in &[false, true] {
            let mut out = String::with_capacity(64);
            for &bytes in samples {
                let expected = describe(is_wasm64, bytes);
                out.push_str("stale_prefix");
                let actual_len = describe_into(is_wasm64, bytes, &mut out);
                match expected {
                    Some(exp) => {
                        assert_eq!(
                            actual_len,
                            Some(exp.len),
                            "length mismatch (wasm64={is_wasm64}) for {bytes:02x?}"
                        );
                        assert_eq!(
                            out, exp.text,
                            "WAT mismatch (wasm64={is_wasm64}) for {bytes:02x?}"
                        );
                    }
                    None => {
                        assert_eq!(
                            actual_len, None,
                            "expected None (wasm64={is_wasm64}) for {bytes:02x?}"
                        );
                    }
                }
            }
        }
    }
}
