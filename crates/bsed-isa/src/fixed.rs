//! Generic adapter for fixed-field template-only instruction codecs.
#![allow(dead_code, unused_imports, unused_macros)]

use std::{
    fmt,
    panic::{AssertUnwindSafe, catch_unwind},
    sync::Arc,
};

use bsed_lang::{
    BackendTemplateError, ClassInfo, ClassKind, CompiledTemplate, DescribedInstruction,
    EncodeOperand, InstructionDecodeOutcome, MatchedOperand, TemplateClassDomain, TemplateDomain,
    TemplateHoleSpec, TemplatePosition,
};

/// An exact form matcher implemented by the owning generated codec.
pub trait RawTemplate: fmt::Debug + Send + Sync {
    fn match_holes(&self, bytes: &[u8], names: &[String], values: &mut [i128]) -> Option<usize>;
    fn could_match(&self, bytes: &[u8]) -> bool;
    fn encode(&self, values: &[(&str, i128)]) -> Result<Vec<Vec<u8>>, BackendTemplateError>;
    fn encode_first_into(
        &self,
        values: &[(&str, i128)],
        out: &mut Vec<u8>,
    ) -> Result<bool, BackendTemplateError> {
        let encoded = self.encode(values)?;
        let Some(best) = encoded
            .iter()
            .min_by(|a, b| a.len().cmp(&b.len()).then_with(|| a.cmp(b)))
        else {
            return Ok(false);
        };
        out.extend_from_slice(best);
        Ok(true)
    }
}

pub type StartByteFilter = (usize, [u64; 4], usize);
pub type Compiled = (
    Arc<dyn RawTemplate>,
    Vec<HoleMeta>,
    [u64; 4],
    StartByteFilter,
);
pub type Features = Option<&'static [&'static str]>;
pub type CompileFn =
    fn(&str, u64, Features, InstructionOrder) -> Result<Compiled, BackendTemplateError>;
pub type DescribeFn = fn(&[u8], u64, Features) -> Option<Description>;
pub type DescribeIntoFn = fn(&[u8], u64, Features, &mut String) -> Option<usize>;
pub type SpansFn = fn(&[u8], u64, Features, &mut [Span]) -> Option<(usize, usize)>;
pub type EncodingMatchesFn = fn(&str, &[u8]) -> Option<bool>;
pub type LengthFn = fn(&[u8], Features) -> InstructionDecodeOutcome;
pub type ValueNormalizer = fn(&str) -> std::borrow::Cow<'_, str>;

/// Static operations for a generated fixed-field instruction codec.
#[derive(Debug)]
pub struct Codec {
    pub alignment: u8,
    pub address_bits: u8,
    pub packet: bool,
    pub registry: fn() -> Option<&'static Registry>,
    pub compile: CompileFn,
    pub describe: DescribeFn,
    pub describe_into: DescribeIntoFn,
    pub spans: SpansFn,
    pub encoding_matches: EncodingMatchesFn,
    pub length: LengthFn,
}

impl Codec {
    pub const fn select(&'static self) -> CodecProfile {
        CodecProfile {
            codec: self,
            alignment: self.alignment,
            address_bits: self.address_bits,
            bank_bytes: None,
            active: None,
            order: InstructionOrder::Native,
            nop_syntax: if self.packet { "{ nop }" } else { "nop" },
            value_normalizer: None,
        }
    }
}

/// Symmetric byte-order conversion between a target profile and its generated codec.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InstructionOrder {
    Native,
    SwapHalfwords,
    SwapWords,
    BpfBigEndian,
}

impl InstructionOrder {
    fn unit(self) -> usize {
        match self {
            Self::Native => 1,
            Self::SwapHalfwords => 2,
            Self::SwapWords => 4,
            Self::BpfBigEndian => 8,
        }
    }

    fn transform(self, bytes: &mut [u8]) {
        match self {
            Self::Native => {}
            Self::SwapHalfwords | Self::SwapWords => {
                for unit in bytes.chunks_exact_mut(self.unit()) {
                    unit.reverse();
                }
            }
            Self::BpfBigEndian => {
                for slot in bytes.as_chunks_mut::<8>().0 {
                    slot[1] = slot[1].rotate_left(4);
                    slot[2..4].reverse();
                    slot[4..8].reverse();
                }
            }
        }
    }

    fn with_instruction<T>(self, bytes: &[u8], use_bytes: impl FnOnce(&[u8]) -> T) -> T {
        if self == Self::Native {
            return use_bytes(bytes);
        }
        let mut raw = [0; 16];
        let length = bytes.len().min(raw.len()) / self.unit() * self.unit();
        let raw = &mut raw[..length];
        raw.copy_from_slice(&bytes[..length]);
        self.transform(raw);
        use_bytes(raw)
    }
}

/// Selected codec profile, including feature filter, byte order, and address space.
#[derive(Clone, Copy, Debug)]
pub struct CodecProfile {
    codec: &'static Codec,
    alignment: u8,
    address_bits: u8,
    bank_bytes: Option<u64>,
    active: Features,
    order: InstructionOrder,
    nop_syntax: &'static str,
    value_normalizer: Option<ValueNormalizer>,
}

impl CodecProfile {
    pub const fn with_features(mut self, active: &'static [&'static str]) -> Self {
        self.active = Some(active);
        self
    }

    pub const fn with_address_space(mut self, bits: u8, alignment: u8) -> Self {
        self.address_bits = bits;
        self.alignment = alignment;
        self
    }

    pub const fn with_bank_bytes(mut self, bytes: u64) -> Self {
        self.bank_bytes = Some(bytes);
        self
    }

    pub const fn with_order(mut self, order: InstructionOrder) -> Self {
        self.order = order;
        self
    }

    pub const fn with_nop(mut self, syntax: &'static str) -> Self {
        self.nop_syntax = syntax;
        self
    }

    pub const fn with_value_normalizer(mut self, normalizer: ValueNormalizer) -> Self {
        self.value_normalizer = Some(normalizer);
        self
    }

    pub const fn alignment(self) -> usize {
        self.alignment as usize
    }

    fn admits(self, address: u64, length: usize) -> bool {
        address.is_multiple_of(u64::from(self.alignment))
            && u128::from(address) + length.max(1) as u128 <= 1u128 << self.address_bits
            && self
                .bank_bytes
                .is_none_or(|bank| u128::from(address % bank) + length as u128 <= u128::from(bank))
    }

    pub fn classes(self) -> &'static [&'static str] {
        (self.codec.registry)().map_or(&[], |r| r.names.as_slice())
    }

    pub fn class_info(self, name: &str) -> Option<ClassInfo> {
        let class = (self.codec.registry)()?.class(name)?;
        let register = class.specs.iter().any(|s| s.register);
        Some(ClassInfo {
            name: class.name,
            kind: if register {
                ClassKind::Register
            } else if class.specs.iter().any(|s| !s.names.is_empty()) {
                ClassKind::Other
            } else {
                ClassKind::Integer
            },
            summary: if register {
                "Register values from the architecture's generated operand metadata."
            } else {
                "Operand values in the generated codec's semantic units."
            },
        })
    }

    pub fn parse_value(self, class: &str, text: &str) -> Option<i128> {
        let text = match self.value_normalizer {
            Some(normalize) => normalize(text),
            None => std::borrow::Cow::Borrowed(text),
        };
        let class = (self.codec.registry)()?.class(class)?;
        let mut result = None;
        for value in class.specs.iter().filter_map(|s| s.parse(&text)) {
            if result.is_some_and(|old| old != value) {
                return None;
            }
            result = Some(value);
        }
        result
    }

    pub fn format_value(self, class: &str, value: i128) -> Option<String> {
        (self.codec.registry)()?
            .class(class)?
            .specs
            .iter()
            .find_map(|s| s.format(value))
    }

    pub fn parse_template_at(
        self,
        text: &str,
        address: u64,
    ) -> Result<Arc<dyn CompiledTemplate>, BackendTemplateError> {
        let (compiled, meta, first, start_filter) =
            (self.codec.compile)(text, address, self.active, self.order)?;
        let holes = meta
            .iter()
            .map(|h| {
                let mut classes = Vec::new();
                let mut domains = Vec::new();
                for f in &h.fields {
                    if !classes.contains(&f.class) {
                        classes.push(f.class);
                    }
                    let dom = TemplateClassDomain {
                        class: f.class,
                        domain: f.domain,
                    };
                    if !domains.contains(&dom) {
                        domains.push(dom);
                    }
                }
                let position = h
                    .fields
                    .first()
                    .map(|f| f.position)
                    .filter(|p| h.fields.iter().all(|f| f.position == *p));
                TemplateHoleSpec {
                    name: h.name.clone(),
                    classes,
                    position,
                    domains,
                }
            })
            .collect();
        let hole_names = meta.iter().map(|h| h.name.clone()).collect();
        let ambiguous = meta.iter().any(|h| {
            h.fields.first().is_some_and(|f| {
                h.fields
                    .iter()
                    .any(|other| other.class != f.class || other.position != f.position)
            })
        });
        Ok(Arc::new(FixedTemplate {
            profile: self,
            compiled,
            address,
            holes,
            hole_names,
            ambiguous,
            meta,
            first,
            start_filter,
        }))
    }

    pub fn instruction_len(self, bytes: &[u8]) -> InstructionDecodeOutcome {
        if bytes.len() < self.order.unit() {
            return InstructionDecodeOutcome::Truncated;
        }
        self.order.with_instruction(bytes, |canonical| {
            (self.codec.length)(canonical, self.active)
        })
    }

    pub fn describe(self, bytes: &[u8], address: u64) -> Option<DescribedInstruction> {
        let desc = self
            .order
            .with_instruction(bytes, |canonical| self.description(canonical, address))?;
        Some(DescribedInstruction {
            text: desc.text,
            len: desc.length,
        })
    }

    pub fn describe_into(self, bytes: &[u8], address: u64, out: &mut String) -> Option<usize> {
        let len = self.order.with_instruction(bytes, |canonical| {
            (self.codec.describe_into)(canonical, address, self.active, out)
        })?;
        self.admits(address, len).then_some(len)
    }

    fn description(self, canonical: &[u8], address: u64) -> Option<Description> {
        let desc = (self.codec.describe)(canonical, address, self.active)?;
        self.admits(address, desc.length).then_some(desc)
    }

    pub fn encode_nop(self, count: usize) -> Result<Vec<u8>, String> {
        let template = self
            .parse_template_at(self.nop_syntax, 0)
            .map_err(|_| "processor has no canonical NOP encoding for this profile".to_owned())?;
        let mut encodings = template
            .encode(&[])
            .map_err(|e| format!("failed to encode NOP: {}", e.message))?;
        encodings.retain(|b| !b.is_empty());
        encodings.sort_by_key(Vec::len);
        encodings.dedup();
        let shortest = encodings
            .first()
            .ok_or_else(|| "processor has no canonical NOP encoding for this profile".to_owned())?;
        if count.is_multiple_of(shortest.len()) {
            return Ok(shortest.repeat(count / shortest.len()));
        }
        // Greedy fill from largest to smallest encoding for variable-length ISAs.
        let mut out = Vec::with_capacity(count);
        let mut rem = count;
        for enc in encodings.iter().rev() {
            while rem >= enc.len() {
                out.extend_from_slice(enc);
                rem -= enc.len();
            }
        }
        if rem == 0 {
            return Ok(out);
        }
        Err(format!(
            "{count} bytes cannot be filled with complete {}-byte NOPs",
            shortest.len()
        ))
    }
}

#[derive(Clone, Debug)]
pub struct HoleField {
    pub encoding: &'static str,
    pub operand: &'static str,
    pub class: &'static str,
    pub domain: TemplateDomain,
    pub position: TemplatePosition,
}

#[derive(Clone, Debug)]
pub struct HoleMeta {
    pub name: String,
    pub fields: Vec<HoleField>,
}

#[derive(Clone, Copy)]
pub struct Span {
    pub encoding: &'static str,
    pub operand: &'static str,
    pub value: i128,
}

pub struct Description {
    pub length: usize,
    pub text: String,
    pub spans: Vec<Span>,
}

#[derive(Debug)]
struct FixedTemplate {
    profile: CodecProfile,
    compiled: Arc<dyn RawTemplate>,
    address: u64,
    holes: Vec<TemplateHoleSpec>,
    hole_names: Vec<String>,
    ambiguous: bool,
    meta: Vec<HoleMeta>,
    first: [u64; 4],
    start_filter: StartByteFilter,
}

impl FixedTemplate {
    fn matches_canonical(&self, bytes: &[u8], out: &mut Vec<MatchedOperand>) -> Option<usize> {
        let mut stack_vals = [0i128; 16];
        let mut heap_vals;
        let vals: &mut [i128] = if self.hole_names.len() <= stack_vals.len() {
            &mut stack_vals[..self.hole_names.len()]
        } else {
            heap_vals = vec![0i128; self.hole_names.len()];
            &mut heap_vals[..]
        };
        let length = self.compiled.match_holes(bytes, &self.hole_names, vals)?;
        if !self.profile.admits(self.address, length) {
            return None;
        }
        let mut stack_spans = [Span {
            encoding: "",
            operand: "",
            value: 0,
        }; 16];
        let fallback_desc;
        let active_spans: &[Span] = if self.ambiguous {
            if let Some((desc_len, count)) = (self.profile.codec.spans)(
                bytes,
                self.address,
                self.profile.active,
                &mut stack_spans,
            ) {
                if !self.profile.admits(self.address, desc_len) {
                    return None;
                }
                &stack_spans[..count]
            } else {
                fallback_desc = self.profile.description(bytes, self.address)?;
                &fallback_desc.spans
            }
        } else {
            &[]
        };
        out.clear();
        for (h, &value) in self.meta.iter().zip(vals.iter()) {
            let first = h.fields.first()?;
            let field = if !self.ambiguous
                || h.fields
                    .iter()
                    .all(|f| f.class == first.class && f.position == first.position)
            {
                first
            } else {
                h.fields
                    .iter()
                    .find(|f| {
                        active_spans.iter().any(|s| {
                            s.encoding == f.encoding && s.operand == f.operand && s.value == value
                        })
                    })
                    .unwrap_or(first)
            };
            out.push(MatchedOperand {
                class: field.class,
                value,
                position: field.position,
            });
        }
        Some(length)
    }
}

impl CompiledTemplate for FixedTemplate {
    fn holes(&self) -> &[TemplateHoleSpec] {
        &self.holes
    }

    fn encode(&self, values: &[EncodeOperand]) -> Result<Vec<Vec<u8>>, BackendTemplateError> {
        if values.len() != self.holes.len() {
            return Err(BackendTemplateError {
                message: "wrong capture count".into(),
                nearest_mnemonics: Vec::new(),
            });
        }
        for (h, v) in self.holes.iter().zip(values) {
            if !h.classes.contains(&v.class) {
                return Err(BackendTemplateError {
                    message: format!(
                        "operand `${}` expects class {}, got `{}`",
                        h.name,
                        h.classes.join(" or "),
                        v.class
                    ),
                    nearest_mnemonics: Vec::new(),
                });
            }
        }
        let mut allowed_encodings: Vec<&'static str> = Vec::new();
        if self.ambiguous
            && let Some(first_meta) = self.meta.first()
        {
            for f in &first_meta.fields {
                if allowed_encodings.contains(&f.encoding) {
                    continue;
                }
                let ok = self.meta.iter().zip(values.iter()).all(|(h, v)| {
                    let mut saw = false;
                    let mut match_class = true;
                    for hf in &h.fields {
                        if hf.encoding == f.encoding {
                            saw = true;
                            if hf.class != v.class {
                                match_class = false;
                            }
                        }
                    }
                    saw && match_class
                });
                if ok {
                    allowed_encodings.push(f.encoding);
                }
            }
            if allowed_encodings.is_empty() {
                return Err(BackendTemplateError {
                    message: "no instruction encoding accepts the bound operand classes".into(),
                    nearest_mnemonics: Vec::new(),
                });
            }
        }
        let pairs: Vec<(&str, i128)> = self
            .holes
            .iter()
            .zip(values)
            .map(|(h, v)| (h.name.as_str(), v.value))
            .collect();
        let mut encoded = self.compiled.encode(&pairs)?;
        if self.ambiguous {
            let mut stack_spans = [Span {
                encoding: "",
                operand: "",
                value: 0,
            }; 16];
            let mut filtered = Vec::with_capacity(encoded.len());
            for bytes in encoded {
                if !self.profile.admits(self.address, bytes.len()) {
                    continue;
                }
                let direct_match = allowed_encodings.iter().find_map(|&enc_id| {
                    (self.profile.codec.encoding_matches)(enc_id, &bytes)
                        .and_then(|matched| matched.then_some(true))
                });
                if direct_match.is_some() {
                    filtered.push(bytes);
                    continue;
                }
                let any_direct_supported = allowed_encodings.first().is_some_and(|&enc_id| {
                    (self.profile.codec.encoding_matches)(enc_id, &bytes).is_some()
                });
                if any_direct_supported {
                    continue;
                }
                let fallback_desc;
                let active_spans: &[Span] = if let Some((desc_len, count)) =
                    (self.profile.codec.spans)(
                        &bytes,
                        self.address,
                        self.profile.active,
                        &mut stack_spans,
                    ) {
                    if desc_len != bytes.len() {
                        continue;
                    }
                    &stack_spans[..count]
                } else if let Some(desc) = self.profile.description(&bytes, self.address) {
                    if desc.length != bytes.len() {
                        continue;
                    }
                    fallback_desc = desc;
                    &fallback_desc.spans
                } else {
                    continue;
                };
                if active_spans
                    .first()
                    .is_some_and(|s| allowed_encodings.contains(&s.encoding))
                {
                    filtered.push(bytes);
                }
            }
            if filtered.is_empty() {
                return Err(BackendTemplateError {
                    message: "no instruction encoding accepts the bound operand classes".into(),
                    nearest_mnemonics: Vec::new(),
                });
            }
            encoded = filtered;
        }
        for bytes in &mut encoded {
            self.profile.order.transform(bytes);
        }
        Ok(encoded)
    }

    fn encode_first_into(
        &self,
        values: &[EncodeOperand],
        out: &mut Vec<u8>,
    ) -> Result<bool, BackendTemplateError> {
        if self.ambiguous || values.len() != self.holes.len() || values.len() > 8 {
            let encodings = self.encode(values)?;
            let Some(best) = encodings
                .iter()
                .min_by(|a, b| a.len().cmp(&b.len()).then_with(|| a.cmp(b)))
            else {
                return Ok(false);
            };
            out.extend_from_slice(best);
            return Ok(true);
        }
        for (h, v) in self.holes.iter().zip(values) {
            if !h.classes.contains(&v.class) {
                return Err(BackendTemplateError {
                    message: format!(
                        "operand `${}` expects class {}, got `{}`",
                        h.name,
                        h.classes.join(" or "),
                        v.class
                    ),
                    nearest_mnemonics: Vec::new(),
                });
            }
        }
        let mut pairs = [("", 0i128); 8];
        for (slot, (h, v)) in pairs.iter_mut().zip(self.holes.iter().zip(values)) {
            *slot = (h.name.as_str(), v.value);
        }
        let start = out.len();
        let ok = self
            .compiled
            .encode_first_into(&pairs[..values.len()], out)?;
        if ok && !self.profile.admits(self.address, out.len() - start) {
            out.truncate(start);
            let encodings = self.encode(values)?;
            let Some(best) = encodings
                .iter()
                .min_by(|a, b| a.len().cmp(&b.len()).then_with(|| a.cmp(b)))
            else {
                return Ok(false);
            };
            out.extend_from_slice(best);
        }
        Ok(ok)
    }

    fn matches(&self, input: &[u8], out: &mut Vec<MatchedOperand>) -> Option<usize> {
        self.profile
            .order
            .with_instruction(input, |canonical| self.matches_canonical(canonical, out))
    }

    fn could_match(&self, bytes: &[u8]) -> bool {
        if bytes.len() < self.profile.order.unit() {
            return true;
        }
        self.profile
            .order
            .with_instruction(bytes, |canonical| self.compiled.could_match(canonical))
    }

    fn first_bytes(&self) -> [u64; 4] {
        self.first
    }

    fn start_byte_filter(&self) -> (usize, [u64; 4], usize) {
        self.start_filter
    }

    fn wasm_address_width_independent(&self) -> bool {
        false
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct Spelling {
    pub register: bool,
    pub prefix: &'static str,
    pub names: &'static [&'static str],
    pub aliases: &'static [(&'static str, i128)],
    pub lookup: &'static [i128],
    pub scale: i128,
    pub bias: i128,
    pub domain: TemplateDomain,
}

fn domain_contains(d: TemplateDomain, value: i128) -> bool {
    d.step > 0
        && (d.min..=d.max).contains(&value)
        && (d.step == 1 || value.rem_euclid(d.step) == d.min.rem_euclid(d.step))
}

impl Spelling {
    fn semantic(&self, index: usize) -> Option<i128> {
        let value = if self.lookup.is_empty() {
            index as i128
        } else {
            *self.lookup.get(index)?
        };
        value.checked_mul(self.scale)?.checked_add(self.bias)
    }

    fn parse(&self, text: &str) -> Option<i128> {
        let text = text.trim();
        if let Some((index, _)) = self
            .names
            .iter()
            .enumerate()
            .find(|(_, n)| !n.is_empty() && n.eq_ignore_ascii_case(text))
        {
            return self.semantic(index);
        }
        if let Some((_, raw)) = self
            .aliases
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(text))
        {
            return self.semantic(usize::try_from(*raw).ok()?);
        }
        if self.register && !self.names.is_empty() {
            return None;
        }
        let text = if self.register {
            text.get(..self.prefix.len())
                .filter(|p| p.eq_ignore_ascii_case(self.prefix))?;
            &text[self.prefix.len()..]
        } else {
            text
        };
        let negative = text.starts_with('-');
        let text = text.strip_prefix(['-', '+']).unwrap_or(text);
        let (base, digits) =
            if let Some(s) = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
                (16, s)
            } else if let Some(s) = text.strip_prefix("0b") {
                (2, s)
            } else if let Some(s) = text.strip_prefix("0o") {
                (8, s)
            } else {
                (10, text)
            };
        let magnitude = u128::from_str_radix(digits, base).ok()?;
        let value = if negative && magnitude == 1u128 << 127 {
            i128::MIN
        } else {
            let value = i128::try_from(magnitude).ok()?;
            if negative {
                value.checked_neg()?
            } else {
                value
            }
        };
        (!self.register || domain_contains(self.domain, value)).then_some(value)
    }

    fn format(&self, value: i128) -> Option<String> {
        if self.register && !domain_contains(self.domain, value) {
            return None;
        }
        if !self.names.is_empty() {
            return self
                .names
                .iter()
                .enumerate()
                .find(|(i, n)| !n.is_empty() && self.semantic(*i) == Some(value))
                .map(|(_, n)| (*n).to_owned());
        }
        Some(if self.register {
            format!("{}{value}", self.prefix)
        } else {
            value.to_string()
        })
    }
}

pub struct Class {
    pub name: &'static str,
    pub specs: Vec<Spelling>,
}

#[derive(Default)]
pub struct Registry {
    pub names: Vec<&'static str>,
    pub classes: Vec<Class>,
}

impl Registry {
    fn class(&self, name: &str) -> Option<&Class> {
        self.classes
            .iter()
            .find(|c| c.name.eq_ignore_ascii_case(name))
    }

    pub fn add(&mut self, name: &'static str, spelling: Spelling) {
        if let Some(class) = self.classes.iter_mut().find(|c| c.name == name) {
            if !class.specs.contains(&spelling) {
                class.specs.push(spelling);
            }
        } else {
            self.names.push(name);
            self.classes.push(Class {
                name,
                specs: vec![spelling],
            });
        }
    }
}

pub fn class_name(class: &'static str, kind: &'static str) -> &'static str {
    if class.is_empty() { kind } else { class }
}

pub fn guarded<T>(call: impl FnOnce() -> T) -> Option<T> {
    catch_unwind(AssertUnwindSafe(call)).ok()
}

pub fn template_panic() -> BackendTemplateError {
    BackendTemplateError {
        message: "codec failed while processing the template".into(),
        nearest_mnemonics: Vec::new(),
    }
}

fn canonical_index_for_wire(wire_offset: usize, order: InstructionOrder) -> Option<usize> {
    match order {
        InstructionOrder::Native => Some(wire_offset),
        InstructionOrder::SwapHalfwords => Some((wire_offset / 2) * 2 + (1 - (wire_offset % 2))),
        InstructionOrder::SwapWords => Some((wire_offset / 4) * 4 + (3 - (wire_offset % 4))),
        InstructionOrder::BpfBigEndian => {
            let slot = (wire_offset / 8) * 8;
            match wire_offset % 8 {
                0 => Some(slot),
                1 => None, // Nibbles are rotated in big-endian eBPF byte 1
                2 => Some(slot + 3),
                3 => Some(slot + 2),
                4 => Some(slot + 7),
                5 => Some(slot + 6),
                6 => Some(slot + 5),
                7 => Some(slot + 4),
                _ => None,
            }
        }
    }
}

fn wire_byte_set(
    filters: &[(&[u8], &[u8])],
    wire_offset: usize,
    order: InstructionOrder,
) -> [u64; 4] {
    let Some(index) = canonical_index_for_wire(wire_offset, order) else {
        return [u64::MAX; 4];
    };
    let mut set = [0u64; 4];
    for &(mask, value) in filters {
        if let (Some(&mask), Some(&value)) = (mask.get(index), value.get(index)) {
            for byte in 0..=255u16 {
                if byte as u8 & mask == value {
                    set[byte as usize / 64] |= 1 << (byte % 64);
                }
            }
        } else {
            return [u64::MAX; 4];
        }
    }
    set
}

pub fn start_byte_filter_for_order<'a>(
    filters: impl Iterator<Item = (&'a [u8], &'a [u8])>,
    order: InstructionOrder,
) -> ([u64; 4], StartByteFilter) {
    let list: Vec<(&[u8], &[u8])> = filters.collect();
    if list.is_empty() {
        return ([u64::MAX; 4], (0, [u64::MAX; 4], 1));
    }
    let rank = |set: [u64; 4]| -> (u32, bool, bool) {
        let pop: u32 = set.iter().map(|w| w.count_ones()).sum();
        if pop == 0 {
            return (0, false, false);
        }
        if pop >= 256 {
            return (u32::MAX, true, true);
        }
        let has_zero = (set[0] & 1) != 0;
        let has_ff = (set[3] & (1u64 << 63)) != 0;
        let score = pop + if has_zero { 64 } else { 0 } + if has_ff { 16 } else { 0 };
        (score, has_zero, has_ff)
    };
    let min_len = list.iter().map(|(m, _)| m.len()).min().unwrap_or(1).max(1);
    let first = wire_byte_set(&list, 0, order);
    let mut best_off = 0usize;
    let mut best_set = first;
    let mut best_rank = rank(first);
    for off in 1..min_len.min(8) {
        let set = wire_byte_set(&list, off, order);
        let r = rank(set);
        if r < best_rank {
            best_off = off;
            best_set = set;
            best_rank = r;
        }
    }
    (first, (best_off, best_set, min_len))
}

pub fn first_bytes_for_order<'a>(
    filters: impl Iterator<Item = (&'a [u8], &'a [u8])>,
    order: InstructionOrder,
) -> [u64; 4] {
    start_byte_filter_for_order(filters, order).0
}

pub fn first_bytes<'a>(filters: impl Iterator<Item = (&'a [u8], &'a [u8])>) -> [u64; 4] {
    first_bytes_for_order(filters, InstructionOrder::Native)
}

fn bit_mask(bits: u32) -> u64 {
    if bits >= 64 {
        u64::MAX
    } else {
        (1u64 << bits) - 1
    }
}

fn relative_base(position: TemplatePosition, address: u64) -> Option<(u64, u32, u32)> {
    let TemplatePosition::Relative {
        bias,
        pre_align_bias,
        align_bits,
        region_bits,
        wrap_bits,
        low_wrap_bits,
        bank_bits,
    } = position
    else {
        return None;
    };
    if align_bits > 63
        || region_bits > 63
        || wrap_bits > 64
        || low_wrap_bits > 63
        || low_wrap_bits > wrap_bits
        || bank_bits > 63
        || (bank_bits > 0 && (region_bits > 0 || bank_bits > wrap_bits))
    {
        return None;
    }
    let base = (address.wrapping_add(pre_align_bias as u64) & !bit_mask(align_bits))
        .wrapping_add(bias as u64);
    let wrap = if low_wrap_bits > 0 && base < (1u64 << low_wrap_bits) {
        low_wrap_bits
    } else {
        wrap_bits
    };
    Some((base, region_bits, wrap))
}

pub(crate) fn target(position: TemplatePosition, address: u64, value: i128) -> Option<i128> {
    let (base, region, wrap) = relative_base(position, address)?;
    if region > 0 {
        let mut result = (base & !bit_mask(region)) | (value as u64 & bit_mask(region));
        if wrap > 0 {
            result &= bit_mask(wrap);
        }
        return Some(i128::from(result));
    }
    if let TemplatePosition::Relative { bank_bits, .. } = position
        && bank_bits > 0
    {
        let m = bit_mask(bank_bits);
        let mut result = (address & !m) | (base.wrapping_add(value as u64) & m);
        if wrap > 0 {
            result &= bit_mask(wrap);
        }
        return Some(i128::from(result));
    }
    if wrap > 0 && wrap < 32 {
        return Some(i128::from(base.wrapping_add(value as u64) & bit_mask(wrap)));
    }
    let TemplatePosition::Relative {
        bias,
        pre_align_bias,
        align_bits,
        ..
    } = position
    else {
        return None;
    };
    let signed_base =
        ((i128::from(address) + pre_align_bias) & !i128::from(bit_mask(align_bits))) + bias;
    signed_base.checked_add(value)
}

pub(crate) fn value_for_target(
    position: TemplatePosition,
    address: u64,
    target_addr: i128,
) -> Option<i128> {
    let (mut base, region, wrap) = relative_base(position, address)?;
    if region > 0 {
        let target_u64 = u64::try_from(target_addr).ok()?;
        if wrap > 0 {
            if target_u64 & !bit_mask(wrap) != 0 {
                return None;
            }
            base &= bit_mask(wrap);
        }
        return (target_u64 & !bit_mask(region) == base & !bit_mask(region))
            .then_some((target_u64 & bit_mask(region)) as i128);
    }
    if let TemplatePosition::Relative { bank_bits, .. } = position
        && bank_bits > 0
    {
        let target_u64 = u64::try_from(target_addr).ok()?;
        if wrap > 0 {
            if target_u64 & !bit_mask(wrap) != 0 {
                return None;
            }
            base &= bit_mask(wrap);
        }
        let m = bit_mask(bank_bits);
        let bank = (address & !m) & if wrap > 0 { bit_mask(wrap) } else { u64::MAX };
        if target_u64 & !m != bank {
            return None;
        }
        let shift = 64 - bank_bits;
        return Some((((target_u64.wrapping_sub(base) << shift) as i64) >> shift) as i128);
    }
    if wrap > 0 && wrap < 32 {
        let target_u64 = u64::try_from(target_addr).ok()?;
        if target_u64 & !bit_mask(wrap) != 0 {
            return None;
        }
        base &= bit_mask(wrap);
        let delta = target_u64.wrapping_sub(base);
        let shift = 64 - wrap;
        return Some((((delta << shift) as i64) >> shift) as i128);
    }
    let TemplatePosition::Relative {
        bias,
        pre_align_bias,
        align_bits,
        ..
    } = position
    else {
        return None;
    };
    let signed_base =
        ((i128::from(address) + pre_align_bias) & !i128::from(bit_mask(align_bits))) + bias;
    target_addr.checked_sub(signed_base)
}

#[macro_export]
#[doc(hidden)]
macro_rules! fixed_codec {
    ($module:ident, $codec:path, $layout:ident, $wide:expr) => {
        mod $module {
            use std::{
                collections::HashSet,
                sync::{Arc, OnceLock},
            };

            use $codec as codec;
            use bsed_lang::{
                BackendTemplateError, InstructionDecodeOutcome, TemplateDomain, TemplatePosition,
            };

            use $crate::fixed::*;

            const PACKET: bool = $crate::fixed_codec!(@packet $layout);
            pub(crate) static CODEC: Codec = Codec {
                alignment: if PACKET { 4 } else { 2 },
                address_bits: if $wide { 64 } else { 32 },
                packet: PACKET,
                registry,
                compile,
                describe,
                describe_into,
                spans,
                encoding_matches,
                length,
            };

            fn position(p: codec::Position) -> TemplatePosition {
                match p {
                    codec::Position::Fixed => TemplatePosition::Fixed,
                    codec::Position::Relative {
                        bias,
                        pre_align_bias,
                        align_bits,
                        region_bits,
                        wrap_bits,
                        low_wrap_bits,
                        bank_bits,
                    } => TemplatePosition::Relative {
                        bias,
                        pre_align_bias,
                        align_bits,
                        region_bits,
                        wrap_bits,
                        low_wrap_bits,
                        bank_bits,
                    },
                }
            }

            fn domain(d: codec::Domain) -> TemplateDomain {
                TemplateDomain {
                    min: d.min,
                    max: d.max,
                    step: d.step,
                    exact: d.exact,
                }
            }

            fn registry() -> Option<&'static Registry> {
                static REGISTRY: OnceLock<Registry> = OnceLock::new();
                guarded(|| {
                    REGISTRY.get_or_init(|| {
                        let mut result = Registry::default();
                        let mut visited = HashSet::new();
                        for encoding in codec::ENCODINGS.iter() {
                            for o in encoding.operands {
                                if o.implicit
                                    || !visited.insert(o as *const codec::Operand as usize)
                                {
                                    continue;
                                }
                                result.add(
                                    class_name(o.class, o.kind),
                                    Spelling {
                                        register: o.is_register(),
                                        prefix: o.prefix,
                                        names: o.names,
                                        aliases: o.aliases,
                                        lookup: o.lookup,
                                        scale: o.scale,
                                        bias: o.bias,
                                        domain: domain(o.domain()),
                                    },
                                );
                            }
                        }
                        result
                    })
                })
            }

            fn compile(
                text: &str,
                address: u64,
                active: Features,
                order: InstructionOrder,
            ) -> Result<Compiled, BackendTemplateError> {
                guarded(|| {
                    let template = codec::Template::parse_with_features(text, address, active)
                        .map_err(|error| BackendTemplateError {
                            message: format!("unsupported template: {error}"),
                            nearest_mnemonics: Vec::new(),
                        })?;
                    let holes = template
                        .holes()
                        .into_iter()
                        .map(|h| HoleMeta {
                            name: h.name,
                            fields: h
                                .domains
                                .into_iter()
                                .map(|d| HoleField {
                                    encoding: d.encoding,
                                    operand: d.operand,
                                    class: class_name(d.class, d.kind),
                                    domain: domain(d.domain),
                                    position: position(d.position),
                                })
                                .collect(),
                        })
                        .collect();
                    let (first, start_filter) =
                        $crate::fixed_codec!(@first $layout template order);
                    let compiled: Arc<dyn RawTemplate> = Arc::new(Pattern(template));
                    Ok((compiled, holes, first, start_filter))
                })
                .ok_or_else(template_panic)?
            }

            #[derive(Debug)]
            struct Pattern(codec::Template);

            impl RawTemplate for Pattern {
                fn match_holes(
                    &self,
                    bytes: &[u8],
                    names: &[String],
                    values: &mut [i128],
                ) -> Option<usize> {
                    guarded(|| {
                        let mut stack = [("", 0i128); 16];
                        let mut heap;
                        let buf: &mut [(&str, i128)] = if names.len() <= stack.len() {
                            &mut stack[..names.len()]
                        } else {
                            heap = vec![("", 0i128); names.len()];
                            &mut heap[..]
                        };
                        let (len, count) = self.0.matches_into(bytes, buf).ok()??;
                        for (slot, want_name) in values.iter_mut().zip(names.iter()) {
                            *slot = buf[..count]
                                .iter()
                                .find(|(name, _)| *name == want_name.as_str())?
                                .1;
                        }
                        Some(len)
                    })
                    .flatten()
                }

                fn could_match(&self, bytes: &[u8]) -> bool {
                    guarded(|| self.0.could_match(bytes)).unwrap_or(false)
                }

                fn encode(
                    &self,
                    values: &[(&str, i128)],
                ) -> Result<Vec<Vec<u8>>, BackendTemplateError> {
                    guarded(|| {
                        self.0.encode(values).map_err(|error| BackendTemplateError {
                            message: match error {
                                codec::Error::Operand => {
                                    "operand value out of range or invalid for this instruction"
                                        .into()
                                }
                                codec::Error::Syntax => "invalid instruction syntax".into(),
                                codec::Error::Truncated => "truncated instruction encoding".into(),
                                other => other.to_string(),
                            },
                            nearest_mnemonics: Vec::new(),
                        })
                    })
                    .ok_or_else(template_panic)?
                }

                $crate::fixed_codec!(@encode_first $layout);
            }

            fn length(bytes: &[u8], active: Features) -> InstructionDecodeOutcome {
                guarded(|| match codec::decode_with_features(bytes, active) {
                    Ok(decoded) => InstructionDecodeOutcome::Decoded(decoded.length as u64),
                    Err(codec::Error::Truncated) => InstructionDecodeOutcome::Truncated,
                    Err(error) => InstructionDecodeOutcome::Unknown(error.to_string()),
                })
                .unwrap_or_else(|| {
                    InstructionDecodeOutcome::Unknown(
                        "codec failed while decoding instruction length".into(),
                    )
                })
            }

            fn spans(
                bytes: &[u8],
                address: u64,
                active: Features,
                out: &mut [Span],
            ) -> Option<(usize, usize)> {
                let _ = address;
                guarded(|| $crate::fixed_codec!(@spans $layout bytes active out)).flatten()
            }

            fn encoding_matches(id: &str, bytes: &[u8]) -> Option<bool> {
                guarded(|| $crate::fixed_codec!(@enc_matches $layout id bytes)).flatten()
            }

            fn describe_into(
                bytes: &[u8],
                address: u64,
                active: Features,
                out: &mut String,
            ) -> Option<usize> {
                guarded(|| $crate::fixed_codec!(@describe_into $layout bytes address active out))
                    .flatten()
            }

            fn describe(bytes: &[u8], address: u64, active: Features) -> Option<Description> {
                guarded(|| {
                    let decoded = codec::decode_with_features(bytes, active).ok()?;
                    let d = decoded.describe(address);
                    Some(Description {
                        length: decoded.length,
                        text: d.text,
                        spans: d
                            .operands
                            .into_iter()
                            .map(|s| Span {
                                encoding: s.encoding,
                                operand: s.name,
                                value: s.value,
                            })
                            .collect(),
                    })
                })
                .flatten()
            }
        }
    };
    (@encode_first plain_min) => {
        fn encode_first_into(
            &self,
            values: &[(&str, i128)],
            out: &mut Vec<u8>,
        ) -> Result<bool, BackendTemplateError> {
            guarded(|| {
                self.0
                    .encode_min_into(values, out)
                    .map(|()| true)
                    .map_err(|error| BackendTemplateError {
                        message: match error {
                            codec::Error::Operand => {
                                "operand value out of range or invalid for this instruction"
                                    .into()
                            }
                            codec::Error::Syntax => "invalid instruction syntax".into(),
                            codec::Error::Truncated => "truncated instruction encoding".into(),
                            other => other.to_string(),
                        },
                        nearest_mnemonics: Vec::new(),
                    })
            })
            .ok_or_else(template_panic)?
        }
    };
    (@encode_first $layout:ident) => {};
    (@describe_into plain_min $bytes:ident $address:ident $active:ident $out:ident) => {
        $crate::fixed_codec!(@describe_into plain $bytes $address $active $out)
    };
    (@describe_into plain $bytes:ident $address:ident $active:ident $out:ident) => {{
        let decoded = codec::decode_with_features($bytes, $active).ok()?;
        $out.clear();
        decoded.write_to($address, $out).ok()?;
        Some(decoded.length)
    }};
    (@describe_into $layout:ident $bytes:ident $address:ident $active:ident $out:ident) => {{
        let decoded = codec::decode_with_features($bytes, $active).ok()?;
        $out.clear();
        let described = decoded.describe($address);
        $out.push_str(&described.text);
        Some(decoded.length)
    }};
    (@packet packet) => { true };
    (@packet $layout:ident) => { false };
    (@first packet $template:ident $order:ident) => { { let _ = $order; ([u64::MAX; 4], (0, [u64::MAX; 4], 1)) } };
    (@first bundle $template:ident $order:ident) => { { let _ = $order; ([u64::MAX; 4], (0, [u64::MAX; 4], 1)) } };
    (@first prefixed $template:ident $order:ident) => { { let _ = $order; ([u64::MAX; 4], (0, [u64::MAX; 4], 1)) } };
    (@first plain_min $template:ident $order:ident) => {
        $crate::fixed_codec!(@first plain $template $order)
    };
    (@first plain $template:ident $order:ident) => {
        start_byte_filter_for_order($template.byte_filters().map(|f| (f.mask, f.value)), $order)
    };
    (@spans plain_min $bytes:ident $active:ident $out:ident) => {
        $crate::fixed_codec!(@spans plain $bytes $active $out)
    };
    (@spans plain $bytes:ident $active:ident $out:ident) => {{
        let decoded = codec::decode_with_features($bytes, $active).ok()?;
        let encoding = decoded.encoding().id;
        let mut count = 0;
        for (op, value) in decoded.operands() {
            if count == $out.len() {
                return None;
            }
            $out[count] = Span {
                encoding,
                operand: op.name,
                value,
            };
            count += 1;
        }
        Some((decoded.length, count))
    }};
    (@spans $layout:ident $bytes:ident $active:ident $out:ident) => {{
        let _ = ($bytes, $active, $out);
        None
    }};
    (@enc_matches plain_min $id:ident $bytes:ident) => {
        $crate::fixed_codec!(@enc_matches plain $id $bytes)
    };
    (@enc_matches plain $id:ident $bytes:ident) => {{
        let matched = codec::ENCODINGS.iter().any(|e| {
            e.id == $id
                && e.value.len() == $bytes.len()
                && $bytes
                    .iter()
                    .zip(e.mask)
                    .zip(e.value)
                    .all(|((&b, &m), &v)| b & m == v)
        });
        Some(matched)
    }};
    (@enc_matches $layout:ident $id:ident $bytes:ident) => {{
        let _ = ($id, $bytes);
        None
    }};
}

pub use crate::fixed_codec;
