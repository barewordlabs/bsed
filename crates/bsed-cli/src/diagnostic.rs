//! Rich, rustc-style source diagnostics and contextual hints for CLI errors.
use std::{
    error::Error as StdError,
    fmt,
    io::{self, Write},
};

use bsed_lang::{
    BsedError, SourceText,
    syntax::{ErrorLocation, SyntaxError},
};

use crate::color::Palette;

/// Wraps a [`BsedError`] together with its original [`SourceText`] so the CLI
/// can render source snippets, underlined spans, and actionable hints.
#[derive(Debug)]
pub struct SourceDiagnostic {
    pub kind: &'static str,
    pub source: SourceText,
    pub error: BsedError,
}

impl SourceDiagnostic {
    pub fn new(kind: &'static str, source: SourceText, error: BsedError) -> Self {
        Self {
            kind,
            source,
            error,
        }
    }

    #[cfg(test)]
    pub fn render(&self, p: Palette, out: &mut dyn Write) -> io::Result<()> {
        self.render_with_context(&[], p, out)
    }

    pub fn render_with_context(
        &self,
        outer_context: &[String],
        p: Palette,
        out: &mut dyn Write,
    ) -> io::Result<()> {
        let asm_analysis = if let BsedError::Syntax(SyntaxError::Assembly(detail)) = &self.error {
            let class_names: Vec<&str> =
                detail.classes.iter().map(|(c, _, _)| c.as_str()).collect();
            Some(crate::asm_diag::analyze_assembly_error_with_classes(
                &detail.atom,
                &detail.message,
                detail.architecture.as_deref(),
                &class_names,
            ))
        } else {
            None
        };
        let error_summary =
            if let (Some(analysis), BsedError::Syntax(SyntaxError::Assembly(detail))) =
                (&asm_analysis, &self.error)
            {
                if detail.architecture.is_some() {
                    format!(
                        "invalid assembly `{}`: {}",
                        detail.atom, analysis.clean_summary
                    )
                } else {
                    self.error.to_string()
                }
            } else {
                self.error.to_string()
            };
        let base = format!(
            "compile {} {}: {error_summary}",
            self.kind,
            self.source.path().display(),
        );
        let headline = if outer_context.is_empty() {
            base
        } else {
            format!("{}: {base}", outer_context.join(": "))
        };
        writeln!(
            out,
            "{}error{}: {}{}{}",
            p.bold_red(),
            p.reset(),
            p.bold(),
            headline,
            p.reset()
        )?;

        let text = self.source.text().unwrap_or_default();
        let path = self.source.path().display();

        if !text.is_empty() {
            let span = locate_span(text, &self.error, asm_analysis.as_ref());
            let (line_no, col_start, col_end, line_text) = line_window(text, span.start, span.end);
            let gutter_width = line_no.to_string().len().max(2);

            writeln!(
                out,
                "{:>width$}{}-->{} {path}:{line_no}:{col_start}",
                "",
                p.cyan(),
                p.reset(),
                width = gutter_width
            )?;
            writeln!(
                out,
                "{:>width$} {}|{}",
                "",
                p.cyan(),
                p.reset(),
                width = gutter_width
            )?;
            writeln!(
                out,
                "{}{line_no:>width$}{} {}|{} {line_text}",
                p.cyan(),
                p.reset(),
                p.cyan(),
                p.reset(),
                width = gutter_width
            )?;

            let pad = " ".repeat(col_start.saturating_sub(1));
            let caret_len = col_end.saturating_sub(col_start).max(1);
            let carets = "^".repeat(caret_len);
            if let Some(label) = span.label {
                writeln!(
                    out,
                    "{:>width$} {}|{} {pad}{}{carets} {label}{}",
                    "",
                    p.cyan(),
                    p.reset(),
                    p.bold_red(),
                    p.reset(),
                    width = gutter_width
                )?;
            } else {
                writeln!(
                    out,
                    "{:>width$} {}|{} {pad}{}{carets}{}",
                    "",
                    p.cyan(),
                    p.reset(),
                    p.bold_red(),
                    p.reset(),
                    width = gutter_width
                )?;
            }
            writeln!(
                out,
                "{:>width$} {}|{}",
                "",
                p.cyan(),
                p.reset(),
                width = gutter_width
            )?;
        }

        // Extra structured detail for assembly errors (smart analysis + operand classes).
        if let (Some(analysis), BsedError::Syntax(SyntaxError::Assembly(detail))) =
            (&asm_analysis, &self.error)
        {
            if let Some(arch) = &detail.architecture {
                write_note(out, p, &format!("architecture: {arch}"))?;
            }
            for note in &analysis.notes {
                write_note(out, p, note)?;
            }
            if detail.classes.is_empty()
                && let (Some(expected), Some(actual)) = (&detail.expected, &detail.actual)
                && !expected.contains("the classes are ")
                && !analysis.notes.iter().any(|n| n.contains(actual.as_str()))
            {
                write_note(out, p, &format!("expected {expected}, found `{actual}`"))?;
            }
            if !detail.classes.is_empty() {
                let shown: Vec<String> = detail
                    .classes
                    .iter()
                    .take(10)
                    .map(|(class, kind, _)| format!("{class} ({kind})"))
                    .collect();
                let suffix = if detail.classes.len() > 10 {
                    format!(", ... (+{} more)", detail.classes.len() - 10)
                } else {
                    String::new()
                };
                write_note(
                    out,
                    p,
                    &format!("valid operand classes: {}{suffix}", shown.join(", ")),
                )?;
            }
            for help in &analysis.helps {
                write_help(out, p, help)?;
            }
            if detail.architecture.is_none() && !detail.message.contains("remove `:") {
                write_help(
                    out,
                    p,
                    "specify a target architecture with `--arch ARCH` (run `bsed asm --list` to see all targets)",
                )?;
            }
        } else {
            for hint in contextual_hints(self.kind, text, &self.error) {
                write_help(out, p, &hint)?;
            }
        }

        Ok(())
    }
}

impl fmt::Display for SourceDiagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "compile {} {}: {}",
            self.kind,
            self.source.path().display(),
            self.error
        )
    }
}

impl StdError for SourceDiagnostic {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        Some(&self.error)
    }
}

/// Top-level CLI error renderer. Renders structured [`SourceDiagnostic`] errors
/// with snippets and hints, and styles multi-line `hint:`/`note:` lines on ordinary errors.
pub fn render_error(error: &anyhow::Error, p: Palette, out: &mut dyn Write) -> io::Result<()> {
    let mut outer_context = Vec::new();
    for cause in error.chain() {
        if let Some(diag) = cause.downcast_ref::<SourceDiagnostic>() {
            return diag.render_with_context(&outer_context, p, out);
        }
        if let Some(diag) = cause.downcast_ref::<crate::asm_diag::AssemblyDiagnostic>() {
            return diag.render_with_context(&outer_context, p, out);
        }
        outer_context.push(cause.to_string());
    }

    let rendered = format!("{error:#}");
    let mut lines = rendered.lines();
    if let Some(first) = lines.next() {
        writeln!(out, "{}bsed:{} {first}", p.bold_red(), p.reset())?;
    }
    for line in lines {
        let trimmed = line.trim_start();
        if let Some(help) = trimmed.strip_prefix("hint: ") {
            write_help(out, p, help)?;
        } else if let Some(note) = trimmed.strip_prefix("note: ") {
            write_note(out, p, note)?;
        } else {
            writeln!(out, "{line}")?;
        }
    }
    Ok(())
}

pub(crate) fn write_help(out: &mut dyn Write, p: Palette, text: &str) -> io::Result<()> {
    writeln!(
        out,
        "  {}= {}help{}: {text}",
        p.cyan(),
        p.bold_green(),
        p.reset()
    )
}

pub(crate) fn write_note(out: &mut dyn Write, p: Palette, text: &str) -> io::Result<()> {
    writeln!(out, "  {}= {}note{}: {text}", p.cyan(), p.bold(), p.reset())
}

struct LocatedSpan {
    start: usize,
    end: usize,
    label: Option<String>,
}

fn locate_span(
    text: &str,
    error: &BsedError,
    asm_analysis: Option<&crate::asm_diag::AsmErrorAnalysis>,
) -> LocatedSpan {
    match error {
        BsedError::Syntax(SyntaxError::Assembly(detail)) => {
            if let Some(analysis) = asm_analysis {
                let atom_start = detail
                    .location
                    .as_ref()
                    .and_then(|loc| {
                        let s = loc.start.byte.min(text.len());
                        let rest = text.get(s..)?;
                        if rest.starts_with('`') && rest[1..].starts_with(&detail.atom) {
                            Some(s + 1)
                        } else if rest.starts_with(&detail.atom) {
                            Some(s)
                        } else {
                            None
                        }
                    })
                    .or_else(|| find_uncommented(text, &detail.atom));
                if let Some(base) = atom_start {
                    let start = (base + analysis.token_start).min(text.len());
                    let end = (base + analysis.token_end).clamp(start, text.len());
                    return LocatedSpan {
                        start,
                        end,
                        label: Some(analysis.caret_label.clone()),
                    };
                }
            }
            if let Some(loc) = &detail.location {
                return span_from_location(
                    text,
                    loc,
                    detail.architecture.as_ref().map(|a| format!("in `{a}`")),
                );
            }
            if let Some(pos) = find_uncommented(text, &detail.atom) {
                return LocatedSpan {
                    start: pos,
                    end: pos + detail.atom.len(),
                    label: Some(detail.message.clone()),
                };
            }
            full_first_line(text, Some(detail.message.clone()))
        }
        BsedError::Relocation {
            error: reloc,
            location: Some(loc),
        } => span_from_location(text, loc, Some(reloc.to_string())),
        BsedError::Syntax(SyntaxError::Token { token, message }) => {
            if let Some(ch) = parse_unbalanced_delimiter_message(message) {
                return locate_unbalanced_span(text, ch);
            }
            if message.contains("missing `=>`") {
                return full_first_line(text, Some("expected `pattern => replacement`".to_owned()));
            }
            if let Some((start, end)) = find_token_span(text, token) {
                return LocatedSpan {
                    start,
                    end,
                    label: Some(message.clone()),
                };
            }
            full_first_line(text, Some(message.clone()))
        }
        BsedError::Syntax(SyntaxError::Unbalanced(ch)) => locate_unbalanced_span(text, *ch),
        BsedError::Syntax(SyntaxError::MissingArrow) => {
            full_first_line(text, Some("expected `pattern => replacement`".to_owned()))
        }
        BsedError::Syntax(SyntaxError::Empty) => LocatedSpan {
            start: 0,
            end: 0,
            label: Some("source is empty".to_owned()),
        },
        BsedError::UnknownPattern(name) => {
            if let Some((start, end)) = find_token_span(text, name) {
                return LocatedSpan {
                    start,
                    end,
                    label: Some(format!("not a built-in type or declared pattern `{name}`")),
                };
            }
            full_first_line(text, Some(format!("unknown pattern `{name}`")))
        }
        BsedError::UnknownCapture(name) => {
            if let Some((start, end)) = find_token_span(text, name) {
                return LocatedSpan {
                    start,
                    end,
                    label: Some(format!("no capture or --bind named `{name}` in scope")),
                };
            }
            full_first_line(text, Some(format!("unavailable capture `{name}`")))
        }
        BsedError::SourceExpression(msg) | BsedError::Evaluation(msg) => {
            if let Some(open) = text.find('{') {
                let end = text[open..]
                    .find('}')
                    .map_or(text.len(), |rel| open + rel + 1);
                return LocatedSpan {
                    start: open,
                    end,
                    label: Some(msg.clone()),
                };
            }
            full_first_line(text, Some(msg.clone()))
        }
        _ => full_first_line(text, None),
    }
}

fn parse_unbalanced_delimiter_message(message: &str) -> Option<char> {
    let rest = message.strip_prefix("unbalanced delimiter `")?;
    let mut chars = rest.chars();
    let ch = chars.next()?;
    (chars.as_str() == "`").then_some(ch)
}

fn locate_unbalanced_span(text: &str, ch: char) -> LocatedSpan {
    if let Some(pos) = find_unbalanced_delimiter(text, ch) {
        let label = match ch {
            '<' => "unclosed `<` — add a matching `>`".to_owned(),
            '(' => "unclosed `(` — add a matching `)`".to_owned(),
            '[' => "unclosed `[` — add a matching `]`".to_owned(),
            '{' => "unclosed `{` — add a matching `}`".to_owned(),
            '"' => "unclosed string literal `\"`".to_owned(),
            '`' => "unclosed assembly backtick `` ` ``".to_owned(),
            other => format!("unmatched `{other}`"),
        };
        return LocatedSpan {
            start: pos,
            end: (pos + ch.len_utf8()).min(text.len()),
            label: Some(label),
        };
    }
    full_first_line(text, Some(format!("unbalanced `{ch}`")))
}

fn find_uncommented(text: &str, needle: &str) -> Option<usize> {
    if needle.is_empty() {
        return None;
    }
    let mut offset = 0usize;
    for line in text.split_inclusive('\n') {
        let code = line.split_once("//").map_or(line, |(c, _)| c);
        if let Some(rel) = code.find(needle) {
            return Some(offset + rel);
        }
        offset += line.len();
    }
    text.find(needle)
}

fn span_from_location(text: &str, loc: &ErrorLocation, label: Option<String>) -> LocatedSpan {
    let start = loc.start.byte.min(text.len());
    let end = loc.end.byte.clamp(start, text.len());
    LocatedSpan { start, end, label }
}

fn full_first_line(text: &str, label: Option<String>) -> LocatedSpan {
    let mut start = 0;
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim();
        if !trimmed.is_empty() && !trimmed.starts_with("//") {
            let lead = line.len() - line.trim_start().len();
            let line_start = start + lead;
            let line_end = line_start + trimmed.len();
            return LocatedSpan {
                start: line_start,
                end: line_end,
                label,
            };
        }
        start += line.len();
    }
    LocatedSpan {
        start: 0,
        end: text.len(),
        label,
    }
}

fn find_token_span(text: &str, token: &str) -> Option<(usize, usize)> {
    if token.is_empty() || token == "<source>" {
        return None;
    }
    let is_word = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let token_is_word = token.bytes().all(is_word);
    let bytes = text.as_bytes();
    let mut in_string = false;
    let mut escape = false;
    let mut in_comment = false;
    let mut i = 0;
    let mut fallback = None;
    while i < bytes.len() {
        let b = bytes[i];
        if in_comment {
            if b == b'\n' {
                in_comment = false;
            }
            i += 1;
            continue;
        }
        if in_string {
            if escape {
                escape = false;
            } else if b == b'\\' {
                escape = true;
            } else if b == b'"' {
                in_string = false;
            }
            i += 1;
            continue;
        }
        if b == b'/' && bytes.get(i + 1) == Some(&b'/') {
            in_comment = true;
            i += 2;
            continue;
        }
        if b == b'"' && !token.starts_with('"') {
            in_string = true;
            i += 1;
            continue;
        }
        if text[i..].starts_with(token) {
            let end = i + token.len();
            if token_is_word {
                let left_ok = i == 0 || !is_word(bytes[i - 1]);
                let right_ok = end == bytes.len() || !is_word(bytes[end]);
                if left_ok && right_ok {
                    return Some((i, end));
                }
                fallback.get_or_insert((i, end));
            } else {
                return Some((i, end));
            }
        }
        i += 1;
    }
    fallback.or_else(|| text.find(token).map(|start| (start, start + token.len())))
}

fn find_unbalanced_delimiter(text: &str, target: char) -> Option<usize> {
    let bytes = text.as_bytes();
    let (open, close) = match target {
        '<' | '>' => ('<', '>'),
        '(' | ')' => ('(', ')'),
        '[' | ']' => ('[', ']'),
        '{' | '}' => ('{', '}'),
        '"' => {
            let mut in_str = false;
            let mut escape = false;
            let mut in_comment = false;
            let mut last_open = None;
            let mut chars = text.char_indices().peekable();
            while let Some((idx, ch)) = chars.next() {
                if in_comment {
                    if ch == '\n' {
                        in_comment = false;
                    }
                    continue;
                }
                if !in_str && ch == '/' && bytes.get(idx + 1) == Some(&b'/') {
                    in_comment = true;
                    chars.next();
                    continue;
                }
                if escape {
                    escape = false;
                    continue;
                }
                if ch == '\\' && in_str {
                    escape = true;
                    continue;
                }
                if ch == '"' {
                    if in_str {
                        in_str = false;
                        last_open = None;
                    } else {
                        in_str = true;
                        last_open = Some(idx);
                    }
                }
            }
            return last_open;
        }
        '`' => {
            let mut open_idx = None;
            let mut in_str = false;
            let mut escape = false;
            let mut in_comment = false;
            let mut chars = text.char_indices().peekable();
            while let Some((idx, ch)) = chars.next() {
                if in_comment {
                    if ch == '\n' {
                        in_comment = false;
                    }
                    continue;
                }
                if in_str {
                    if escape {
                        escape = false;
                    } else if ch == '\\' {
                        escape = true;
                    } else if ch == '"' {
                        in_str = false;
                    }
                    continue;
                }
                if open_idx.is_none() && ch == '/' && bytes.get(idx + 1) == Some(&b'/') {
                    in_comment = true;
                    chars.next();
                    continue;
                }
                if open_idx.is_none() && ch == '"' {
                    in_str = true;
                    continue;
                }
                if ch == '`' {
                    open_idx = if open_idx.is_some() { None } else { Some(idx) };
                }
            }
            return open_idx;
        }
        _ => return text.find(target),
    };

    let mut stack = Vec::new();
    let mut in_string = false;
    let mut escape = false;
    let mut in_backtick = false;
    let mut in_comment = false;
    let mut chars = text.char_indices().peekable();
    while let Some((idx, ch)) = chars.next() {
        if in_comment {
            if ch == '\n' {
                in_comment = false;
            }
            continue;
        }
        if in_string {
            if escape {
                escape = false;
            } else if ch == '\\' {
                escape = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        if in_backtick {
            if ch == '`' {
                in_backtick = false;
            }
            continue;
        }
        if ch == '/' && bytes.get(idx + 1) == Some(&b'/') {
            in_comment = true;
            chars.next();
            continue;
        }
        if ch == '"' {
            in_string = true;
            continue;
        }
        if ch == '`' {
            in_backtick = true;
            continue;
        }
        if ch == open {
            stack.push(idx);
        } else if ch == close && stack.pop().is_none() && target == close {
            return Some(idx);
        }
    }
    stack.last().copied().or_else(|| text.rfind(target))
}

pub(crate) fn line_window(text: &str, start: usize, end: usize) -> (usize, usize, usize, String) {
    let clamped_start = clamp_char_boundary(text, start);
    let clamped_end = clamp_char_boundary(text, end.max(clamped_start));
    let prefix = &text[..clamped_start];
    let line_no = prefix.bytes().filter(|&b| b == b'\n').count() + 1;
    let line_start = prefix.rfind('\n').map_or(0, |i| i + 1);
    let line_end = text[line_start..]
        .find('\n')
        .map_or(text.len(), |rel| line_start + rel);
    let raw_line = &text[line_start..line_end];

    let span_end_on_line = clamped_end.min(line_end);
    let col_start = display_width(&text[line_start..clamped_start]) + 1;
    let col_end = display_width(&text[line_start..span_end_on_line]) + 1;
    let display_line = raw_line.replace('\t', " ");
    (line_no, col_start, col_end.max(col_start + 1), display_line)
}

/// Terminal column width of `s` (handles ASCII, zero-width combining marks,
/// CJK/Fullwidth glyphs, and emoji so carets align beneath wide Unicode text).
fn display_width(s: &str) -> usize {
    s.chars().map(char_display_width).sum()
}

fn char_display_width(ch: char) -> usize {
    let c = ch as u32;
    if ch == '\t' {
        return 1;
    }
    if c < 0x20 || (0x7f..0xa0).contains(&c) {
        return 0;
    }
    // Zero-width combining marks, variation selectors, and joiners.
    if matches!(
        c,
        0x0300..=0x036f
            | 0x1ab0..=0x1aff
            | 0x1dc0..=0x1dff
            | 0x200b..=0x200f
            | 0x202a..=0x202e
            | 0x2060..=0x206f
            | 0x20d0..=0x20ff
            | 0xfe00..=0xfe0f
            | 0xfe20..=0xfe2f
            | 0xe0100..=0xe01ef
    ) {
        return 0;
    }
    // East Asian Wide / Fullwidth and SMP emoji blocks.
    if matches!(
        c,
        0x1100..=0x115f
            | 0x2329..=0x232a
            | 0x2e80..=0x303e
            | 0x3040..=0xa4cf
            | 0xac00..=0xd7a3
            | 0xf900..=0xfaff
            | 0xfe10..=0xfe19
            | 0xfe30..=0xfe6f
            | 0xff00..=0xff60
            | 0xffe0..=0xffe6
            | 0x1f300..=0x1faff
            | 0x20000..=0x3fffd
    ) {
        return 2;
    }
    1
}

fn clamp_char_boundary(text: &str, mut idx: usize) -> usize {
    idx = idx.min(text.len());
    while idx > 0 && !text.is_char_boundary(idx) {
        idx -= 1;
    }
    idx
}

fn contextual_hints(kind: &str, text: &str, error: &BsedError) -> Vec<String> {
    let mut hints = Vec::new();
    match error {
        BsedError::Syntax(SyntaxError::MissingArrow) => {
            add_missing_arrow_hints(kind, &mut hints);
        }
        BsedError::Syntax(SyntaxError::Unbalanced(ch)) => {
            add_unbalanced_hint(*ch, &mut hints);
        }
        BsedError::Syntax(SyntaxError::Token { token, message }) => {
            if let Some(ch) = parse_unbalanced_delimiter_message(message) {
                add_unbalanced_hint(ch, &mut hints);
            } else if message.contains("missing `=>`") {
                add_missing_arrow_hints(kind, &mut hints);
            } else {
                add_token_hints(token, message, text, &mut hints);
            }
        }
        BsedError::UnknownPattern(name) => {
            if let Some(scalar_hint) = endianless_scalar_hint(name) {
                hints.push(scalar_hint);
            } else if let Some(hint) = bare_hex_rule_hint(text) {
                hints.push(hint);
            } else if kind == "pattern" {
                hints.push(format!(
                    "to search literal text, pass `-F` (`bsed -F '{text}'`) or quote with an encoding (`\"{name}\":ascii` / `\"{name}\":utf8`)"
                ));
                hints.push(
                    "to declare a named pattern inline, pass `-D 'pattern name = <...>'`"
                        .to_owned(),
                );
            }
        }
        BsedError::UnknownCapture(name) => {
            hints.push(format!(
                "capture `{name}` in the pattern first (e.g. `{name}=u16le` or `{name}=<...>`) or pass `--bind {name}:Int=...`"
            ));
        }
        BsedError::Syntax(SyntaxError::Assembly(detail)) => {
            if detail.architecture.is_none() {
                hints.push(
                    "specify a target architecture with `--arch ARCH` (e.g. `--arch x86_64`, `--arch arm64`, `--arch riscv64`)"
                        .to_owned(),
                );
            }
            hints.push(
                "run `bsed cheatsheet asm` for assembly syntax and register-capture examples"
                    .to_owned(),
            );
        }
        _ => {}
    }
    hints
}

fn add_missing_arrow_hints(kind: &str, hints: &mut Vec<String>) {
    hints.push("rewrite rules use `pattern => replacement`, e.g. `<00 01> => <00 02>`".to_owned());
    if kind == "rule" {
        hints.push(
            "to validate a search pattern instead of a rewrite rule, pass `--kind pattern`"
                .to_owned(),
        );
    }
}

fn add_unbalanced_hint(ch: char, hints: &mut Vec<String>) {
    match ch {
        '<' | '>' => hints.push(
            "hex byte patterns are enclosed in angle brackets, e.g. `<50 4b 03 04>`".to_owned(),
        ),
        '{' | '}' => hints.push(
            "predicates and computed emissions use `{ ... }`, e.g. `where { n.value > 0 }` or `{n.value + 1}:u8`"
                .to_owned(),
        ),
        '`' => hints.push(
            "assembly atoms inside structural patterns are wrapped in backticks, e.g. `` `add x1, x1, #1` `` (or use `--asm` for bare instructions)"
                .to_owned(),
        ),
        '"' => hints.push(
            "string literals require a closing quote and encoding suffix, e.g. `\"RC\":ascii` or `\"hello\":utf8`"
                .to_owned(),
        ),
        _ => {}
    }
}

fn add_token_hints(token: &str, message: &str, text: &str, hints: &mut Vec<String>) {
    let lower_msg = message.to_ascii_lowercase();
    if let Some(scalar_hint) = endianless_scalar_hint(token) {
        hints.push(scalar_hint);
        return;
    }
    if let Some(hint) = bare_hex_rule_hint(text) {
        hints.push(hint);
        return;
    }
    if token == "target" || text.trim_start().starts_with("target ") {
        hints.push(
            "select the assembly architecture via `--arch ARCH` on the CLI (e.g. `bsed run --asm --arch arm64 -e 'add x0, x1, #1 => nop'`)"
                .to_owned(),
        );
        return;
    }
    if lower_msg.contains("encoding") || text.contains('"') && token.contains(':') {
        hints.push(
            "supported string encodings: `:ascii`, `:asciiz`, `:utf8`, `:utf8z`, `:utf16le`, `:utf16be` (e.g. `\"RC\":ascii`)"
                .to_owned(),
        );
        return;
    }
    if text.contains('"') && !text.contains(':') && !text.contains("relocate ") {
        hints.push(
            "string literals in Bsed patterns need an encoding suffix (e.g. `\"RC\":ascii`, `\"hello\":utf8`), or pass `-F` for plain UTF-8 search"
                .to_owned(),
        );
        return;
    }
    if lower_msg.contains("hex") || lower_msg.contains("nibble") || lower_msg.contains("byte") {
        hints.push(
            "hex byte patterns use space-separated 2-digit bytes inside `<...>` (e.g. `<50 4b ?? 0b1010_????>`), or bare CLI shorthand for nibble wildcards (`'50 4b ?? a?'`)"
                .to_owned(),
        );
        return;
    }
    if lower_msg.contains("scalar") || lower_msg.contains("integer") {
        hints.push(
            "valid scalar types: `u8`, `i8`, `u16le`/`u16be`, `i16le`/`i16be`, `u32le`/`u32be`, `i32le`/`i32be`, `u64le`/`u64be`, `i64le`/`i64be`"
                .to_owned(),
        );
        return;
    }
    hints.push(
        "run `bsed cheatsheet patterns` for a quick reference of Bsed pattern syntax".to_owned(),
    );
}

fn format_bare_hex_side(side: &str) -> Option<String> {
    let mut bytes = Vec::new();
    for tok in side.split_ascii_whitespace() {
        if tok.is_empty()
            || !tok.len().is_multiple_of(2)
            || !tok.bytes().all(|b| b.is_ascii_hexdigit() || b == b'?')
        {
            return None;
        }
        for pair in tok.as_bytes().as_chunks::<2>().0 {
            bytes.push(std::str::from_utf8(pair).ok()?.to_owned());
        }
    }
    (!bytes.is_empty()).then(|| bytes.join(" "))
}

fn bare_hex_rule_hint(text: &str) -> Option<String> {
    let (lhs, rhs) = text.split_once("=>")?;
    let lhs_fmt = format_bare_hex_side(lhs.trim())?;
    let rhs_fmt = format_bare_hex_side(rhs.trim())?;
    Some(format!(
        "hex byte sequences in rules must be wrapped in `<...>`: try `<{lhs_fmt}> => <{rhs_fmt}>`"
    ))
}

fn endianless_scalar_hint(name: &str) -> Option<String> {
    match name {
        "u16" | "i16" | "u32" | "i32" | "u64" | "i64" => Some(format!(
            "multi-byte scalar `{name}` requires explicit endianness: use `{name}le` (little-endian) or `{name}be` (big-endian)"
        )),
        "int" | "uint" | "byte" | "u128" | "i128" => Some(
            "supported scalar types are `u8`, `i8`, `u16le`/`u16be`, `i16le`/`i16be`, `u32le`/`u32be`, `i32le`/`i32be`, `u64le`/`u64be`, `i64le`/`i64be`"
                .to_owned(),
        ),
        _ => None,
    }
}

/// Suggest the closest matching architecture name, or note if the requested target
/// is one of Bsed's opt-in extended ISAs (`bsed-all-isas` / `bsed-all`).
pub fn unknown_arch_hint(requested: &str, available: &[&str]) -> Option<String> {
    let lower = requested.trim().to_ascii_lowercase();
    if let Some(_feature) = opt_in_isa_feature(&lower)
        && bsed_lang::active_backend().is_none_or(|b| b.parse_architecture("z80").is_none())
    {
        return Some(format!(
            "note: `{requested}` is an opt-in ISA not bundled in the default `bsed` release binary\nhint: install all 25 ISAs from source with `cargo install --git https://github.com/barewordlabs/bsed bsed-all-isas` (provides `bsed-all`)"
        ));
    }

    let mut best: Option<(&str, usize)> = None;
    for &candidate in available {
        let dist = levenshtein(&lower, &candidate.to_ascii_lowercase());
        if dist <= 3 && best.is_none_or(|(_, best_dist)| dist < best_dist) {
            best = Some((candidate, dist));
        }
    }
    best.map(|(suggestion, _)| format!("hint: did you mean `--arch {suggestion}`?"))
}

fn opt_in_isa_feature(name: &str) -> Option<&'static str> {
    match name {
        "amdgpu" | "gcn" | "rdna" => Some("amdgpu"),
        "arc" | "arc32" | "arc32be" | "arcompact" => Some("arc"),
        "avr" => Some("avr"),
        "ebc" => Some("ebc"),
        "hexagon" | "q6" => Some("hexagon"),
        "loongarch" | "loongarch32" | "loongarch64" => Some("loongarch"),
        "mcs51" | "8051" | "i8051" => Some("mcs51"),
        "mos6502" | "6502" => Some("mos6502"),
        "msp430" => Some("msp430"),
        "pic" | "pic14" | "pic16" | "pic18" | "dspic" => Some("pic"),
        "sparc" | "sparc32" | "sparc64" | "sparcv9" => Some("sparc"),
        "systemz" | "s390" | "s390x" => Some("systemz"),
        "tricore" => Some("tricore"),
        "v850" | "rh850" => Some("v850"),
        "w65c816" | "65816" | "65c816" => Some("w65c816"),
        "xtensa" | "esp32" | "esp8266" => Some("xtensa"),
        "z80" | "gbz80" => Some("z80"),
        _ => None,
    }
}

pub(crate) fn levenshtein(a: &str, b: &str) -> usize {
    let b_chars: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b_chars.len()).collect();
    let mut curr = vec![0; b_chars.len() + 1];
    for (i, ca) in a.chars().enumerate() {
        curr[0] = i + 1;
        for (j, &cb) in b_chars.iter().enumerate() {
            let cost = usize::from(ca != cb);
            curr[j + 1] = (prev[j + 1] + 1).min(curr[j] + 1).min(prev[j] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[b_chars.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_pinpoint_snippet_and_endianness_hint() {
        let source = SourceText::new("<command-line>", b"tag=<52 43> n=u16".to_vec()).unwrap();
        let diag = SourceDiagnostic::new(
            "pattern",
            source,
            BsedError::UnknownPattern("u16".to_owned()),
        );
        let mut out = Vec::new();
        diag.render(Palette::disabled(), &mut out).unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("<command-line>:1:15"), "{text}");
        assert!(text.contains("^^^"), "{text}");
        assert!(text.contains("u16le") && text.contains("u16be"), "{text}");
    }

    #[test]
    fn locates_unclosed_angle_bracket() {
        let source = SourceText::new("<command-line>", b"tag=<52 43".to_vec()).unwrap();
        let diag = SourceDiagnostic::new(
            "pattern",
            source,
            BsedError::Syntax(SyntaxError::Unbalanced('<')),
        );
        let mut out = Vec::new();
        diag.render(Palette::disabled(), &mut out).unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("<command-line>:1:5"), "{text}");
        assert!(text.contains("unclosed `<`"), "{text}");
    }

    #[test]
    fn unknown_arch_suggests_typo_and_opt_in_isa() {
        let available = ["x86", "x86_64", "arm64", "riscv64"];
        let typo = unknown_arch_hint("arm65", &available).unwrap();
        assert!(typo.contains("--arch arm64"), "{typo}");

        let opt_in = unknown_arch_hint("hexagon", &available).unwrap();
        assert!(opt_in.contains("bsed-all-isas"), "{opt_in}");
    }

    #[test]
    fn line_window_aligns_carets_using_unicode_display_width() {
        let src = "\"🚀日本\":utf8 n=u16";
        let start = src.find("u16").unwrap();
        let (_, col_start, col_end, _) = line_window(src, start, start + 3);
        // `"` (1) + `🚀` (2) + `日` (2) + `本` (2) + `":utf8 n=` (9) = 16 display cols -> col 17.
        assert_eq!(col_start, 17);
        assert_eq!(col_end, 20);
    }
}
