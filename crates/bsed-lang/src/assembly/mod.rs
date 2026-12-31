//! Bsed backtick assembly atoms, compiled to the ISA's instruction templates.
//!
//! An atom is one [`InstructionTemplate`]: the set of every encoding the
//! disassembler prints as its text, not one preferred spelling. A `$name`
//! hole binds an operand (or sub-operand) on first use and constrains every
//! later use of the same name, in the same atom, in later atoms, and against
//! an existing capture or binding. `_` matches any operand and binds nothing.
//! `$name:class` restricts a hole to one ISA operand class
//! ([`AssemblyBackend::template_classes`]); `$name:u8` (any Bsed integer type)
//! restricts it to integer operands whose value fits the type.
//!
//! A captured operand keeps its class: the capture's type is the
//! architecture-qualified class (`arm64.gpr64`), so emission can encode it
//! again and reports can spell it as the disassembler does.

use std::collections::BTreeMap;
use std::fmt::{self, Write as _};
use std::sync::{Arc, OnceLock};

pub mod backend;
pub use backend::{
    ArchitectureInfo, AssemblyBackend, BackendTemplateError, ClassInfo, ClassKind,
    CompiledTemplate, DescribedInstruction, EncodeOperand, InstructionDecodeOutcome,
    InstructionStreamReader, MatchedOperand, TemplateClassDomain, TemplateDomain, TemplateHoleSpec,
    TemplatePosition, active_backend, register_assembly_backend, try_register_assembly_backend,
};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use thiserror::Error;

mod boundaries;
pub use boundaries::is_instruction_span;

/// A compile-time assembly architecture.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Architecture(ArchitectureInfo);

impl Architecture {
    pub(crate) const X86_64: Self = Self(ArchitectureInfo {
        key: "x86_64",
        family: "x86_64",
        alignment: 1,
        is_a64: false,
        is_wasm: false,
        is_x86_64: true,
    });
    pub(crate) const ARM64: Self = Self(ArchitectureInfo {
        key: "arm64",
        family: "arm64",
        alignment: 4,
        is_a64: true,
        is_wasm: false,
        is_x86_64: false,
    });

    pub(crate) fn parse(value: &str) -> Result<Self, AssemblyError> {
        let backend = active_backend().ok_or(AssemblyError::BackendUnavailable)?;
        let info = backend
            .parse_architecture(value)
            .ok_or_else(|| AssemblyError::Architecture(value.to_owned()))?;
        Ok(Self(info))
    }

    pub(crate) const fn key(self) -> &'static str {
        self.0.key
    }

    const fn family(self) -> &'static str {
        self.0.family
    }

    const fn is_a64(self) -> bool {
        self.0.is_a64
    }

    const fn is_wasm(self) -> bool {
        self.0.is_wasm
    }

    const fn is_x86_64(self) -> bool {
        self.0.is_x86_64
    }

    pub(crate) const fn alignment(self) -> usize {
        self.0.alignment
    }
}

#[derive(Clone, Debug, Error)]
pub(crate) enum AssemblyError {
    #[error("no assembly backend is registered for assembly patterns")]
    BackendUnavailable,
    #[error("unknown assembly architecture `{0}`")]
    Architecture(String),
    #[error("{0}")]
    Template(String),
    #[error("{0}")]
    Isa(String),
    #[error(
        "unknown {architecture} operand class `{authored}`{}; the classes are {}",
        nearest_clause(.nearest),
        .valid.join(", ")
    )]
    UnknownClass {
        authored: String,
        architecture: &'static str,
        /// The closest class names, nearest first.
        nearest: Vec<&'static str>,
        valid: Vec<&'static str>,
    },
    #[error(
        "`${name}:{restriction}` refines an integer operand, but this operand is {}",
        .classes.join(" or ")
    )]
    Restriction {
        name: String,
        restriction: String,
        classes: Vec<&'static str>,
    },
    #[error("assembly operand `${0}` is not definitely bound")]
    Substitution(String),
    #[error("assembly operand `${name}`: {message}")]
    Value { name: String, message: String },
    /// A value supplied for a declared parameter its type cannot hold.
    #[error("{value} is outside `{kind}`")]
    OutsideKind { value: i128, kind: String },
    #[error("assembly encoder rejected the operand values: {0}")]
    Encode(String),
    #[error("{0} cannot provide canonical no-operation fill for {1} bytes")]
    Fill(&'static str, usize),
    /// A later use of a name accepts nothing its earlier binding can hold.
    #[error("`${name}` is {bound} in `{origin}` and {here} here, in `{atom}`")]
    TypeMismatch {
        name: String,
        bound: String,
        origin: String,
        here: String,
        atom: String,
        expected: Vec<&'static str>,
        actual: Vec<&'static str>,
    },
    /// An emitted hole cannot encode every class its binding may hold.
    #[error(
        "`${name}` may be {bound} (bound in `{origin}`), but `{atom}` takes only {here}{}",
        fix_clause(.name, .fix.as_deref())
    )]
    EmissionType {
        name: String,
        bound: String,
        origin: String,
        here: String,
        atom: String,
        /// The restriction that makes the binding fit, when one exists.
        fix: Option<String>,
        expected: Vec<&'static str>,
        actual: Vec<&'static str>,
    },
    /// A later use of a name accepts none of the values its binding holds.
    #[error("`${name}` holds {bound} in `{origin}`, which never meets {here} here, in `{atom}`")]
    RangeMismatch {
        name: String,
        bound: String,
        origin: String,
        here: String,
        atom: String,
    },
    /// An emitted hole cannot encode every value its binding may hold.
    #[error(
        "`${name}` may hold {bound} (bound in `{origin}`), but `{atom}` encodes only {here}{}",
        range_fix_clause(.name, .fix.as_deref())
    )]
    EmissionRange {
        name: String,
        bound: String,
        origin: String,
        here: String,
        atom: String,
        fix: Option<String>,
    },
    /// An emitted position-dependent operand cannot reach its target.
    #[error(
        "`{atom}` at {address:#x} cannot reach `${name}`'s target {target:#x} \
         ({distance:+} bytes from the instruction)"
    )]
    Unreachable {
        name: String,
        atom: String,
        address: u64,
        target: i128,
        distance: i128,
    },
}

fn range_fix_clause(name: &str, fix: Option<&str>) -> String {
    match fix {
        Some(kind) => format!("; restrict it where it is bound: `${name}:{kind}`"),
        None => "; no Bsed integer type fits those values, so bind it at a position \
                 with the same values"
            .into(),
    }
}

fn fix_clause(name: &str, fix: Option<&str>) -> String {
    match fix {
        Some(class) => format!("; restrict it where it is bound: `${name}:{class}`"),
        None => "; no operand it can hold is encodable here".into(),
    }
}

impl AssemblyError {
    pub(crate) fn expected_actual(&self) -> (Option<String>, Option<String>) {
        match self {
            Self::UnknownClass {
                authored, valid, ..
            } => (Some(valid.join(", ")), Some(authored.clone())),
            Self::Restriction {
                restriction,
                classes,
                ..
            } => (Some(classes.join(", ")), Some(restriction.clone())),
            Self::TypeMismatch {
                expected, actual, ..
            }
            | Self::EmissionType {
                expected, actual, ..
            } => (Some(expected.join(", ")), Some(actual.join(", "))),
            _ => (None, None),
        }
    }

    /// Every valid class with its summary, for an unknown-class diagnostic's
    /// structured detail: `(class, kind, summary)`.
    pub(crate) fn class_summaries(&self) -> Vec<(String, String, String)> {
        let Self::UnknownClass {
            architecture,
            valid,
            ..
        } = self
        else {
            return Vec::new();
        };
        let Ok(architecture) = Architecture::parse(architecture) else {
            return Vec::new();
        };
        let Some(backend) = active_backend() else {
            return Vec::new();
        };
        valid
            .iter()
            .filter_map(|class| backend.template_class_info(architecture.key(), class))
            .map(|info| {
                let kind = match info.kind {
                    ClassKind::Register => "register",
                    ClassKind::Integer => "integer",
                    ClassKind::Other => "other",
                };
                (
                    info.name.to_owned(),
                    kind.to_owned(),
                    info.summary.to_owned(),
                )
            })
            .collect()
    }

    fn isa(error: &BackendTemplateError) -> Self {
        let mut message = error.message.clone();
        if !error.nearest_mnemonics.is_empty()
            && !error
                .nearest_mnemonics
                .iter()
                .any(|name| message.contains(name.as_str()))
        {
            message.push_str("; nearest: ");
            message.push_str(&error.nearest_mnemonics.join(", "));
        }
        Self::Isa(message)
    }
}

// ---------------------------------------------------------------------------
// Hole syntax
// ---------------------------------------------------------------------------

/// One `$name` occurrence in atom text.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct AtomHole {
    /// The capture name; `${a.b}` names a qualified capture.
    pub(crate) name: String,
    /// The authored `:class` or `:u8` restriction.
    pub(crate) restriction: Option<String>,
    start: usize,
    end: usize,
}

struct ScannedAtom {
    holes: Vec<AtomHole>,
    wildcard: bool,
}

const fn is_ident(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

const fn is_ident_start(byte: u8) -> bool {
    byte.is_ascii_alphabetic() || byte == b'_'
}

fn take_ident(bytes: &[u8], mut at: usize) -> usize {
    while at < bytes.len() && is_ident(bytes[at]) {
        at += 1;
    }
    at
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.split('.').all(|part| {
            part.bytes().next().is_some_and(is_ident_start) && part.bytes().all(is_ident)
        })
}

fn is_architecture_name(name: &str) -> bool {
    Architecture::parse(name).is_ok()
}

fn is_profile_character(byte: u8) -> bool {
    is_ident(byte) || matches!(byte, b'-' | b'+')
}

fn valid_restriction(spec: &str) -> bool {
    valid_name(spec)
        || spec
            .split_once('.')
            .is_some_and(|(profile, class)| is_architecture_name(profile) && valid_name(class))
}

fn scan(source: &str) -> Result<ScannedAtom, AssemblyError> {
    if source.trim().is_empty() {
        return Err(AssemblyError::Template("atom may not be empty".into()));
    }
    if source.chars().any(|ch| matches!(ch, '`' | '\r' | '\0')) {
        return Err(AssemblyError::Template(
            "atom contains a forbidden character".into(),
        ));
    }
    let bytes = source.as_bytes();
    let mut holes = Vec::new();
    let mut wildcard = false;
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at] {
            b'$' => {
                let start = at;
                at += 1;
                if bytes.get(at).copied().is_some_and(|b| b.is_ascii_digit()) {
                    // Numeric `$` token (e.g. MIPS `$0`..`$31`, 6502 `$1234`):
                    // never a Bsed capture name, so pass through as ISA text.
                    at = take_ident(bytes, at);
                    continue;
                }
                if start > 0 && bytes[start - 1] == b'#' && bytes.get(at) != Some(&b'{') {
                    let end = take_ident(bytes, at);
                    if end > at
                        && bytes[at..end].iter().all(u8::is_ascii_hexdigit)
                        && !(bytes.get(end) == Some(&b':')
                            && bytes.get(end + 1).copied().is_some_and(is_ident_start))
                    {
                        // Immediate hex literal (e.g. 6502/65C816 `#$ff`, `#$a0`).
                        at = end;
                        continue;
                    }
                }
                let (name, restriction) = if bytes.get(at) == Some(&b'{') {
                    at += 1;
                    let name_start = at;
                    while at < bytes.len() && (is_ident(bytes[at]) || bytes[at] == b'.') {
                        at += 1;
                    }
                    let name = &source[name_start..at];
                    let restriction = if bytes.get(at) == Some(&b':') {
                        at += 1;
                        let spec_start = at;
                        while at < bytes.len()
                            && (is_profile_character(bytes[at]) || bytes[at] == b'.')
                        {
                            at += 1;
                        }
                        Some(&source[spec_start..at])
                    } else {
                        None
                    };
                    if bytes.get(at) != Some(&b'}') {
                        return Err(AssemblyError::Template(
                            "`${` requires a closing `}`".into(),
                        ));
                    }
                    at += 1;
                    (name, restriction)
                } else {
                    let name_start = at;
                    at = take_ident(bytes, at);
                    let name = &source[name_start..at];
                    // `:` before a letter restricts the hole; before a digit it
                    // is instruction text (ARM's `<a>:<b>` ranges).
                    let restriction = if bytes.get(at) == Some(&b':')
                        && bytes.get(at + 1).copied().is_some_and(is_ident_start)
                    {
                        let spec_start = at + 1;
                        at = take_ident(bytes, spec_start);
                        let mut qualifier_end = at;
                        while bytes
                            .get(qualifier_end)
                            .copied()
                            .is_some_and(is_profile_character)
                        {
                            qualifier_end += 1;
                        }
                        if bytes.get(qualifier_end) == Some(&b'.')
                            && bytes
                                .get(qualifier_end + 1)
                                .copied()
                                .is_some_and(is_ident_start)
                            && is_architecture_name(&source[spec_start..qualifier_end])
                        {
                            at = take_ident(bytes, qualifier_end + 1);
                        }
                        Some(&source[spec_start..at])
                    } else {
                        None
                    };
                    (name, restriction)
                };
                if !valid_name(name) {
                    return Err(AssemblyError::Template(format!(
                        "`$` requires a hole name, not `{}`",
                        &source[start..at]
                    )));
                }
                if let Some(spec) = restriction
                    && !valid_restriction(spec)
                {
                    return Err(AssemblyError::Template(format!(
                        "invalid operand restriction `{spec}`"
                    )));
                }
                holes.push(AtomHole {
                    name: name.to_owned(),
                    restriction: restriction.map(str::to_owned),
                    start,
                    end: at,
                });
            }
            b'_' if (at == 0 || !is_ident(bytes[at - 1]))
                && !bytes.get(at + 1).copied().is_some_and(is_ident) =>
            {
                wildcard = true;
                at += 1;
            }
            _ => at += 1,
        }
    }
    Ok(ScannedAtom { holes, wildcard })
}

/// Check atom hole syntax without an architecture. Emission atoms take each
/// operand's class from its bound value, so they carry no restriction and no
/// `_`.
pub(crate) fn parse_template(source: &str, emission: bool) -> Result<Vec<AtomHole>, AssemblyError> {
    let scanned = scan(source)?;
    if emission {
        if scanned.wildcard {
            return Err(AssemblyError::Template(
                "`_` matches any operand and cannot be emitted".into(),
            ));
        }
        if let Some(hole) = scanned.holes.iter().find(|hole| hole.restriction.is_some()) {
            return Err(AssemblyError::Template(format!(
                "emitted operand `${}` takes its class from its bound value; remove `:{}`",
                hole.name,
                hole.restriction.as_deref().unwrap_or_default()
            )));
        }
    }
    Ok(scanned.holes)
}

/// Canonical architecture literals accepted by Bsed's `Arch` value type.
pub(crate) const CORE_ARCHITECTURES: &[&str] = &[
    "x86",
    "x86_64",
    "arm",
    "arm64",
    "arm64e",
    "arc32",
    "arc32be",
    "hexagon32",
    "tricore32",
    "v850",
];

/// Canonical names of the installed instruction-template assemblers.
pub fn assembly_architectures() -> &'static [&'static str] {
    static ARCHITECTURES: OnceLock<Vec<&'static str>> = OnceLock::new();
    let Some(backend) = active_backend() else {
        return &[];
    };
    ARCHITECTURES.get_or_init(|| {
        let mut names: Vec<_> = backend
            .target_names()
            .into_iter()
            .filter_map(|name| Architecture::parse(name).ok().map(Architecture::key))
            .collect();
        names.sort_unstable();
        names.dedup();
        names
    })
}

/// Encode a sequence of concrete instructions starting at `base_address`,
/// choosing each instruction's shortest encoding in the same canonical order
/// as a Bsed emission.
pub fn assemble_instructions_at<'a>(
    architecture: &str,
    base_address: u64,
    instructions: impl IntoIterator<Item = &'a str>,
) -> Result<Vec<u8>, String> {
    let arch = Architecture::parse(architecture).map_err(|e| e.to_string())?;
    let backend = active_backend().ok_or_else(|| AssemblyError::BackendUnavailable.to_string())?;
    let mut bytes = Vec::new();
    for instruction in instructions {
        let pc = base_address
            .checked_add(bytes.len() as u64)
            .ok_or_else(|| "instruction address overflow".to_owned())?;
        let encoding = backend
            .parse_template_at(arch.key(), instruction, pc)
            .and_then(|template| template.encode(&[]))
            .map_err(|error| error.message)?
            .into_iter()
            .min_by(|left, right| left.len().cmp(&right.len()).then(left.cmp(right)))
            .ok_or_else(|| format!("no encoding for `{instruction}`"))?;
        bytes.extend(encoding);
    }
    Ok(bytes)
}

/// Encode a sequence of concrete instructions, choosing each instruction's
/// shortest encoding in the same canonical order as a Bsed emission.
pub fn assemble_instructions<'a>(
    architecture: &str,
    instructions: impl IntoIterator<Item = &'a str>,
) -> Result<Vec<u8>, String> {
    assemble_instructions_at(architecture, 0, instructions)
}

/// Whether `atom` compiles as a match-side atom on `architecture`; the
/// error is the atom diagnostic (unknown mnemonic with the nearest ones,
/// unknown class, no matching form).
pub fn check_assembly_atom(architecture: &str, atom: &str) -> Result<(), String> {
    let architecture = Architecture::parse(architecture).map_err(|error| error.to_string())?;
    compile(architecture, atom, &BTreeMap::new(), false)
        .map(|_| ())
        .map_err(|error| error.to_string())
}

/// The static value type of an assembly atom hole, read before an
/// architecture is known.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AssemblyHoleType {
    /// `$name:u8` (or `u16`, `u32`, `u64`): an unsigned integer operand.
    Unsigned,
    /// `$name:i8` (or wider), or a hole restricted to an integer class.
    Signed,
    /// Any other hole: its value is the operand the disassembler spells
    /// (`x8`, `ne`), so it projects as that text.
    Operand,
}

/// One distinct `$name` hole of an assembly atom and its static type.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AssemblyHoleShape {
    pub name: String,
    pub ty: AssemblyHoleType,
}

/// The distinct unqualified holes of one atom, in first-appearance order;
/// empty when the hole syntax is malformed.
#[must_use]
pub fn assembly_hole_shapes(atom: &str) -> Vec<AssemblyHoleShape> {
    let Ok(scanned) = scan(atom) else {
        return Vec::new();
    };
    let mut shapes: Vec<AssemblyHoleShape> = Vec::new();
    for hole in scanned.holes {
        if hole.name.contains('.') || shapes.iter().any(|shape| shape.name == hole.name) {
            continue;
        }
        let ty = hole
            .restriction
            .as_deref()
            .map_or(AssemblyHoleType::Operand, restriction_type);
        shapes.push(AssemblyHoleShape {
            name: hole.name,
            ty,
        });
    }
    shapes
}

fn restriction_type(authored: &str) -> AssemblyHoleType {
    let (qualifier, name) = authored
        .split_once('.')
        .map_or((None, authored), |(qualifier, name)| {
            (Some(qualifier), name)
        });
    if let Some(range) = scalar_range(name) {
        return if range.minimum < 0 {
            AssemblyHoleType::Signed
        } else {
            AssemblyHoleType::Unsigned
        };
    }
    let integer = match qualifier {
        Some(qualifier) => Architecture::parse(qualifier)
            .is_ok_and(|architecture| integer_class(architecture, name)),
        None => assembly_architectures()
            .iter()
            .filter_map(|name| Architecture::parse(name).ok())
            .any(|architecture| integer_class(architecture, name)),
    };
    if integer {
        AssemblyHoleType::Signed
    } else {
        AssemblyHoleType::Operand
    }
}

// ---------------------------------------------------------------------------
// Restrictions and classes
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct ScalarRange {
    kind: &'static str,
    minimum: i128,
    maximum: i128,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Restriction {
    Class(&'static str),
    Scalar(ScalarRange),
}

fn scalar_range(name: &str) -> Option<ScalarRange> {
    let (kind, minimum, maximum) = match name {
        "u8" => ("u8", 0, i128::from(u8::MAX)),
        "u16" => ("u16", 0, i128::from(u16::MAX)),
        "u32" => ("u32", 0, i128::from(u32::MAX)),
        "u64" => ("u64", 0, i128::from(u64::MAX)),
        "i8" => ("i8", i128::from(i8::MIN), i128::from(i8::MAX)),
        "i16" => ("i16", i128::from(i16::MIN), i128::from(i16::MAX)),
        "i32" => ("i32", i128::from(i32::MIN), i128::from(i32::MAX)),
        "i64" => ("i64", i128::from(i64::MIN), i128::from(i64::MAX)),
        _ => return None,
    };
    Some(ScalarRange {
        kind,
        minimum,
        maximum,
    })
}

fn resolve_restriction(
    architecture: Architecture,
    authored: &str,
) -> Result<Restriction, AssemblyError> {
    let name = match authored.split_once('.') {
        Some((qualifier, name)) => {
            let qualified = Architecture::parse(qualifier)?;
            if qualified.family() != architecture.family() {
                return Err(AssemblyError::Template(format!(
                    "operand class `{authored}` belongs to {}, not {}",
                    qualified.key(),
                    architecture.key()
                )));
            }
            name
        }
        None => authored,
    };
    if let Some(range) = scalar_range(name) {
        return Ok(Restriction::Scalar(range));
    }
    let Some(backend) = active_backend() else {
        return Err(AssemblyError::BackendUnavailable);
    };
    let classes = backend.template_classes(architecture.key());
    classes
        .iter()
        .find(|class| class.eq_ignore_ascii_case(name))
        .map(|class| Restriction::Class(class))
        .ok_or_else(|| AssemblyError::UnknownClass {
            authored: authored.to_owned(),
            architecture: architecture.key(),
            nearest: nearest_names(name, classes),
            valid: classes.to_vec(),
        })
}

fn nearest_clause(nearest: &[&str]) -> String {
    if nearest.is_empty() {
        String::new()
    } else {
        format!(" (nearest: {})", nearest.join(", "))
    }
}

/// The (at most three) names closest to `name` by edit distance.
fn nearest_names(name: &str, names: &[&'static str]) -> Vec<&'static str> {
    fn distance(left: &str, right: &str) -> usize {
        let right = right.as_bytes();
        let mut row = (0..=right.len()).collect::<Vec<_>>();
        for (i, a) in left.bytes().enumerate() {
            let mut previous = row[0];
            row[0] = i + 1;
            for (j, b) in right.iter().enumerate() {
                let substitution = previous + usize::from(!a.eq_ignore_ascii_case(b));
                previous = row[j + 1];
                row[j + 1] = substitution.min(row[j] + 1).min(row[j + 1] + 1);
            }
        }
        row[right.len()]
    }
    let mut ranked = names
        .iter()
        .map(|candidate| (distance(name, candidate), *candidate))
        .filter(|(distance, candidate)| *distance <= candidate.len().max(name.len()) / 2 + 1)
        .collect::<Vec<_>>();
    ranked.sort();
    ranked
        .into_iter()
        .take(3)
        .map(|(_, candidate)| candidate)
        .collect()
}

/// Whether the ISA reads `class` values as plain integers (immediates,
/// displacements, branch displacements, scales).
fn integer_class(architecture: Architecture, class: &str) -> bool {
    active_backend()
        .and_then(|backend| backend.template_class_info(architecture.key(), class))
        .is_some_and(|info| info.kind == ClassKind::Integer)
}

pub(crate) fn qualified(architecture: Architecture, class: &str) -> String {
    format!("{}.{class}", architecture.family())
}

/// The class of a qualified capture type on `architecture`. A class from
/// another architecture is returned whole: it converts to nothing.
fn local_class(architecture: Architecture, qualified: &str) -> &str {
    match qualified.split_once('.') {
        Some((family, class)) if family == architecture.family() => class,
        _ => qualified,
    }
}

/// `value` of class `from` (`None`: a plain integer) as a value of class
/// `to`: the same number between integer classes, otherwise the operand the
/// disassembler spells identically (`x8` is both `gpr64` 8 and `gpr64sp` 8;
/// `xzr` and `sp` are not the same operand).
fn convert(architecture: Architecture, from: Option<&str>, value: i128, to: &str) -> Option<i128> {
    let backend = active_backend()?;
    let arch = architecture.key();
    if let Some(from) = from
        && from == to
    {
        return Some(value);
    }
    if let Some(converted) = backend.convert_template_value(arch, from, value, to) {
        return converted;
    }
    match from {
        Some(from) if !integer_class(architecture, from) || !integer_class(architecture, to) => {
            let spelling = backend.format_template_value(arch, from, value)?;
            backend.parse_template_value(arch, to, &spelling)
        }
        _ if integer_class(architecture, to) => backend
            .format_template_value(arch, to, value)
            .map(|_| value),
        _ => None,
    }
}

/// Spell one captured operand as the disassembler does (`x8`, `ne`, `.+8`).
pub(crate) fn capture_spelling(assembly_type: &str, value: i128) -> Option<String> {
    let (family, class) = assembly_type.split_once('.')?;
    let arch = Architecture::parse(family).ok()?;
    active_backend()?.format_template_value(arch.key(), class, value)
}

/// Zero-allocation spelling of one captured assembly operand into `out`.
pub(crate) fn write_capture_spelling(
    assembly_type: &str,
    value: i128,
    file_target: Option<i128>,
    out: &mut String,
) -> bool {
    let Some((family, class)) = assembly_type.split_once('.') else {
        return false;
    };
    let Ok(arch) = Architecture::parse(family) else {
        return false;
    };
    let Some(backend) = active_backend() else {
        return false;
    };
    if !backend.format_template_value_into(arch.key(), class, value, out) {
        return false;
    }
    if file_target.is_some() && !out.starts_with('.') {
        out.clear();
        let sign = if value < 0 { '-' } else { '+' };
        let _ = std::fmt::Write::write_fmt(out, format_args!(".{sign}{:#x}", value.unsigned_abs()));
    }
    true
}

// ---------------------------------------------------------------------------
// Compiled atoms
// ---------------------------------------------------------------------------

#[derive(Debug)]
struct CompiledHole {
    name: String,
    classes: Vec<&'static str>,
    /// How the hole's values relate to the instruction's position, when
    /// every candidate form agrees.
    position: Option<TemplatePosition>,
    /// The values each class can hold here, across the candidate forms.
    domains: Vec<TemplateClassDomain>,
    scalar: Option<ScalarRange>,
    /// The class a declared parameter of this name binds.
    declared: Option<&'static str>,
}

#[derive(Debug)]
struct CompiledAtom {
    template: Arc<dyn CompiledTemplate>,
    holes: Vec<CompiledHole>,
    /// A closed atom's encodings, shortest then byte order.
    fixed: Result<Vec<Vec<u8>>, AssemblyError>,
    min_width: usize,
    /// Hole names in first-appearance order.
    names: Vec<String>,
}

fn compile_atom(
    architecture: Architecture,
    source: &str,
    declared: &BTreeMap<String, String>,
) -> Result<CompiledAtom, AssemblyError> {
    let scanned = scan(source)?;
    let mut text = String::with_capacity(source.len() + 8);
    let mut names = BTreeMap::<String, String>::new();
    let mut restrictions = BTreeMap::<String, Restriction>::new();
    let mut cursor = 0;
    for hole in &scanned.holes {
        text.push_str(&source[cursor..hole.start]);
        cursor = hole.end;
        let isa_name = hole.name.replace('.', "__");
        if let Some(previous) = names.insert(isa_name.clone(), hole.name.clone())
            && previous != hole.name
        {
            return Err(AssemblyError::Template(format!(
                "holes `${previous}` and `${}` collide; rename one",
                hole.name
            )));
        }
        let restriction = hole
            .restriction
            .as_deref()
            .map(|spec| resolve_restriction(architecture, spec))
            .transpose()?;
        if let Some(restriction) = restriction
            && let Some(previous) = restrictions.insert(hole.name.clone(), restriction)
            && previous != restriction
        {
            return Err(AssemblyError::Template(format!(
                "hole `${}` carries two different restrictions",
                hole.name
            )));
        }
        // A binding declared as one integer class picks that reading of the
        // operand (a bare `[$t]` is a displacement, not a base register);
        // register bindings are checked by the static types instead, which
        // accept a register another class spells identically.
        let backend = active_backend().ok_or(AssemblyError::BackendUnavailable)?;
        let class = match restriction {
            Some(Restriction::Class(class)) => Some(class),
            Some(Restriction::Scalar(_)) => None,
            None => declared
                .get(&hole.name)
                .map(|class| local_class(architecture, class))
                .and_then(|class| {
                    backend
                        .template_classes(architecture.key())
                        .iter()
                        .copied()
                        .find(|known| *known == class)
                })
                .filter(|class| integer_class(architecture, class)),
        };
        // Braces only where a letter or digit follows: not every ISA lexer
        // accepts `${name}`.
        let braced = source
            .as_bytes()
            .get(hole.end)
            .copied()
            .is_some_and(is_ident);
        let _ = match (class, braced) {
            (Some(class), true) => write!(text, "${{{isa_name}:{class}}}"),
            (Some(class), false) => write!(text, "${isa_name}:{class}"),
            (None, true) => write!(text, "${{{isa_name}}}"),
            (None, false) => write!(text, "${isa_name}"),
        };
    }
    text.push_str(&source[cursor..]);
    let backend = active_backend().ok_or(AssemblyError::BackendUnavailable)?;
    let template = backend
        .parse_template(architecture.key(), &text)
        .map_err(|error| AssemblyError::isa(&error))?;
    let holes = template
        .holes()
        .iter()
        .map(|hole| {
            let name = names
                .get(&hole.name)
                .cloned()
                .unwrap_or_else(|| hole.name.clone());
            let scalar = match restrictions.get(&name) {
                Some(Restriction::Scalar(range)) => Some(*range),
                _ => None,
            };
            let mut classes = hole.classes.clone();
            if let Some(range) = scalar {
                classes.retain(|class| integer_class(architecture, class));
                if classes.is_empty() {
                    return Err(AssemblyError::Restriction {
                        name,
                        restriction: range.kind.to_owned(),
                        classes: hole.classes.clone(),
                    });
                }
            }
            let declared = declared
                .get(&name)
                .map(|class| local_class(architecture, class))
                .and_then(|class| classes.iter().copied().find(|known| *known == class));
            Ok(CompiledHole {
                name,
                classes,
                position: hole.position,
                domains: hole.domains.clone(),
                scalar,
                declared,
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let fixed = if holes.is_empty() && !scanned.wildcard {
        template
            .encode(&[])
            .map(|mut encodings| {
                encodings.sort_by(|left, right| left.len().cmp(&right.len()).then(left.cmp(right)));
                encodings.dedup();
                encodings
            })
            .map_err(|error| AssemblyError::isa(&error))
    } else {
        Err(AssemblyError::Template("the atom has open operands".into()))
    };
    let min_width = if architecture.is_a64() {
        4
    } else {
        fixed
            .as_ref()
            .ok()
            .and_then(|encodings| encodings.iter().map(Vec::len).min())
            .unwrap_or_else(|| architecture.alignment())
    };
    let names = holes.iter().map(|hole| hole.name.clone()).collect();
    Ok(CompiledAtom {
        template,
        holes,
        fixed,
        min_width,
        names,
    })
}

/// One compiled atom. It serializes as its architecture and text and
/// compiles again on first use.
#[derive(Clone)]
pub struct AssemblyProgram {
    architecture: Architecture,
    text: String,
    declared: BTreeMap<String, String>,
    compiled: OnceLock<Arc<CompiledAtom>>,
}

impl AssemblyProgram {
    fn compiled(&self) -> Result<&CompiledAtom, AssemblyError> {
        if let Some(atom) = self.compiled.get() {
            return Ok(&**atom);
        }
        let atom = Arc::new(compile_atom(self.architecture, &self.text, &self.declared)?);
        Ok(&**self.compiled.get_or_init(|| atom))
    }

    pub(crate) fn wasm_address_width_independent(&self) -> bool {
        self.compiled()
            .is_ok_and(|a| a.template.wasm_address_width_independent())
    }

    /// The fewest bytes one match consumes.
    pub(crate) fn min_width(&self) -> usize {
        self.compiled()
            .map_or_else(|_| self.architecture.alignment(), |atom| atom.min_width)
    }

    pub(crate) fn match_file(
        &self,
        file: &crate::file_rewrite::FileInput,
        range: std::ops::Range<usize>,
        matcher: impl Fn(&[u8]) -> Result<Option<ProgramMatch>, crate::BsedError>,
    ) -> Result<Option<ProgramMatch>, crate::BsedError> {
        let wasm = self.architecture.is_wasm();
        // Native instructions/packets fit in 64 bytes. Each explicitly written
        // Wasm table entry has at most three padded LEB indices and a tag.
        let bound = if wasm {
            64usize.saturating_add(self.text.len().saturating_mul(16))
        } else {
            64
        };
        let n = range.len().min(bound);
        let result = file.bytes(range.start, n, &matcher)??;
        if result.is_some()
            || !wasm
            || n == range.len()
            || !file.bytes(range.start, n.min(64), |b| {
                self.could_match(b, range.start as u64)
            })?
        {
            return Ok(result);
        }
        let Some(backend) = active_backend() else {
            return Err(crate::BsedError::Evaluation(
                AssemblyError::BackendUnavailable.to_string(),
            ));
        };
        let mut result = Ok(None);
        let mut reader =
            backend.new_instruction_reader(self.architecture.key(), Box::new(file.reader(range)));
        let width = reader
            .wildcard_table_len(&mut |sample| {
                result = matcher(sample);
                matches!(result, Ok(Some(_)))
            })
            .map_err(crate::file_rewrite::read_error)?;
        let matched = result?;
        Ok(match (width, matched) {
            (Some(n), Some(mut m)) => {
                m.width = usize::try_from(n).map_err(|_| crate::BsedError::Range)?;
                Some(m)
            }
            _ => None,
        })
    }

    /// Matches start only at multiples of this many bytes.
    pub(crate) fn alignment(&self) -> usize {
        self.architecture.alignment()
    }

    /// Each hole's static classes, in first-appearance order.
    pub(crate) fn hole_types(&self) -> Vec<(String, Vec<&'static str>)> {
        self.compiled()
            .map(|atom| {
                atom.holes
                    .iter()
                    .map(|hole| (hole.name.clone(), hole.classes.clone()))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Hole names in first-appearance order.
    pub(crate) fn hole_names(&self) -> &[String] {
        self.compiled().map_or(&[], |atom| atom.names.as_slice())
    }

    /// Cheap prefilter: `false` only when the instruction at the start of
    /// `bytes` (at absolute `offset`) cannot match. A program that fails to
    /// compile passes, so matching reports its error.
    pub(crate) fn could_match(&self, bytes: &[u8], offset: u64) -> bool {
        offset.is_multiple_of(self.architecture.alignment() as u64)
            && self
                .compiled()
                .map_or(true, |atom| atom.template.could_match(bytes))
    }

    /// The bytes a match can start with (bit `b` of word `b / 64`).
    pub(crate) fn first_bytes(&self) -> [u64; 4] {
        self.compiled()
            .map_or([u64::MAX; 4], |atom| atom.template.first_bytes())
    }

    /// Most selective fixed-offset byte filter `(offset, allowed_bytes, min_len)`.
    pub(crate) fn start_byte_filter(&self) -> (usize, [u64; 4], usize) {
        self.compiled().map_or((0, [u64::MAX; 4], 1), |atom| {
            let (offset, set, min_len) = atom.template.start_byte_filter();
            let min_len = min_len.max(offset.saturating_add(1));
            (offset, set, min_len)
        })
    }

    /// Expose compiled atom internals for single-atom hot-loop scanning.
    pub(crate) fn compiled_fast(&self) -> Result<CompiledAssemblyFast<'_>, AssemblyError> {
        let backend = active_backend().ok_or(AssemblyError::BackendUnavailable)?;
        let atom = self.compiled()?;
        Ok(CompiledAssemblyFast {
            architecture: self.architecture,
            backend,
            atom,
            has_scalar_ranges: atom.holes.iter().any(|h| h.scalar.is_some()),
        })
    }

    /// Build a direct match-to-emit assembly rewrite plan that bypasses
    /// `CaptureMap` construction/lookup when every emitted hole maps directly
    /// from a matched hole without PC-relative targets or scalar checks.
    pub(crate) fn compiled_direct_rewrite<'a>(
        &'a self,
        emit: &'a AssemblyProgram,
    ) -> Option<CompiledDirectAsmRewrite<'a>> {
        if self.architecture != emit.architecture {
            return None;
        }
        let match_atom = self.compiled().ok()?;
        let emit_atom = emit.compiled().ok()?;
        if match_atom.holes.len() > 8 || emit_atom.holes.len() > 8 {
            return None;
        }
        if match_atom.holes.iter().any(|h| h.scalar.is_some())
            || emit_atom.holes.iter().any(|h| h.scalar.is_some())
        {
            return None;
        }
        let emit_fixed = if emit_atom.holes.is_empty() {
            let fixed = emit_atom.fixed.as_ref().ok()?;
            let best = fixed
                .iter()
                .min_by(|a, b| a.len().cmp(&b.len()).then_with(|| a.cmp(b)))?;
            Some(best.as_slice())
        } else {
            None
        };
        let mut hole_map = [0u8; 8];
        for (dst_i, eh) in emit_atom.holes.iter().enumerate() {
            if eh
                .position
                .is_some_and(TemplatePosition::is_position_dependent)
            {
                return None;
            }
            let src_i = match_atom.holes.iter().position(|mh| mh.name == eh.name)?;
            if match_atom.holes[src_i]
                .position
                .is_some_and(TemplatePosition::is_position_dependent)
            {
                return None;
            }
            hole_map[dst_i] = src_i as u8;
        }
        Some(CompiledDirectAsmRewrite {
            architecture: self.architecture,
            match_atom,
            emit_atom,
            emit_fixed,
            hole_map,
            match_holes: match_atom.holes.len(),
            emit_holes: emit_atom.holes.len(),
        })
    }
}

pub(crate) struct CompiledDirectAsmRewrite<'a> {
    architecture: Architecture,
    match_atom: &'a CompiledAtom,
    emit_atom: &'a CompiledAtom,
    emit_fixed: Option<&'a [u8]>,
    hole_map: [u8; 8],
    match_holes: usize,
    emit_holes: usize,
}

impl CompiledDirectAsmRewrite<'_> {
    #[inline]
    pub(crate) fn match_hole_count(&self) -> usize {
        self.match_holes
    }

    #[inline]
    pub(crate) fn match_raw(&self, input: &[u8], bound: &mut Vec<MatchedOperand>) -> Option<usize> {
        bound.clear();
        self.match_atom.template.matches(input, bound)
    }

    /// Try to emit directly from matched operands. Returns `Some(())` on
    /// fast success, or `None` when multi-class search / target handling /
    /// error reporting should run through the general `CaptureMap` + `emit_into` path.
    #[inline]
    pub(crate) fn try_emit_direct(
        &self,
        bound: &[MatchedOperand],
        out: &mut Vec<u8>,
    ) -> Option<()> {
        if let Some(fixed) = self.emit_fixed {
            out.extend_from_slice(fixed);
            return Some(());
        }
        if bound.len() < self.match_holes {
            return None;
        }
        let dummy = EncodeOperand {
            class: "",
            value: 0,
            position: TemplatePosition::Fixed,
        };
        let mut chosen = [dummy; 8];
        for i in 0..self.emit_holes {
            let op = &bound[self.hole_map[i] as usize];
            if op.position.is_position_dependent() {
                return None;
            }
            let target_classes = &self.emit_atom.holes[i].classes;
            if target_classes.contains(&op.class) {
                chosen[i] = EncodeOperand {
                    class: op.class,
                    value: op.value,
                    position: TemplatePosition::Fixed,
                };
            } else {
                // Single-step class conversion (e.g. `gpr64` -> `gpr64sp` for x0..x30)
                // without building CaptureMap.
                let mut found = None;
                for &to in target_classes {
                    if let Some(val) = convert(self.architecture, Some(op.class), op.value, to) {
                        found = Some(EncodeOperand {
                            class: to,
                            value: val,
                            position: TemplatePosition::Fixed,
                        });
                        break;
                    }
                }
                chosen[i] = found?;
            }
        }
        let start = out.len();
        match self
            .emit_atom
            .template
            .encode_first_into(&chosen[..self.emit_holes], out)
        {
            Ok(true) => Some(()),
            _ => {
                out.truncate(start);
                None
            }
        }
    }
}

pub(crate) struct CompiledAssemblyFast<'a> {
    architecture: Architecture,
    backend: &'static dyn AssemblyBackend,
    atom: &'a CompiledAtom,
    has_scalar_ranges: bool,
}

impl CompiledAssemblyFast<'_> {
    #[inline]
    pub(crate) fn alignment(&self) -> usize {
        self.architecture.alignment()
    }

    #[inline]
    pub(crate) fn could_match(&self, bytes: &[u8]) -> bool {
        self.atom.template.could_match(bytes)
    }

    /// Fast capture-free match returning consumed byte width.
    #[inline]
    pub(crate) fn match_span_only(
        &self,
        input: &[u8],
        bound: &mut Vec<MatchedOperand>,
    ) -> Option<usize> {
        if !self.has_scalar_ranges {
            return self.atom.template.matches_only(input);
        }
        bound.clear();
        let width = self.atom.template.matches(input, bound)?;
        for (hole, operand) in self.atom.holes.iter().zip(bound.iter()) {
            if let Some(range) = hole.scalar
                && (!integer_class(self.architecture, operand.class)
                    || !(range.minimum..=range.maximum).contains(&operand.value))
            {
                return None;
            }
        }
        Some(width)
    }

    /// Fast match populating a reusable `CaptureMap` directly without
    /// constructing `State`, `States`, or `SmallAssemblyCaptures`.
    #[inline]
    pub(crate) fn match_into_captures(
        &self,
        full_input: &[u8],
        boundary: usize,
        region_end: usize,
        capture_start: u64,
        address: u64,
        bound: &mut Vec<MatchedOperand>,
        captures: &mut crate::CaptureMap,
    ) -> Option<usize> {
        bound.clear();
        let width = self
            .atom
            .template
            .matches(&full_input[boundary..region_end], bound)?;
        let end = boundary + width;
        captures.clear();
        let raw_bytes = &full_input[boundary..end];
        for (hole, operand) in self.atom.holes.iter().zip(bound.iter()) {
            if let Some(range) = hole.scalar
                && (!integer_class(self.architecture, operand.class)
                    || !(range.minimum..=range.maximum).contains(&operand.value))
            {
                captures.clear();
                return None;
            }
            let target = operand
                .position
                .is_position_dependent()
                .then(|| {
                    self.backend
                        .template_target(operand.position, address, operand.value)
                })
                .flatten();
            let key = crate::SmallStr::<22>::from_str(&hole.name);
            let kind = crate::SmallStr::<22>::from_pair(self.architecture.family(), operand.class);
            if let Some(existing) = captures.get(key.as_str()) {
                if existing.scalar() != Some(operand.value)
                    || existing.assembly_type_str() != Some(kind.as_str())
                {
                    captures.clear();
                    return None;
                }
                continue;
            }
            captures.insert(
                key,
                crate::StateCapture::new(
                    capture_start,
                    crate::CaptureBytes::from_slice(raw_bytes),
                    Some(operand.value),
                    None,
                    Some(kind),
                    target,
                ),
            );
        }
        Some(width)
    }
}

impl PartialEq for AssemblyProgram {
    fn eq(&self, other: &Self) -> bool {
        self.architecture == other.architecture
            && self.text == other.text
            && self.declared == other.declared
    }
}

impl Eq for AssemblyProgram {}

impl fmt::Debug for AssemblyProgram {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AssemblyProgram")
            .field("architecture", &self.architecture.key())
            .field("text", &self.text)
            .field("declared", &self.declared)
            .finish_non_exhaustive()
    }
}

#[derive(Serialize, Deserialize)]
struct AssemblyProgramWire {
    architecture: String,
    text: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    declared: BTreeMap<String, String>,
}

impl Serialize for AssemblyProgram {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        AssemblyProgramWire {
            architecture: self.architecture.key().to_owned(),
            text: self.text.clone(),
            declared: self.declared.clone(),
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for AssemblyProgram {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let wire = AssemblyProgramWire::deserialize(deserializer)?;
        Ok(Self {
            architecture: Architecture::parse(&wire.architecture)
                .map_err(serde::de::Error::custom)?,
            text: wire.text,
            declared: wire.declared,
            compiled: OnceLock::new(),
        })
    }
}

// ---------------------------------------------------------------------------
// Static hole types
// ---------------------------------------------------------------------------

/// What a name can hold where it is used, on one architecture.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct StaticType {
    /// The operand classes it can hold; `None` for a plain integer (a
    /// scalar capture, an Int binding or an integer-typed parameter).
    pub(crate) classes: Option<Vec<&'static str>>,
    /// Where it was bound, for diagnostics: an atom or capture spelling.
    pub(crate) origin: String,
    /// The integer values it can hold, when known; `None` when unknown (an
    /// Int binding) or not an integer (a register, a target).
    pub(crate) values: Option<Vec<ValueRange>>,
}

impl StaticType {
    /// A plain integer bound by `origin`, of unknown value.
    pub(crate) fn integer(origin: impl Into<String>) -> Self {
        Self {
            classes: None,
            origin: origin.into(),
            values: None,
        }
    }

    /// A plain integer bound by `origin` to `minimum..=maximum` (a scalar
    /// capture's type).
    pub(crate) fn integer_in(origin: impl Into<String>, minimum: i128, maximum: i128) -> Self {
        Self {
            values: Some(vec![ValueRange {
                min: minimum,
                max: maximum,
                step: 1,
            }]),
            ..Self::integer(origin)
        }
    }

    /// The type a declared spelling names: a class (`gpr64`,
    /// `arm64.gpr64`) or, for a Bsed integer type, `int` or anything
    /// unrecognized, a plain integer.
    pub(crate) fn from_spec(architecture: Architecture, spec: &str, origin: &str) -> Self {
        match resolve_restriction(architecture, spec) {
            Ok(Restriction::Class(class)) => Self {
                classes: Some(vec![class]),
                origin: origin.to_owned(),
                values: None,
            },
            Ok(Restriction::Scalar(range)) => {
                Self::integer_in(origin, range.minimum, range.maximum)
            }
            Err(_) => Self::integer(origin),
        }
    }

    /// The union of two bindings of one name (alternatives that each bind
    /// it); `None` when they share no operand.
    pub(crate) fn union(&self, other: &Self, architecture: Architecture) -> Option<Self> {
        let values = match (&self.values, &other.values) {
            (Some(left), Some(right)) => Some([left.as_slice(), right.as_slice()].concat()),
            _ => None,
        };
        self.union_classes(other, architecture)
            .map(|union| Self { values, ..union })
    }

    fn union_classes(&self, other: &Self, architecture: Architecture) -> Option<Self> {
        match (&self.classes, &other.classes) {
            (None, None) => Some(self.clone()),
            (Some(left), Some(right)) => {
                if !left
                    .iter()
                    .any(|a| right.iter().any(|b| compatible(architecture, a, b)))
                {
                    return None;
                }
                let mut classes = left.clone();
                for class in right {
                    if !classes.contains(class) {
                        classes.push(class);
                    }
                }
                Some(Self {
                    classes: Some(classes),
                    origin: self.origin.clone(),
                    values: None,
                })
            }
            (Some(classes), None) | (None, Some(classes)) => classes
                .iter()
                .any(|class| integer_class(architecture, class))
                .then(|| Self::integer(self.origin.clone())),
        }
    }
}

/// An arithmetic progression of integer values, `min..=max` by `step`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ValueRange {
    pub(crate) min: i128,
    pub(crate) max: i128,
    pub(crate) step: i128,
}

fn egcd(a: i128, b: i128) -> (i128, i128, i128) {
    let (mut old_r, mut r) = (a, b);
    let (mut old_s, mut s) = (1_i128, 0_i128);
    let (mut old_t, mut t) = (0_i128, 1_i128);
    while r != 0 {
        let q = old_r / r;
        (old_r, r) = (r, old_r - q * r);
        (old_s, s) = (s, old_s - q * s);
        (old_t, t) = (t, old_t - q * t);
    }
    if old_r < 0 {
        (-old_r, -old_s, -old_t)
    } else {
        (old_r, old_s, old_t)
    }
}

fn mul_mod_u128(mut a: u128, mut b: u128, m: u128) -> u128 {
    if m <= 1 {
        return 0;
    }
    a %= m;
    b %= m;
    let mut acc = 0_u128;
    while b > 0 {
        if b & 1 == 1 {
            acc = if acc >= m - a { acc - (m - a) } else { acc + a };
        }
        a = if a >= m - a { a - (m - a) } else { a + a };
        b >>= 1;
    }
    acc
}

/// The values two progressions share, computed in O(log step) via extended GCD.
fn intersect_one(a: ValueRange, b: ValueRange) -> Option<ValueRange> {
    if a.step <= 0 || b.step <= 0 {
        return None;
    }
    let low = a.min.max(b.min);
    let high = a.max.min(b.max);
    if low > high {
        return None;
    }
    // First value at or above `low` on progression `a`.
    let rem_a = (a.min.checked_sub(low)?).rem_euclid(a.step);
    let x0 = low.checked_add(rem_a)?;
    if x0 > high {
        return None;
    }
    let (g, u, _) = egcd(a.step, b.step);
    let diff = b.min.checked_sub(x0)?;
    if diff % g != 0 {
        return None;
    }
    let m = b.step / g;
    let rhs = (diff / g).rem_euclid(m) as u128;
    let inv = u.rem_euclid(m) as u128;
    let k = i128::try_from(mul_mod_u128(rhs, inv, m as u128)).ok()?;
    let value = x0.checked_add(k.checked_mul(a.step)?)?;
    if value > high {
        return None;
    }
    let step = (a.step / g).checked_mul(b.step)?;
    let span = high.checked_sub(value)?;
    let max = value.checked_add((span / step).checked_mul(step)?)?;
    Some(ValueRange {
        min: value,
        max,
        step,
    })
}

fn intersect(a: &[ValueRange], b: &[ValueRange]) -> Vec<ValueRange> {
    a.iter()
        .flat_map(|left| b.iter().filter_map(|right| intersect_one(*left, *right)))
        .collect()
}

/// Whether every value of `values` is in one of `domains`.
fn contained(values: &[ValueRange], domains: &[ValueRange]) -> bool {
    values.iter().all(|value| {
        domains.iter().any(|domain| {
            domain.min <= value.min
                && value.max <= domain.max
                && (value.min - domain.min).rem_euclid(domain.step) == 0
                && (value.min == value.max || value.step % domain.step == 0)
        })
    })
}

fn describe_values(values: &[ValueRange]) -> String {
    values
        .iter()
        .map(|range| match range.step {
            1 => format!("{}..={}", range.min, range.max),
            step => format!("{}..={} step {step}", range.min, range.max),
        })
        .collect::<Vec<_>>()
        .join(" or ")
}

/// The integer values a hole can bind: its integer classes' domains,
/// narrowed by a `:uN`/`:iN` restriction. `None` for a target (its reach is
/// checked where it is emitted) or a hole with no integer class.
fn hole_values(architecture: Architecture, hole: &CompiledHole) -> Option<Vec<ValueRange>> {
    if hole
        .position
        .is_some_and(TemplatePosition::is_position_dependent)
    {
        return None;
    }
    let mut values = hole
        .domains
        .iter()
        .filter(|entry| integer_class(architecture, entry.class))
        .map(|entry| ValueRange {
            min: entry.domain.min,
            max: entry.domain.max,
            step: entry.domain.step.max(1),
        })
        .collect::<Vec<_>>();
    if values.is_empty() {
        return None;
    }
    if let Some(range) = hole.scalar {
        values = intersect(
            &values,
            &[ValueRange {
                min: range.minimum,
                max: range.maximum,
                step: 1,
            }],
        );
    }
    Some(values)
}

/// The values every candidate form provably encodes here, or `None` when a
/// domain is only a necessary bound (containment cannot be proven).
fn exact_values(architecture: Architecture, hole: &CompiledHole) -> Option<Vec<ValueRange>> {
    let entries = hole
        .domains
        .iter()
        .filter(|entry| integer_class(architecture, entry.class))
        .collect::<Vec<_>>();
    if entries.is_empty() || entries.iter().any(|entry| !entry.domain.exact) {
        return None;
    }
    hole_values(architecture, hole)
}

thread_local! {
    static COMPATIBLE: std::cell::RefCell<BTreeMap<(&'static str, &'static str, &'static str), bool>> =
        const { std::cell::RefCell::new(BTreeMap::new()) };
}

/// Whether a value of class `a` can be the same operand as one of class
/// `b`: the same class, two integer classes (they meet by value), or two
/// classes some operand spells identically in (`x8` is `gpr64` and
/// `gpr64sp`). Computed from the ISA's formatter and parser, cached.
fn compatible(architecture: Architecture, a: &'static str, b: &'static str) -> bool {
    if a == b {
        return true;
    }
    if integer_class(architecture, a) && integer_class(architecture, b) {
        return true;
    }
    if integer_class(architecture, a) || integer_class(architecture, b) {
        return false;
    }
    let Some(backend) = active_backend() else {
        return false;
    };
    let arch = architecture.key();
    let key = (arch, a.min(b), a.max(b));
    if let Some(known) = COMPATIBLE.with_borrow(|cache| cache.get(&key).copied()) {
        return known;
    }
    let spelled = |from: &str, to: &str| {
        (0..=512_i128).any(|value| {
            backend
                .format_template_value(arch, from, value)
                .is_some_and(|spelling| backend.parse_template_value(arch, to, &spelling).is_some())
        })
    };
    let result = spelled(a, b) || spelled(b, a);
    COMPATIBLE.with_borrow_mut(|cache| cache.insert(key, result));
    result
}

/// The classes of `here` a binding of `bound` can meet; `None` for a plain
/// integer binding means every integer class.
pub(crate) fn meet(
    architecture: Architecture,
    bound: Option<&[&'static str]>,
    here: &[&'static str],
) -> Vec<&'static str> {
    here.iter()
        .copied()
        .filter(|class| match bound {
            Some(bound) => bound.iter().any(|b| compatible(architecture, b, class)),
            None => integer_class(architecture, class),
        })
        .collect()
}

/// "a register (gpr64)", "an integer (immediate)", "a target (label)", "an
/// integer", or a mixture.
pub(crate) fn describe(architecture: Architecture, classes: Option<&[&'static str]>) -> String {
    let Some(classes) = classes else {
        return "an integer".into();
    };
    let kind = |class: &str| match active_backend()
        .and_then(|backend| backend.template_class_info(architecture.key(), class))
        .map(|info| info.kind)
    {
        Some(ClassKind::Register) => "a register",
        Some(ClassKind::Integer) if matches!(class, "label" | "relative") => "a target",
        Some(ClassKind::Integer) => "an integer",
        _ => "a named operand",
    };
    let kinds = classes.iter().map(|class| kind(class)).collect::<Vec<_>>();
    if kinds.windows(2).all(|pair| pair[0] == pair[1]) {
        format!(
            "{} ({})",
            kinds.first().copied().unwrap_or("nothing"),
            classes.join(", ")
        )
    } else {
        format!("one of {}", classes.join(", "))
    }
}

#[derive(Clone, Debug)]
pub(crate) struct CompiledAssembly {
    pub(crate) program: AssemblyProgram,
    /// Holes this atom binds (every hole whose name `available` lacks) and
    /// their static types.
    pub(crate) binders: Vec<(String, StaticType)>,
    /// Bound names this atom constrains, narrowed to what it accepts.
    pub(crate) constrained: Vec<(String, StaticType)>,
}

/// Compile one atom and type it. `available` holds every name already bound
/// where the atom appears, with its static type: on the match side each
/// later use must accept something the binding can hold; on the emission
/// side every class the binding can hold must be encodable here.
pub(crate) fn compile(
    architecture: Architecture,
    source: &str,
    available: &BTreeMap<String, StaticType>,
    emission: bool,
) -> Result<CompiledAssembly, AssemblyError> {
    let holes = parse_template(source, emission)?;
    let declared = holes
        .iter()
        .filter_map(|hole| {
            let classes = available.get(&hole.name)?.classes.as_ref()?;
            match classes.as_slice() {
                [class] => Some((hole.name.clone(), qualified(architecture, class))),
                _ => None,
            }
        })
        .collect::<BTreeMap<_, _>>();
    let atom = compile_atom(architecture, source, &declared)?;
    if emission
        && let Some(hole) = atom
            .holes
            .iter()
            .find(|hole| !available.contains_key(&hole.name))
    {
        return Err(AssemblyError::Substitution(hole.name.clone()));
    }
    let mut binders = Vec::new();
    let mut constrained = Vec::new();
    for hole in &atom.holes {
        let Some(bound) = available.get(&hole.name) else {
            binders.push((
                hole.name.clone(),
                StaticType {
                    classes: Some(hole.classes.clone()),
                    origin: source.to_owned(),
                    values: hole_values(architecture, hole),
                },
            ));
            continue;
        };
        let accepted = meet(architecture, bound.classes.as_deref(), &hole.classes);
        let all = bound.classes.as_ref().map_or_else(
            || !accepted.is_empty(),
            |classes| {
                classes.iter().all(|class| {
                    hole.classes
                        .iter()
                        .any(|here| compatible(architecture, class, here))
                })
            },
        );
        let mismatch = |here: Vec<&'static str>| AssemblyError::TypeMismatch {
            name: hole.name.clone(),
            bound: describe(architecture, bound.classes.as_deref()),
            origin: bound.origin.clone(),
            here: describe(architecture, Some(&here)),
            atom: source.to_owned(),
            expected: here,
            actual: bound.classes.clone().unwrap_or_default(),
        };
        if emission {
            if accepted.is_empty() || !all {
                // The classes of the binding that are encodable here.
                let fix = bound.classes.as_ref().and_then(|classes| {
                    classes
                        .iter()
                        .find(|class| {
                            hole.classes
                                .iter()
                                .any(|here| compatible(architecture, class, here))
                        })
                        .map(|class| (*class).to_owned())
                });
                return Err(AssemblyError::EmissionType {
                    name: hole.name.clone(),
                    bound: describe(architecture, bound.classes.as_deref()),
                    origin: bound.origin.clone(),
                    here: describe(architecture, Some(&hole.classes)),
                    atom: source.to_owned(),
                    fix,
                    expected: hole.classes.clone(),
                    actual: bound.classes.clone().unwrap_or_default(),
                });
            }
            // Every value the binding can hold must encode here; an inexact
            // domain cannot prove it, so that case is left to the encoder.
            if let (Some(values), Some(domains)) =
                (bound.values.as_ref(), exact_values(architecture, hole))
                && !contained(values, &domains)
            {
                let fix = ["u64", "i64", "u32", "i32", "u16", "i16", "u8", "i8"]
                    .into_iter()
                    .find(|kind| {
                        scalar_range(kind).is_some_and(|range| {
                            let range = [ValueRange {
                                min: range.minimum,
                                max: range.maximum,
                                step: 1,
                            }];
                            contained(&range, &domains) && !intersect(values, &range).is_empty()
                        })
                    })
                    .map(str::to_owned);
                return Err(AssemblyError::EmissionRange {
                    name: hole.name.clone(),
                    bound: describe_values(values),
                    origin: bound.origin.clone(),
                    here: describe_values(&domains),
                    atom: source.to_owned(),
                    fix,
                });
            }
            continue;
        }
        if accepted.is_empty() {
            return Err(mismatch(hole.classes.clone()));
        }
        // Narrow the values too: a later use must accept one of them.
        let here_values = hole_values(architecture, hole);
        let values = match (&bound.values, &here_values) {
            (Some(bound_values), Some(here)) => {
                let shared = intersect(bound_values, here);
                if shared.is_empty() {
                    return Err(AssemblyError::RangeMismatch {
                        name: hole.name.clone(),
                        bound: describe_values(bound_values),
                        origin: bound.origin.clone(),
                        here: describe_values(here),
                        atom: source.to_owned(),
                    });
                }
                Some(shared)
            }
            (Some(bound_values), None) => Some(bound_values.clone()),
            (None, _) if bound.classes.is_none() => here_values,
            (None, _) => None,
        };
        // Narrow the binding to the classes this use can meet.
        let narrowed = bound.classes.as_ref().map(|classes| {
            classes
                .iter()
                .copied()
                .filter(|class| {
                    hole.classes
                        .iter()
                        .any(|here| compatible(architecture, class, here))
                })
                .collect::<Vec<_>>()
        });
        constrained.push((
            hole.name.clone(),
            StaticType {
                classes: narrowed,
                origin: bound.origin.clone(),
                values,
            },
        ));
    }
    Ok(CompiledAssembly {
        program: AssemblyProgram {
            architecture,
            text: source.to_owned(),
            declared,
            compiled: OnceLock::from(Arc::new(atom)),
        },
        binders,
        constrained,
    })
}

/// Every encoding of one closed instruction, shortest then byte order.
pub(crate) fn assemble(
    architecture: Architecture,
    source: &str,
) -> Result<Vec<Vec<u8>>, AssemblyError> {
    compile_atom(architecture, source, &BTreeMap::new())?.fixed
}

// ---------------------------------------------------------------------------
// Matching and emission
// ---------------------------------------------------------------------------

/// A value already bound to a hole's name.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct HoleValue {
    pub(crate) value: i128,
    /// The qualified class of an atom capture; `None` for a plain integer.
    pub(crate) class: Option<String>,
    /// For a position-dependent capture, the address it reaches in the
    /// input's coordinates; a later use compares targets, not values.
    pub(crate) target: Option<i128>,
}

/// Borrowed view of a value already bound to a hole's name (zero-alloc).
#[derive(Clone, Copy, Debug)]
pub(crate) struct HoleValueRef<'a> {
    pub(crate) value: i128,
    pub(crate) class: Option<&'a str>,
    pub(crate) target: Option<i128>,
}

/// One operand an atom match bound (inline-first strings, zero heap allocs
/// for normal hole and operand class names).
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct AssemblyCapture {
    pub(crate) name: crate::SmallStr<22>,
    /// The architecture-qualified class (`arm64.gpr64`).
    pub(crate) kind: crate::SmallStr<22>,
    pub(crate) value: i128,
    /// The address a position-dependent operand reaches, in the input's
    /// coordinates (`value` stays the raw displacement).
    pub(crate) target: Option<i128>,
}

const INLINE_ASM_CAPTURES: usize = 4;

/// Inline-first container for matched assembly captures (zero heap allocations
/// for instructions binding up to 4 operands).
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum SmallAssemblyCaptures {
    Inline {
        entries: [Option<AssemblyCapture>; INLINE_ASM_CAPTURES],
        len: u8,
    },
    Heap(Vec<AssemblyCapture>),
}

impl SmallAssemblyCaptures {
    #[inline]
    pub(crate) const fn new() -> Self {
        Self::Inline {
            entries: [None, None, None, None],
            len: 0,
        }
    }

    pub(crate) fn push(&mut self, capture: AssemblyCapture) {
        match self {
            Self::Inline { entries, len } => {
                let n = usize::from(*len);
                if n < INLINE_ASM_CAPTURES {
                    entries[n] = Some(capture);
                    *len = (n + 1) as u8;
                } else {
                    let mut v = Vec::with_capacity(INLINE_ASM_CAPTURES + 4);
                    for slot in entries.iter_mut() {
                        if let Some(item) = slot.take() {
                            v.push(item);
                        }
                    }
                    v.push(capture);
                    *self = Self::Heap(v);
                }
            }
            Self::Heap(v) => v.push(capture),
        }
    }

    pub(crate) fn drain_into<E>(
        self,
        mut visit: impl FnMut(AssemblyCapture) -> Result<(), E>,
    ) -> Result<(), E> {
        match self {
            Self::Inline { mut entries, len } => {
                for slot in &mut entries[..usize::from(len)] {
                    if let Some(item) = slot.take() {
                        visit(item)?;
                    }
                }
                Ok(())
            }
            Self::Heap(v) => {
                for item in v {
                    visit(item)?;
                }
                Ok(())
            }
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ProgramMatch {
    pub(crate) width: usize,
    /// Holes bound by this match; holes whose name `lookup` held are checked
    /// against it instead.
    pub(crate) captures: SmallAssemblyCaptures,
}

thread_local! {
    static MATCH_BOUND: std::cell::RefCell<Vec<MatchedOperand>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// Match the instruction at the start of `input`, which sits at absolute
/// offset `offset`.
pub(crate) fn match_program<'a>(
    program: &AssemblyProgram,
    input: &[u8],
    offset: u64,
    lookup: impl Fn(&str) -> Option<HoleValueRef<'a>>,
) -> Result<Option<ProgramMatch>, AssemblyError> {
    let architecture = program.architecture;
    if !offset.is_multiple_of(architecture.alignment() as u64) {
        return Ok(None);
    }
    let backend = active_backend().ok_or(AssemblyError::BackendUnavailable)?;
    let atom = program.compiled()?;
    MATCH_BOUND.with_borrow_mut(|bound| {
        bound.clear();
        let Some(width) = atom.template.matches(input, bound) else {
            return Ok(None);
        };
        let mut captures = SmallAssemblyCaptures::new();
        for (hole, operand) in atom.holes.iter().zip(bound.iter()) {
            if let Some(range) = hole.scalar
                && (!integer_class(architecture, operand.class)
                    || !(range.minimum..=range.maximum).contains(&operand.value))
            {
                return Ok(None);
            }
            let target = operand
                .position
                .is_position_dependent()
                .then(|| backend.template_target(operand.position, offset, operand.value))
                .flatten();
            if let Some(existing) = lookup(&hole.name) {
                // A position-dependent use of a target binding means "reaches
                // the same place"; anything else compares values.
                if let (Some(bound_target), true) =
                    (existing.target, operand.position.is_position_dependent())
                {
                    if target != Some(bound_target) {
                        return Ok(None);
                    }
                    continue;
                }
                let class = existing
                    .class
                    .map(|class| local_class(architecture, class))
                    .or(hole.declared);
                if convert(architecture, class, existing.value, operand.class)
                    != Some(operand.value)
                {
                    return Ok(None);
                }
            } else {
                captures.push(AssemblyCapture {
                    name: crate::SmallStr::<22>::from_str(&hole.name),
                    kind: crate::SmallStr::<22>::from_pair(architecture.family(), operand.class),
                    value: operand.value,
                    target,
                });
            }
        }
        Ok(Some(ProgramMatch { width, captures }))
    })
}

#[cfg(feature = "test-instrumentation")]
thread_local! {
    /// Atom attempts, and attempts that passed the prefilter, on this thread.
    static ATOM_WORK: std::cell::Cell<(u64, u64)> = const { std::cell::Cell::new((0, 0)) };
}

/// Count one atom attempt (test instrumentation).
pub(crate) fn count_attempt() {
    #[cfg(feature = "test-instrumentation")]
    ATOM_WORK.with(|work| {
        let (attempts, full) = work.get();
        work.set((attempts + 1, full));
    });
}

/// Count one attempt that reached the full template match.
pub(crate) fn count_template_match() {
    #[cfg(feature = "test-instrumentation")]
    ATOM_WORK.with(|work| {
        let (attempts, full) = work.get();
        work.set((attempts, full + 1));
    });
}

/// Take this thread's (attempts, full template matches) and reset them.
#[cfg(all(
    any(test, feature = "isa-test-support"),
    feature = "test-instrumentation"
))]
pub(crate) fn take_atom_work() -> (u64, u64) {
    ATOM_WORK.with(|work| work.replace((0, 0)))
}

/// One encoding an emission can choose.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct EmittedAssemblyForm {
    /// Position in the ISA's preferred order.
    pub(crate) canonical_form_index: u64,
    pub(crate) bytes: Vec<u8>,
}

fn sorted_forms(encodings: Vec<Vec<u8>>) -> Vec<EmittedAssemblyForm> {
    let mut forms = encodings
        .into_iter()
        .enumerate()
        .map(|(index, bytes)| EmittedAssemblyForm {
            canonical_form_index: u64::try_from(index).unwrap_or(u64::MAX),
            bytes,
        })
        .collect::<Vec<_>>();
    forms.sort_by(|left, right| {
        left.bytes
            .len()
            .cmp(&right.bytes.len())
            .then(left.bytes.cmp(&right.bytes))
            .then(left.canonical_form_index.cmp(&right.canonical_form_index))
    });
    forms.dedup_by(|right, left| right.bytes == left.bytes);
    forms
}

/// Every encoding of the atom for the bound values: shortest, then byte
/// order. Each hole takes its value's own class when the instruction accepts
/// it, otherwise the first accepted class that spells the same operand.
pub(crate) fn emit_program_forms(
    program: &AssemblyProgram,
    values: &BTreeMap<String, HoleValue>,
    address: Option<u64>,
) -> Result<Vec<EmittedAssemblyForm>, AssemblyError> {
    let backend = active_backend().ok_or(AssemblyError::BackendUnavailable)?;
    let architecture = program.architecture;
    let atom = program.compiled()?;
    if atom.holes.is_empty() {
        return atom.fixed.clone().map(sorted_forms);
    }
    let mut options = Vec::with_capacity(atom.holes.len());
    let mut targeted = Vec::new();
    for hole in &atom.holes {
        let existing = values
            .get(&hole.name)
            .ok_or_else(|| AssemblyError::Substitution(hole.name.clone()))?;
        let class = existing
            .class
            .as_deref()
            .map(|class| local_class(architecture, class))
            .or(hole.declared);
        // A target is re-encoded for the place this atom is written to.
        if let (Some(target), Some(address)) = (existing.target, address) {
            let position = hole
                .position
                .filter(|position| position.is_position_dependent())
                .unwrap_or(TemplatePosition::InstructionRelative);
            let unreachable = || AssemblyError::Unreachable {
                name: hole.name.clone(),
                atom: program.text.clone(),
                address,
                target,
                distance: target - i128::from(address),
            };
            let value = backend
                .template_value_for_target(position, address, target)
                .ok_or_else(unreachable)?;
            let candidates = hole
                .classes
                .iter()
                .filter(|to| integer_class(architecture, to))
                .map(|to| EncodeOperand {
                    class: to,
                    value,
                    position,
                })
                .collect::<Vec<_>>();
            if candidates.is_empty() {
                return Err(unreachable());
            }
            targeted.push(options.len());
            options.push(candidates);
            continue;
        }
        let mut ordered = hole.classes.clone();
        if let Some(own) = class
            && let Some(position) = ordered.iter().position(|known| *known == own)
        {
            ordered[..=position].rotate_right(1);
        }
        let candidates = ordered
            .into_iter()
            .filter_map(|to| {
                let value = convert(architecture, class, existing.value, to)?;
                hole.scalar
                    .is_none_or(|range| (range.minimum..=range.maximum).contains(&value))
                    .then_some(EncodeOperand {
                        class: to,
                        value,
                        position: TemplatePosition::Fixed,
                    })
            })
            .collect::<Vec<_>>();
        if candidates.is_empty() {
            let spelling = class
                .and_then(|class| {
                    backend.format_template_value(architecture.key(), class, existing.value)
                })
                .unwrap_or_else(|| existing.value.to_string());
            return Err(AssemblyError::Value {
                name: hole.name.clone(),
                message: format!(
                    "`{spelling}` is not an operand this instruction accepts here (it takes {})",
                    hole.classes.join(" or ")
                ),
            });
        }
        options.push(candidates);
    }
    let mut choice = vec![0_usize; options.len()];
    let mut first_error = None;
    loop {
        let chosen = options
            .iter()
            .zip(&choice)
            .map(|(candidates, index)| candidates[*index])
            .collect::<Vec<_>>();
        match atom.template.encode(&chosen) {
            Ok(encodings) if !encodings.is_empty() => return Ok(sorted_forms(encodings)),
            Ok(_) => {}
            Err(error) => {
                first_error.get_or_insert(error.message);
            }
        }
        let mut position = choice.len();
        loop {
            if position == 0 {
                // A target no form can reach is a reach error, not a
                // wrapped value.
                if let (Some(&index), Some(address)) = (targeted.first(), address) {
                    let hole = &atom.holes[index];
                    if let Some(target) = values.get(&hole.name).and_then(|value| value.target) {
                        return Err(AssemblyError::Unreachable {
                            name: hole.name.clone(),
                            atom: program.text.clone(),
                            address,
                            target,
                            distance: target - i128::from(address),
                        });
                    }
                }
                return Err(AssemblyError::Encode(first_error.unwrap_or_else(|| {
                    "no encoding accepts the bound operand values".into()
                })));
            }
            position -= 1;
            choice[position] += 1;
            if choice[position] < options[position].len() {
                break;
            }
            choice[position] = 0;
        }
    }
}

/// Zero-allocation fast path appending the first (shortest, bytewise-smallest)
/// encoding of `program` directly into `out`. Falls back to `emit_program_forms`
/// only when an instruction has more than 8 holes or a hole accepts more than
/// 8 operand classes.
pub(crate) fn emit_program_first_into<'a>(
    program: &AssemblyProgram,
    lookup: impl Fn(&str) -> Option<HoleValueRef<'a>>,
    address: Option<u64>,
    out: &mut Vec<u8>,
) -> Result<(), AssemblyError> {
    const MAX_STACK_HOLES: usize = 8;
    const MAX_STACK_CANDS: usize = 16;
    let backend = active_backend().ok_or(AssemblyError::BackendUnavailable)?;
    let architecture = program.architecture;
    let atom = program.compiled()?;
    if atom.holes.is_empty() {
        let fixed = atom.fixed.as_ref().map_err(Clone::clone)?;
        let best = fixed
            .iter()
            .min_by(|a, b| a.len().cmp(&b.len()).then_with(|| a.cmp(b)))
            .ok_or_else(|| {
                AssemblyError::Encode("no encoding accepts the bound operand values".into())
            })?;
        out.extend_from_slice(best);
        return Ok(());
    }
    let nholes = atom.holes.len();
    // Fast direct-class try: when every bound operand already carries its exact
    // local class with no PC-relative target, try encoding immediately without
    // initializing the full cartesian `options` matrix or converting unused classes.
    let mut tried_direct = false;
    if nholes <= MAX_STACK_HOLES {
        let dummy = EncodeOperand {
            class: "",
            value: 0,
            position: TemplatePosition::Fixed,
        };
        let mut direct = [dummy; MAX_STACK_HOLES];
        let mut all_direct = true;
        for (hi, hole) in atom.holes.iter().enumerate() {
            let Some(existing) = lookup(&hole.name) else {
                all_direct = false;
                break;
            };
            if existing.target.is_some() && address.is_some() {
                all_direct = false;
                break;
            }
            let class = existing
                .class
                .map(|class| local_class(architecture, class))
                .or(hole.declared);
            let Some(own) = class else {
                all_direct = false;
                break;
            };
            if let Some(&exact) = hole.classes.iter().find(|&&known| known == own)
                && hole
                    .scalar
                    .is_none_or(|range| (range.minimum..=range.maximum).contains(&existing.value))
            {
                direct[hi] = EncodeOperand {
                    class: exact,
                    value: existing.value,
                    position: TemplatePosition::Fixed,
                };
            } else {
                all_direct = false;
                break;
            }
        }
        if all_direct {
            tried_direct = true;
            let start = out.len();
            if let Ok(true) = atom.template.encode_first_into(&direct[..nholes], out) {
                return Ok(());
            }
            out.truncate(start);
        }
    }
    if nholes > MAX_STACK_HOLES || atom.holes.iter().any(|h| h.classes.len() > MAX_STACK_CANDS) {
        let mut values = BTreeMap::new();
        for hole in &atom.holes {
            if let Some(v) = lookup(&hole.name) {
                values.insert(
                    hole.name.clone(),
                    HoleValue {
                        value: v.value,
                        class: v.class.map(str::to_owned),
                        target: v.target,
                    },
                );
            }
        }
        let forms = emit_program_forms(program, &values, address)?;
        let best = forms.first().ok_or_else(|| {
            AssemblyError::Encode("no encoding accepts the bound operand values".into())
        })?;
        out.extend_from_slice(&best.bytes);
        return Ok(());
    }
    let dummy = EncodeOperand {
        class: "",
        value: 0,
        position: TemplatePosition::Fixed,
    };
    let mut options = [[dummy; MAX_STACK_CANDS]; MAX_STACK_HOLES];
    let mut option_lens = [0usize; MAX_STACK_HOLES];
    let mut first_targeted: Option<usize> = None;
    for (hi, hole) in atom.holes.iter().enumerate() {
        let existing =
            lookup(&hole.name).ok_or_else(|| AssemblyError::Substitution(hole.name.clone()))?;
        let class = existing
            .class
            .map(|class| local_class(architecture, class))
            .or(hole.declared);
        if let (Some(target), Some(address)) = (existing.target, address) {
            let position = hole
                .position
                .filter(|position| position.is_position_dependent())
                .unwrap_or(TemplatePosition::InstructionRelative);
            let unreachable = || AssemblyError::Unreachable {
                name: hole.name.clone(),
                atom: program.text.clone(),
                address,
                target,
                distance: target - i128::from(address),
            };
            let value = backend
                .template_value_for_target(position, address, target)
                .ok_or_else(unreachable)?;
            let mut n = 0usize;
            for &to in &hole.classes {
                if integer_class(architecture, to) {
                    options[hi][n] = EncodeOperand {
                        class: to,
                        value,
                        position,
                    };
                    n += 1;
                }
            }
            if n == 0 {
                return Err(unreachable());
            }
            option_lens[hi] = n;
            first_targeted.get_or_insert(hi);
            continue;
        }
        let mut ordered = [""; MAX_STACK_CANDS];
        let clen = hole.classes.len();
        ordered[..clen].copy_from_slice(&hole.classes);
        if let Some(own) = class
            && let Some(pos) = ordered[..clen].iter().position(|known| *known == own)
        {
            ordered[..=pos].rotate_right(1);
        }
        let mut n = 0usize;
        for &to in &ordered[..clen] {
            if let Some(value) = convert(architecture, class, existing.value, to)
                && hole
                    .scalar
                    .is_none_or(|range| (range.minimum..=range.maximum).contains(&value))
            {
                options[hi][n] = EncodeOperand {
                    class: to,
                    value,
                    position: TemplatePosition::Fixed,
                };
                n += 1;
            }
        }
        if n == 0 {
            let spelling = class
                .and_then(|class| {
                    backend.format_template_value(architecture.key(), class, existing.value)
                })
                .unwrap_or_else(|| existing.value.to_string());
            return Err(AssemblyError::Value {
                name: hole.name.clone(),
                message: format!(
                    "`{spelling}` is not an operand this instruction accepts here (it takes {})",
                    hole.classes.join(" or ")
                ),
            });
        }
        option_lens[hi] = n;
    }
    let mut choice = [0usize; MAX_STACK_HOLES];
    let mut chosen = [dummy; MAX_STACK_HOLES];
    let mut first_error = None;
    let mut skip_first = tried_direct;
    loop {
        if skip_first {
            skip_first = false;
        } else {
            for i in 0..nholes {
                chosen[i] = options[i][choice[i]];
            }
            match atom.template.encode_first_into(&chosen[..nholes], out) {
                Ok(true) => return Ok(()),
                Ok(false) => {}
                Err(error) => {
                    first_error.get_or_insert(error.message);
                }
            }
        }
        let mut position = nholes;
        loop {
            if position == 0 {
                if let (Some(index), Some(address)) = (first_targeted, address) {
                    let hole = &atom.holes[index];
                    if let Some(target) = lookup(&hole.name).and_then(|v| v.target) {
                        return Err(AssemblyError::Unreachable {
                            name: hole.name.clone(),
                            atom: program.text.clone(),
                            address,
                            target,
                            distance: target - i128::from(address),
                        });
                    }
                }
                return Err(AssemblyError::Encode(first_error.unwrap_or_else(|| {
                    "no encoding accepts the bound operand values".into()
                })));
            }
            position -= 1;
            choice[position] += 1;
            if choice[position] < option_lens[position] {
                break;
            }
            choice[position] = 0;
        }
    }
}

/// Check a declared assembly parameter type: an ISA class or a Bsed
/// integer type.
pub(crate) fn validate_kind(
    architecture: Architecture,
    authored: &str,
) -> Result<(), AssemblyError> {
    resolve_restriction(architecture, authored).map(|_| ())
}

/// Check a value supplied for a declared assembly parameter.
pub(crate) fn validate_value(
    architecture: Architecture,
    kind: &str,
    value: i128,
) -> Result<(), AssemblyError> {
    let valid = match resolve_restriction(architecture, kind)? {
        Restriction::Scalar(range) => (range.minimum..=range.maximum).contains(&value),
        Restriction::Class(class) => active_backend()
            .and_then(|backend| backend.format_template_value(architecture.key(), class, value))
            .is_some(),
    };
    if valid {
        Ok(())
    } else {
        Err(AssemblyError::OutsideKind {
            value,
            kind: kind.to_owned(),
        })
    }
}

// ---------------------------------------------------------------------------
// Fill
// ---------------------------------------------------------------------------

/// The recommended x86-64 multi-byte NOPs, one per length 1..=9.
const X86_NOPS: [&[u8]; 9] = [
    &[0x90],
    &[0x66, 0x90],
    &[0x0F, 0x1F, 0x00],
    &[0x0F, 0x1F, 0x40, 0x00],
    &[0x0F, 0x1F, 0x44, 0x00, 0x00],
    &[0x66, 0x0F, 0x1F, 0x44, 0x00, 0x00],
    &[0x0F, 0x1F, 0x80, 0x00, 0x00, 0x00, 0x00],
    &[0x0F, 0x1F, 0x84, 0x00, 0x00, 0x00, 0x00, 0x00],
    &[0x66, 0x0F, 0x1F, 0x84, 0x00, 0x00, 0x00, 0x00, 0x00],
];

fn a64_nop() -> Result<&'static [u8], AssemblyError> {
    static NOP: OnceLock<Vec<u8>> = OnceLock::new();
    if let Some(nop) = NOP.get() {
        return Ok(nop.as_slice());
    }
    let bytes = assemble(Architecture::ARM64, "nop")?
        .into_iter()
        .next()
        .ok_or_else(|| AssemblyError::Encode("the A64 assembler has no `nop`".into()))?;
    Ok(NOP.get_or_init(|| bytes).as_slice())
}

/// Canonical no-operation fill of exactly `count` bytes.
pub(crate) fn fill(architecture: Architecture, mut count: usize) -> Result<Vec<u8>, AssemblyError> {
    let mut output = Vec::with_capacity(count);
    if architecture.is_a64() {
        let nop = a64_nop()?;
        if !count.is_multiple_of(nop.len()) {
            return Err(AssemblyError::Fill(architecture.key(), count));
        }
        while count != 0 {
            output.extend_from_slice(nop);
            count -= nop.len();
        }
    } else if architecture.is_x86_64() {
        while count != 0 {
            let width = count.min(X86_NOPS.len());
            output.extend_from_slice(X86_NOPS[width - 1]);
            count -= width;
        }
    } else if count != 0 {
        let backend = active_backend().ok_or(AssemblyError::BackendUnavailable)?;
        return backend
            .encode_nop(architecture.key(), count)
            .map_err(|_| AssemblyError::Fill(architecture.key(), count));
    }
    Ok(output)
}

// Note: real-ISA assembly tests live in `bsed-isa` (`crates/bsed-isa`) and `bsed`.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assembly_operations_report_missing_backend_cleanly() {
        if active_backend().is_some() {
            return;
        }
        assert!(matches!(
            Architecture::parse("x86_64"),
            Err(AssemblyError::BackendUnavailable)
        ));
        let err = assemble_instructions("x86_64", ["nop"]).unwrap_err();
        assert!(
            err.to_string()
                .contains("no assembly backend is registered")
        );
        let fill_err = fill(Architecture::ARM64, 4).unwrap_err();
        assert!(
            fill_err
                .to_string()
                .contains("no assembly backend is registered")
        );
        let mut rule = crate::syntax::parse_rule("`nop` => <>").unwrap();
        let err = crate::syntax::resolve_rule_assembly(&mut rule, "x86_64").unwrap_err();
        assert!(
            err.to_string()
                .contains("no assembly backend is registered")
        );
    }
}
