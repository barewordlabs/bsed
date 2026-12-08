//! Capture analysis.

use super::{
    Atom, BTreeMap, BTreeSet, Deserialize, Emission, Pattern, ScalarKind, Serialize,
    StringEncoding, SyntaxError, Term, token_error,
};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Repetition {
    Once,
    Fixed(u64),
    Range {
        minimum: u64,
        maximum: u64,
    },
    Expression(String),
    /// Compatibility spelling for the common `#{capture.value}` form.
    CaptureValue(String),
}

pub(super) fn validate_pattern(pattern: &Pattern, top_level: bool) -> Result<(), SyntaxError> {
    if pattern.alternatives.is_empty() || pattern.alternatives.iter().any(Vec::is_empty) {
        return Err(SyntaxError::Empty);
    }
    for sequence in &pattern.alternatives {
        for term in sequence {
            match &term.atom {
                Atom::Group(group) | Atom::Assertion { pattern: group, .. } => {
                    validate_pattern(group, false)?;
                }
                _ => {}
            }
            if !matches!(term.repetition, Repetition::Once) && atom_min_width(&term.atom) == Some(0)
            {
                return Err(token_error(
                    "#",
                    "a repeated primary must consume at least one byte",
                ));
            }
        }
    }
    if top_level && pattern_min_width(pattern) == Some(0) {
        return Err(token_error(
            "pattern",
            "top-level pattern must consume on every success",
        ));
    }
    Ok(())
}
pub(super) fn pattern_min_width(pattern: &Pattern) -> Option<u64> {
    pattern
        .alternatives
        .iter()
        .map(|sequence| {
            sequence.iter().try_fold(0_u64, |sum, term| {
                let lower = match term.repetition {
                    Repetition::Once => 1,
                    Repetition::Fixed(n) => n,
                    Repetition::Range { minimum, .. } => minimum,
                    Repetition::Expression(_) | Repetition::CaptureValue(_) => 0,
                };
                if lower == 0 {
                    return Some(sum);
                }
                let atom = atom_min_width(&term.atom)?;
                sum.checked_add(atom.checked_mul(lower)?)
            })
        })
        .collect::<Option<Vec<_>>>()
        .map(|widths| widths.into_iter().min().unwrap_or(0))
}
pub(super) fn atom_min_width(atom: &Atom) -> Option<u64> {
    Some(match atom {
        Atom::Bytes(bytes) => bytes.len() as u64,
        Atom::Fragment(items) => items.len() as u64,
        Atom::Wildcard | Atom::Class(_) => 1,
        Atom::Scalar(kind) | Atom::Computed { kind, .. } => kind.width() as u64,
        Atom::EncodedString { value, encoding } => encoding.encode(value).ok()?.len() as u64,
        Atom::Assembly { program, .. } => program.as_ref()?.min_width() as u64,
        Atom::Group(pattern) => pattern_min_width(pattern)?,
        Atom::AnchorStart | Atom::AnchorEnd | Atom::Align(_) | Atom::Assertion { .. } => 0,
        Atom::Named(_) => return None,
    })
}

pub(super) fn validate_capture_names(pattern: &Pattern) -> Result<(), SyntaxError> {
    validate_capture_names_in_scope(pattern, &BTreeSet::new())
}

fn validate_capture_names_in_scope(
    pattern: &Pattern,
    inherited: &BTreeSet<String>,
) -> Result<(), SyntaxError> {
    for sequence in &pattern.alternatives {
        let mut names = inherited.clone();
        for term in sequence {
            if let Some(name) = &term.capture
                && !names.insert(name.clone())
            {
                return Err(token_error(name, "duplicate capture in lexical scope"));
            }
            if let Atom::Group(group) = &term.atom {
                validate_capture_names_in_scope(group, &names)?;
            }
            if term.capture.is_none()
                && let Atom::Assembly { text, .. } = &term.atom
            {
                // A repeated hole name constrains rather than rebinds, so it
                // is not a duplicate; a later term capture of that name is.
                for hole in crate::assembly::parse_template(text, false)
                    .map_err(|error| token_error(text, &error.to_string()))?
                {
                    names.insert(hole.name);
                }
            }
        }
    }
    Ok(())
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct CaptureShape {
    pub(super) scalar: bool,
    pub(super) repeated: bool,
    pub(super) fields: BTreeMap<String, CaptureShape>,
}
#[derive(Clone, Debug, Default)]
pub(super) struct CaptureAnalysis {
    pub(super) definite: BTreeMap<String, CaptureShape>,
    pub(super) possible: BTreeSet<String>,
}
pub(super) fn validate_capture_semantics(
    pattern: &Pattern,
    predicate: Option<&str>,
    emission: Option<&[Emission]>,
) -> Result<(), SyntaxError> {
    let analysis = analyze_capture_pattern(pattern, &CaptureAnalysis::default())?;
    if let Some(predicate) = predicate {
        validate_capture_expression(predicate, &analysis)?;
    }
    for item in emission.into_iter().flatten() {
        match item {
            Emission::Capture(path) => validate_capture_path(path, &analysis)?,
            Emission::Scalar { expression, .. } => {
                validate_capture_expression(expression, &analysis)?;
            }
            Emission::Bytes(_) | Emission::EncodedString { .. } | Emission::Assembly { .. } => {}
        }
    }
    Ok(())
}
pub(super) fn analyze_capture_pattern(
    pattern: &Pattern,
    inherited: &CaptureAnalysis,
) -> Result<CaptureAnalysis, SyntaxError> {
    let mut arms = pattern
        .alternatives
        .iter()
        .map(|sequence| analyze_capture_sequence(sequence, inherited))
        .collect::<Result<Vec<_>, _>>()?;
    let Some(mut combined) = arms.pop() else {
        return Ok(inherited.clone());
    };
    for arm in arms {
        combined.possible.extend(arm.possible);
        combined
            .definite
            .retain(|name, shape| arm.definite.get(name) == Some(shape));
    }
    Ok(combined)
}
pub(super) fn analyze_capture_sequence(
    sequence: &[Term],
    inherited: &CaptureAnalysis,
) -> Result<CaptureAnalysis, SyntaxError> {
    let mut visible = inherited.clone();
    for term in sequence {
        match &term.repetition {
            Repetition::CaptureValue(name) => {
                let Some(shape) = visible.definite.get(name) else {
                    return Err(token_error(
                        name,
                        "computed repetition requires an earlier definitely bound scalar capture",
                    ));
                };
                if !shape.scalar {
                    return Err(token_error(
                        name,
                        "computed repetition requires a scalar capture",
                    ));
                }
            }
            Repetition::Expression(expression) => {
                validate_capture_expression(expression, &visible)?;
            }
            Repetition::Once | Repetition::Fixed(_) | Repetition::Range { .. } => {}
        }

        let nested = match &term.atom {
            Atom::Group(group) => analyze_capture_pattern(group, &visible)?,
            Atom::Assertion { pattern, .. } => {
                analyze_capture_pattern(pattern, &visible)?;
                visible.clone()
            }
            Atom::Computed { expression, .. } => {
                validate_capture_expression(expression, &visible)?;
                visible.clone()
            }
            Atom::Named(reference) => {
                for argument in &reference.arguments {
                    validate_capture_expression(&argument.expression, &visible)?;
                }
                visible.clone()
            }
            Atom::Assembly { text, .. } => {
                let mut nested = visible.clone();
                for hole in crate::assembly::parse_template(text, false)
                    .map_err(|error| token_error(text, &error.to_string()))?
                {
                    // The first use of a name binds it; `${a.b}` refers to a
                    // qualified capture and binds nothing new here.
                    if hole.name.contains('.') || nested.definite.contains_key(&hole.name) {
                        continue;
                    }
                    let shape = CaptureShape {
                        scalar: true,
                        repeated: false,
                        fields: BTreeMap::new(),
                    };
                    nested.possible.insert(hole.name.clone());
                    nested.definite.insert(hole.name, shape);
                }
                nested
            }
            _ => visible.clone(),
        };
        let repeated = !matches!(term.repetition, Repetition::Once);
        if let Some(name) = &term.capture {
            let fields = if repeated {
                BTreeMap::new()
            } else {
                nested
                    .definite
                    .iter()
                    .filter(|(nested_name, _)| !visible.definite.contains_key(*nested_name))
                    .map(|(nested_name, shape)| (nested_name.clone(), shape.clone()))
                    .collect()
            };
            visible.possible.insert(name.clone());
            visible.definite.insert(
                name.clone(),
                CaptureShape {
                    scalar: !repeated
                        && matches!(term.atom, Atom::Scalar(_) | Atom::Computed { .. }),
                    repeated,
                    fields,
                },
            );
        } else if !repeated && !matches!(term.atom, Atom::Assertion { .. }) {
            visible.possible.extend(
                nested
                    .possible
                    .iter()
                    .filter(|name| !inherited.possible.contains(*name))
                    .cloned(),
            );
            for (name, shape) in nested.definite {
                if !inherited.definite.contains_key(&name) {
                    visible.definite.insert(name, shape);
                }
            }
        }
    }
    Ok(visible)
}

pub(super) fn validate_capture_expression(
    expression: &str,
    analysis: &CaptureAnalysis,
) -> Result<(), SyntaxError> {
    for path in expression_paths(expression) {
        validate_capture_path(&path, analysis)?;
    }
    Ok(())
}
pub(super) fn expression_paths(expression: &str) -> Vec<String> {
    let bytes = expression.as_bytes();
    let mut paths = Vec::new();
    let mut cursor = 0;
    while cursor < bytes.len() {
        match bytes[cursor] {
            b'"' => {
                cursor += 1;
                while cursor < bytes.len() {
                    if bytes[cursor] == b'\\' {
                        cursor = (cursor + 2).min(bytes.len());
                    } else if bytes[cursor] == b'"' {
                        cursor += 1;
                        break;
                    } else {
                        cursor += 1;
                    }
                }
            }
            b'<' => {
                // Skip byte literal `<AA BB>` without skipping `<` comparison operator.
                let mut probe = cursor + 1;
                while probe < bytes.len()
                    && (bytes[probe].is_ascii_hexdigit() || bytes[probe].is_ascii_whitespace())
                {
                    probe += 1;
                }
                if probe < bytes.len() && bytes[probe] == b'>' {
                    cursor = probe + 1;
                } else {
                    cursor += 1;
                }
            }
            b'.' => {
                // Target root member `.foo.bar` — skip leading `.` and member chain so
                // target properties are not mistaken for capture names.
                cursor += 1;
                while cursor < bytes.len()
                    && (bytes[cursor].is_ascii_alphanumeric()
                        || matches!(bytes[cursor], b'_' | b'.'))
                {
                    cursor += 1;
                }
            }
            b if b.is_ascii_alphabetic() || b == b'_' => {
                let start = cursor;
                cursor += 1;
                while cursor < bytes.len()
                    && (bytes[cursor].is_ascii_alphanumeric()
                        || matches!(bytes[cursor], b'_' | b'.'))
                {
                    cursor += 1;
                }
                let path = expression[start..cursor].trim_end_matches('.');
                // Skip named-argument labels (`label: expr`) and function calls (`foo(`)
                // when not a dotted capture path.
                let mut after = cursor;
                while after < bytes.len() && bytes[after].is_ascii_whitespace() {
                    after += 1;
                }
                let is_label =
                    bytes.get(after) == Some(&b':') && bytes.get(after + 1) != Some(&b':');
                if !path.is_empty() && (!is_label || path.contains('.')) {
                    paths.push(path.to_owned());
                }
            }
            _ => {
                cursor += 1;
            }
        }
    }
    paths
}
pub(super) fn validate_capture_path(
    path: &str,
    analysis: &CaptureAnalysis,
) -> Result<(), SyntaxError> {
    let parts = path.split('.').collect::<Vec<_>>();
    let Some(root) = parts.first().copied() else {
        return Ok(());
    };
    let Some(mut shape) = analysis.definite.get(root) else {
        if analysis.possible.contains(root) {
            return Err(token_error(
                root,
                "capture is not definitely bound on every arm",
            ));
        }
        // A non-capture root can be a declared pattern parameter.
        return Ok(());
    };
    for (index, member) in parts.iter().enumerate().skip(1) {
        let terminal = index + 1 == parts.len();
        if terminal {
            match *member {
                "value" if !shape.scalar => {
                    return Err(token_error(
                        path,
                        "value requires a statically scalar capture",
                    ));
                }
                "count" if !shape.repeated => {
                    return Err(token_error(path, "count requires a repeated capture"));
                }
                "bytes" | "len" | "count" | "value" | "pos" | "end" | "file" | "va" | "rva"
                | "end_file" | "end_va" | "end_rva" | "target" => return Ok(()),
                _ => {}
            }
        }
        let Some(nested) = shape.fields.get(*member) else {
            // Named-pattern fields are resolved once the library declaration is
            // available; the syntax parser deliberately does not invent them.
            return Ok(());
        };
        shape = nested;
    }
    Ok(())
}

/// Full lexical expression validation.  Runtime typing/evaluation is owned by
/// the engine because bindings and capture shapes are operation-specific.
pub fn validate_expression(source: &str) -> Result<(), SyntaxError> {
    let source = source.trim();
    if source.is_empty() {
        return Err(token_error(source, "expression may not be empty"));
    }
    crate::CompiledExpression::compile(source)
        .map(drop)
        .map_err(|error| token_error(source, &error.to_string()))
}

pub(super) fn parse_scalar_kind(name: &str) -> Option<ScalarKind> {
    Some(match name {
        "u8" => ScalarKind::U8,
        "i8" => ScalarKind::I8,
        "u16le" => ScalarKind::U16Le,
        "i16le" => ScalarKind::I16Le,
        "u16be" => ScalarKind::U16Be,
        "i16be" => ScalarKind::I16Be,
        "u32le" => ScalarKind::U32Le,
        "i32le" => ScalarKind::I32Le,
        "u32be" => ScalarKind::U32Be,
        "i32be" => ScalarKind::I32Be,
        "u64le" => ScalarKind::U64Le,
        "i64le" => ScalarKind::I64Le,
        "u64be" => ScalarKind::U64Be,
        "i64be" => ScalarKind::I64Be,
        _ => return None,
    })
}
pub(super) fn scalar_name(kind: ScalarKind) -> &'static str {
    match kind {
        ScalarKind::U8 => "u8",
        ScalarKind::I8 => "i8",
        ScalarKind::U16Le => "u16le",
        ScalarKind::I16Le => "i16le",
        ScalarKind::U16Be => "u16be",
        ScalarKind::I16Be => "i16be",
        ScalarKind::U32Le => "u32le",
        ScalarKind::I32Le => "i32le",
        ScalarKind::U32Be => "u32be",
        ScalarKind::I32Be => "i32be",
        ScalarKind::U64Le => "u64le",
        ScalarKind::I64Le => "i64le",
        ScalarKind::U64Be => "u64be",
        ScalarKind::I64Be => "i64be",
    }
}
pub(super) fn parse_string_encoding(name: &str) -> Option<StringEncoding> {
    Some(match name {
        "ascii" => StringEncoding::Ascii,
        "asciiz" => StringEncoding::AsciiZ,
        "utf8" => StringEncoding::Utf8,
        "utf8z" => StringEncoding::Utf8Z,
        "utf16le" => StringEncoding::Utf16Le,
        "utf16be" => StringEncoding::Utf16Be,
        _ => return None,
    })
}
pub(super) fn encoding_name(kind: StringEncoding) -> &'static str {
    match kind {
        StringEncoding::Ascii => "ascii",
        StringEncoding::AsciiZ => "asciiz",
        StringEncoding::Utf8 => "utf8",
        StringEncoding::Utf8Z => "utf8z",
        StringEncoding::Utf16Le => "utf16le",
        StringEncoding::Utf16Be => "utf16be",
    }
}

pub(super) const RESERVED_DECLARATION_NAMES: &[&str] = &[
    "import",
    "as",
    "pattern",
    "where",
    "in",
    "true",
    "false",
    "null",
    "transform",
    "patch",
    "live",
    "entry",
    "require",
    "matches",
    "allow",
    "analysis",
    "invalidation",
    "write",
    "expect",
    "bsed",
    "edit",
    "when",
    "verify",
    "test",
    "run",
    "ready",
    "changes",
    "output",
    "error",
    "Binary",
    "Image",
    "Process",
    "Bool",
    "Int",
    "String",
    "Path",
    "Bytes",
    "Arch",
    "Format",
    "Endian",
    "Region",
    "ImageView",
    "ModuleView",
    "List",
    "u8",
    "i8",
    "u16le",
    "i16le",
    "u16be",
    "i16be",
    "u32le",
    "i32le",
    "u32be",
    "i32be",
    "u64le",
    "i64le",
    "u64be",
    "i64be",
    "ascii",
    "asciiz",
    "utf8",
    "utf8z",
    "utf16le",
    "utf16be",
    "bytes",
    "len",
    "pos",
    "end",
    "file",
    "va",
    "rva",
    "end_file",
    "end_va",
    "end_rva",
    "self",
];
pub(super) fn validate_name(name: &str, role: &str) -> Result<(), SyntaxError> {
    if !is_identifier(name) {
        return Err(token_error(name, &format!("invalid {role} identifier")));
    }
    if RESERVED_DECLARATION_NAMES.contains(&name) {
        return Err(token_error(
            name,
            &format!("reserved name cannot be a {role}"),
        ));
    }
    Ok(())
}
pub(super) fn validate_qualified_name(name: &str) -> Result<(), SyntaxError> {
    for part in name.split('.') {
        validate_name(part, "pattern name")?;
    }
    Ok(())
}
pub(super) fn validate_emission_reference(name: &str) -> Result<(), SyntaxError> {
    let mut parts = name.split('.').peekable();
    let mut saw_capture = false;
    while let Some(part) = parts.next() {
        if parts.peek().is_none() && part == "bytes" && saw_capture {
            return Ok(());
        }
        validate_name(part, "capture name")?;
        saw_capture = true;
    }
    Ok(())
}
pub(super) fn is_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| c == '_' || c.is_ascii_alphabetic())
        && chars.all(is_identifier_character)
}
pub(super) fn is_identifier_character(ch: char) -> bool {
    ch == '_' || ch.is_ascii_alphanumeric()
}
