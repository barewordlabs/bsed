//! Opaque Bsed syntax sessions for standalone and embedded use.

use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::model::Sha256Digest;
use crate::syntax::{
    Atom, Library, Pattern, Rule, RuleBody, SyntaxError, parse_library_with_syntax_depth,
    parse_pattern_with_syntax_depth, parse_rule_with_syntax_depth, syntax_depth_requirement,
};
use crate::{BsedError, BsedLimits, CompiledExpression, CompiledExpressionPlan, PatternLibrary};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BsedStartRule {
    Pattern,
    Rule,
    Library,
    HostExpression,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BsedOuterFollow {
    EndOfInput,
    LineTerminator,
    ClosingBrace,
}

#[derive(Clone, Copy)]
enum FollowRule<'a> {
    Fixed(BsedOuterFollow),
    DeclarationPrefixes(&'a [&'a str]),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BsedParseBudget {
    pub items: u64,
    pub text_bytes: u64,
    pub diagnostic_depth: u64,
    pub syntax_depth: u64,
    pub current_syntax_depth: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BsedCharge {
    pub items: u64,
    pub text_bytes: u64,
    pub maximum_syntax_depth: u64,
    pub work_steps: u64,
    pub allocation_high_water: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BsedSyntaxErrorKind {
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
pub struct BsedSyntaxDiagnostic {
    pub logical_path: String,
    pub kind: BsedSyntaxErrorKind,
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
    charge: BsedCharge,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParsedBsedPattern {
    identity: ParsedIdentity,
    pattern: Pattern,
    predicate: Option<String>,
    expressions: CompiledExpressionPlan,
}

impl ParsedBsedPattern {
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
    pub const fn charge(&self) -> BsedCharge {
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
pub struct ParsedBsedRule {
    identity: ParsedIdentity,
    rule: Rule,
    expressions: CompiledExpressionPlan,
}

impl ParsedBsedRule {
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
    pub const fn charge(&self) -> BsedCharge {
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
pub struct ParsedBsedLibrary {
    identity: ParsedIdentity,
    library: Library,
}

impl ParsedBsedLibrary {
    #[must_use]
    pub const fn ast(&self) -> &Library {
        &self.library
    }

    #[must_use]
    pub const fn charge(&self) -> BsedCharge {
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
    pub const fn charge(&self) -> BsedCharge {
        self.identity.charge
    }

    #[must_use]
    pub const fn consumed_end(&self) -> usize {
        self.identity.end
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ParsedBsed {
    Pattern(ParsedBsedPattern),
    Rule(ParsedBsedRule),
    Library(ParsedBsedLibrary),
    HostExpression(ParsedHostExpression),
}

/// Validated source shared by all embedded artifacts in one document.
pub struct BsedSource {
    source: Arc<str>,
    logical_path: String,
}

impl BsedSource {
    pub fn new(source: &str, logical_path: &str) -> Result<Self, Box<BsedSyntaxDiagnostic>> {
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
        start_rule: BsedStartRule,
        outer_follow: BsedOuterFollow,
        budget: BsedParseBudget,
    ) -> Result<ParsedBsed, Box<BsedSyntaxDiagnostic>> {
        self.parse_with_follow(
            absolute_start,
            start_rule,
            FollowRule::Fixed(outer_follow),
            budget,
        )
    }

    /// Parse an embedded Bsed fragment starting at `absolute_start`, stopping at `;`
    /// or before the next non-comment line beginning with any prefix in `declaration_prefixes`.
    pub fn parse_at_offset_before_declarations(
        &self,
        absolute_start: usize,
        start_rule: BsedStartRule,
        declaration_prefixes: &[&str],
        budget: BsedParseBudget,
    ) -> Result<ParsedBsed, Box<BsedSyntaxDiagnostic>> {
        self.parse_with_follow(
            absolute_start,
            start_rule,
            FollowRule::DeclarationPrefixes(declaration_prefixes),
            budget,
        )
    }

    fn parse_with_follow(
        &self,
        absolute_start: usize,
        start_rule: BsedStartRule,
        follow: FollowRule<'_>,
        budget: BsedParseBudget,
    ) -> Result<ParsedBsed, Box<BsedSyntaxDiagnostic>> {
        let source = &self.source;
        let logical_path = &self.logical_path;
        validate_offset(
            source.len(),
            source.is_char_boundary(absolute_start),
            logical_path,
            absolute_start,
        )?;
        validate_diagnostic_budget(logical_path, absolute_start, budget)?;
        BsedSyntaxSession::parse_fragment(
            source,
            || Arc::clone(source),
            logical_path,
            absolute_start,
            start_rule,
            follow,
            budget,
        )
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct BsedSyntaxSession;

impl BsedSyntaxSession {
    #[allow(clippy::too_many_arguments)]
    pub fn parse_at_offset(
        &self,
        normalized_bytes: &[u8],
        logical_path: &str,
        claimed_normalized_digest: Sha256Digest,
        absolute_start: usize,
        start_rule: BsedStartRule,
        outer_follow: BsedOuterFollow,
        budget: BsedParseBudget,
    ) -> Result<ParsedBsed, Box<BsedSyntaxDiagnostic>> {
        self.parse_bytes_with_follow(
            normalized_bytes,
            logical_path,
            claimed_normalized_digest,
            absolute_start,
            start_rule,
            FollowRule::Fixed(outer_follow),
            budget,
        )
    }

    /// Parse an embedded Bsed fragment from normalized bytes starting at `absolute_start`,
    /// stopping at `;` or before the next non-comment line beginning with any prefix in
    /// `declaration_prefixes`.
    #[allow(clippy::too_many_arguments)]
    pub fn parse_at_offset_before_declarations(
        &self,
        normalized_bytes: &[u8],
        logical_path: &str,
        claimed_normalized_digest: Sha256Digest,
        absolute_start: usize,
        start_rule: BsedStartRule,
        declaration_prefixes: &[&str],
        budget: BsedParseBudget,
    ) -> Result<ParsedBsed, Box<BsedSyntaxDiagnostic>> {
        self.parse_bytes_with_follow(
            normalized_bytes,
            logical_path,
            claimed_normalized_digest,
            absolute_start,
            start_rule,
            FollowRule::DeclarationPrefixes(declaration_prefixes),
            budget,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn parse_bytes_with_follow(
        &self,
        normalized_bytes: &[u8],
        logical_path: &str,
        claimed_normalized_digest: Sha256Digest,
        absolute_start: usize,
        start_rule: BsedStartRule,
        follow: FollowRule<'_>,
        budget: BsedParseBudget,
    ) -> Result<ParsedBsed, Box<BsedSyntaxDiagnostic>> {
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
                BsedSyntaxErrorKind::InvalidUtf8,
                absolute_start,
                absolute_start,
                "Bsed source is not valid UTF-8",
            ))
        })?;
        Self::parse_fragment(
            source,
            || Arc::from(source),
            logical_path,
            absolute_start,
            start_rule,
            follow,
            budget,
        )
    }

    fn parse_fragment(
        source: &str,
        retain: impl FnOnce() -> Arc<str>,
        logical_path: &str,
        absolute_start: usize,
        start_rule: BsedStartRule,
        follow: FollowRule<'_>,
        budget: BsedParseBudget,
    ) -> Result<ParsedBsed, Box<BsedSyntaxDiagnostic>> {
        let end = followed_end(source, absolute_start, follow).map_err(|message| {
            Box::new(diagnostic(
                logical_path,
                BsedSyntaxErrorKind::TrailingTokens,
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
                BsedSyntaxErrorKind::TextBytes,
                parsed_start,
                trimmed_end,
                budget.text_bytes,
                text_bytes,
                "Bsed retained text exceeds the configured text budget",
            )));
        }
        let available_depth = budget
            .syntax_depth
            .checked_sub(budget.current_syntax_depth)
            .ok_or_else(|| {
                Box::new(resource_diagnostic(
                    logical_path,
                    BsedSyntaxErrorKind::SyntaxDepth,
                    parsed_start,
                    parsed_start,
                    budget.syntax_depth,
                    budget.current_syntax_depth,
                    "embedded Bsed starts beyond the configured syntax depth",
                ))
            })?;
        let parsed = match start_rule {
            BsedStartRule::Pattern => {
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
                        BsedSyntaxErrorKind::UnexpectedToken,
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
                ParsedBsed::Pattern(ParsedBsedPattern {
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
            BsedStartRule::Rule => {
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
                        BsedSyntaxErrorKind::UnexpectedToken,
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
                ParsedBsed::Rule(ParsedBsedRule {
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
            BsedStartRule::Library => {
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
                ParsedBsed::Library(ParsedBsedLibrary {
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
            BsedStartRule::HostExpression => {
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
                ParsedBsed::HostExpression(ParsedHostExpression {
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
    budget: BsedParseBudget,
) -> Result<(), Box<BsedSyntaxDiagnostic>> {
    validate_path(logical_path, start)?;
    if Sha256Digest::of(bytes) != digest {
        return Err(Box::new(diagnostic(
            logical_path,
            BsedSyntaxErrorKind::ParsedSourceMismatch,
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

fn validate_path(logical_path: &str, start: usize) -> Result<(), Box<BsedSyntaxDiagnostic>> {
    if logical_path.is_empty() || logical_path.contains('\0') || logical_path.contains('\\') {
        return Err(Box::new(diagnostic(
            logical_path,
            BsedSyntaxErrorKind::InvalidPath,
            start,
            start,
            "Bsed logical path is invalid",
        )));
    }
    Ok(())
}

fn validate_offset(
    len: usize,
    on_boundary: bool,
    logical_path: &str,
    start: usize,
) -> Result<(), Box<BsedSyntaxDiagnostic>> {
    if start > len || !on_boundary {
        return Err(Box::new(diagnostic(
            logical_path,
            BsedSyntaxErrorKind::ParsedSourceMismatch,
            start.min(len),
            start.min(len),
            "Bsed start offset is not a normalized UTF-8 boundary",
        )));
    }
    Ok(())
}

fn validate_normalization(
    bytes: &[u8],
    logical_path: &str,
) -> Result<(), Box<BsedSyntaxDiagnostic>> {
    if bytes.contains(&0) || bytes.starts_with(&[0xef, 0xbb, 0xbf]) || bytes.contains(&b'\r') {
        return Err(Box::new(diagnostic(
            logical_path,
            BsedSyntaxErrorKind::ParsedSourceMismatch,
            0,
            bytes.len(),
            "Bsed parse-at-offset requires normalized BOM-free, NUL-free LF source",
        )));
    }
    Ok(())
}

fn validate_diagnostic_budget(
    logical_path: &str,
    start: usize,
    budget: BsedParseBudget,
) -> Result<(), Box<BsedSyntaxDiagnostic>> {
    if budget.diagnostic_depth == 0 {
        return Err(Box::new(resource_diagnostic(
            logical_path,
            BsedSyntaxErrorKind::UnexpectedToken,
            start,
            start,
            0,
            1,
            "Bsed syntax diagnostics require one diagnostic-depth item",
        )));
    }
    Ok(())
}

fn followed_end(source: &str, start: usize, follow: FollowRule<'_>) -> Result<usize, &'static str> {
    if matches!(follow, FollowRule::Fixed(BsedOuterFollow::EndOfInput)) {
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
                    return Err("Bsed source has an unmatched delimiter");
                }
            }
            '}' => {
                if stack.last() == Some(&'{') {
                    stack.pop();
                } else if stack.is_empty()
                    && matches!(follow, FollowRule::Fixed(BsedOuterFollow::ClosingBrace))
                {
                    return Ok(cursor);
                } else {
                    return Err("Bsed source has an unmatched closing brace");
                }
            }
            ';' if stack.is_empty()
                && matches!(
                    follow,
                    FollowRule::Fixed(BsedOuterFollow::LineTerminator)
                        | FollowRule::DeclarationPrefixes(_)
                ) =>
            {
                return Ok(cursor);
            }
            '\n' if stack.is_empty()
                && matches!(follow, FollowRule::Fixed(BsedOuterFollow::LineTerminator)) =>
            {
                return Ok(cursor);
            }
            '\n' if stack.is_empty() => {
                if let FollowRule::DeclarationPrefixes(prefixes) = follow
                    && next_line_has_prefix(source, cursor + 1, prefixes)
                {
                    return Ok(cursor);
                }
            }
            _ => {}
        }
        cursor += character.len_utf8();
    }
    match follow {
        FollowRule::Fixed(BsedOuterFollow::ClosingBrace) => {
            Err("Bsed source did not reach the required outer brace")
        }
        FollowRule::Fixed(BsedOuterFollow::LineTerminator | BsedOuterFollow::EndOfInput)
        | FollowRule::DeclarationPrefixes(_) => Ok(source.len()),
    }
}

fn next_line_has_prefix(source: &str, mut cursor: usize, prefixes: &[&str]) -> bool {
    while cursor < source.len() {
        let end = source[cursor..]
            .find('\n')
            .map_or(source.len(), |relative| cursor + relative);
        let line = source[cursor..end].trim();
        if !line.is_empty() && !line.starts_with("//") {
            return prefixes.iter().any(|prefix| line.starts_with(prefix));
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
    budget: BsedParseBudget,
) -> Result<BsedCharge, Box<BsedSyntaxDiagnostic>> {
    if items > budget.items {
        return Err(Box::new(resource_diagnostic(
            path,
            BsedSyntaxErrorKind::Items,
            start,
            end,
            budget.items,
            items,
            "Bsed syntax exceeds the configured item budget",
        )));
    }
    let maximum_syntax_depth = budget.current_syntax_depth.saturating_add(nested_depth);
    if maximum_syntax_depth > budget.syntax_depth {
        return Err(Box::new(resource_diagnostic(
            path,
            BsedSyntaxErrorKind::SyntaxDepth,
            start,
            end,
            budget.syntax_depth,
            maximum_syntax_depth,
            "Bsed syntax exceeds the configured syntax-depth budget",
        )));
    }
    let source_len = u64::try_from(source_len).unwrap_or(u64::MAX);
    Ok(BsedCharge {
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
    charge: BsedCharge,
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
    budget: BsedParseBudget,
) -> BsedSyntaxDiagnostic {
    if let Some((configured, required)) = syntax_depth_requirement(&error) {
        return resource_diagnostic(
            path,
            BsedSyntaxErrorKind::SyntaxDepth,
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
        BsedSyntaxErrorKind::UnexpectedToken,
        start,
        start,
        &error.to_string(),
    )
}

fn expression_diagnostic(
    path: &str,
    start: usize,
    end: usize,
    error: BsedError,
    budget: BsedParseBudget,
) -> BsedSyntaxDiagnostic {
    if let BsedError::ResourceLimit {
        name: "syntax_depth",
        required,
        ..
    } = error
    {
        return resource_diagnostic(
            path,
            BsedSyntaxErrorKind::SyntaxDepth,
            start,
            end,
            budget.syntax_depth,
            budget.current_syntax_depth.saturating_add(required),
            "host expression exceeds the configured syntax-depth budget",
        );
    }
    diagnostic(
        path,
        BsedSyntaxErrorKind::UnexpectedToken,
        start,
        end,
        &error.to_string(),
    )
}

fn diagnostic(
    path: &str,
    kind: BsedSyntaxErrorKind,
    start: usize,
    end: usize,
    message: &str,
) -> BsedSyntaxDiagnostic {
    BsedSyntaxDiagnostic {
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
    kind: BsedSyntaxErrorKind,
    start: usize,
    end: usize,
    configured: u64,
    required: u64,
    message: &str,
) -> BsedSyntaxDiagnostic {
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

    pub(crate) fn validate_for_engine(&self, limits: BsedLimits) -> Result<(), BsedError> {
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
                return Err(BsedError::ResourceLimit {
                    name,
                    configured,
                    required,
                });
            }
        }
        if self.initial_depth > self.charge.maximum_syntax_depth {
            return Err(BsedError::Evaluation(
                "parsed Bsed source has an inconsistent initial depth".into(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn budget() -> BsedParseBudget {
        BsedParseBudget {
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
        let document = BsedSource::new(source, "module.host").unwrap();
        let parse = |start| {
            let parsed = document
                .parse_at_offset(
                    start,
                    BsedStartRule::Pattern,
                    BsedOuterFollow::LineTerminator,
                    budget(),
                )
                .unwrap();
            let standalone = BsedSyntaxSession
                .parse_at_offset(
                    source.as_bytes(),
                    "module.host",
                    Sha256Digest::of(source.as_bytes()),
                    start,
                    BsedStartRule::Pattern,
                    BsedOuterFollow::LineTerminator,
                    budget(),
                )
                .unwrap();
            assert_eq!(parsed, standalone);
            let ParsedBsed::Pattern(pattern) = parsed else {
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
                    BsedStartRule::Pattern,
                    BsedOuterFollow::LineTerminator,
                    budget(),
                )
                .unwrap_err()
                .kind,
            BsedSyntaxErrorKind::ParsedSourceMismatch,
        );
        assert_eq!(
            document
                .parse_at_offset(
                    source.len() + 1,
                    BsedStartRule::Pattern,
                    BsedOuterFollow::LineTerminator,
                    budget(),
                )
                .unwrap_err()
                .kind,
            BsedSyntaxErrorKind::ParsedSourceMismatch,
        );
        assert!(BsedSource::new("a\r\n", "module.host").is_err());
    }

    #[test]
    fn parse_at_offset_retains_absolute_end_and_identity() {
        let source = b"prefix <AA>;\n";
        let parsed = BsedSyntaxSession
            .parse_at_offset(
                source,
                "module.host",
                Sha256Digest::of(source),
                7,
                BsedStartRule::Pattern,
                BsedOuterFollow::LineTerminator,
                budget(),
            )
            .unwrap();
        let ParsedBsed::Pattern(parsed) = parsed else {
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
            let parsed = BsedSyntaxSession
                .parse_at_offset(
                    source,
                    "rule.bsed",
                    Sha256Digest::of(source),
                    0,
                    BsedStartRule::Rule,
                    BsedOuterFollow::EndOfInput,
                    budget())
                .unwrap();
            let ParsedBsed::Rule(parsed) = parsed else {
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
            BsedSyntaxSession
                .parse_at_offset(
                    source,
                    "pattern.bsed",
                    Sha256Digest::of(source),
                    0,
                    BsedStartRule::Pattern,
                    BsedOuterFollow::EndOfInput,
                    shallow
                )
                .unwrap_err()
                .kind,
            BsedSyntaxErrorKind::SyntaxDepth
        );
    }

    #[test]
    fn host_expression_depth_is_bounded_at_the_parser() {
        let mut exact = budget();
        exact.current_syntax_depth = 0;
        exact.syntax_depth = 2;
        let source = b"(1)";
        assert!(
            BsedSyntaxSession
                .parse_at_offset(
                    source,
                    "expression.bsed",
                    Sha256Digest::of(source),
                    0,
                    BsedStartRule::HostExpression,
                    BsedOuterFollow::EndOfInput,
                    exact
                )
                .is_ok()
        );
        let source = b"((1))";
        let error = BsedSyntaxSession
            .parse_at_offset(
                source,
                "expression.bsed",
                Sha256Digest::of(source),
                0,
                BsedStartRule::HostExpression,
                BsedOuterFollow::EndOfInput,
                exact,
            )
            .unwrap_err();
        assert_eq!(error.kind, BsedSyntaxErrorKind::SyntaxDepth);
        assert_eq!(error.configured, Some(2));
        assert_eq!(error.required, Some(3));
    }

    #[test]
    fn embedded_depth_is_not_reset_at_the_bsed_boundary() {
        let source = b"(<AA>)";
        let mut embedded = budget();
        embedded.current_syntax_depth = 1;
        embedded.syntax_depth = 2;
        let error = BsedSyntaxSession
            .parse_at_offset(
                source,
                "embedded.host",
                Sha256Digest::of(source),
                0,
                BsedStartRule::Pattern,
                BsedOuterFollow::EndOfInput,
                embedded,
            )
            .unwrap_err();
        assert_eq!(error.kind, BsedSyntaxErrorKind::SyntaxDepth);
        assert_eq!(error.configured, Some(2));
        assert_eq!(error.required, Some(3));
    }

    #[test]
    fn outer_follow_ignores_terminators_inside_bsed_comments() {
        let host_prefixes = ["@", "pattern ", "fn ", "record ", "import "];
        let source = b"pattern p = <AA> name//comment; { ignored }\n";
        let start = "pattern p = ".len();
        let ParsedBsed::Pattern(parsed) = BsedSyntaxSession
            .parse_at_offset_before_declarations(
                source,
                "embedded.host",
                Sha256Digest::of(source),
                start,
                BsedStartRule::Pattern,
                &host_prefixes,
                budget(),
            )
            .expect("comment belongs to the Bsed fragment")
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
    fn embedded_patterns_stop_before_host_declarations() {
        let host_prefixes = [
            "@",
            "session ",
            "probe ",
            "signature ",
            "handler ",
            "analysis ",
            "fn ",
        ];
        for declaration in [
            "session s(app: Process) {}",
            "probe p around Check { enter(e) { proceed } }",
            "signature Check = extern(c) fn() -> I32",
            "handler h(e: Event) -> Unit {}",
            "analysis a(image: Image) {}",
            "@attr(title: \"Observe\")\nsession s(app: Process) {}",
        ] {
            let source = format!("<AA>\n{declaration}\n");
            let ParsedBsed::Pattern(parsed) = BsedSyntaxSession
                .parse_at_offset_before_declarations(
                    source.as_bytes(),
                    "embedded.host",
                    Sha256Digest::of(source.as_bytes()),
                    0,
                    BsedStartRule::Pattern,
                    &host_prefixes,
                    budget(),
                )
                .unwrap()
            else {
                panic!("wrong parsed artifact");
            };
            assert_eq!(parsed.consumed_end(), 4, "{declaration}");

            let doc = BsedSource::new(&source, "embedded.host").unwrap();
            let via_doc = doc
                .parse_at_offset_before_declarations(
                    0,
                    BsedStartRule::Pattern,
                    &host_prefixes,
                    budget(),
                )
                .unwrap();
            assert_eq!(via_doc, ParsedBsed::Pattern(parsed));
        }
    }

    #[test]
    fn leading_trivia_does_not_change_committed_bsed_charge() {
        let plain = b"x";
        let trivia = b"\tx";
        let parse = |source: &[u8]| {
            let ParsedBsed::Pattern(parsed) = BsedSyntaxSession
                .parse_at_offset(
                    source,
                    "pattern.bsed",
                    Sha256Digest::of(source),
                    0,
                    BsedStartRule::Pattern,
                    BsedOuterFollow::EndOfInput,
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
