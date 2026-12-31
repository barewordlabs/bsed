//! Cursor.

use super::{
    BTreeMap, Deserialize, Diagnostic, DiagnosticCode, Error, RelocationArchitecture,
    RelocationStatement, Repetition, Serialize, is_identifier_character,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SourceRange {
    pub start: usize,
    pub end: usize,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ErrorPosition {
    pub line: usize,
    pub column: usize,
    pub byte: usize,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ErrorLocation {
    pub path: String,
    pub start: ErrorPosition,
    pub end: ErrorPosition,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    /// Compatibility projection of the first pattern alternative.
    pub terms: Vec<Term>,
    pub pattern: Pattern,
    pub predicate: Option<String>,
    pub body: RuleBody,
}
/// The single retained body shape for every Bsed rule.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RuleBody {
    Emission {
        emission: Vec<Emission>,
    },
    Guarded {
        arms: Vec<RewriteArm>,
    },
    Relocation {
        architecture: RelocationArchitecture,
        statements: Vec<RelocationStatement>,
    },
}
/// One typed rewrite arm. `None` is the final `else` arm.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RewriteArm {
    pub guard: Option<String>,
    pub emission: Vec<Emission>,
    pub span: SourceRange,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Pattern {
    pub alternatives: Vec<Vec<Term>>,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Term {
    pub capture: Option<String>,
    pub atom: Atom,
    pub repetition: Repetition,
    pub span: SourceRange,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Atom {
    Bytes(Vec<ByteAtom>),
    Fragment(Vec<ByteMatcher>),
    Wildcard,
    Class(ByteClass),
    Scalar(ScalarKind),
    EncodedString {
        value: String,
        encoding: StringEncoding,
    },
    Assembly {
        text: String,
        architecture: String,
        program: Option<crate::assembly::AssemblyProgram>,
    },
    Computed {
        expression: String,
        kind: ScalarKind,
    },
    Named(PatternReference),
    Group(Pattern),
    AnchorStart,
    AnchorEnd,
    Align(u64),
    Assertion {
        positive: bool,
        pattern: Pattern,
    },
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PatternReference {
    pub name: String,
    pub arguments: Vec<NamedArgument>,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct NamedArgument {
    pub name: String,
    pub expression: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ByteMatcher {
    Atom(ByteAtom),
    Class(ByteClass),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ByteAtom {
    pub value: u8,
    pub mask: u8,
}
impl ByteAtom {
    #[must_use]
    pub const fn matches(self, byte: u8) -> bool {
        byte & self.mask == self.value & self.mask
    }
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ByteClass {
    /// A leading `!` complements the union of every range as one whole set.
    pub complemented: bool,
    pub ranges: Vec<ByteRange>,
}
impl ByteClass {
    #[must_use]
    pub fn matches(&self, byte: u8) -> bool {
        let contained = self
            .ranges
            .iter()
            .any(|range| range.start <= byte && byte <= range.end);
        contained != self.complemented
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ByteRange {
    pub start: u8,
    pub end: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ScalarKind {
    U8,
    I8,
    U16Le,
    I16Le,
    U16Be,
    I16Be,
    U32Le,
    I32Le,
    U32Be,
    I32Be,
    U64Le,
    I64Le,
    U64Be,
    I64Be,
}
impl ScalarKind {
    /// The type as written in Bsed source (`u8`, `i32le`, ...).
    #[must_use]
    pub const fn spelling(self) -> &'static str {
        match self {
            Self::U8 => "u8",
            Self::I8 => "i8",
            Self::U16Le => "u16le",
            Self::I16Le => "i16le",
            Self::U16Be => "u16be",
            Self::I16Be => "i16be",
            Self::U32Le => "u32le",
            Self::I32Le => "i32le",
            Self::U32Be => "u32be",
            Self::I32Be => "i32be",
            Self::U64Le => "u64le",
            Self::I64Le => "i64le",
            Self::U64Be => "u64be",
            Self::I64Be => "i64be",
        }
    }

    #[must_use]
    pub const fn width(self) -> usize {
        match self {
            Self::U8 | Self::I8 => 1,
            Self::U16Le | Self::I16Le | Self::U16Be | Self::I16Be => 2,
            Self::U32Le | Self::I32Le | Self::U32Be | Self::I32Be => 4,
            Self::U64Le | Self::I64Le | Self::U64Be | Self::I64Be => 8,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum StringEncoding {
    Ascii,
    AsciiZ,
    Utf8,
    Utf8Z,
    Utf16Le,
    Utf16Be,
}
impl StringEncoding {
    pub fn encoded_len(self, value: &str) -> Result<usize, SyntaxError> {
        match self {
            Self::Ascii => {
                if !value.is_ascii() {
                    return Err(token_error(value, "ASCII encoding requires ASCII scalars"));
                }
                Ok(value.len())
            }
            Self::AsciiZ => {
                if !value.is_ascii() {
                    return Err(token_error(value, "ASCII encoding requires ASCII scalars"));
                }
                if value.contains('\0') {
                    return Err(token_error(value, "zero-terminated string contains NUL"));
                }
                Ok(value.len() + 1)
            }
            Self::Utf8 => Ok(value.len()),
            Self::Utf8Z => {
                if value.contains('\0') {
                    return Err(token_error(value, "zero-terminated string contains NUL"));
                }
                Ok(value.len() + 1)
            }
            Self::Utf16Le | Self::Utf16Be => Ok(value.encode_utf16().count() * 2),
        }
    }

    /// Compare `bytes` against the encoded form of `value` without heap
    /// allocation. Callers should validate `value` via `encoded_len` first (or
    /// rely on this returning `false` on length mismatch).
    #[must_use]
    pub fn matches_encoded_bytes(self, value: &str, bytes: &[u8]) -> bool {
        match self {
            Self::Ascii | Self::Utf8 => bytes == value.as_bytes(),
            Self::AsciiZ | Self::Utf8Z => {
                let raw = value.as_bytes();
                bytes.len() == raw.len() + 1 && &bytes[..raw.len()] == raw && bytes[raw.len()] == 0
            }
            Self::Utf16Le | Self::Utf16Be => {
                let mut offset = 0;
                for unit in value.encode_utf16() {
                    let encoded = if matches!(self, Self::Utf16Le) {
                        unit.to_le_bytes()
                    } else {
                        unit.to_be_bytes()
                    };
                    if bytes.get(offset..offset + 2) != Some(&encoded) {
                        return false;
                    }
                    offset += 2;
                }
                offset == bytes.len()
            }
        }
    }

    pub fn encode(self, value: &str) -> Result<Vec<u8>, SyntaxError> {
        match self {
            Self::Ascii | Self::AsciiZ => {
                if !value.is_ascii() {
                    return Err(token_error(value, "ASCII encoding requires ASCII scalars"));
                }
                if matches!(self, Self::AsciiZ) && value.contains('\0') {
                    return Err(token_error(value, "zero-terminated string contains NUL"));
                }
                let mut bytes = value.as_bytes().to_vec();
                if matches!(self, Self::AsciiZ) {
                    bytes.push(0);
                }
                Ok(bytes)
            }
            Self::Utf8 | Self::Utf8Z => {
                if matches!(self, Self::Utf8Z) && value.contains('\0') {
                    return Err(token_error(value, "zero-terminated string contains NUL"));
                }
                let mut bytes = value.as_bytes().to_vec();
                if matches!(self, Self::Utf8Z) {
                    bytes.push(0);
                }
                Ok(bytes)
            }
            Self::Utf16Le | Self::Utf16Be => {
                let mut bytes = Vec::new();
                for unit in value.encode_utf16() {
                    let encoded = if matches!(self, Self::Utf16Le) {
                        unit.to_le_bytes()
                    } else {
                        unit.to_be_bytes()
                    };
                    bytes.extend_from_slice(&encoded);
                }
                Ok(bytes)
            }
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Emission {
    Capture(String),
    Bytes(Vec<u8>),
    EncodedString {
        value: String,
        encoding: StringEncoding,
    },
    Assembly {
        text: String,
        architecture: String,
        program: Option<crate::assembly::AssemblyProgram>,
    },
    Scalar {
        expression: String,
        kind: ScalarKind,
    },
}

#[derive(Debug, Error, Clone, Eq, PartialEq)]
pub enum SyntaxError {
    #[error("empty Bsed source")]
    Empty,
    #[error("Bsed rule is missing `=>`")]
    MissingArrow,
    #[error("invalid Bsed token `{token}`: {message}")]
    Token { token: String, message: String },
    #[error("invalid assembly atom `{}`: {}", .0.atom, .0.message)]
    Assembly(Box<AssemblySyntaxError>),
    #[error("unbalanced delimiter `{0}`")]
    Unbalanced(char),
}
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct AssemblySyntaxError {
    pub atom: String,
    pub architecture: Option<String>,
    pub expected: Option<String>,
    pub actual: Option<String>,
    pub message: String,
    pub location: Option<ErrorLocation>,
    /// For an unknown operand class: every valid class as
    /// `(class, kind, summary)`.
    pub classes: Vec<(String, String, String)>,
}
impl SyntaxError {
    #[must_use]
    pub fn diagnostic(&self) -> Diagnostic {
        let mut diagnostic = Diagnostic::error(DiagnosticCode::SourceInvalid, self.to_string());
        // An unknown operand class lists each class with what it holds.
        if let Self::Assembly(detail) = self
            && !detail.classes.is_empty()
        {
            diagnostic.detail = Some(
                detail
                    .classes
                    .iter()
                    .map(|(class, kind, summary)| format!("{class} ({kind}): {summary}"))
                    .collect::<Vec<_>>()
                    .join("\n"),
            );
        }
        diagnostic
    }
}

/// Resolve every assembly atom in a parsed rule for one compile-time architecture.
pub fn resolve_rule_assembly(rule: &mut Rule, architecture: &str) -> Result<(), SyntaxError> {
    resolve_rule_assembly_with_parameters(rule, architecture, &BTreeMap::new())
}
/// Resolve every assembly atom in a parsed rule for one compile-time
/// architecture, with `parameters` (name → declared type: an operand class, a
/// Bsed integer type or `int`) bound everywhere in the rule.
pub fn resolve_rule_assembly_with_parameters(
    rule: &mut Rule,
    architecture: &str,
    parameters: &BTreeMap<String, String>,
) -> Result<(), SyntaxError> {
    let parsed = crate::assembly::Architecture::parse(architecture)
        .map_err(|error| token_error(architecture, &error.to_string()))?;
    // A declared parameter's type is the hole type wherever it is used.
    let mut types = parameters
        .iter()
        .map(|(name, spec)| {
            (
                name.clone(),
                crate::assembly::StaticType::from_spec(
                    parsed,
                    spec,
                    &format!("parameter `{name}: {spec}`"),
                ),
            )
        })
        .collect::<BTreeMap<_, _>>();
    resolve_pattern_assembly(&mut rule.pattern, parsed, architecture, &mut types)?;
    crate::syntax::capture_analysis::validate_pattern(&rule.pattern, true)?;
    rule.terms = rule
        .pattern
        .alternatives
        .first()
        .cloned()
        .unwrap_or_default();
    match &mut rule.body {
        RuleBody::Emission { emission } => {
            resolve_emission_assembly(emission, parsed, architecture, &types)?;
        }
        RuleBody::Guarded { arms } => {
            for arm in arms {
                resolve_emission_assembly(&mut arm.emission, parsed, architecture, &types)?;
            }
        }
        RuleBody::Relocation { .. } => {}
    }
    Ok(())
}
pub(super) fn resolve_emission_assembly(
    emissions: &mut [Emission],
    parsed: crate::assembly::Architecture,
    architecture: &str,
    types: &BTreeMap<String, crate::assembly::StaticType>,
) -> Result<(), SyntaxError> {
    for emission in emissions {
        if let Emission::Assembly {
            text,
            architecture: resolved_architecture,
            program,
        } = emission
        {
            let compiled = crate::assembly::compile(parsed, text, types, true)
                .map_err(|error| assembly_error(text, Some(architecture), &error))?;
            *program = Some(compiled.program);
            *resolved_architecture = architecture.to_owned();
        }
    }
    Ok(())
}
/// Return whether a parsed rule contains an assembly match or emission atom.
#[must_use]
pub fn rule_has_assembly(rule: &Rule) -> bool {
    pattern_has_assembly(&rule.pattern)
        || match &rule.body {
            RuleBody::Emission { emission } => emission
                .iter()
                .any(|item| matches!(item, Emission::Assembly { .. })),
            RuleBody::Guarded { arms } => arms
                .iter()
                .flat_map(|arm| &arm.emission)
                .any(|item| matches!(item, Emission::Assembly { .. })),
            RuleBody::Relocation { .. } => false,
        }
}
/// The text of every assembly atom in a parsed rule, match side then
/// emission side, in source order.
#[must_use]
pub fn rule_assembly_atoms(rule: &Rule) -> Vec<String> {
    fn pattern_atoms(pattern: &Pattern, output: &mut Vec<String>) {
        for term in pattern.alternatives.iter().flatten() {
            match &term.atom {
                Atom::Assembly { text, .. } => output.push(text.clone()),
                Atom::Group(nested)
                | Atom::Assertion {
                    pattern: nested, ..
                } => pattern_atoms(nested, output),
                _ => {}
            }
        }
    }
    let mut atoms = Vec::new();
    pattern_atoms(&rule.pattern, &mut atoms);
    let emissions: Vec<&Emission> = match &rule.body {
        RuleBody::Emission { emission } => emission.iter().collect(),
        RuleBody::Guarded { arms } => arms.iter().flat_map(|arm| &arm.emission).collect(),
        RuleBody::Relocation { .. } => Vec::new(),
    };
    for emission in emissions {
        if let Emission::Assembly { text, .. } = emission {
            atoms.push(text.clone());
        }
    }
    atoms
}
pub(super) fn pattern_has_assembly(pattern: &Pattern) -> bool {
    pattern
        .alternatives
        .iter()
        .flatten()
        .any(|term| match &term.atom {
            Atom::Assembly { .. } => true,
            Atom::Group(nested)
            | Atom::Assertion {
                pattern: nested, ..
            } => pattern_has_assembly(nested),
            _ => false,
        })
}
/// The values a scalar atom of `kind` decodes to.
const fn scalar_kind_range(kind: ScalarKind) -> (i128, i128) {
    match kind {
        ScalarKind::U8 => (0, u8::MAX as i128),
        ScalarKind::I8 => (i8::MIN as i128, i8::MAX as i128),
        ScalarKind::U16Le | ScalarKind::U16Be => (0, u16::MAX as i128),
        ScalarKind::I16Le | ScalarKind::I16Be => (i16::MIN as i128, i16::MAX as i128),
        ScalarKind::U32Le | ScalarKind::U32Be => (0, u32::MAX as i128),
        ScalarKind::I32Le | ScalarKind::I32Be => (i32::MIN as i128, i32::MAX as i128),
        ScalarKind::U64Le | ScalarKind::U64Be => (0, u64::MAX as i128),
        ScalarKind::I64Le | ScalarKind::I64Be => (i64::MIN as i128, i64::MAX as i128),
    }
}
pub(super) fn resolve_pattern_assembly(
    pattern: &mut Pattern,
    parsed: crate::assembly::Architecture,
    architecture: &str,
    inherited: &mut BTreeMap<String, crate::assembly::StaticType>,
) -> Result<(), SyntaxError> {
    let mut arm_types = Vec::new();
    for sequence in &mut pattern.alternatives {
        let mut types = inherited.clone();
        for term in sequence {
            match &mut term.atom {
                Atom::Assembly {
                    text,
                    architecture: resolved_architecture,
                    program,
                } => {
                    let compiled = crate::assembly::compile(parsed, text, &types, false)
                        .map_err(|error| assembly_error(text, Some(architecture), &error))?;
                    *program = Some(compiled.program);
                    *resolved_architecture = architecture.to_owned();
                    // A hole binds on first use; later uses of the name, here
                    // or in later atoms, constrain against that binding and
                    // narrow its type to what they accept.
                    for (name, narrowed) in compiled.constrained {
                        types.insert(name, narrowed);
                    }
                    for (name, bound) in compiled.binders {
                        let name = term
                            .capture
                            .as_ref()
                            .map_or(name.clone(), |capture| format!("{capture}.{name}"));
                        types.entry(name).or_insert(bound);
                    }
                }
                Atom::Scalar(kind) | Atom::Computed { kind, .. }
                    if matches!(term.repetition, Repetition::Once) =>
                {
                    if let Some(capture) = &term.capture {
                        let (minimum, maximum) = scalar_kind_range(*kind);
                        types.entry(capture.clone()).or_insert_with(|| {
                            crate::assembly::StaticType::integer_in(
                                format!("{capture}={}", kind.spelling()),
                                minimum,
                                maximum,
                            )
                        });
                    }
                }
                Atom::Group(nested)
                | Atom::Assertion {
                    pattern: nested, ..
                } => {
                    let mut nested_types = types.clone();
                    resolve_pattern_assembly(nested, parsed, architecture, &mut nested_types)?;
                    if !matches!(term.atom, Atom::Assertion { .. }) {
                        for (name, kind) in nested_types {
                            if types.contains_key(&name) {
                                continue;
                            }
                            let name = term
                                .capture
                                .as_ref()
                                .map_or(name.clone(), |capture| format!("{capture}.{name}"));
                            types.insert(name, kind);
                        }
                    }
                }
                _ => {}
            }
        }
        arm_types.push(types);
    }
    // A name bound in every alternative may hold what any of them binds;
    // alternatives whose bindings share no operand are an error.
    if let Some(first) = arm_types.first().cloned() {
        let mut definite = first;
        for arm in &arm_types[1..] {
            let mut merged = BTreeMap::new();
            for (name, left) in &definite {
                let Some(right) = arm.get(name) else {
                    continue;
                };
                let union = left.union(right, parsed).ok_or_else(|| {
                    token_error(
                        name,
                        &format!(
                            "alternatives bind `${name}` to operands that never meet: `{}` and `{}`",
                            left.origin, right.origin
                        ),
                    )
                })?;
                merged.insert(name.clone(), union);
            }
            definite = merged;
        }
        *inherited = definite;
    }
    Ok(())
}

#[derive(Clone)]
pub(super) struct Cursor<'a> {
    pub(super) source: &'a str,
    pub(super) pos: usize,
}
impl<'a> Cursor<'a> {
    pub(super) fn new(source: &'a str) -> Self {
        Self { source, pos: 0 }
    }
    pub(super) fn eof(&self) -> bool {
        self.pos >= self.source.len()
    }
    pub(super) fn rest(&self) -> &'a str {
        &self.source[self.pos..]
    }
    pub(super) fn starts_with(&self, text: &str) -> bool {
        self.rest().starts_with(text)
    }
    pub(super) fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }
    pub(super) fn peek_is(&self, ch: char) -> bool {
        self.peek() == Some(ch)
    }
    pub(super) fn space(&mut self) {
        while let Some(character) = self.peek() {
            if !character.is_whitespace() {
                break;
            }
            self.pos += character.len_utf8();
        }
    }
    pub(super) fn take(&mut self, ch: char) -> bool {
        if self.peek_is(ch) {
            self.pos += ch.len_utf8();
            true
        } else {
            false
        }
    }
    pub(super) fn take_str(&mut self, text: &str) -> bool {
        if self.starts_with(text) {
            self.pos += text.len();
            true
        } else {
            false
        }
    }
    pub(super) fn take_single_equals(&mut self) -> bool {
        self.starts_with("=")
            && !self.starts_with("==")
            && !self.starts_with("=>")
            && self.take('=')
    }
    pub(super) fn expect(&mut self, ch: char) -> Result<(), SyntaxError> {
        if self.take(ch) {
            Ok(())
        } else {
            Err(token_error(self.rest(), &format!("expected `{ch}`")))
        }
    }
    pub(super) fn keyword(&mut self, keyword: &str) -> Result<(), SyntaxError> {
        if self.peek_keyword(keyword) {
            self.pos += keyword.len();
            Ok(())
        } else {
            Err(token_error(self.rest(), &format!("expected `{keyword}`")))
        }
    }
    pub(super) fn peek_keyword(&self, keyword: &str) -> bool {
        self.starts_with(keyword)
            && self.rest()[keyword.len()..]
                .chars()
                .next()
                .is_none_or(|c| !is_identifier_character(c))
    }
    pub(super) fn finish(&self) -> Result<(), SyntaxError> {
        if self.eof() {
            Ok(())
        } else {
            Err(token_error(self.rest(), "unexpected trailing input"))
        }
    }

    pub(super) fn identifier(&mut self) -> Result<&'a str, SyntaxError> {
        let start = self.pos;
        let first = self.peek().ok_or(SyntaxError::Empty)?;
        if first != '_' && !first.is_ascii_alphabetic() {
            return Err(token_error(self.rest(), "expected identifier"));
        }
        self.pos += first.len_utf8();
        while self.peek().is_some_and(is_identifier_character) {
            self.pos += 1;
        }
        Ok(&self.source[start..self.pos])
    }

    pub(super) fn qualified_name(&mut self) -> Result<String, SyntaxError> {
        let mut name = self.identifier()?.to_owned();
        loop {
            let checkpoint = self.pos;
            if !self.take('.') {
                break;
            }
            if let Ok(part) = self.identifier() {
                name.push('.');
                name.push_str(part);
            } else {
                self.pos = checkpoint;
                break;
            }
        }
        Ok(name)
    }

    pub(super) fn integer_u64(&mut self) -> Result<u64, SyntaxError> {
        let start = self.pos;
        if self.take_str("0x") {
            let digits_start = self.pos;
            while self
                .peek()
                .is_some_and(|c| c.is_ascii_hexdigit() || c == '_')
            {
                self.pos += 1;
            }
            let digits = &self.source[digits_start..self.pos];
            validate_digit_separators(digits)?;
            u64::from_str_radix(&digits.replace('_', ""), 16).map_err(|_| {
                token_error(&self.source[start..self.pos], "integer is outside UInt64")
            })
        } else {
            while self.peek().is_some_and(|c| c.is_ascii_digit() || c == '_') {
                self.pos += 1;
            }
            let digits = &self.source[start..self.pos];
            validate_digit_separators(digits)?;
            digits
                .replace('_', "")
                .parse()
                .map_err(|_| token_error(digits, "integer is outside UInt64"))
        }
    }

    pub(super) fn integer_i64(&mut self) -> Result<i64, SyntaxError> {
        let negative = self.take('-');
        if !negative {
            self.take('+');
        }
        let magnitude = self.integer_u64()?;
        if negative {
            if magnitude == i64::MAX as u64 + 1 {
                Ok(i64::MIN)
            } else {
                i64::try_from(magnitude)
                    .map(|value| -value)
                    .map_err(|_| token_error("integer", "integer is outside Int64"))
            }
        } else {
            i64::try_from(magnitude).map_err(|_| token_error("integer", "integer is outside Int64"))
        }
    }

    pub(super) fn hex_byte(&mut self) -> Result<u8, SyntaxError> {
        let start = self.pos;
        for _ in 0..2 {
            if !self.peek().is_some_and(|c| c.is_ascii_hexdigit()) {
                return Err(token_error(
                    self.rest(),
                    "hexadecimal byte requires exactly two digits",
                ));
            }
            self.pos += 1;
        }
        if self.peek().is_some_and(|c| c.is_ascii_hexdigit()) {
            return Err(token_error(
                &self.source[start..=self.pos],
                "hexadecimal byte requires exactly two digits",
            ));
        }
        u8::from_str_radix(&self.source[start..self.pos], 16)
            .map_err(|_| token_error(self.rest(), "invalid hexadecimal byte"))
    }

    pub(super) fn bit_mask(&mut self) -> Result<ByteAtom, SyntaxError> {
        self.take_str("0b");
        let start = self.pos;
        while self
            .peek()
            .is_some_and(|c| matches!(c, '0' | '1' | '?' | '_'))
        {
            self.pos += 1;
        }
        let bits = self.source[start..self.pos].replace('_', "");
        if bits.len() != 8 || !bits.chars().all(|c| matches!(c, '0' | '1' | '?')) {
            return Err(token_error(
                &bits,
                "bit mask must contain exactly eight bits",
            ));
        }
        let mut value = 0;
        let mut mask = 0;
        for bit in bits.bytes() {
            value <<= 1;
            mask <<= 1;
            if bit != b'?' {
                mask |= 1;
                value |= u8::from(bit == b'1');
            }
        }
        Ok(ByteAtom { value, mask })
    }

    pub(super) fn string(&mut self) -> Result<String, SyntaxError> {
        self.expect('"')?;
        let mut output = String::new();
        loop {
            let ch = self.peek().ok_or(SyntaxError::Unbalanced('"'))?;
            self.pos += ch.len_utf8();
            match ch {
                '"' => break,
                '\n' | '\r' => return Err(token_error("newline", "raw newline in string")),
                '\\' => {
                    let escaped = self.peek().ok_or(SyntaxError::Unbalanced('"'))?;
                    self.pos += escaped.len_utf8();
                    match escaped {
                        '"' => output.push('"'),
                        '\\' => output.push('\\'),
                        'n' => output.push('\n'),
                        'r' => output.push('\r'),
                        't' => output.push('\t'),
                        '0' => output.push('\0'),
                        'u' => {
                            self.expect('{')?;
                            let start = self.pos;
                            while self.peek().is_some_and(|c| c.is_ascii_hexdigit())
                                && self.pos - start < 6
                            {
                                self.pos += 1;
                            }
                            let digits = &self.source[start..self.pos];
                            if digits.is_empty() || self.peek() != Some('}') {
                                return Err(token_error(
                                    digits,
                                    "Unicode escape requires one to six hex digits",
                                ));
                            }
                            self.pos += 1;
                            let value = u32::from_str_radix(digits, 16)
                                .map_err(|_| token_error(digits, "invalid Unicode escape"))?;
                            output
                                .push(char::from_u32(value).ok_or_else(|| {
                                    token_error(digits, "invalid Unicode scalar")
                                })?);
                        }
                        _ => {
                            return Err(token_error(&escaped.to_string(), "invalid string escape"));
                        }
                    }
                }
                _ => output.push(ch),
            }
        }
        Ok(output)
    }

    pub(super) fn assembly(&mut self) -> Result<String, SyntaxError> {
        self.expect('`')?;
        let start = self.pos;
        while let Some(ch) = self.peek() {
            if ch == '`' {
                if self.pos == start {
                    return Err(token_error("``", "assembly atom may not be empty"));
                }
                let text = self.source[start..self.pos].to_owned();
                self.pos += 1;
                return Ok(text);
            }
            if matches!(ch, '\r' | '\0') {
                return Err(token_error(
                    &ch.to_string(),
                    "assembly atom contains a forbidden character",
                ));
            }
            self.pos += ch.len_utf8();
        }
        Err(SyntaxError::Unbalanced('`'))
    }

    pub(super) fn delimited(
        &mut self,
        opening: char,
        closing: char,
    ) -> Result<String, SyntaxError> {
        self.expect(opening)?;
        let start = self.pos;
        let mut depth = 1_u64;
        let mut quote = false;
        let mut escape = false;
        while let Some(ch) = self.peek() {
            let at = self.pos;
            self.pos += ch.len_utf8();
            if quote {
                if escape {
                    escape = false;
                } else if ch == '\\' {
                    escape = true;
                } else if ch == '"' {
                    quote = false;
                }
                continue;
            }
            if ch == '"' {
                quote = true;
            } else if ch == opening {
                depth += 1;
            } else if ch == closing {
                depth -= 1;
                if depth == 0 {
                    return Ok(self.source[start..at].to_owned());
                }
            }
        }
        Err(SyntaxError::Unbalanced(opening))
    }

    pub(super) fn expression_until(&mut self, stops: &[char]) -> Result<String, SyntaxError> {
        let start = self.pos;
        let mut stack = Vec::new();
        let mut quote = false;
        let mut escape = false;
        while let Some(ch) = self.peek() {
            if !quote && stack.is_empty() && stops.contains(&ch) {
                break;
            }
            self.pos += ch.len_utf8();
            if quote {
                if escape {
                    escape = false;
                } else if ch == '\\' {
                    escape = true;
                } else if ch == '"' {
                    quote = false;
                }
                continue;
            }
            if ch == '"' {
                quote = true;
            } else if matches!(ch, '(' | '[' | '{') {
                stack.push(ch);
            } else if matches!(ch, ')' | ']' | '}') {
                stack.pop();
            }
        }
        let expression = self.source[start..self.pos].trim().to_owned();
        if expression.is_empty() {
            Err(token_error("", "expression may not be empty"))
        } else {
            Ok(expression)
        }
    }
}

pub(super) fn validate_digit_separators(digits: &str) -> Result<(), SyntaxError> {
    if digits.is_empty()
        || digits.starts_with('_')
        || digits.ends_with('_')
        || digits.contains("__")
    {
        Err(token_error(digits, "invalid integer digit separator"))
    } else {
        Ok(())
    }
}
pub(super) fn token_error(token: &str, message: &str) -> SyntaxError {
    SyntaxError::Token {
        token: token.into(),
        message: message.into(),
    }
}
pub(super) fn syntax_depth_error(token: &str, configured: u64, required: u64) -> SyntaxError {
    token_error(
        token,
        &format!(
            "resource limit `syntax_depth` exceeded: configured {configured}, required {required}"
        ),
    )
}
pub(crate) fn syntax_depth_requirement(error: &SyntaxError) -> Option<(u64, u64)> {
    let SyntaxError::Token { message, .. } = error else {
        return None;
    };
    let values = message.strip_prefix("resource limit `syntax_depth` exceeded: configured ")?;
    let (configured, required) = values.split_once(", required ")?;
    Some((configured.parse().ok()?, required.parse().ok()?))
}
pub(super) fn assembly_error(
    atom: &str,
    architecture: Option<&str>,
    error: &crate::assembly::AssemblyError,
) -> SyntaxError {
    let (expected, actual) = error.expected_actual();
    SyntaxError::Assembly(Box::new(AssemblySyntaxError {
        atom: atom.into(),
        architecture: architecture.map(str::to_owned),
        expected,
        actual,
        message: error.to_string(),
        location: None,
        classes: error.class_summaries(),
    }))
}
