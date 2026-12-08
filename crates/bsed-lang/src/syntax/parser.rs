//! Parser.

use super::{
    Atom, BTreeSet, ByteAtom, ByteClass, ByteMatcher, ByteRange, Cursor, Deserialize, Emission,
    NamedArgument, Pattern, PatternReference, RelocationArchitecture, RelocationExpression,
    RelocationIntent, RelocationKind, RelocationStatement, RelocationTarget, Repetition,
    RewriteArm, Rule, RuleBody, Serialize, SourceRange, SyntaxError, Term, assembly_error,
    atom_min_width, encoding_name, format_expression, is_identifier, is_identifier_character,
    normalize_fragment, normalize_library, parse_scalar_kind, parse_string_encoding,
    syntax_depth_error, token_error, validate_capture_names, validate_capture_semantics,
    validate_delimiters, validate_emission_reference, validate_expression, validate_name,
    validate_pattern, validate_qualified_name,
};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PatternParameter {
    pub name: String,
    pub kind: PatternParameterType,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum PatternParameterType {
    Int,
    Bool,
    Bytes,
    Assembly(String),
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PatternDeclaration {
    pub name: String,
    pub parameters: Vec<PatternParameter>,
    pub pattern: Pattern,
    pub predicate: Option<String>,
    pub documentation: Option<String>,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ImportDeclaration {
    pub path: String,
    pub alias: String,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Default)]
pub struct Library {
    pub imports: Vec<ImportDeclaration>,
    pub patterns: Vec<PatternDeclaration>,
}

pub fn parse_rule(source: &str) -> Result<Rule, SyntaxError> {
    parse_rule_with_syntax_depth(source, 256)
}
pub(crate) fn parse_rule_with_syntax_depth(
    source: &str,
    syntax_depth: u64,
) -> Result<Rule, SyntaxError> {
    let source = normalize_fragment(source)?;
    let arrow = find_top_level(&source, "=>").ok_or(SyntaxError::MissingArrow)?;
    let (pattern_source, predicate) = split_where(source[..arrow].trim())?;
    let pattern =
        Parser::with_syntax_depth(pattern_source, syntax_depth).parse_pattern_complete()?;
    validate_pattern(&pattern, true)?;
    validate_capture_names(&pattern)?;
    let body_source = source[arrow + 2..].trim();
    let body = parse_rule_body(body_source)?;
    match &body {
        RuleBody::Emission { emission } => {
            validate_capture_semantics(&pattern, predicate.as_deref(), Some(emission))?;
        }
        RuleBody::Guarded { arms } => {
            let mut guards = BTreeSet::new();
            for arm in arms {
                if let Some(guard) = &arm.guard
                    && !guards.insert(guard.clone())
                {
                    return Err(token_error(
                        guard,
                        "guarded rewrite arms may not repeat an identical guard",
                    ));
                }
                validate_capture_semantics(&pattern, predicate.as_deref(), Some(&arm.emission))?;
            }
        }
        RuleBody::Relocation { .. } => {
            validate_capture_semantics(&pattern, predicate.as_deref(), None)?;
        }
    }
    Ok(Rule {
        terms: pattern.alternatives[0].clone(),
        pattern,
        predicate,
        body,
    })
}
pub(super) fn parse_rule_body(source: &str) -> Result<RuleBody, SyntaxError> {
    RuleBodyParser::new(source).parse()
}
/// Grammar-directed rule-body parser shared by ordinary, guarded, and
/// relocation emissions. It consumes the original cursor directly so no body
/// is rescanned or reparsed from a substring.
pub(super) struct RuleBodyParser<'a> {
    pub(super) cursor: Cursor<'a>,
}
impl<'a> RuleBodyParser<'a> {
    pub(super) fn new(source: &'a str) -> Self {
        Self {
            cursor: Cursor::new(source),
        }
    }

    pub(super) fn parse(mut self) -> Result<RuleBody, SyntaxError> {
        self.cursor.space();
        let body = if self.cursor.peek_is('{') && self.brace_starts_guarded_body() {
            self.guarded_body()?
        } else if self.cursor.peek_keyword("relocate") {
            self.relocation_body()?
        } else {
            RuleBody::Emission {
                emission: parse_emission_cursor(&mut self.cursor, EmissionFollow::EndOfInput)?,
            }
        };
        self.cursor.space();
        self.cursor.finish()?;
        Ok(body)
    }

    pub(super) fn brace_starts_guarded_body(&self) -> bool {
        let mut lookahead = self.cursor.clone();
        lookahead.take('{');
        lookahead.space();
        lookahead.peek_keyword("case")
    }

    pub(super) fn guarded_body(&mut self) -> Result<RuleBody, SyntaxError> {
        self.cursor.expect('{')?;
        let body_start = self.cursor.pos;
        let mut arms = Vec::new();
        let mut saw_else = false;
        loop {
            self.cursor.space();
            if self.cursor.take('}') {
                break;
            }
            if saw_else {
                return Err(token_error("else", "`case else` must be the final arm"));
            }
            let start = self.cursor.pos.saturating_sub(body_start);
            self.cursor.keyword("case")?;
            self.cursor.space();
            let guard = if self.cursor.peek_keyword("when") {
                self.cursor.keyword("when")?;
                self.cursor.space();
                if !self.cursor.peek_is('{') {
                    return Err(token_error(
                        self.cursor.rest(),
                        "`case when` requires a braced Bool guard",
                    ));
                }
                let expression = self.cursor.delimited('{', '}')?;
                validate_expression(&expression)?;
                Some(expression.trim().to_owned())
            } else if self.cursor.peek_keyword("else") {
                self.cursor.keyword("else")?;
                saw_else = true;
                None
            } else {
                return Err(token_error(
                    self.cursor.rest(),
                    "rewrite arm requires `when { ... }` or final `else`",
                ));
            };
            self.cursor.space();
            if !self.cursor.take_str("=>") {
                return Err(token_error(self.cursor.rest(), "rewrite arm requires `=>`"));
            }
            self.cursor.space();
            let emission = parse_emission_cursor(&mut self.cursor, EmissionFollow::GuardedArm)?;
            if emission.is_empty() {
                return Err(token_error("=>", "rewrite arm emission may not be empty"));
            }
            let end = self.cursor.pos.saturating_sub(body_start);
            arms.push(RewriteArm {
                guard,
                emission,
                span: SourceRange { start, end },
            });
        }
        if arms.len() < 2 {
            return Err(token_error(
                self.cursor.source,
                "a guarded rewrite requires at least two `case` arms",
            ));
        }
        Ok(RuleBody::Guarded { arms })
    }

    pub(super) fn relocation_body(&mut self) -> Result<RuleBody, SyntaxError> {
        self.cursor.keyword("relocate")?;
        self.cursor.space();
        let architecture_source = self.cursor.identifier()?;
        let architecture = match architecture_source {
            "x86_64" => RelocationArchitecture::X86_64,
            "arm64" => RelocationArchitecture::Arm64,
            other => {
                return Err(token_error(
                    other,
                    "relocation architecture must be x86_64 or arm64",
                ));
            }
        };
        self.cursor.space();
        self.cursor.expect('{')?;
        let mut statements = Vec::new();
        loop {
            self.cursor.space();
            if self.cursor.take('}') {
                break;
            }
            let statement = if self.cursor.peek_keyword("label") {
                self.cursor.keyword("label")?;
                self.cursor.space();
                RelocationStatement::Label {
                    name: self.cursor.identifier()?.to_owned(),
                }
            } else if self.cursor.peek_is('`') {
                RelocationStatement::Instruction {
                    text: self.cursor.assembly()?,
                }
            } else if self.cursor.peek_keyword("relocate") {
                self.relocation_item()?
            } else {
                return Err(token_error(
                    self.cursor.rest(),
                    "expected `label`, an assembly instruction, or `relocate`",
                ));
            };
            self.cursor.space();
            self.cursor.expect(';')?;
            statements.push(statement);
        }
        if statements.is_empty() {
            return Err(SyntaxError::Empty);
        }
        for statement in &statements {
            if let RelocationStatement::Relocation { kind, .. } = statement {
                let valid = matches!(
                    (architecture, kind),
                    (
                        RelocationArchitecture::X86_64,
                        RelocationKind::X86Rel8
                            | RelocationKind::X86Rel32
                            | RelocationKind::X86RipRel32
                            | RelocationKind::X86Abs32
                            | RelocationKind::X86Abs64
                            | RelocationKind::DataAbs32Le
                            | RelocationKind::DataAbs64Le
                            | RelocationKind::DataAbs32Be
                            | RelocationKind::DataAbs64Be
                    ) | (
                        RelocationArchitecture::Arm64,
                        RelocationKind::Arm64Rel19x4
                            | RelocationKind::Arm64Rel26x4
                            | RelocationKind::Arm64Page21
                            | RelocationKind::Arm64PageOffset12Add
                            | RelocationKind::Arm64PageOffset12Ldr64
                            | RelocationKind::MachoChainedPtr64
                            | RelocationKind::DataAbs32Le
                            | RelocationKind::DataAbs64Le
                            | RelocationKind::DataAbs32Be
                            | RelocationKind::DataAbs64Be
                    )
                );
                if !valid {
                    return Err(token_error(
                        architecture_source,
                        "relocation kind is incompatible with the selected architecture",
                    ));
                }
            }
        }
        Ok(RuleBody::Relocation {
            architecture,
            statements,
        })
    }

    pub(super) fn relocation_item(&mut self) -> Result<RelocationStatement, SyntaxError> {
        self.cursor.keyword("relocate")?;
        self.cursor.space();
        let kind_name = self.cursor.identifier()?;
        let kind = match kind_name {
            "rel8" => RelocationKind::X86Rel8,
            "rel32" => RelocationKind::X86Rel32,
            "riprel32" => RelocationKind::X86RipRel32,
            "abs32" => RelocationKind::X86Abs32,
            "abs64" => RelocationKind::X86Abs64,
            "data_abs32le" => RelocationKind::DataAbs32Le,
            "data_abs64le" => RelocationKind::DataAbs64Le,
            "data_abs32be" => RelocationKind::DataAbs32Be,
            "data_abs64be" => RelocationKind::DataAbs64Be,
            "rel19x4" => RelocationKind::Arm64Rel19x4,
            "rel26x4" => RelocationKind::Arm64Rel26x4,
            "page21" => RelocationKind::Arm64Page21,
            "pageoff12_add" => RelocationKind::Arm64PageOffset12Add,
            "pageoff12_ldr64" => RelocationKind::Arm64PageOffset12Ldr64,
            "chained_ptr64" => RelocationKind::MachoChainedPtr64,
            _ => {
                return Err(token_error(
                    kind_name,
                    "relocation kind must be rel8, rel32, riprel32, abs32, abs64, data_abs32le, data_abs64le, data_abs32be, data_abs64be, rel19x4, rel26x4, page21, pageoff12_add, pageoff12_ldr64, or chained_ptr64",
                ));
            }
        };
        self.cursor.space();
        let operand = self.cursor.identifier()?.to_owned();
        self.cursor.space();
        let template = self.cursor.assembly()?;
        let holes = crate::assembly::parse_template(&template, true)
            .map_err(|error| assembly_error(&template, None, &error))?;
        if holes.len() != 1 || holes[0].name != operand {
            return Err(token_error(
                &template,
                "relocation template must contain exactly one hole named by its operand",
            ));
        }
        self.cursor.space();
        let target = self.relocation_target()?;
        Ok(RelocationStatement::Relocation {
            template,
            operand,
            kind,
            target,
        })
    }

    pub(super) fn relocation_target(&mut self) -> Result<RelocationTarget, SyntaxError> {
        if self.cursor.peek_keyword("local") {
            self.cursor.keyword("local")?;
            self.cursor.space();
            self.cursor.expect('(')?;
            self.cursor.space();
            let label = self.cursor.identifier()?.to_owned();
            self.cursor.space();
            let addend = if self.cursor.take(',') {
                self.cursor.space();
                self.cursor.integer_i64()?
            } else {
                0
            };
            self.cursor.space();
            self.cursor.expect(')')?;
            Ok(RelocationTarget::Local { label, addend })
        } else if self.cursor.peek_keyword("symbol") {
            self.cursor.keyword("symbol")?;
            self.cursor.space();
            self.cursor.expect('(')?;
            self.cursor.space();
            let namespace = self.cursor.string()?;
            let intent = RelocationIntent::from_namespace(&namespace)
                .map_err(|error| token_error(self.cursor.rest(), &error.to_string()))?;
            self.cursor.space();
            self.cursor.expect(',')?;
            self.cursor.space();
            let symbol = self.cursor.string()?;
            self.cursor.space();
            let addend = if self.cursor.take(',') {
                self.cursor.space();
                self.cursor.integer_i64()?
            } else {
                0
            };
            self.cursor.space();
            self.cursor.expect(')')?;
            Ok(RelocationTarget::External {
                expression: RelocationExpression {
                    intent,
                    symbol,
                    addend,
                },
            })
        } else {
            Err(token_error(
                self.cursor.rest(),
                "relocation target must be `local(...)` or `symbol(...)`",
            ))
        }
    }
}

pub fn parse_pattern(source: &str) -> Result<(Pattern, Option<String>), SyntaxError> {
    parse_pattern_with_syntax_depth(source, 256)
}
pub(crate) fn parse_pattern_with_syntax_depth(
    source: &str,
    syntax_depth: u64,
) -> Result<(Pattern, Option<String>), SyntaxError> {
    let source = normalize_fragment(source)?;
    let (pattern_source, predicate) = split_where(&source)?;
    let pattern =
        Parser::with_syntax_depth(pattern_source, syntax_depth).parse_pattern_complete()?;
    validate_pattern(&pattern, true)?;
    validate_capture_names(&pattern)?;
    validate_capture_semantics(&pattern, predicate.as_deref(), None)?;
    Ok((pattern, predicate))
}

/// Parse a normalized Bsed library.  Import resolution belongs to the host,
/// but the complete declaration syntax and local uniqueness are checked here.
pub fn parse_library(source: &str) -> Result<Library, SyntaxError> {
    parse_library_with_syntax_depth(source, 256)
}
pub(crate) fn parse_library_with_syntax_depth(
    source: &str,
    syntax_depth: u64,
) -> Result<Library, SyntaxError> {
    let source = normalize_library(source)?;
    let declarations = split_declarations(&source)?;
    let mut library = Library::default();
    let mut names = BTreeSet::new();
    let mut docs = Vec::new();
    for declaration in declarations {
        let text = declaration.trim();
        if text.is_empty() {
            continue;
        }
        if text.starts_with("///") {
            docs.extend(text.lines().map(|line| {
                line.trim_start()
                    .strip_prefix("///")
                    .unwrap_or(line)
                    .strip_prefix(' ')
                    .unwrap_or_else(|| line.trim_start().strip_prefix("///").unwrap_or(line))
                    .to_owned()
            }));
            continue;
        }
        if let Some(rest) = text.strip_prefix("import") {
            if !docs.is_empty() {
                return Err(token_error(
                    text,
                    "documentation cannot attach to an import",
                ));
            }
            let mut cursor = Cursor::new(rest);
            cursor.space();
            let path = cursor.string()?;
            cursor.space();
            cursor.keyword("as")?;
            cursor.space();
            let alias = cursor.identifier()?.to_owned();
            cursor.space();
            cursor.finish()?;
            if path.is_empty() || path.contains('\0') || path.starts_with('/') {
                return Err(token_error(
                    &path,
                    "import path must be nonempty and relative",
                ));
            }
            validate_name(&alias, "import alias")?;
            if !names.insert(alias.clone()) {
                return Err(token_error(&alias, "duplicate declaration or import alias"));
            }
            library.imports.push(ImportDeclaration { path, alias });
            continue;
        }
        let rest = text
            .strip_prefix("pattern")
            .ok_or_else(|| token_error(text, "expected import or pattern declaration"))?;
        let equal = find_top_level(rest, "=")
            .filter(|index| !rest[*index..].starts_with("=="))
            .ok_or_else(|| token_error(text, "pattern declaration is missing `=`"))?;
        let header = rest[..equal].trim();
        let (name, parameters) = parse_pattern_header(header)?;
        if !names.insert(name.clone()) {
            return Err(token_error(&name, "duplicate declaration or import alias"));
        }
        let (pattern, predicate) =
            parse_pattern_with_syntax_depth(rest[equal + 1..].trim(), syntax_depth)?;
        library.patterns.push(PatternDeclaration {
            name,
            parameters,
            pattern,
            predicate,
            documentation: (!docs.is_empty()).then(|| std::mem::take(&mut docs).join("\n")),
        });
        docs.clear();
    }
    if !docs.is_empty() {
        return Err(token_error("///", "documentation has no following pattern"));
    }
    Ok(library)
}

/// Performs start-rule-specific parsing rather than merely checking balanced
/// delimiters.  The `conformance` rule remains the structural whole-source
/// admission used by host conformance adapters.
pub fn parse_fragment(source: &str, start_rule: &str) -> Result<(), SyntaxError> {
    match start_rule {
        "rule_source" | "bsed_rule" => parse_rule(source).map(drop),
        "pattern_source" | "bsed_pattern" | "bsed_alternation" | "bsed_sequence" => {
            parse_pattern(source).map(drop)
        }
        "bsed_match_block" => {
            let source = source.trim();
            let body = source
                .strip_prefix('{')
                .and_then(|text| text.strip_suffix('}'))
                .ok_or_else(|| token_error(source, "match block requires outer braces"))?;
            parse_pattern(body).map(drop)
        }
        "bsed_primary" | "bsed_term" => {
            let mut parser = Parser::new(source);
            let term = parser.parse_term()?;
            parser.cursor.space();
            parser.cursor.finish()?;
            validate_pattern(
                &Pattern {
                    alternatives: vec![vec![term]],
                },
                false,
            )
        }
        "byte_class" => parse_class(source).map(drop),
        "byte_fragment" => Parser::new(source).parse_fragment_only().map(drop),
        "bsed_emission" | "emission_atom" => parse_emission(source).map(drop),
        "expression" | "logical_or" | "logical_and" | "comparison" | "additive"
        | "multiplicative" | "unary" | "postfix" | "primary" => validate_expression(source),
        "bsed_library" => parse_library(source).map(drop),
        "conformance" => {
            normalize_fragment(source).and_then(|normalized| validate_delimiters(&normalized))
        }
        _ => Err(token_error(start_rule, "unknown parser start rule")),
    }
}

pub(super) struct Parser<'a> {
    pub(super) cursor: Cursor<'a>,
    pub(super) syntax_depth: u64,
    pub(super) maximum_syntax_depth: u64,
}
impl<'a> Parser<'a> {
    pub(super) fn new(source: &'a str) -> Self {
        Self::with_syntax_depth(source, 256)
    }

    pub(super) fn with_syntax_depth(source: &'a str, maximum_syntax_depth: u64) -> Self {
        Self {
            cursor: Cursor::new(source),
            syntax_depth: 0,
            maximum_syntax_depth,
        }
    }

    pub(super) fn nested<T>(
        &mut self,
        token: &'static str,
        parse: impl FnOnce(&mut Self) -> Result<T, SyntaxError>,
    ) -> Result<T, SyntaxError> {
        let required = self
            .syntax_depth
            .checked_add(1)
            .ok_or_else(|| syntax_depth_error(token, self.maximum_syntax_depth, u64::MAX))?;
        if required > self.maximum_syntax_depth {
            return Err(syntax_depth_error(
                token,
                self.maximum_syntax_depth,
                required,
            ));
        }
        self.syntax_depth = required;
        let result = parse(self);
        self.syntax_depth -= 1;
        result
    }

    pub(super) fn parse_pattern_complete(mut self) -> Result<Pattern, SyntaxError> {
        let pattern = self.parse_alternation(None)?;
        self.cursor.space();
        self.cursor.finish()?;
        Ok(pattern)
    }

    pub(super) fn parse_alternation(
        &mut self,
        closing: Option<char>,
    ) -> Result<Pattern, SyntaxError> {
        let mut alternatives = Vec::new();
        loop {
            self.cursor.space();
            let mut terms = Vec::new();
            while !self.cursor.eof()
                && !self.cursor.peek_is('|')
                && !closing.is_some_and(|end| self.cursor.peek_is(end))
            {
                terms.push(self.parse_term()?);
                self.cursor.space();
            }
            if terms.is_empty() {
                return Err(token_error("|", "alternation arm may not be empty"));
            }
            alternatives.push(terms);
            if self.cursor.take('|') {
                continue;
            }
            break;
        }
        Ok(Pattern { alternatives })
    }

    pub(super) fn parse_term(&mut self) -> Result<Term, SyntaxError> {
        self.cursor.space();
        let start = self.cursor.pos;
        let checkpoint = self.cursor.pos;
        let capture = if let Ok(identifier) = self.cursor.identifier() {
            let identifier = identifier.to_owned();
            self.cursor.space();
            if self.cursor.take_single_equals() {
                validate_name(&identifier, "capture")?;
                Some(identifier)
            } else {
                self.cursor.pos = checkpoint;
                None
            }
        } else {
            self.cursor.pos = checkpoint;
            None
        };
        self.cursor.space();
        let assertion = if self.cursor.take_str("?=") {
            Some(true)
        } else if self.cursor.take_str("?!") {
            Some(false)
        } else {
            None
        };
        self.cursor.space();
        let mut atom = if assertion.is_some() {
            self.nested("assertion", Self::parse_primary)?
        } else {
            self.parse_primary()?
        };
        if let Some(positive) = assertion {
            if matches!(atom, Atom::AnchorStart | Atom::AnchorEnd | Atom::Align(_)) {
                return Err(token_error(
                    "assertion",
                    "assertion requires a pattern primary",
                ));
            }
            let span = SourceRange {
                start,
                end: self.cursor.pos,
            };
            atom = Atom::Assertion {
                positive,
                pattern: Pattern {
                    alternatives: vec![vec![Term {
                        capture: None,
                        atom,
                        repetition: Repetition::Once,
                        span,
                    }]],
                },
            };
        }
        self.cursor.space();
        let repetition = if self.cursor.take('#') {
            self.parse_repetition()?
        } else {
            Repetition::Once
        };
        if !matches!(repetition, Repetition::Once) && atom_min_width(&atom) == Some(0) {
            return Err(token_error(
                "#",
                "a repeated primary must consume at least one byte",
            ));
        }
        if capture.is_some() && atom_min_width(&atom) == Some(0) {
            return Err(token_error("=", "a capture cannot bind a zero-width atom"));
        }
        Ok(Term {
            capture,
            atom,
            repetition,
            span: SourceRange {
                start,
                end: self.cursor.pos,
            },
        })
    }

    pub(super) fn parse_primary(&mut self) -> Result<Atom, SyntaxError> {
        if self.cursor.take_str("@0") {
            return Ok(Atom::AnchorStart);
        }
        if self.cursor.take_str("@$") {
            return Ok(Atom::AnchorEnd);
        }
        if self.cursor.take_str("@align") {
            self.cursor.space();
            self.cursor.expect('(')?;
            self.cursor.space();
            let value = self.cursor.integer_u64()?;
            self.cursor.space();
            self.cursor.expect(')')?;
            if value == 0 {
                return Err(token_error("@align(0)", "alignment must be positive"));
            }
            return Ok(Atom::Align(value));
        }
        if self.cursor.peek_is('<') {
            return self.nested("<", Self::parse_fragment_only);
        }
        if self.cursor.peek_is('[') {
            return self.nested("[", Self::parse_class_cursor).map(Atom::Class);
        }
        if self.cursor.take_str("??") {
            return Ok(Atom::Wildcard);
        }
        if self.cursor.peek_is('(') {
            self.cursor.take('(');
            let pattern = self.nested("(", |parser| parser.parse_alternation(Some(')')))?;
            self.cursor.expect(')')?;
            return Ok(Atom::Group(pattern));
        }
        if self.cursor.peek_is('{') {
            let expression = self.nested("{", |parser| parser.cursor.delimited('{', '}'))?;
            validate_expression(&expression)?;
            self.cursor.space();
            self.cursor.expect(':')?;
            let name = self.cursor.identifier()?;
            let kind = parse_scalar_kind(name)
                .ok_or_else(|| token_error(name, "invalid computed scalar kind"))?;
            return Ok(Atom::Computed {
                expression: expression.trim().into(),
                kind,
            });
        }
        if self.cursor.peek_is('`') {
            let text = self.cursor.assembly()?;
            crate::assembly::parse_template(&text, false)
                .map_err(|error| assembly_error(&text, None, &error))?;
            return Ok(Atom::Assembly {
                text,
                architecture: String::new(),
                program: None,
            });
        }
        if self.cursor.peek_is('"') {
            let value = self.cursor.string()?;
            self.cursor.space();
            self.cursor.expect(':')?;
            let encoding_name = self.cursor.identifier()?;
            let encoding = parse_string_encoding(encoding_name)
                .ok_or_else(|| token_error(encoding_name, "invalid string encoding"))?;
            encoding.encode(&value)?;
            return Ok(Atom::EncodedString { value, encoding });
        }
        let name = self.cursor.qualified_name()?;
        if let Some(kind) = parse_scalar_kind(&name) {
            return Ok(Atom::Scalar(kind));
        }
        validate_qualified_name(&name)?;
        self.cursor.space();
        let arguments = if self.cursor.take('(') {
            self.parse_arguments()?
        } else {
            Vec::new()
        };
        Ok(Atom::Named(PatternReference { name, arguments }))
    }

    pub(super) fn parse_fragment_only(&mut self) -> Result<Atom, SyntaxError> {
        self.cursor.expect('<')?;
        let mut items = Vec::new();
        loop {
            self.cursor.space();
            if self.cursor.take('>') {
                break;
            }
            if self.cursor.eof() {
                return Err(SyntaxError::Unbalanced('<'));
            }
            if self.cursor.peek_is('[') {
                items.push(ByteMatcher::Class(self.parse_class_cursor()?));
            } else if self.cursor.take_str("??") {
                items.push(ByteMatcher::Atom(ByteAtom { value: 0, mask: 0 }));
            } else if self.cursor.starts_with("0b") {
                items.push(ByteMatcher::Atom(self.cursor.bit_mask()?));
            } else {
                items.push(ByteMatcher::Atom(ByteAtom {
                    value: self.cursor.hex_byte()?,
                    mask: u8::MAX,
                }));
            }
        }
        if items.is_empty() {
            return Err(token_error("<>", "match byte fragment may not be empty"));
        }
        if items
            .iter()
            .all(|item| matches!(item, ByteMatcher::Atom(_)))
        {
            Ok(Atom::Bytes(
                items
                    .into_iter()
                    .map(|item| match item {
                        ByteMatcher::Atom(atom) => Ok(atom),
                        ByteMatcher::Class(_) => Err(token_error(
                            "<>",
                            "byte fragment classification changed during parsing",
                        )),
                    })
                    .collect::<Result<Vec<_>, SyntaxError>>()?,
            ))
        } else {
            Ok(Atom::Fragment(items))
        }
    }

    pub(super) fn parse_class_cursor(&mut self) -> Result<ByteClass, SyntaxError> {
        self.cursor.expect('[')?;
        self.cursor.space();
        let complemented = self.cursor.take('!');
        let mut ranges = Vec::new();
        loop {
            self.cursor.space();
            if self.cursor.take(']') {
                break;
            }
            if self.cursor.eof() {
                return Err(SyntaxError::Unbalanced('['));
            }
            let start = self.cursor.hex_byte()?;
            let end = if self.cursor.take_str("..") {
                self.cursor.hex_byte()?
            } else {
                start
            };
            if start > end {
                return Err(token_error("class", "class range is reversed"));
            }
            ranges.push(ByteRange { start, end });
        }
        if ranges.is_empty() {
            return Err(token_error("[]", "byte class may not be empty"));
        }
        Ok(ByteClass {
            complemented,
            ranges,
        })
    }

    pub(super) fn parse_repetition(&mut self) -> Result<Repetition, SyntaxError> {
        self.cursor.space();
        if self.cursor.peek_is('{') {
            let expression = self.nested("{", |parser| parser.cursor.delimited('{', '}'))?;
            validate_expression(&expression)?;
            let expression = expression.trim().to_owned();
            if let Some(name) = expression
                .strip_suffix(".value")
                .filter(|name| is_identifier(name))
            {
                return Ok(Repetition::CaptureValue(name.into()));
            }
            return Ok(Repetition::Expression(expression));
        }
        let minimum = self.cursor.integer_u64()?;
        if self.cursor.take_str("..") {
            let maximum = self.cursor.integer_u64()?;
            if minimum > maximum {
                return Err(token_error("#", "repetition minimum exceeds maximum"));
            }
            Ok(Repetition::Range { minimum, maximum })
        } else {
            Ok(Repetition::Fixed(minimum))
        }
    }

    pub(super) fn parse_arguments(&mut self) -> Result<Vec<NamedArgument>, SyntaxError> {
        let mut arguments = Vec::new();
        let mut names = BTreeSet::new();
        loop {
            self.cursor.space();
            if self.cursor.take(')') {
                break;
            }
            let name = self.cursor.identifier()?.to_owned();
            validate_name(&name, "argument")?;
            if !names.insert(name.clone()) {
                return Err(token_error(&name, "duplicate named argument"));
            }
            self.cursor.space();
            self.cursor.expect(':')?;
            let expression = self.nested("argument", |parser| {
                parser.cursor.expression_until(&[',', ')'])
            })?;
            validate_expression(&expression)?;
            arguments.push(NamedArgument {
                name,
                expression: expression.trim().into(),
            });
            self.cursor.space();
            if self.cursor.take(',') {
                continue;
            }
            self.cursor.expect(')')?;
            break;
        }
        Ok(arguments)
    }
}

#[derive(Clone, Copy)]
pub(super) enum EmissionFollow {
    EndOfInput,
    GuardedArm,
}
pub(super) fn parse_emission_cursor(
    cursor: &mut Cursor<'_>,
    follow: EmissionFollow,
) -> Result<Vec<Emission>, SyntaxError> {
    let mut output = Vec::new();
    while !cursor.eof() {
        cursor.space();
        if cursor.eof()
            || matches!(follow, EmissionFollow::GuardedArm)
                && (cursor.peek_is('}') || cursor.peek_keyword("case"))
        {
            break;
        }
        if cursor.peek_is('<') {
            cursor.take('<');
            let mut bytes = Vec::new();
            loop {
                cursor.space();
                if cursor.take('>') {
                    break;
                }
                bytes.push(cursor.hex_byte()?);
            }
            output.push(Emission::Bytes(bytes));
        } else if cursor.peek_is('"') {
            let value = cursor.string()?;
            cursor.space();
            cursor.expect(':')?;
            let name = cursor.identifier()?;
            let encoding = parse_string_encoding(name)
                .ok_or_else(|| token_error(name, "invalid string encoding"))?;
            encoding.encode(&value)?;
            output.push(Emission::EncodedString { value, encoding });
        } else if cursor.peek_is('`') {
            let text = cursor.assembly()?;
            crate::assembly::parse_template(&text, true)
                .map_err(|error| assembly_error(&text, None, &error))?;
            output.push(Emission::Assembly {
                text,
                architecture: String::new(),
                program: None,
            });
        } else if cursor.peek_is('{') {
            let expression = cursor.delimited('{', '}')?;
            validate_expression(&expression)?;
            cursor.space();
            cursor.expect(':')?;
            let name = cursor.identifier()?;
            let kind =
                parse_scalar_kind(name).ok_or_else(|| token_error(name, "invalid scalar kind"))?;
            output.push(Emission::Scalar {
                expression: expression.trim().into(),
                kind,
            });
        } else {
            let name = cursor.qualified_name()?;
            validate_emission_reference(&name)?;
            output.push(Emission::Capture(name));
        }
        cursor.space();
    }
    Ok(output)
}
pub(super) fn parse_emission(source: &str) -> Result<Vec<Emission>, SyntaxError> {
    let mut cursor = Cursor::new(source);
    let emission = parse_emission_cursor(&mut cursor, EmissionFollow::EndOfInput)?;
    cursor.space();
    cursor.finish()?;
    Ok(emission)
}

pub(super) fn parse_class(source: &str) -> Result<ByteClass, SyntaxError> {
    let mut parser = Parser::new(source);
    let class = parser.parse_class_cursor()?;
    parser.cursor.space();
    parser.cursor.finish()?;
    Ok(class)
}

pub(super) fn split_where(source: &str) -> Result<(&str, Option<String>), SyntaxError> {
    let Some(index) = find_top_level_keyword(source, "where") else {
        return Ok((source.trim(), None));
    };
    let rest = source[index + 5..].trim();
    if !rest.starts_with('{') || !rest.ends_with('}') {
        return Err(token_error(rest, "where predicate requires braces"));
    }
    let expression = rest[1..rest.len() - 1].trim();
    validate_expression(expression)?;
    // The retained predicate is canonical, not the authored spelling. The
    // formatter prints guards through `format_expression`, so keeping the raw
    // text here would make `format` then reparse project a different artifact
    // for any non-canonical spacing.
    Ok((source[..index].trim(), Some(format_expression(expression))))
}
pub(super) fn find_top_level(source: &str, needle: &str) -> Option<usize> {
    top_level_offsets(source).find(|offset| source[*offset..].starts_with(needle))
}
pub(super) fn find_top_level_keyword(source: &str, word: &str) -> Option<usize> {
    top_level_offsets(source).find(|offset| {
        source[*offset..].starts_with(word)
            && source[..*offset]
                .chars()
                .next_back()
                .is_none_or(|c| !is_identifier_character(c))
            && source[*offset + word.len()..]
                .chars()
                .next()
                .is_none_or(|c| !is_identifier_character(c))
    })
}
pub(super) fn top_level_offsets(source: &str) -> impl Iterator<Item = usize> + '_ {
    let mut stack = Vec::new();
    let mut quote = false;
    let mut escape = false;
    let mut assembly = false;
    source.char_indices().filter_map(move |(offset, ch)| {
        if assembly {
            if ch == '`' {
                assembly = false;
            }
            return None;
        }
        if quote {
            if escape {
                escape = false;
            } else if ch == '\\' {
                escape = true;
            } else if ch == '"' {
                quote = false;
            }
            return None;
        }
        if ch == '"' {
            quote = true;
            return None;
        }
        if ch == '`' {
            assembly = true;
            return None;
        }
        let top = stack.is_empty();
        if matches!(ch, '(' | '[' | '{') {
            stack.push(ch);
        } else if matches!(
            (stack.last(), ch),
            (Some('('), ')') | (Some('['), ']') | (Some('{'), '}')
        ) {
            stack.pop();
        }
        top.then_some(offset)
    })
}

pub(super) fn parse_pattern_header(
    header: &str,
) -> Result<(String, Vec<PatternParameter>), SyntaxError> {
    let mut cursor = Cursor::new(header);
    let name = cursor.identifier()?.to_owned();
    validate_name(&name, "pattern")?;
    cursor.space();
    let mut parameters = Vec::new();
    let mut names = BTreeSet::new();
    if cursor.take('(') {
        loop {
            cursor.space();
            if cursor.take(')') {
                break;
            }
            let param = cursor.identifier()?.to_owned();
            validate_name(&param, "parameter")?;
            if !names.insert(param.clone()) {
                return Err(token_error(&param, "duplicate parameter"));
            }
            cursor.space();
            cursor.expect(':')?;
            cursor.space();
            let kind_name = cursor.qualified_name()?;
            let kind = match kind_name {
                ref name if name == "Int" => PatternParameterType::Int,
                ref name if name == "Bool" => PatternParameterType::Bool,
                ref name if name == "Bytes" => PatternParameterType::Bytes,
                name => PatternParameterType::Assembly(name),
            };
            parameters.push(PatternParameter { name: param, kind });
            cursor.space();
            if cursor.take(',') {
                continue;
            }
            cursor.expect(')')?;
            break;
        }
    }
    cursor.space();
    cursor.finish()?;
    Ok((name, parameters))
}
pub(super) fn split_declarations(source: &str) -> Result<Vec<String>, SyntaxError> {
    let mut declarations = Vec::new();
    let mut current = String::new();
    let mut stack = Vec::new();
    let mut quote = false;
    let mut escape = false;
    let mut assembly = false;
    let mut line_comment = false;
    let mut chars = source.chars().peekable();
    while let Some(ch) = chars.next() {
        if line_comment {
            if ch == '\n' {
                line_comment = false;
                if stack.is_empty()
                    && !current.trim().is_empty()
                    && !current.trim_end().ends_with('=')
                {
                    declarations.push(std::mem::take(&mut current));
                } else {
                    current.push(ch);
                }
            } else {
                current.push(ch);
            }
            continue;
        }
        if assembly {
            current.push(ch);
            if ch == '`' {
                assembly = false;
            }
            continue;
        }
        if quote {
            current.push(ch);
            if escape {
                escape = false;
            } else if ch == '\\' {
                escape = true;
            } else if ch == '"' {
                quote = false;
            }
            continue;
        }
        if ch == '/' && chars.peek() == Some(&'/') {
            line_comment = true;
            current.push(ch);
            current.push(chars.next().unwrap());
            continue;
        }
        if ch == '"' {
            quote = true;
            current.push(ch);
        } else if ch == '`' {
            assembly = true;
            current.push(ch);
        } else if matches!(ch, '(' | '[' | '{')
            || (ch == '<' && !stack.iter().any(|open| matches!(open, '{' | '(')))
        {
            stack.push(ch);
            current.push(ch);
        } else if matches!(
            (stack.last(), ch),
            (Some('('), ')') | (Some('['), ']') | (Some('{'), '}') | (Some('<'), '>')
        ) {
            stack.pop();
            current.push(ch);
        } else if (ch == ';' || ch == '\n') && stack.is_empty() {
            if current.trim().is_empty() {
                if ch == ';' {
                    return Err(token_error(";", "terminator has no preceding declaration"));
                }
            } else if ch == '\n' && current.trim_end().ends_with('=') {
                current.push(ch);
            } else {
                declarations.push(std::mem::take(&mut current));
            }
        } else {
            current.push(ch);
        }
    }
    if !current.trim().is_empty() {
        declarations.push(current);
    }
    Ok(declarations)
}
