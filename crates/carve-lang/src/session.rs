//! Opaque Carve syntax sessions for standalone and embedded use.

use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::model::Sha256Digest;
use crate::syntax::{
    Atom, Library, Pattern, Rule, RuleBody, SyntaxError, parse_library_with_syntax_depth,
    parse_pattern_with_syntax_depth, parse_rule_with_syntax_depth, syntax_depth_requirement,
};
use crate::{CarveError, CarveLimits, CompiledExpression, CompiledExpressionPlan, PatternLibrary};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CarveStartRule {
    Pattern,
    Rule,
    Library,
    HostExpression,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CarveOuterFollow {
    EndOfInput,
    LineTerminator,
    SplicePatternDeclaration,
    ClosingBrace,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CarveParseBudget {
    pub items: u64,
    pub text_bytes: u64,
    pub diagnostic_depth: u64,
    pub syntax_depth: u64,
    pub current_syntax_depth: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CarveCharge {
    pub items: u64,
    pub text_bytes: u64,
    pub maximum_syntax_depth: u64,
    pub work_steps: u64,
    pub allocation_high_water: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CarveSyntaxErrorKind {
    InvalidUtf8,
    InvalidPath,
    ParsedSourceMismatch,
    UnexpectedToken,
    TrailingTokens,
    SyntaxDepth,
    Items,
    TextBytes,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CarveSyntaxDiagnostic {
    pub logical_path: String,
    pub kind: CarveSyntaxErrorKind,
    pub relative_start: usize,
    pub relative_end: usize,
    pub absolute_start: usize,
    pub absolute_end: usize,
    pub expected: Vec<String>,
    pub actual: Option<String>,
    pub configured: Option<u64>,
    pub required: Option<u64>,
    pub message: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ParsedIdentity {
    source: Arc<str>,
    logical_path: String,
    start: usize,
    end: usize,
    initial_depth: u64,
    charge: CarveCharge,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParsedCarvePattern {
    identity: ParsedIdentity,
    pattern: Pattern,
    predicate: Option<String>,
    expressions: CompiledExpressionPlan,
}

impl ParsedCarvePattern {
    #[must_use]
    pub const fn ast(&self) -> &Pattern {
        &self.pattern
    }

    #[must_use]
    pub fn predicate(&self) -> Option<&str> {
        self.predicate.as_deref()
    }

    /// Return expression trees parsed as part of this retained artifact.
    #[must_use]
    pub const fn expressions(&self) -> &CompiledExpressionPlan {
        &self.expressions
    }

    #[must_use]
    pub const fn charge(&self) -> CarveCharge {
        self.identity.charge
    }

    #[must_use]
    pub const fn consumed_end(&self) -> usize {
        self.identity.end
    }

    pub(crate) fn into_parts(self) -> (ParsedIdentity, Pattern, Option<String>) {
        (self.identity, self.pattern, self.predicate)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParsedCarveRule {
    identity: ParsedIdentity,
    rule: Rule,
    expressions: CompiledExpressionPlan,
}

impl ParsedCarveRule {
    #[must_use]
    pub const fn ast(&self) -> &Rule {
        &self.rule
    }

    /// Return expression trees parsed as part of this retained artifact.
    #[must_use]
    pub const fn expressions(&self) -> &CompiledExpressionPlan {
        &self.expressions
    }

    #[must_use]
    pub const fn charge(&self) -> CarveCharge {
        self.identity.charge
    }

    #[must_use]
    pub const fn consumed_end(&self) -> usize {
        self.identity.end
    }

    /// Return the exact admitted rule bytes as normalized UTF-8.
    #[must_use]
    pub fn source(&self) -> &str {
        &self.identity.source[self.identity.start..self.identity.end]
    }

    pub(crate) fn into_parts(self) -> (ParsedIdentity, Rule) {
        (self.identity, self.rule)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParsedCarveLibrary {
    identity: ParsedIdentity,
    library: Library,
}

impl ParsedCarveLibrary {
    #[must_use]
    pub const fn ast(&self) -> &Library {
        &self.library
    }

    #[must_use]
    pub const fn charge(&self) -> CarveCharge {
        self.identity.charge
    }

    #[must_use]
    pub const fn consumed_end(&self) -> usize {
        self.identity.end
    }

    pub(crate) fn into_parts(self) -> (ParsedIdentity, Library) {
        (self.identity, self.library)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParsedHostExpression {
    identity: ParsedIdentity,
    expression: CompiledExpression,
}

impl ParsedHostExpression {
    #[must_use]
    pub const fn expression(&self) -> &CompiledExpression {
        &self.expression
    }

    #[must_use]
    pub const fn charge(&self) -> CarveCharge {
        self.identity.charge
    }

    #[must_use]
    pub const fn consumed_end(&self) -> usize {
        self.identity.end
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ParsedCarve {
    Pattern(ParsedCarvePattern),
    Rule(ParsedCarveRule),
    Library(ParsedCarveLibrary),
    HostExpression(ParsedHostExpression),
}

/// Validated source shared by all embedded artifacts in one document.
pub struct CarveSource {
    source: Arc<str>,
    logical_path: String,
}

impl CarveSource {
    pub fn new(source: &str, logical_path: &str) -> Result<Self, Box<CarveSyntaxDiagnostic>> {
        validate_path(logical_path, 0)?;
        validate_normalization(source.as_bytes(), logical_path)?;
        Ok(Self {
            source: Arc::from(source),
            logical_path: logical_path.to_owned(),
        })
    }

    pub fn parse_at_offset(
        &self,
        absolute_start: usize,
        start_rule: CarveStartRule,
        outer_follow: CarveOuterFollow,
        budget: CarveParseBudget,
    ) -> Result<ParsedCarve, Box<CarveSyntaxDiagnostic>> {
        let source = &self.source;
        let logical_path = &self.logical_path;
        validate_offset(
            source.len(),
            source.is_char_boundary(absolute_start),
            logical_path,
            absolute_start,
        )?;
        validate_diagnostic_budget(logical_path, absolute_start, budget)?;
        CarveSyntaxSession::parse_fragment(
            source,
            || Arc::clone(source),
            logical_path,
            absolute_start,
            start_rule,
            outer_follow,
            budget,
        )
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct CarveSyntaxSession;

impl CarveSyntaxSession {
    #[allow(clippy::too_many_arguments)]
    pub fn parse_at_offset(
        &self,
        normalized_bytes: &[u8],
        logical_path: &str,
        claimed_normalized_digest: Sha256Digest,
        absolute_start: usize,
        start_rule: CarveStartRule,
        outer_follow: CarveOuterFollow,
        budget: CarveParseBudget,
    ) -> Result<ParsedCarve, Box<CarveSyntaxDiagnostic>> {
        validate_request(
            normalized_bytes,
            logical_path,
            claimed_normalized_digest,
            absolute_start,
            budget,
        )?;
        let source = std::str::from_utf8(normalized_bytes).map_err(|_| {
            Box::new(diagnostic(
                logical_path,
                CarveSyntaxErrorKind::InvalidUtf8,
                absolute_start,
                absolute_start,
                "Carve source is not valid UTF-8",
            ))
        })?;
        Self::parse_fragment(
            source,
            || Arc::from(source),
            logical_path,
            absolute_start,
            start_rule,
            outer_follow,
            budget,
        )
    }

    fn parse_fragment(
        source: &str,
        retain: impl FnOnce() -> Arc<str>,
        logical_path: &str,
        absolute_start: usize,
        start_rule: CarveStartRule,
        outer_follow: CarveOuterFollow,
        budget: CarveParseBudget,
    ) -> Result<ParsedCarve, Box<CarveSyntaxDiagnostic>> {
        let end = followed_end(source, absolute_start, outer_follow).map_err(|message| {
            Box::new(diagnostic(
                logical_path,
                CarveSyntaxErrorKind::TrailingTokens,
                absolute_start,
                source.len(),
                message,
            ))
        })?;
        let untrimmed = &source[absolute_start..end];
        let leading_bytes = untrimmed.len() - untrimmed.trim_start().len();
        let parsed_start = absolute_start + leading_bytes;
        let fragment = untrimmed.trim();
        let trimmed_end = parsed_start + fragment.len();
        let text_bytes = u64::try_from(fragment.len()).unwrap_or(u64::MAX);
        if text_bytes > budget.text_bytes {
            return Err(Box::new(resource_diagnostic(
                logical_path,
                CarveSyntaxErrorKind::TextBytes,
                parsed_start,
                trimmed_end,
                budget.text_bytes,
                text_bytes,
                "Carve retained text exceeds the configured text budget",
            )));
        }
        let available_depth = budget
            .syntax_depth
            .checked_sub(budget.current_syntax_depth)
            .ok_or_else(|| {
                Box::new(resource_diagnostic(
                    logical_path,
                    CarveSyntaxErrorKind::SyntaxDepth,
                    parsed_start,
                    parsed_start,
                    budget.syntax_depth,
                    budget.current_syntax_depth,
                    "embedded Carve starts beyond the configured syntax depth",
                ))
            })?;
        let parsed = match start_rule {
            CarveStartRule::Pattern => {
                let (pattern, predicate) =
                    parse_pattern_with_syntax_depth(fragment, available_depth).map_err(
                        |error| {
                            Box::new(syntax_diagnostic(logical_path, parsed_start, error, budget))
                        },
                    )?;
                let expression_rule = Rule {
                    terms: pattern.alternatives.first().cloned().unwrap_or_default(),
                    pattern: pattern.clone(),
                    predicate: predicate.clone(),
                    body: RuleBody::Emission {
                        emission: Vec::new(),
                    },
                };
                let expressions = CompiledExpressionPlan::compile_with(
                    &expression_rule,
                    &PatternLibrary::new(),
                    |expression| {
                        CompiledExpression::compile_with_syntax_depth(expression, available_depth)
                    },
                )
                .map_err(|error| {
                    Box::new(diagnostic(
                        logical_path,
                        CarveSyntaxErrorKind::UnexpectedToken,
                        parsed_start,
                        trimmed_end,
                        &error.to_string(),
                    ))
                })?;
                let (items, nested_depth) = pattern_charge(&pattern);
                let charge = checked_charge(
                    logical_path,
                    parsed_start,
                    trimmed_end,
                    fragment.len(),
                    items,
                    nested_depth,
                    budget,
                )?;
                ParsedCarve::Pattern(ParsedCarvePattern {
                    identity: identity(
                        retain(),
                        logical_path,
                        parsed_start,
                        trimmed_end,
                        budget.current_syntax_depth,
                        charge,
                    ),
                    pattern,
                    predicate,
                    expressions,
                })
            }
            CarveStartRule::Rule => {
                let rule =
                    parse_rule_with_syntax_depth(fragment, available_depth).map_err(|error| {
                        Box::new(syntax_diagnostic(logical_path, parsed_start, error, budget))
                    })?;
                let expressions = CompiledExpressionPlan::compile_with(
                    &rule,
                    &PatternLibrary::new(),
                    |expression| {
                        CompiledExpression::compile_with_syntax_depth(expression, available_depth)
                    },
                )
                .map_err(|error| {
                    Box::new(diagnostic(
                        logical_path,
                        CarveSyntaxErrorKind::UnexpectedToken,
                        parsed_start,
                        trimmed_end,
                        &error.to_string(),
                    ))
                })?;
                let (items, nested_depth) = pattern_charge(&rule.pattern);
                let charge = checked_charge(
                    logical_path,
                    parsed_start,
                    trimmed_end,
                    fragment.len(),
                    items.saturating_add(rule_body_items(&rule.body)),
                    nested_depth,
                    budget,
                )?;
                ParsedCarve::Rule(ParsedCarveRule {
                    identity: identity(
                        retain(),
                        logical_path,
                        parsed_start,
                        trimmed_end,
                        budget.current_syntax_depth,
                        charge,
                    ),
                    rule,
                    expressions,
                })
            }
            CarveStartRule::Library => {
                let library = parse_library_with_syntax_depth(fragment, available_depth).map_err(
                    |error| Box::new(syntax_diagnostic(logical_path, parsed_start, error, budget)),
                )?;
                let mut items = library.imports.len() as u64 + library.patterns.len() as u64;
                let mut nested_depth = 0;
                for declaration in &library.patterns {
                    let (pattern_items, pattern_depth) = pattern_charge(&declaration.pattern);
                    items = items.saturating_add(pattern_items);
                    nested_depth = nested_depth.max(pattern_depth);
                }
                let charge = checked_charge(
                    logical_path,
                    parsed_start,
                    trimmed_end,
                    fragment.len(),
                    items,
                    nested_depth,
                    budget,
                )?;
                ParsedCarve::Library(ParsedCarveLibrary {
                    identity: identity(
                        retain(),
                        logical_path,
                        parsed_start,
                        trimmed_end,
                        budget.current_syntax_depth,
                        charge,
                    ),
                    library,
                })
            }
            CarveStartRule::HostExpression => {
                let expression =
                    CompiledExpression::compile_with_syntax_depth(fragment, available_depth)
                        .map_err(|error| {
                            Box::new(expression_diagnostic(
                                logical_path,
                                parsed_start,
                                trimmed_end,
                                error,
                                budget,
                            ))
                        })?;
                let charge = checked_charge(
                    logical_path,
                    parsed_start,
                    trimmed_end,
                    fragment.len(),
                    1,
                    0,
                    budget,
                )?;
                ParsedCarve::HostExpression(ParsedHostExpression {
                    identity: identity(
                        retain(),
                        logical_path,
                        parsed_start,
                        trimmed_end,
                        budget.current_syntax_depth,
                        charge,
                    ),
                    expression,
                })
            }
        };
        Ok(parsed)
    }
}

fn rule_body_items(body: &RuleBody) -> u64 {
    match body {
        RuleBody::Emission { emission } => emission.len() as u64,
        RuleBody::Guarded { arms } => arms.iter().fold(0_u64, |items, arm| {
            items
                .saturating_add(1)
                .saturating_add(arm.emission.len() as u64)
        }),
        RuleBody::Relocation { statements, .. } => statements.len() as u64,
    }
}

fn validate_request(
    bytes: &[u8],
    logical_path: &str,
    digest: Sha256Digest,
    start: usize,
    budget: CarveParseBudget,
) -> Result<(), Box<CarveSyntaxDiagnostic>> {
    validate_path(logical_path, start)?;
    if Sha256Digest::of(bytes) != digest {
        return Err(Box::new(diagnostic(
            logical_path,
            CarveSyntaxErrorKind::ParsedSourceMismatch,
            start,
            start,
            "claimed normalized digest does not match the supplied bytes",
        )));
    }
    validate_offset(
        bytes.len(),
        std::str::from_utf8(bytes).map_or(true, |source| source.is_char_boundary(start)),
        logical_path,
        start,
    )?;
    validate_normalization(bytes, logical_path)?;
    validate_diagnostic_budget(logical_path, start, budget)
}

fn validate_path(logical_path: &str, start: usize) -> Result<(), Box<CarveSyntaxDiagnostic>> {
    if logical_path.is_empty() || logical_path.contains('\0') || logical_path.contains('\\') {
        return Err(Box::new(diagnostic(
            logical_path,
            CarveSyntaxErrorKind::InvalidPath,
            start,
            start,
            "Carve logical path is invalid",
        )));
    }
    Ok(())
}

fn validate_offset(
    len: usize,
    on_boundary: bool,
    logical_path: &str,
    start: usize,
) -> Result<(), Box<CarveSyntaxDiagnostic>> {
    if start > len || !on_boundary {
        return Err(Box::new(diagnostic(
            logical_path,
            CarveSyntaxErrorKind::ParsedSourceMismatch,
            start.min(len),
            start.min(len),
            "Carve start offset is not a normalized UTF-8 boundary",
        )));
    }
    Ok(())
}

fn validate_normalization(
    bytes: &[u8],
    logical_path: &str,
) -> Result<(), Box<CarveSyntaxDiagnostic>> {
    if bytes.contains(&0) || bytes.starts_with(&[0xef, 0xbb, 0xbf]) || bytes.contains(&b'\r') {
        return Err(Box::new(diagnostic(
            logical_path,
            CarveSyntaxErrorKind::ParsedSourceMismatch,
            0,
            bytes.len(),
            "Carve parse-at-offset requires normalized BOM-free, NUL-free LF source",
        )));
    }
    Ok(())
}

fn validate_diagnostic_budget(
    logical_path: &str,
    start: usize,
    budget: CarveParseBudget,
) -> Result<(), Box<CarveSyntaxDiagnostic>> {
    if budget.diagnostic_depth == 0 {
        return Err(Box::new(resource_diagnostic(
            logical_path,
            CarveSyntaxErrorKind::UnexpectedToken,
            start,
            start,
            0,
            1,
            "Carve syntax diagnostics require one diagnostic-depth item",
        )));
    }
    Ok(())
}

fn followed_end(
    source: &str,
    start: usize,
    follow: CarveOuterFollow,
) -> Result<usize, &'static str> {
    if follow == CarveOuterFollow::EndOfInput {
        return Ok(source.len());
    }
    let mut stack = Vec::new();
    let mut string = false;
    let mut escaped = false;
    let mut assembly = false;
    let mut cursor = start;
    while cursor < source.len() {
        let character = source[cursor..]
            .chars()
            .next()
            .ok_or("invalid UTF-8 boundary")?;
        if string {
            cursor += character.len_utf8();
            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == '"' {
                string = false;
            }
            continue;
        }
        if assembly {
            cursor += character.len_utf8();
            if character == '`' {
                assembly = false;
            }
            continue;
        }
        if source[cursor..].starts_with("//") {
            cursor = source[cursor..]
                .find('\n')
                .map_or(source.len(), |relative| cursor + relative);
            continue;
        }
        match character {
            '"' => string = true,
            '`' => assembly = true,
            '(' | '[' | '{' => stack.push(character),
            ')' | ']' => {
                let expected = if character == ')' { '(' } else { '[' };
                if stack.pop() != Some(expected) {
                    return Err("Carve source has an unmatched delimiter");
                }
            }
            '}' => {
                if stack.last() == Some(&'{') {
                    stack.pop();
                } else if stack.is_empty() && follow == CarveOuterFollow::ClosingBrace {
                    return Ok(cursor);
                } else {
                    return Err("Carve source has an unmatched closing brace");
                }
            }
            ';' if stack.is_empty()
                && matches!(
                    follow,
                    CarveOuterFollow::LineTerminator | CarveOuterFollow::SplicePatternDeclaration
                ) =>
            {
                return Ok(cursor);
            }
            '\n' if stack.is_empty() && follow == CarveOuterFollow::LineTerminator => {
                return Ok(cursor);
            }
            '\n' if stack.is_empty()
                && follow == CarveOuterFollow::SplicePatternDeclaration
                && next_splice_declaration(source, cursor + 1) =>
            {
                return Ok(cursor);
            }
            _ => {}
        }
        cursor += character.len_utf8();
    }
    match follow {
        CarveOuterFollow::ClosingBrace => {
            Err("Carve source did not reach the required outer brace")
        }
        CarveOuterFollow::LineTerminator
        | CarveOuterFollow::SplicePatternDeclaration
        | CarveOuterFollow::EndOfInput => Ok(source.len()),
    }
}

fn next_splice_declaration(source: &str, mut cursor: usize) -> bool {
    while cursor < source.len() {
        let end = source[cursor..]
            .find('\n')
            .map_or(source.len(), |relative| cursor + relative);
        let line = source[cursor..end].trim();
        if !line.is_empty() && !line.starts_with("//") {
            return [
                "@",
                "target:",
                "import ",
                "pattern ",
                "transform ",
                "patch ",
                "live ",
                "record ",
                "enum ",
                "fn ",
                "signature ",
                "handler ",
                "probe ",
                "instrument ",
                "session ",
                "analysis ",
                "entry ",
                "test ",
            ]
            .iter()
            .any(|prefix| line.starts_with(prefix));
        }
        cursor = end.saturating_add(1);
    }
    true
}

fn pattern_charge(pattern: &Pattern) -> (u64, u64) {
    let mut items = 1u64.saturating_add(pattern.alternatives.len() as u64);
    let mut maximum_depth = 0;
    for alternative in &pattern.alternatives {
        for term in alternative {
            items = items.saturating_add(1);
            let (atom_items, atom_depth) = atom_charge(&term.atom);
            items = items.saturating_add(atom_items);
            maximum_depth = maximum_depth.max(atom_depth);
        }
    }
    (items, maximum_depth)
}

fn atom_charge(atom: &Atom) -> (u64, u64) {
    match atom {
        Atom::Group(pattern) | Atom::Assertion { pattern, .. } => {
            let (items, depth) = pattern_charge(pattern);
            (items.saturating_add(1), depth.saturating_add(1))
        }
        Atom::Bytes(bytes) => (bytes.len() as u64, 1),
        Atom::Fragment(bytes) => (bytes.len() as u64, 1),
        Atom::Class(class) => (class.ranges.len() as u64 + 1, 1),
        Atom::Computed { .. } => (1, 1),
        Atom::Named(reference) => (reference.arguments.len() as u64 + 1, 1),
        _ => (1, 0),
    }
}

fn checked_charge(
    path: &str,
    start: usize,
    end: usize,
    source_len: usize,
    items: u64,
    nested_depth: u64,
    budget: CarveParseBudget,
) -> Result<CarveCharge, Box<CarveSyntaxDiagnostic>> {
    if items > budget.items {
        return Err(Box::new(resource_diagnostic(
            path,
            CarveSyntaxErrorKind::Items,
            start,
            end,
            budget.items,
            items,
            "Carve syntax exceeds the configured item budget",
        )));
    }
    let maximum_syntax_depth = budget.current_syntax_depth.saturating_add(nested_depth);
    if maximum_syntax_depth > budget.syntax_depth {
        return Err(Box::new(resource_diagnostic(
            path,
            CarveSyntaxErrorKind::SyntaxDepth,
            start,
            end,
            budget.syntax_depth,
            maximum_syntax_depth,
            "Carve syntax exceeds the configured syntax-depth budget",
        )));
    }
    let source_len = u64::try_from(source_len).unwrap_or(u64::MAX);
    Ok(CarveCharge {
        items,
        text_bytes: source_len,
        maximum_syntax_depth,
        work_steps: source_len
            .checked_mul(16)
            .and_then(|value| value.checked_add(items))
            .unwrap_or(u64::MAX),
        allocation_high_water: source_len
            .checked_mul(8)
            .and_then(|value| value.checked_add(items.saturating_mul(32)))
            .unwrap_or(u64::MAX),
    })
}

fn identity(
    source: Arc<str>,
    path: &str,
    start: usize,
    end: usize,
    initial_depth: u64,
    charge: CarveCharge,
) -> ParsedIdentity {
    ParsedIdentity {
        source,
        logical_path: path.to_owned(),
        start,
        end,
        initial_depth,
        charge,
    }
}

fn syntax_diagnostic(
    path: &str,
    start: usize,
    error: SyntaxError,
    budget: CarveParseBudget,
) -> CarveSyntaxDiagnostic {
    if let Some((configured, required)) = syntax_depth_requirement(&error) {
        return resource_diagnostic(
            path,
            CarveSyntaxErrorKind::SyntaxDepth,
            start,
            start,
            budget.syntax_depth,
            budget.current_syntax_depth.saturating_add(required),
            &error.to_string().replace(
                &format!("configured {configured}"),
                &format!("configured {}", budget.syntax_depth),
            ),
        );
    }
    diagnostic(
        path,
        CarveSyntaxErrorKind::UnexpectedToken,
        start,
        start,
        &error.to_string(),
    )
}

fn expression_diagnostic(
    path: &str,
    start: usize,
    end: usize,
    error: CarveError,
    budget: CarveParseBudget,
) -> CarveSyntaxDiagnostic {
    if let CarveError::ResourceLimit {
        name: "syntax_depth",
        required,
        ..
    } = error
    {
        return resource_diagnostic(
            path,
            CarveSyntaxErrorKind::SyntaxDepth,
            start,
            end,
            budget.syntax_depth,
            budget.current_syntax_depth.saturating_add(required),
            "host expression exceeds the configured syntax-depth budget",
        );
    }
    diagnostic(
        path,
        CarveSyntaxErrorKind::UnexpectedToken,
        start,
        end,
        &error.to_string(),
    )
}

fn diagnostic(
    path: &str,
    kind: CarveSyntaxErrorKind,
    start: usize,
    end: usize,
    message: &str,
) -> CarveSyntaxDiagnostic {
    CarveSyntaxDiagnostic {
        logical_path: path.to_owned(),
        kind,
        relative_start: 0,
        relative_end: end.saturating_sub(start),
        absolute_start: start,
        absolute_end: end,
        expected: Vec::new(),
        actual: None,
        configured: None,
        required: None,
        message: message.chars().take(1024).collect(),
    }
}

fn resource_diagnostic(
    path: &str,
    kind: CarveSyntaxErrorKind,
    start: usize,
    end: usize,
    configured: u64,
    required: u64,
    message: &str,
) -> CarveSyntaxDiagnostic {
    let mut diagnostic = diagnostic(path, kind, start, end, message);
    diagnostic.configured = Some(configured);
    diagnostic.required = Some(required);
    diagnostic
}

impl ParsedIdentity {
    pub(crate) fn retained_source(&self) -> &str {
        &self.source
    }

    pub(crate) const fn retained_range(&self) -> (usize, usize) {
        (self.start, self.end)
    }

    pub(crate) fn logical_path(&self) -> &str {
        &self.logical_path
    }

    pub(crate) fn validate_for_engine(&self, limits: CarveLimits) -> Result<(), CarveError> {
        for (name, configured, required) in [
            ("items", limits.items, self.charge.items),
            ("text_bytes", limits.text_bytes, self.charge.text_bytes),
            (
                "syntax_depth",
                limits.syntax_depth,
                self.charge.maximum_syntax_depth,
            ),
        ] {
            if required > configured {
                return Err(CarveError::ResourceLimit {
                    name,
                    configured,
                    required,
                });
            }
        }
        if self.initial_depth > self.charge.maximum_syntax_depth {
            return Err(CarveError::Evaluation(
                "parsed Carve source has an inconsistent initial depth".into(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn budget() -> CarveParseBudget {
        CarveParseBudget {
            items: 1_000,
            text_bytes: 1_000,
            diagnostic_depth: 8,
            syntax_depth: 32,
            current_syntax_depth: 1,
        }
    }

    #[test]
    fn embedded_artifacts_share_validated_source_without_changing_coordinates() {
        let source = "é <AA>;\n  <BB>;\n";
        let document = CarveSource::new(source, "module.splice").unwrap();
        let parse = |start| {
            let parsed = document
                .parse_at_offset(
                    start,
                    CarveStartRule::Pattern,
                    CarveOuterFollow::LineTerminator,
                    budget(),
                )
                .unwrap();
            let standalone = CarveSyntaxSession
                .parse_at_offset(
                    source.as_bytes(),
                    "module.splice",
                    Sha256Digest::of(source.as_bytes()),
                    start,
                    CarveStartRule::Pattern,
                    CarveOuterFollow::LineTerminator,
                    budget(),
                )
                .unwrap();
            assert_eq!(parsed, standalone);
            let ParsedCarve::Pattern(pattern) = parsed else {
                panic!("expected pattern")
            };
            pattern
        };
        let first = parse(3);
        let second = parse(11);
        assert!(Arc::ptr_eq(&first.identity.source, &second.identity.source));
        assert_ne!(first.consumed_end(), second.consumed_end());
        assert_eq!(
            document
                .parse_at_offset(
                    1,
                    CarveStartRule::Pattern,
                    CarveOuterFollow::LineTerminator,
                    budget(),
                )
                .unwrap_err()
                .kind,
            CarveSyntaxErrorKind::ParsedSourceMismatch,
        );
        assert_eq!(
            document
                .parse_at_offset(
                    source.len() + 1,
                    CarveStartRule::Pattern,
                    CarveOuterFollow::LineTerminator,
                    budget(),
                )
                .unwrap_err()
                .kind,
            CarveSyntaxErrorKind::ParsedSourceMismatch,
        );
        assert!(CarveSource::new("a\r\n", "module.splice").is_err());
    }

    #[test]
    fn parse_at_offset_retains_absolute_end_and_identity() {
        let source = b"prefix <AA>;\n";
        let parsed = CarveSyntaxSession
            .parse_at_offset(
                source,
                "module.splice",
                Sha256Digest::of(source),
                7,
                CarveStartRule::Pattern,
                CarveOuterFollow::LineTerminator,
                budget(),
            )
            .unwrap();
        let ParsedCarve::Pattern(parsed) = parsed else {
            panic!("expected parsed pattern");
        };
        assert_eq!(parsed.consumed_end(), 11);
        assert_eq!(parsed.ast().alternatives.len(), 1);
        assert_eq!(parsed.charge().maximum_syntax_depth, 2);
    }

    #[test]
    fn rule_session_retains_guarded_and_relocation_bodies() {
        for (source, expected) in [
            (
                b"value=u8 => { case when { value.value == 1 } => <AA> case else => value }"
                    .as_slice(),
                "guarded",
            ),
            (
                b"<90 90 90 90 90> => relocate x86_64 { label retry; relocate rel32 target `call $target` local(retry); }"
                    .as_slice(),
                "relocation",
            ),
        ] {
            let parsed = CarveSyntaxSession
                .parse_at_offset(
                    source,
                    "rule.carve",
                    Sha256Digest::of(source),
                    0,
                    CarveStartRule::Rule,
                    CarveOuterFollow::EndOfInput,
                    budget())
                .unwrap();
            let ParsedCarve::Rule(parsed) = parsed else {
                panic!("expected retained rule");
            };
            assert!(parsed.charge().items > 0);
            assert!(matches!(
                (&parsed.ast().body, expected),
                (RuleBody::Guarded { .. }, "guarded")
                    | (RuleBody::Relocation { .. }, "relocation")
            ));
        }
    }

    #[test]
    fn parse_at_offset_rejects_depth_mismatch() {
        let source = b"(<AA>)";
        let mut shallow = budget();
        shallow.syntax_depth = 1;
        assert_eq!(
            CarveSyntaxSession
                .parse_at_offset(
                    source,
                    "pattern.carve",
                    Sha256Digest::of(source),
                    0,
                    CarveStartRule::Pattern,
                    CarveOuterFollow::EndOfInput,
                    shallow
                )
                .unwrap_err()
                .kind,
            CarveSyntaxErrorKind::SyntaxDepth
        );
    }

    #[test]
    fn host_expression_depth_is_bounded_at_the_parser() {
        let mut exact = budget();
        exact.current_syntax_depth = 0;
        exact.syntax_depth = 2;
        let source = b"(1)";
        assert!(
            CarveSyntaxSession
                .parse_at_offset(
                    source,
                    "expression.carve",
                    Sha256Digest::of(source),
                    0,
                    CarveStartRule::HostExpression,
                    CarveOuterFollow::EndOfInput,
                    exact
                )
                .is_ok()
        );
        let source = b"((1))";
        let error = CarveSyntaxSession
            .parse_at_offset(
                source,
                "expression.carve",
                Sha256Digest::of(source),
                0,
                CarveStartRule::HostExpression,
                CarveOuterFollow::EndOfInput,
                exact,
            )
            .unwrap_err();
        assert_eq!(error.kind, CarveSyntaxErrorKind::SyntaxDepth);
        assert_eq!(error.configured, Some(2));
        assert_eq!(error.required, Some(3));
    }

    #[test]
    fn embedded_depth_is_not_reset_at_the_carve_boundary() {
        let source = b"(<AA>)";
        let mut embedded = budget();
        embedded.current_syntax_depth = 1;
        embedded.syntax_depth = 2;
        let error = CarveSyntaxSession
            .parse_at_offset(
                source,
                "embedded.splice",
                Sha256Digest::of(source),
                0,
                CarveStartRule::Pattern,
                CarveOuterFollow::EndOfInput,
                embedded,
            )
            .unwrap_err();
        assert_eq!(error.kind, CarveSyntaxErrorKind::SyntaxDepth);
        assert_eq!(error.configured, Some(2));
        assert_eq!(error.required, Some(3));
    }

    #[test]
    fn outer_follow_ignores_terminators_inside_carve_comments() {
        let source = b"pattern p = <AA> name//comment; { ignored }\n";
        let start = "pattern p = ".len();
        let ParsedCarve::Pattern(parsed) = CarveSyntaxSession
            .parse_at_offset(
                source,
                "embedded.splice",
                Sha256Digest::of(source),
                start,
                CarveStartRule::Pattern,
                CarveOuterFollow::SplicePatternDeclaration,
                budget(),
            )
            .expect("comment belongs to the Carve fragment")
        else {
            panic!("wrong parsed artifact");
        };
        assert_eq!(parsed.consumed_end(), source.len() - 1);
        assert_eq!(
            parsed.charge().text_bytes,
            u64::try_from(source.len() - start - 1).unwrap()
        );
    }

    #[test]
    fn embedded_patterns_stop_before_host_and_resident_declarations() {
        for declaration in [
            "session s(app: Process) {}",
            "probe p around Check { enter(e) { proceed } }",
            "signature Check = extern(c) fn() -> I32",
            "handler h(e: Event) -> Unit {}",
            "analysis a(image: Image) {}",
            "@recipe(title: \"Observe\")\nsession s(app: Process) {}",
        ] {
            let source = format!("<AA>\n{declaration}\n");
            let ParsedCarve::Pattern(parsed) = CarveSyntaxSession
                .parse_at_offset(
                    source.as_bytes(),
                    "embedded.splice",
                    Sha256Digest::of(source.as_bytes()),
                    0,
                    CarveStartRule::Pattern,
                    CarveOuterFollow::SplicePatternDeclaration,
                    budget(),
                )
                .unwrap()
            else {
                panic!("wrong parsed artifact");
            };
            assert_eq!(parsed.consumed_end(), 4, "{declaration}");
        }
    }

    #[test]
    fn leading_trivia_does_not_change_committed_carve_charge() {
        let plain = b"x";
        let trivia = b"\tx";
        let parse = |source: &[u8]| {
            let ParsedCarve::Pattern(parsed) = CarveSyntaxSession
                .parse_at_offset(
                    source,
                    "pattern.carve",
                    Sha256Digest::of(source),
                    0,
                    CarveStartRule::Pattern,
                    CarveOuterFollow::EndOfInput,
                    budget(),
                )
                .expect("pattern")
            else {
                panic!("wrong parsed artifact");
            };
            parsed.charge()
        };
        assert_eq!(parse(plain), parse(trivia));
    }
}
