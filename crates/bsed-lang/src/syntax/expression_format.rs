//! Expression format.

use super::{
    Atom, ByteAtom, ByteClass, ByteMatcher, Emission, Parser, Pattern, PatternParameterType,
    RelocationArchitecture, RelocationKind, RelocationStatement, RelocationTarget, Repetition,
    Rule, RuleBody, SyntaxError, Term, encoding_name, parse_library_with_syntax_depth,
    parse_pattern_with_syntax_depth, parse_rule_body, parse_rule_with_syntax_depth, scalar_name,
    token_error,
};

/// Canonical spelling of one pattern term (`name=<85 C0>#2..8`, `"x":utf8`,
/// `{e}:u16le`, `payload=??#{length.value}`) given its source text.
///
/// Hosts that embed Bsed in a larger grammar lay out the fragments
/// themselves and use these entry points so every fragment is spelled by the
/// one Bsed printer. The text is only parsed, never validated against the
/// surrounding pattern.
pub fn format_term_source(source: &str) -> Result<String, SyntaxError> {
    let source = normalize_fragment(source)?;
    let pattern = Parser::with_syntax_depth(&source, 256).parse_pattern_complete()?;
    match pattern.alternatives.as_slice() {
        [terms] if terms.len() == 1 => Ok(format_term(&terms[0])),
        _ => Err(token_error(&source, "expected exactly one pattern term")),
    }
}

/// Canonical spelling of one emission atom (`<85 C0>`, `\"x\":utf8`, `{e}:u8`,
/// `` `asm` ``, or a capture reference).
pub fn format_emission_source(source: &str) -> Result<String, SyntaxError> {
    match parse_rule_body(source)? {
        RuleBody::Emission { emission } if emission.len() == 1 => Ok(format_emission(&emission[0])),
        _ => Err(token_error(source, "expected exactly one emission atom")),
    }
}

/// Canonical spelling of a predicate, guard, or computed expression.
#[must_use]
pub fn format_predicate_source(source: &str) -> String {
    format_expression(source)
}

/// Canonical spelling of one relocation-body statement, including its `;`.
pub fn format_relocation_statement_source(
    architecture: &str,
    source: &str,
) -> Result<String, SyntaxError> {
    let body = format!("relocate {architecture} {{\n{source}\n}}");
    match parse_rule_body(&body)? {
        RuleBody::Relocation { statements, .. } if statements.len() == 1 => {
            Ok(format_relocation_statement(&statements[0]))
        }
        _ => Err(token_error(
            source,
            "expected exactly one relocation statement",
        )),
    }
}

#[must_use]
pub fn format_rule(rule: &Rule) -> String {
    let mut output = format_pattern(&rule.pattern);
    if let Some(predicate) = &rule.predicate {
        output.push_str(" where { ");
        output.push_str(&format_expression(predicate));
        output.push_str(" }");
    }
    output.push_str(" =>");
    match &rule.body {
        RuleBody::Emission { emission } => {
            if !emission.is_empty() {
                output.push(' ');
                output.push_str(
                    &emission
                        .iter()
                        .map(format_emission)
                        .collect::<Vec<_>>()
                        .join(" "),
                );
            }
        }
        RuleBody::Guarded { arms } => {
            output.push_str(" {\n");
            for arm in arms {
                output.push_str("    case ");
                if let Some(guard) = &arm.guard {
                    output.push_str("when { ");
                    output.push_str(&format_expression(guard));
                    output.push_str(" }");
                } else {
                    output.push_str("else");
                }
                output.push_str(" => ");
                output.push_str(
                    &arm.emission
                        .iter()
                        .map(format_emission)
                        .collect::<Vec<_>>()
                        .join(" "),
                );
                output.push('\n');
            }
            output.push('}');
        }
        RuleBody::Relocation {
            architecture,
            statements,
        } => {
            let architecture = match architecture {
                RelocationArchitecture::X86_64 => "x86_64",
                RelocationArchitecture::Arm64 => "arm64",
            };
            output.push_str(" relocate ");
            output.push_str(architecture);
            output.push_str(" {\n");
            for statement in statements {
                output.push_str("    ");
                output.push_str(&format_relocation_statement(statement));
                output.push('\n');
            }
            output.push('}');
        }
    }
    output
}

pub(super) fn format_relocation_statement(statement: &RelocationStatement) -> String {
    match statement {
        RelocationStatement::Label { name } => format!("label {name};"),
        RelocationStatement::Instruction { text } => format!("`{text}`;"),
        RelocationStatement::Relocation {
            template,
            operand,
            kind,
            target,
        } => {
            let kind = match kind {
                RelocationKind::X86Rel8 => "rel8",
                RelocationKind::X86Rel32 => "rel32",
                RelocationKind::X86RipRel32 => "riprel32",
                RelocationKind::X86Abs32 => "abs32",
                RelocationKind::X86Abs64 => "abs64",
                RelocationKind::DataAbs32Le => "data_abs32le",
                RelocationKind::DataAbs64Le => "data_abs64le",
                RelocationKind::DataAbs32Be => "data_abs32be",
                RelocationKind::DataAbs64Be => "data_abs64be",
                RelocationKind::Arm64Rel19x4 => "rel19x4",
                RelocationKind::Arm64Rel26x4 => "rel26x4",
                RelocationKind::Arm64Page21 => "page21",
                RelocationKind::Arm64PageOffset12Add => "pageoff12_add",
                RelocationKind::Arm64PageOffset12Ldr64 => "pageoff12_ldr64",
                RelocationKind::MachoChainedPtr64 => "chained_ptr64",
            };
            let target = match target {
                RelocationTarget::Local { label, addend: 0 } => format!("local({label})"),
                RelocationTarget::Local { label, addend } => {
                    format!("local({label}, {addend})")
                }
                RelocationTarget::External { expression } if expression.addend == 0 => {
                    format!(
                        "symbol({:?}, {:?})",
                        expression.intent.namespace(),
                        expression.symbol
                    )
                }
                RelocationTarget::External { expression } => format!(
                    "symbol({:?}, {:?}, {})",
                    expression.intent.namespace(),
                    expression.symbol,
                    expression.addend
                ),
            };
            format!("relocate {kind} {operand} `{template}` {target};")
        }
    }
}

#[must_use]
pub fn format_pattern(pattern: &Pattern) -> String {
    pattern
        .alternatives
        .iter()
        .map(|sequence| {
            sequence
                .iter()
                .map(format_term)
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect::<Vec<_>>()
        .join(" | ")
}
/// Validates and formats a complete rule source without dropping comments.
pub fn format_rule_source(source: &str) -> Result<String, SyntaxError> {
    format_rule_source_with_syntax_depth(source, 256)
}
pub(crate) fn format_rule_source_with_syntax_depth(
    source: &str,
    syntax_depth: u64,
) -> Result<String, SyntaxError> {
    let normalized = normalize_line_endings(source)?;
    let rule = parse_rule_with_syntax_depth(&normalized, syntax_depth)?;
    let (leading, trailing) = split_ordinary_comments(&normalized, false);
    let mut output = String::new();
    prepend_ordinary_comments(&mut output, leading);
    output.push_str(&format_rule(&rule));
    append_ordinary_comments(&mut output, trailing);
    Ok(output)
}
/// Validates and formats a complete pattern source without dropping comments.
pub fn format_pattern_source(source: &str) -> Result<String, SyntaxError> {
    format_pattern_source_with_syntax_depth(source, 256)
}
pub(crate) fn format_pattern_source_with_syntax_depth(
    source: &str,
    syntax_depth: u64,
) -> Result<String, SyntaxError> {
    let normalized = normalize_line_endings(source)?;
    let (pattern, predicate) = parse_pattern_with_syntax_depth(&normalized, syntax_depth)?;
    let (leading, trailing) = split_ordinary_comments(&normalized, false);
    let mut output = String::new();
    prepend_ordinary_comments(&mut output, leading);
    output.push_str(&format_pattern(&pattern));
    if let Some(predicate) = predicate {
        output.push_str(" where { ");
        output.push_str(&format_expression(&predicate));
        output.push_str(" }");
    }
    append_ordinary_comments(&mut output, trailing);
    Ok(output)
}

/// Validates and formats a complete library source without dropping ordinary
/// or documentation comments.
pub fn format_library_source(source: &str) -> Result<String, SyntaxError> {
    format_library_source_with_syntax_depth(source, 256)
}
pub(crate) fn format_library_source_with_syntax_depth(
    source: &str,
    syntax_depth: u64,
) -> Result<String, SyntaxError> {
    let normalized = normalize_line_endings(source)?;
    let library = parse_library_with_syntax_depth(&normalized, syntax_depth)?;
    let (leading, trailing) = split_ordinary_comments(&normalized, true);
    let mut declarations = Vec::new();
    for import in &library.imports {
        declarations.push(format!("import {:?} as {}", import.path, import.alias));
    }
    for pattern in &library.patterns {
        let mut declaration = String::new();
        if let Some(documentation) = &pattern.documentation {
            for line in documentation.lines() {
                declaration.push_str("/// ");
                declaration.push_str(line);
                declaration.push('\n');
            }
        }
        declaration.push_str("pattern ");
        declaration.push_str(&pattern.name);
        if !pattern.parameters.is_empty() {
            declaration.push('(');
            declaration.push_str(
                &pattern
                    .parameters
                    .iter()
                    .map(|parameter| {
                        let kind = match &parameter.kind {
                            PatternParameterType::Int => "Int",
                            PatternParameterType::Bool => "Bool",
                            PatternParameterType::Bytes => "Bytes",
                            PatternParameterType::Assembly(name) => name.as_str(),
                        };
                        format!("{}: {kind}", parameter.name)
                    })
                    .collect::<Vec<_>>()
                    .join(", "),
            );
            declaration.push(')');
        }
        declaration.push_str(" =\n    ");
        declaration.push_str(&format_pattern(&pattern.pattern));
        if let Some(predicate) = &pattern.predicate {
            declaration.push_str(" where { ");
            declaration.push_str(&format_expression(predicate));
            declaration.push_str(" }");
        }
        declarations.push(declaration);
    }
    let mut output = String::new();
    prepend_ordinary_comments(&mut output, leading);
    output.push_str(&declarations.join("\n\n"));
    output.push('\n');
    append_ordinary_comments(&mut output, trailing);
    Ok(output)
}

pub(super) fn normalize_line_endings(source: &str) -> Result<String, SyntaxError> {
    if source.is_empty() {
        return Err(SyntaxError::Empty);
    }
    if source.starts_with('\u{feff}') {
        return Err(token_error("BOM", "byte-order marks are forbidden"));
    }
    if source.contains('\0') {
        return Err(token_error("NUL", "NUL is not valid source text"));
    }
    Ok(source.replace("\r\n", "\n").replace('\r', "\n"))
}
pub(super) fn split_ordinary_comments(
    source: &str,
    skip_doc_comments: bool,
) -> (Vec<String>, Vec<String>) {
    let mut leading = Vec::new();
    let mut trailing = Vec::new();
    let mut saw_code = false;
    for line in source.lines() {
        let offset = line_comment_offset(line);
        let code_part = offset.map_or(line, |o| &line[..o]).trim();
        let comment = offset.map(|o| line[o..].trim_end());
        if let Some(comment) = comment {
            if skip_doc_comments && code_part.is_empty() && comment.starts_with("///") {
                saw_code = true;
            } else if !saw_code && code_part.is_empty() {
                leading.push(comment.to_owned());
            } else if skip_doc_comments && comment.starts_with("///") {
                // Mid-line `///` in a library is an ordinary comment, not declaration docs;
                // emit as `// ...` when moved to a trailing line so reparsing stays idempotent.
                trailing.push(format!("// {}", &comment[2..]));
            } else {
                trailing.push(comment.to_owned());
            }
        }
        if !code_part.is_empty() {
            saw_code = true;
        }
    }
    (leading, trailing)
}
pub(super) fn prepend_ordinary_comments(output: &mut String, comments: Vec<String>) {
    for comment in comments {
        output.push_str(&comment);
        output.push('\n');
    }
}
pub(super) fn line_comment_offset(source: &str) -> Option<usize> {
    let mut chars = source.char_indices().peekable();
    let mut quoted = false;
    let mut escaped = false;
    let mut assembly = false;
    while let Some((offset, character)) = chars.next() {
        if assembly {
            if character == '`' {
                assembly = false;
            }
        } else if quoted {
            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == '"' {
                quoted = false;
            }
        } else if character == '"' {
            quoted = true;
        } else if character == '`' {
            assembly = true;
        } else if character == '/' && chars.peek().is_some_and(|(_, character)| *character == '/') {
            return Some(offset);
        }
    }
    None
}
pub(super) fn append_ordinary_comments(output: &mut String, comments: Vec<String>) {
    if comments.is_empty() {
        return;
    }
    if !output.ends_with('\n') {
        output.push('\n');
    }
    for comment in comments {
        output.push_str(&comment);
        output.push('\n');
    }
}
pub(super) fn normalize_fragment(source: &str) -> Result<String, SyntaxError> {
    if source.is_empty() {
        return Err(SyntaxError::Empty);
    }
    if source.starts_with('\u{feff}') {
        return Err(token_error("BOM", "byte-order marks are forbidden"));
    }
    if source.contains('\0') {
        return Err(token_error("NUL", "NUL is not valid source text"));
    }
    let normalized = source.replace("\r\n", "\n").replace('\r', "\n");
    let stripped = strip_comments(&normalized, false)?;
    if stripped.trim().is_empty() {
        return Err(SyntaxError::Empty);
    }
    validate_delimiters(&stripped)?;
    Ok(stripped)
}
pub(super) fn normalize_library(source: &str) -> Result<String, SyntaxError> {
    let normalized = normalize_line_endings(source)?;
    let stripped = strip_comments(&normalized, true)?;
    if stripped.trim().is_empty() {
        return Err(SyntaxError::Empty);
    }
    validate_delimiters(&stripped)?;
    Ok(stripped)
}

pub(super) fn strip_comments(
    source: &str,
    preserve_documentation: bool,
) -> Result<String, SyntaxError> {
    let mut output = String::with_capacity(source.len());
    let mut chars = source.char_indices().peekable();
    let mut quote = false;
    let mut escape = false;
    let mut assembly = false;
    while let Some((_, ch)) = chars.next() {
        if assembly {
            output.push(ch);
            if ch == '`' {
                assembly = false;
            }
            continue;
        }
        if quote {
            output.push(ch);
            if escape {
                escape = false;
            } else if ch == '\\' {
                escape = true;
            } else if ch == '"' {
                quote = false;
            } else if ch == '\n' {
                return Err(token_error("newline", "raw newline in string"));
            }
            continue;
        }
        if ch == '"' {
            quote = true;
            output.push(ch);
        } else if ch == '`' {
            assembly = true;
            output.push(ch);
        } else if ch == '/' && chars.peek().is_some_and(|(_, next)| *next == '/') {
            chars.next();
            if preserve_documentation
                && chars.peek().is_some_and(|(_, character)| *character == '/')
            {
                chars.next();
                output.push_str("///");
                for (_, rest) in chars.by_ref() {
                    output.push(rest);
                    if rest == '\n' {
                        break;
                    }
                }
            } else {
                for (_, rest) in chars.by_ref() {
                    if rest == '\n' {
                        output.push('\n');
                        break;
                    }
                }
            }
        } else {
            output.push(ch);
        }
    }
    if quote {
        return Err(SyntaxError::Unbalanced('"'));
    }
    if assembly {
        return Err(SyntaxError::Unbalanced('`'));
    }
    Ok(output)
}

pub(super) fn validate_delimiters(source: &str) -> Result<(), SyntaxError> {
    let mut stack = Vec::new();
    let mut quote = false;
    let mut escape = false;
    let mut assembly = false;
    for ch in source.chars() {
        if assembly {
            if ch == '`' {
                assembly = false;
            }
            continue;
        }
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
        } else if ch == '`' {
            assembly = true;
        } else if matches!(ch, '(' | '[' | '{') {
            stack.push(ch);
        } else if matches!(ch, ')' | ']' | '}') {
            let expected = match ch {
                ')' => '(',
                ']' => '[',
                '}' => '{',
                _ => return Err(SyntaxError::Unbalanced(ch)),
            };
            if stack.pop() != Some(expected) {
                return Err(SyntaxError::Unbalanced(ch));
            }
        }
    }
    if quote {
        return Err(SyntaxError::Unbalanced('"'));
    }
    if assembly {
        return Err(SyntaxError::Unbalanced('`'));
    }
    if let Some(ch) = stack.pop() {
        return Err(SyntaxError::Unbalanced(ch));
    }
    Ok(())
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum ExpressionTokenKind {
    Value,
    Open,
    Close,
    Comma,
    Colon,
    Binary,
    Unary,
}
pub(super) fn format_expression(source: &str) -> String {
    let mut tokens = Vec::<(String, ExpressionTokenKind)>::new();
    let mut position = 0;
    let mut expects_value = true;
    while position < source.len() {
        let Some(character) = source[position..].chars().next() else {
            break;
        };
        if character.is_whitespace() {
            position += character.len_utf8();
            continue;
        }
        if character == '"' {
            let start = position;
            position += 1;
            let mut escaped = false;
            while position < source.len() {
                let Some(character) = source[position..].chars().next() else {
                    break;
                };
                position += character.len_utf8();
                if escaped {
                    escaped = false;
                } else if character == '\\' {
                    escaped = true;
                } else if character == '"' {
                    break;
                }
            }
            tokens.push((
                source[start..position].to_owned(),
                ExpressionTokenKind::Value,
            ));
            expects_value = false;
            continue;
        }
        if character.is_ascii_digit() {
            if let Some(length) = crate::float_literal_prefix_len(&source[position..]) {
                tokens.push((
                    source[position..position + length].to_owned(),
                    ExpressionTokenKind::Value,
                ));
                position += length;
                expects_value = false;
                continue;
            }
            let start = position;
            position += 1;
            while position < source.len() {
                let character = source.as_bytes()[position];
                if character.is_ascii_alphanumeric() || character == b'_' {
                    position += 1;
                } else {
                    break;
                }
            }
            let raw = source[start..position].replace('_', "");
            let normalized = if let Some(hex) = raw.strip_prefix("0x") {
                let digits = hex.to_ascii_lowercase();
                let digits = digits.trim_start_matches('0');
                format!("0x{}", if digits.is_empty() { "0" } else { digits })
            } else {
                raw
            };
            tokens.push((normalized, ExpressionTokenKind::Value));
            expects_value = false;
            continue;
        }
        if character == '_' || character.is_ascii_alphabetic() {
            let start = position;
            position += character.len_utf8();
            while position < source.len() {
                let Some(character) = source[position..].chars().next() else {
                    break;
                };
                if character == '_' || character == '.' || character.is_ascii_alphanumeric() {
                    position += character.len_utf8();
                } else {
                    break;
                }
            }
            let value = &source[start..position];
            let kind = if value == "in" {
                expects_value = true;
                ExpressionTokenKind::Binary
            } else {
                expects_value = false;
                ExpressionTokenKind::Value
            };
            tokens.push((value.to_owned(), kind));
            continue;
        }
        let (value, kind) = match character {
            '(' | '[' | '{' => {
                position += 1;
                expects_value = true;
                (character.to_string(), ExpressionTokenKind::Open)
            }
            ')' | ']' | '}' => {
                position += 1;
                expects_value = false;
                (character.to_string(), ExpressionTokenKind::Close)
            }
            ',' => {
                position += 1;
                expects_value = true;
                (",".to_owned(), ExpressionTokenKind::Comma)
            }
            ':' => {
                position += 1;
                expects_value = true;
                (":".to_owned(), ExpressionTokenKind::Colon)
            }
            _ => {
                const OPERATORS: &[&str] = &[
                    "||", "&&", "==", "!=", "<=", ">=", "<<", ">>", "..<", "+", "-", "*", "/", "%",
                    "|", "^", "&", "<", ">", "!", "~",
                ];
                let operator = OPERATORS
                    .iter()
                    .find(|operator| source[position..].starts_with(**operator))
                    .copied()
                    .unwrap_or_else(|| &source[position..position + character.len_utf8()]);
                position += operator.len();
                let unary = expects_value && matches!(operator, "+" | "-" | "!" | "~");
                expects_value = true;
                (
                    operator.to_owned(),
                    if unary {
                        ExpressionTokenKind::Unary
                    } else {
                        ExpressionTokenKind::Binary
                    },
                )
            }
        };
        tokens.push((value, kind));
    }
    let mut output = String::new();
    let mut previous = None;
    for (value, kind) in tokens {
        let space = match (previous, kind) {
            (None, _) => false,
            (
                _,
                ExpressionTokenKind::Close
                | ExpressionTokenKind::Comma
                | ExpressionTokenKind::Colon,
            ) => false,
            (Some(ExpressionTokenKind::Open | ExpressionTokenKind::Unary), _) => false,
            (
                Some(
                    ExpressionTokenKind::Comma
                    | ExpressionTokenKind::Colon
                    | ExpressionTokenKind::Binary,
                ),
                _,
            ) => true,
            (_, ExpressionTokenKind::Binary) => true,
            (
                Some(ExpressionTokenKind::Value | ExpressionTokenKind::Close),
                ExpressionTokenKind::Open,
            ) => false,
            _ => true,
        };
        if space {
            output.push(' ');
        }
        output.push_str(&value);
        previous = Some(kind);
    }
    output
}

pub(crate) fn format_term(term: &Term) -> String {
    let mut output = term
        .capture
        .as_ref()
        .map_or_else(String::new, |name| format!("{name}="));
    output.push_str(&match &term.atom {
        Atom::Bytes(bytes) => format!("<{}>", format_byte_atoms(bytes)),
        Atom::Fragment(items) => format!(
            "<{}>",
            items
                .iter()
                .map(|item| match item {
                    ByteMatcher::Atom(atom) => format_byte_atom(*atom),
                    ByteMatcher::Class(class) => format_class(class),
                })
                .collect::<Vec<_>>()
                .join(" ")
        ),
        Atom::Wildcard => "??".into(),
        Atom::Class(class) => format_class(class),
        Atom::Scalar(kind) => scalar_name(*kind).into(),
        Atom::EncodedString { value, encoding } => {
            format!("\"{}\":{}", escape_string(value), encoding_name(*encoding))
        }
        Atom::Assembly { text, .. } => format!("`{text}`"),
        Atom::Computed { expression, kind } => {
            format!(
                "{{{}}}:{}",
                format_expression(expression),
                scalar_name(*kind)
            )
        }
        Atom::Named(reference) => {
            let mut value = reference.name.clone();
            if !reference.arguments.is_empty() {
                value.push('(');
                value.push_str(
                    &reference
                        .arguments
                        .iter()
                        .map(|arg| format!("{}: {}", arg.name, format_expression(&arg.expression)))
                        .collect::<Vec<_>>()
                        .join(", "),
                );
                value.push(')');
            }
            value
        }
        Atom::Group(pattern) => format!("({})", format_pattern(pattern)),
        Atom::AnchorStart => "@0".into(),
        Atom::AnchorEnd => "@$".into(),
        Atom::Align(value) => format!("@align({value})"),
        Atom::Assertion { positive, pattern } => format!(
            "?{}{}",
            if *positive { "=" } else { "!" },
            format_pattern(pattern)
        ),
    });
    match &term.repetition {
        Repetition::Once => {}
        Repetition::Fixed(n) => output.push_str(&format!("#{n}")),
        Repetition::Range { minimum, maximum } => {
            output.push_str(&format!("#{minimum}..{maximum}"));
        }
        Repetition::Expression(expr) => {
            output.push_str(&format!("#{{{}}}", format_expression(expr)));
        }
        Repetition::CaptureValue(name) => output.push_str(&format!("#{{{name}.value}}")),
    }
    output
}

pub(super) fn format_emission(emission: &Emission) -> String {
    match emission {
        Emission::Capture(name) => name.clone(),
        Emission::Bytes(bytes) => format!(
            "<{}>",
            bytes
                .iter()
                .map(|b| format!("{b:02X}"))
                .collect::<Vec<_>>()
                .join(" ")
        ),
        Emission::EncodedString { value, encoding } => {
            format!("\"{}\":{}", escape_string(value), encoding_name(*encoding))
        }
        Emission::Assembly { text, .. } => format!("`{text}`"),
        Emission::Scalar { expression, kind } => {
            format!(
                "{{{}}}:{}",
                format_expression(expression),
                scalar_name(*kind)
            )
        }
    }
}

pub(super) fn format_class(class: &ByteClass) -> String {
    format!(
        "[{}{}]",
        if class.complemented { "!" } else { "" },
        class
            .ranges
            .iter()
            .map(|r| if r.start == r.end {
                format!("{:02X}", r.start)
            } else {
                format!("{:02X}..{:02X}", r.start, r.end)
            })
            .collect::<Vec<_>>()
            .join(" ")
    )
}
pub(super) fn format_byte_atoms(bytes: &[ByteAtom]) -> String {
    bytes
        .iter()
        .map(|atom| format_byte_atom(*atom))
        .collect::<Vec<_>>()
        .join(" ")
}
pub(super) fn format_byte_atom(atom: ByteAtom) -> String {
    if atom.mask == u8::MAX {
        format!("{:02X}", atom.value)
    } else if atom.mask == 0 {
        "??".into()
    } else {
        let mut bits = String::from("0b");
        for shift in (0..8).rev() {
            let bit = 1 << shift;
            bits.push(if atom.mask & bit == 0 {
                '?'
            } else if atom.value & bit == 0 {
                '0'
            } else {
                '1'
            });
            if shift == 4 {
                bits.push('_');
            }
        }
        bits
    }
}

pub(super) fn escape_string(value: &str) -> String {
    value
        .chars()
        .map(|ch| match ch {
            '"' => "\\\"".into(),
            '\\' => "\\\\".into(),
            '\n' => "\\n".into(),
            '\r' => "\\r".into(),
            '\t' => "\\t".into(),
            '\0' => "\\0".into(),
            c if c.is_control() => format!("\\u{{{:X}}}", c as u32),
            c => c.to_string(),
        })
        .collect()
}
