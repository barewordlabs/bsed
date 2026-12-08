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
    fn matches(&self, bytes: &[u8]) -> Option<(usize, Vec<(String, i128)>)>;
    fn could_match(&self, bytes: &[u8]) -> bool;
    fn encode(&self, values: &[(&str, i128)]) -> Result<Vec<Vec<u8>>, BackendTemplateError>;
}

pub type Compiled = (Arc<dyn RawTemplate>, Vec<HoleMeta>, [u64; 4]);
pub type Features = Option<&'static [&'static str]>;
pub type CompileFn =
    fn(&str, u64, Features, InstructionOrder) -> Result<Compiled, BackendTemplateError>;
pub type DescribeFn = fn(&[u8], u64, Features) -> Option<Description>;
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
        let register = class.specs.iter().all(|s| s.register);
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
        let (compiled, meta, first) = (self.codec.compile)(text, address, self.active, self.order)?;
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
        Ok(Arc::new(FixedTemplate {
            profile: self,
            compiled,
            address,
            holes,
            meta,
            first,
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
    meta: Vec<HoleMeta>,
    first: [u64; 4],
}

impl FixedTemplate {
    fn matches_canonical(&self, bytes: &[u8], out: &mut Vec<MatchedOperand>) -> Option<usize> {
        let (length, captures) = self.compiled.matches(bytes)?;
        if !self.profile.admits(self.address, length) {
            return None;
        }
        let ambiguous = self.meta.iter().any(|h| {
            h.fields.first().is_some_and(|f| {
                h.fields
                    .iter()
                    .any(|other| other.class != f.class || other.position != f.position)
            })
        });
        let described = if ambiguous {
            Some(self.profile.description(bytes, self.address)?)
        } else {
            None
        };
        out.clear();
        for h in &self.meta {
            let value = captures.iter().find(|(name, _)| *name == h.name)?.1;
            let first = h.fields.first()?;
            let field = if h
                .fields
                .iter()
                .all(|f| f.class == first.class && f.position == first.position)
            {
                first
            } else {
                h.fields
                    .iter()
                    .find(|f| {
                        described.as_ref().is_some_and(|d| {
                            d.spans.iter().any(|s| {
                                s.encoding == f.encoding
                                    && s.operand == f.operand
                                    && s.value == value
                            })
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
        let pairs: Vec<(&str, i128)> = self
            .holes
            .iter()
            .zip(values)
            .map(|(h, v)| (h.name.as_str(), v.value))
            .collect();
        let mut encoded = self.compiled.encode(&pairs)?;
        for bytes in &mut encoded {
            self.profile.order.transform(bytes);
        }
        Ok(encoded)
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

pub fn first_bytes_for_order<'a>(
    filters: impl Iterator<Item = (&'a [u8], &'a [u8])>,
    order: InstructionOrder,
) -> [u64; 4] {
    let index = match order {
        InstructionOrder::Native | InstructionOrder::BpfBigEndian => 0,
        InstructionOrder::SwapHalfwords => 1,
        InstructionOrder::SwapWords => 3,
    };
    let mut set = [0u64; 4];
    for (mask, value) in filters {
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

pub(crate) fn target(position: TemplatePosition, address: u64, value: i128) -> Option<u64> {
    let (base, region, wrap) = relative_base(position, address)?;
    let mut result = if region > 0 {
        (base & !bit_mask(region)) | (value as u64 & bit_mask(region))
    } else {
        base.wrapping_add(value as u64)
    };
    if let TemplatePosition::Relative { bank_bits, .. } = position
        && bank_bits > 0
    {
        let m = bit_mask(bank_bits);
        result = (address & !m) | (result & m);
    }
    Some(if wrap > 0 {
        result & bit_mask(wrap)
    } else {
        result
    })
}

pub(crate) fn value_for_target(
    position: TemplatePosition,
    address: u64,
    target_addr: u64,
) -> Option<i128> {
    let (mut base, region, wrap) = relative_base(position, address)?;
    if wrap > 0 {
        if target_addr & !bit_mask(wrap) != 0 {
            return None;
        }
        base &= bit_mask(wrap);
    }
    if region > 0 {
        return (target_addr & !bit_mask(region) == base & !bit_mask(region))
            .then_some((target_addr & bit_mask(region)) as i128);
    }
    if let TemplatePosition::Relative { bank_bits, .. } = position
        && bank_bits > 0
    {
        let m = bit_mask(bank_bits);
        let bank = (address & !m) & if wrap > 0 { bit_mask(wrap) } else { u64::MAX };
        if target_addr & !m != bank {
            return None;
        }
        let shift = 64 - bank_bits;
        return Some((((target_addr.wrapping_sub(base) << shift) as i64) >> shift) as i128);
    }
    let delta = target_addr.wrapping_sub(base);
    Some(if wrap > 0 && wrap < 64 {
        let shift = 64 - wrap;
        (((delta << shift) as i64) >> shift) as i128
    } else {
        delta as i64 as i128
    })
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
                    let first = $crate::fixed_codec!(@first $layout template order);
                    let compiled: Arc<dyn RawTemplate> = Arc::new(Pattern(template));
                    Ok((compiled, holes, first))
                })
                .ok_or_else(template_panic)?
            }

            #[derive(Debug)]
            struct Pattern(codec::Template);

            impl RawTemplate for Pattern {
                fn matches(&self, bytes: &[u8]) -> Option<(usize, Vec<(String, i128)>)> {
                    guarded(|| self.0.matches(bytes)).flatten()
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
                            message: error.to_string(),
                            nearest_mnemonics: Vec::new(),
                        })
                    })
                    .ok_or_else(template_panic)?
                }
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
    (@packet packet) => { true };
    (@packet $layout:ident) => { false };
    (@first packet $template:ident $order:ident) => { { let _ = $order; [u64::MAX; 4] } };
    (@first bundle $template:ident $order:ident) => { { let _ = $order; [u64::MAX; 4] } };
    (@first prefixed $template:ident $order:ident) => { { let _ = $order; [u64::MAX; 4] } };
    (@first plain $template:ident $order:ident) => {
        first_bytes_for_order($template.byte_filters().map(|f| (f.mask, f.value)), $order)
    };
}

pub use crate::fixed_codec;
