//! The assembly dialect is a property of the query. Input metadata is a tie-breaker.
use anyhow::{Context, Result, bail, ensure};
use bsed_lang::{SourceText, assembly_architectures};

pub(crate) mod header;

fn select_index<T>(options: &[(&str, T)], hints: &[String]) -> Result<usize> {
    let resolved_hints: Vec<&str> = hints
        .iter()
        .map(|hint| {
            bsed_lang::active_backend()
                .and_then(|backend| backend.parse_architecture(hint))
                .map_or(hint.as_str(), |info| info.key)
        })
        .collect();
    let mut matching = options
        .iter()
        .enumerate()
        .filter(|(_, (arch, _))| resolved_hints.contains(arch));
    let any_matched = if let Some((index, (first, _))) = matching.next() {
        if matching.all(|(_, (arch, _))| dialect(arch) == dialect(first)) {
            return Ok(index);
        }
        true
    } else {
        false
    };
    if !any_matched && let Some(index) = default_x86_mode(options) {
        return Ok(index);
    }
    let possible = names(options);
    let identified = if hints.is_empty() {
        "no usable architecture header".to_owned()
    } else {
        hints.join(", ")
    };
    bail!(
        "ambiguous assembly ({possible}); input: {identified}. Select the instruction set with --arch ARCH\n\
         hint: pass `--arch ARCH` (run `bsed asm --list` to see all supported targets)"
    )
}

pub enum Programs<T> {
    One(T),
    Ambiguous(Vec<(&'static str, T)>),
}

impl<T> Programs<T> {
    /// Compile the query, trying container header hints first when `--arch` is omitted
    /// so recognized ELF/Mach-O/PE/Wasm inputs avoid probing all other ISA codecs.
    pub fn compile_with_hints(
        explicit: Option<&str>,
        syntax_only: bool,
        preferred_hints: &[String],
        keep_ambiguous: bool,
        equivalent_wasm: impl Fn(&T, &T) -> bool,
        mut compile: impl FnMut(&str) -> Result<T>,
    ) -> Result<Self> {
        let supported = assembly_architectures();
        if supported.is_empty() {
            bail!(
                "no assembly backend is registered in this build.\n\
                 hint: install prebuilt bsed (https://github.com/barewordlabs/bsed) or compile with the default `builtin-isa` feature"
            );
        }
        if let Some(arch) = explicit {
            if bsed_lang::active_backend().is_some_and(|b| b.parse_architecture(arch).is_none()) {
                let extra = crate::diagnostic::unknown_arch_hint(arch, supported)
                    .map(|hint| format!("\n{hint}"))
                    .unwrap_or_default();
                bail!(
                    "unsupported architecture `{arch}` (available: {}){extra}",
                    supported.join(", ")
                );
            }
            return Ok(Self::One(
                compile(arch).with_context(|| format!("compile assembly for {arch}"))?,
            ));
        }

        let mut tried = Vec::new();
        let mut diagnostics = Vec::new();
        if !syntax_only && !preferred_hints.is_empty() {
            let mut hint_variants = Vec::new();
            for hint in preferred_hints {
                let resolved = bsed_lang::active_backend()
                    .and_then(|backend| backend.parse_architecture(hint))
                    .map_or(hint.as_str(), |info| info.key);
                let Some(&arch) = supported.iter().find(|&&candidate| candidate == resolved) else {
                    continue;
                };
                if tried.contains(&arch) {
                    continue;
                }
                tried.push(arch);
                match compile(arch) {
                    Ok(value) => hint_variants.push((arch, value)),
                    Err(error) => diagnostics.push(format!("{arch}: {}", error.root_cause())),
                }
            }
            if let Some(&(first, _)) = hint_variants.first() {
                if !keep_ambiguous
                    && hint_variants
                        .iter()
                        .all(|(arch, _)| dialect(arch) == dialect(first))
                {
                    return Ok(Self::One(hint_variants.swap_remove(0).1));
                }
                return Ok(Self::Ambiguous(hint_variants));
            }
        }

        let mut variants = Vec::new();
        for &arch in supported {
            if tried.contains(&arch) {
                continue;
            }
            match compile(arch) {
                Ok(value) => variants.push((arch, value)),
                Err(error) if variants.is_empty() => {
                    diagnostics.push(format!("{arch}: {}", error.root_cause()))
                }
                Err(_) => {}
            }
        }
        let Some(&(first, _)) = variants.first() else {
            return Err(NoArchMatchError { diagnostics }.into());
        };
        let portable_wasm = match variants.as_slice() {
            [("wasm32", small), ("wasm64", large)] => equivalent_wasm(small, large),
            _ => false,
        };
        if portable_wasm
            || variants
                .iter()
                .all(|(arch, _)| dialect(arch) == dialect(first))
        {
            return Ok(Self::One(variants.swap_remove(0).1));
        }
        if syntax_only && let Some(index) = default_x86_mode(&variants) {
            return Ok(Self::One(variants.swap_remove(index).1));
        }
        ensure!(
            !syntax_only,
            "ambiguous assembly from syntax alone ({}). Select the instruction set with --arch ARCH\n\
             hint: pass `--arch ARCH` (run `bsed asm --list` to see all supported targets)",
            names(&variants)
        );
        Ok(Self::Ambiguous(variants))
    }

    pub fn first(&self) -> &T {
        match self {
            Self::One(program) => program,
            Self::Ambiguous(options) => &options[0].1,
        }
    }

    pub fn select(&self, hints: &[String]) -> Result<&T> {
        match self {
            Self::One(program) => Ok(program),
            Self::Ambiguous(options) => Ok(&options[select_index(options, hints)?].1),
        }
    }
}

impl Programs<bsed_lang::CompiledPattern> {
    /// A shared Wasm encoding can use the preamble alone; an operand or a boundary
    /// decoder that depends on address width needs the declarations.
    pub fn needs_wasm_width(&self, boundaries: bool) -> bool {
        let Self::Ambiguous(variants) = self else {
            return false;
        };
        let mut widths = 0;
        for (arch, pattern) in variants {
            if matches!(*arch, "wasm32" | "wasm64") {
                if boundaries || !pattern.wasm_address_width_independent() {
                    return true;
                }
                widths += 1;
            }
        }
        widths == 1
    }
}

// Both ARM64 profiles use the same A64 instruction-template codec.
fn dialect(arch: &str) -> &str {
    if arch == "arm64e" { "arm64" } else { arch }
}

// Keep x86-64 as the default for source shared by the two x86 modes. A
// regular search with a container hint still selects its actual mode.
fn default_x86_mode<T>(options: &[(&str, T)]) -> Option<usize> {
    if !options
        .iter()
        .all(|(arch, _)| matches!(*arch, "x86" | "x86_64"))
    {
        return None;
    }
    options.iter().position(|(arch, _)| *arch == "x86_64")
}

const MAX_LISTED_ARCHS: usize = 8;

fn names<T>(options: &[(&str, T)]) -> String {
    if options.len() <= MAX_LISTED_ARCHS {
        return options
            .iter()
            .map(|(name, _)| *name)
            .collect::<Vec<_>>()
            .join(", ");
    }
    let shown = options[..MAX_LISTED_ARCHS]
        .iter()
        .map(|(name, _)| *name)
        .collect::<Vec<_>>()
        .join(", ");
    format!("{shown}, ... ({} total)", options.len())
}

#[derive(Debug)]
pub(crate) struct NoArchMatchError {
    pub(crate) diagnostics: Vec<String>,
}

impl std::fmt::Display for NoArchMatchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&format_no_arch_error(&self.diagnostics))
    }
}

impl std::error::Error for NoArchMatchError {}

pub(crate) fn no_arch_headline(checked: usize) -> String {
    if checked <= MAX_LISTED_ARCHS {
        "no supported architecture accepts this assembly".to_owned()
    } else {
        format!(
            "no supported architecture accepts this assembly ({checked} architectures checked; pass --arch ARCH for a specific diagnostic)"
        )
    }
}

pub(crate) fn summarized_no_arch_lines(diagnostics: &[String]) -> Vec<String> {
    if diagnostics.len() <= MAX_LISTED_ARCHS {
        return diagnostics.to_vec();
    }
    let mut lines = diagnostics[..MAX_LISTED_ARCHS].to_vec();
    lines.push(format!(
        "... ({} more)",
        diagnostics.len() - MAX_LISTED_ARCHS
    ));
    lines
}

pub(crate) fn infer_arch_for_instructions(
    instructions: &[String],
    preferred_hints: &[String],
    supported: &[&'static str],
) -> Option<(&'static str, String)> {
    for insn in instructions {
        if let Some(inferred) = crate::asm_diag::infer_likely_arch(insn, supported) {
            return Some((
                inferred,
                format!(
                    "operands suggest target `{inferred}` (pass `--arch {inferred}` to target it explicitly)"
                ),
            ));
        }
    }
    for hint in preferred_hints {
        let resolved = bsed_lang::active_backend()
            .and_then(|b| b.parse_architecture(hint))
            .map_or(hint.as_str(), |info| info.key);
        if let Some(&arch) = supported.iter().find(|&&c| c == resolved) {
            return Some((
                arch,
                format!(
                    "input binary header suggests target `{arch}` (pass `--arch {arch}` to target it explicitly)"
                ),
            ));
        }
    }
    None
}

fn format_no_arch_error(diagnostics: &[String]) -> String {
    if diagnostics.len() <= MAX_LISTED_ARCHS {
        return format!(
            "no supported architecture accepts this assembly:\n  {}",
            diagnostics.join("\n  ")
        );
    }
    let shown = diagnostics[..MAX_LISTED_ARCHS].join("\n  ");
    format!(
        "no supported architecture accepts this assembly ({} architectures checked; pass --arch ARCH for a specific diagnostic):\n  {}\n  ... ({} more)",
        diagnostics.len(),
        shown,
        diagnostics.len() - MAX_LISTED_ARCHS
    )
}

/// One unquoted instruction per line or semicolon. Keep semicolons inside ISA packet braces.
pub struct Sequence {
    instructions: Vec<String>,
    spans: Vec<(usize, usize)>,
}

#[derive(Clone, Default)]
pub struct Assembled {
    pub arch: Option<String>,
    pub bytes: Vec<u8>,
}

impl Programs<Assembled> {
    pub fn max_width(&self) -> u64 {
        match self {
            Self::One(a) => a.bytes.len() as u64,
            Self::Ambiguous(choices) => choices
                .iter()
                .map(|(_, a)| a.bytes.len() as u64)
                .max()
                .unwrap(),
        }
    }

    pub fn probe_offset(
        &self,
        input: &mut (impl std::io::Read + std::io::Seek),
        size: Option<u64>,
        boundaries: bool,
        selected_offset: Option<u64>,
    ) -> Result<header::Hints> {
        let Self::Ambiguous(choices) = self else {
            return Ok(header::Hints::Unknown);
        };
        let wasm = |name| {
            choices
                .iter()
                .find(|(arch, _)| *arch == name)
                .map(|(_, a)| &a.bytes)
        };
        let need_width = match (wasm("wasm32"), wasm("wasm64")) {
            (Some(a), Some(b)) => boundaries || a != b,
            (None, None) => false,
            _ => true,
        };
        Ok(header::probe_for_offset(
            input,
            size,
            need_width,
            selected_offset,
        )?)
    }

    pub fn at_offset(
        &self,
        hints: &header::Hints,
        offset: u64,
        remove: Option<u64>,
        size: u64,
    ) -> Result<&Assembled> {
        let choices = match self {
            Self::One(a) => return Ok(a),
            Self::Ambiguous(choices) => choices,
        };
        let member = if let header::Hints::Universal(slices) = hints {
            ensure!(
                slices.iter().all(|(r, _)| r.end <= size),
                "ambiguous assembly: universal member exceeds input size. Select the instruction set with --arch ARCH"
            );
            // At an exclusive end only a zero-width insertion can fit. Prefer
            // the following member when two slices meet at the same byte.
            Some(slices.iter().find(|(r, _)| r.contains(&offset))
                .or_else(|| slices.iter().find(|(r, _)| r.end == offset))
                .with_context(|| format!("ambiguous assembly: {offset:#x} is outside every universal slice. Select the instruction set with --arch ARCH"))?)
        } else {
            None
        };
        let names = member.map_or_else(
            || hints.names(offset..offset.saturating_add(1)),
            |(_, arch)| vec![(*arch).to_owned()],
        );
        let encoding = &choices[select_index(choices, &names)?].1;
        if let Some((member, arch)) = member {
            let width = remove.unwrap_or(encoding.bytes.len() as u64);
            ensure!(
                width <= member.end - offset,
                "ambiguous assembly: the edit at {offset:#x} extends past the {arch} slice ending at {:#x}. Select the instruction set with --arch ARCH",
                member.end
            );
        }
        Ok(encoding)
    }
}

impl Sequence {
    pub fn parse(text: &str) -> Result<Self> {
        let mut instructions = Vec::new();
        let mut spans = Vec::new();
        let mut instruction = String::new();
        let mut cur_start: Option<usize> = None;
        let mut cur_end = 0usize;
        let mut braces = 0usize;
        let mut in_comment = false;
        let bytes = text.as_bytes();
        let mut chars = text.char_indices().peekable();
        while let Some((idx, ch)) = chars.next() {
            if in_comment {
                if ch == '\n' {
                    in_comment = false;
                    if braces == 0 {
                        if !instruction.trim().is_empty() {
                            let s = cur_start.unwrap_or(idx);
                            let e = cur_end.max(s);
                            instructions.push(instruction.trim().to_owned());
                            spans.push((s, e));
                        }
                        instruction.clear();
                        cur_start = None;
                        cur_end = 0;
                    } else {
                        instruction.push('\n');
                    }
                }
                continue;
            }
            if ch == '/' && bytes.get(idx + 1) == Some(&b'/') {
                in_comment = true;
                chars.next();
                continue;
            }
            match ch {
                '`' | '\0' => bail!(
                    "--asm takes plain instructions without backticks or NUL\n\
                     hint: omit backticks when passing `--asm` (e.g. `bsed --asm 'nop'`), or omit `--asm` to embed backtick atoms in a structural pattern"
                ),
                '{' => braces += 1,
                '}' => {
                    braces = braces
                        .checked_sub(1)
                        .context("unmatched closing brace in assembly sequence")?
                }
                ';' | '\n' if braces == 0 => {
                    if !instruction.trim().is_empty() {
                        let s = cur_start.unwrap_or(idx);
                        let e = cur_end.max(s);
                        instructions.push(instruction.trim().to_owned());
                        spans.push((s, e));
                    }
                    instruction.clear();
                    cur_start = None;
                    cur_end = 0;
                    continue;
                }
                _ => {}
            }
            if !ch.is_whitespace() {
                if cur_start.is_none() {
                    cur_start = Some(idx);
                }
                cur_end = idx + ch.len_utf8();
            }
            instruction.push(ch);
        }
        if !instruction.trim().is_empty() {
            let s = cur_start.unwrap_or(0);
            let e = cur_end.max(s);
            instructions.push(instruction.trim().to_owned());
            spans.push((s, e));
        }
        ensure!(braces == 0, "unclosed brace in assembly sequence");
        Ok(Self {
            instructions,
            spans,
        })
    }

    fn atoms(&self) -> String {
        self.instructions
            .iter()
            .map(|instruction| format!("`{instruction}`"))
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub fn instructions(&self) -> &[String] {
        &self.instructions
    }

    pub fn spans(&self) -> &[(usize, usize)] {
        &self.spans
    }

    pub fn formatted(&self) -> String {
        self.instructions.join("\n")
    }

    pub fn pattern(&self) -> Result<String> {
        ensure!(
            !self.instructions.is_empty(),
            "empty assembly search sequence"
        );
        Ok(self.atoms())
    }

    pub fn emission(&self) -> String {
        if self.instructions.is_empty() {
            "<>".into()
        } else {
            self.atoms()
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn bytes_with_hints_at_source(
        &self,
        source_name: &str,
        source_text: &str,
        explicit: Option<&str>,
        syntax_only: bool,
        require_arch: bool,
        preferred_hints: &[String],
        keep_ambiguous: bool,
        base_address: u64,
    ) -> Result<Programs<Assembled>> {
        if self.instructions.is_empty() && explicit.is_none() && !require_arch {
            return Ok(Programs::One(Assembled::default()));
        }
        let result = Programs::compile_with_hints(
            explicit,
            syntax_only,
            preferred_hints,
            keep_ambiguous,
            |a: &Assembled, b| !require_arch && a.bytes == b.bytes,
            |arch| {
                bsed_lang::assemble_instructions_at(
                    arch,
                    base_address,
                    self.instructions.iter().map(String::as_str),
                )
                .map(|bytes| Assembled {
                    arch: Some(arch.to_owned()),
                    bytes,
                })
                .map_err(anyhow::Error::msg)
            },
        );
        match result {
            Ok(ok) => Ok(ok),
            Err(err) => {
                if self.instructions.is_empty() {
                    return Err(err);
                }
                let (effective_source, effective_spans) =
                    self.effective_source_and_spans(source_text);
                if let Some(arch) = explicit {
                    // Only upgrade into AssemblyDiagnostic if the arch itself is supported.
                    if bsed_lang::active_backend()
                        .is_some_and(|b| b.parse_architecture(arch).is_some())
                    {
                        let (idx, insn_err) = self.locate_failing_instruction(
                            arch,
                            base_address,
                            &err.root_cause().to_string(),
                        );
                        let (start, _) = effective_spans[idx];
                        return Err(crate::asm_diag::AssemblyDiagnostic::for_arch(
                            source_name,
                            effective_source,
                            arch,
                            &self.instructions[idx],
                            start,
                            insn_err,
                        )
                        .into());
                    }
                    return Err(err);
                }
                if let Some(no_arch) = err.downcast_ref::<NoArchMatchError>() {
                    let supported = assembly_architectures();
                    let headline = no_arch_headline(no_arch.diagnostics.len());
                    if let Some((inferred, reason)) =
                        infer_arch_for_instructions(&self.instructions, preferred_hints, supported)
                    {
                        let (idx, insn_err) = self.locate_failing_instruction(
                            inferred,
                            base_address,
                            "invalid instruction syntax",
                        );
                        let (start, _) = effective_spans[idx];
                        let mut diag = crate::asm_diag::AssemblyDiagnostic::for_arch(
                            source_name,
                            effective_source,
                            inferred,
                            &self.instructions[idx],
                            start,
                            insn_err,
                        );
                        diag.headline_override = Some(headline);
                        diag.extra_notes.push(reason);
                        return Err(diag.into());
                    }
                    let (start, _) = effective_spans[0];
                    return Err(crate::asm_diag::AssemblyDiagnostic {
                        source_name: source_name.to_owned(),
                        source_text: effective_source,
                        arch: None,
                        failing_insn: self.instructions[0].clone(),
                        insn_offset: start,
                        raw_error: "not recognized by any registered architecture".to_owned(),
                        headline_override: Some(headline),
                        extra_notes: Vec::new(),
                        extra_lines: summarized_no_arch_lines(&no_arch.diagnostics),
                        extra_helps: vec![
                            "specify a target with `--arch ARCH` (run `bsed asm --list` to see all targets)"
                                .to_owned(),
                        ],
                    }
                    .into());
                }
                Err(err)
            }
        }
    }

    fn effective_source_and_spans(&self, source_text: &str) -> (String, Vec<(usize, usize)>) {
        if !source_text.is_empty() && self.spans.len() == self.instructions.len() {
            return (source_text.to_owned(), self.spans.clone());
        }
        let mut text = String::new();
        let mut spans = Vec::with_capacity(self.instructions.len());
        for (i, insn) in self.instructions.iter().enumerate() {
            if i > 0 {
                text.push_str("; ");
            }
            let start = text.len();
            text.push_str(insn);
            spans.push((start, text.len()));
        }
        (text, spans)
    }

    fn locate_failing_instruction(
        &self,
        arch: &str,
        base_address: u64,
        fallback_err: &str,
    ) -> (usize, String) {
        let mut pc = base_address;
        for (idx, insn) in self.instructions.iter().enumerate() {
            match bsed_lang::assemble_instructions_at(arch, pc, [insn.as_str()]) {
                Ok(bytes) => pc = pc.wrapping_add(bytes.len() as u64),
                Err(err) => return (idx, err),
            }
        }
        (0, fallback_err.to_owned())
    }
}

pub fn pattern_source(source: SourceText) -> Result<SourceText> {
    let pattern = Sequence::parse(source.text()?)?.pattern()?;
    Ok(SourceText::new(source.path(), pattern.into_bytes())?)
}

pub fn split_asm_rule_sides(source: &str) -> Result<(&str, &str)> {
    let mut arrow = None;
    let mut offset = 0usize;
    for line in source.split_inclusive('\n') {
        let code = line.split_once("//").map_or(line, |(c, _)| c);
        if let Some(rel) = code.find("=>") {
            ensure!(
                arrow.is_none(),
                "multiple => separators in one assembly stage"
            );
            let after_arrow = &code[rel + 2..];
            ensure!(
                !after_arrow.contains("=>"),
                "multiple => separators in one assembly stage"
            );
            arrow = Some(offset + rel);
        }
        offset += line.len();
    }
    let pos = arrow.context("an --asm rule needs FIND => REPLACEMENT")?;
    Ok((&source[..pos], &source[pos + 2..]))
}

/// Parse both sides of an `--asm` `FIND => REPLACEMENT` rule and return every
/// instruction alongside its exact byte span in `source` (skipping `//` comments).
pub fn rule_instruction_spans(source: &str) -> Result<(Vec<String>, Vec<(usize, usize)>)> {
    let (find, emit) = split_asm_rule_sides(source)?;
    let lhs = Sequence::parse(find)?;
    let rhs = Sequence::parse(emit)?;
    let rhs_base = find.len() + 2;
    let mut insns = lhs.instructions().to_vec();
    let mut spans = lhs.spans().to_vec();
    insns.extend(rhs.instructions().iter().cloned());
    spans.extend(
        rhs.spans()
            .iter()
            .map(|&(s, e)| (rhs_base + s, rhs_base + e)),
    );
    Ok((insns, spans))
}

fn rule_sequences(source: &SourceText) -> Result<(Sequence, Sequence)> {
    let (find, emit) = split_asm_rule_sides(source.text()?)?;
    Ok((Sequence::parse(find)?, Sequence::parse(emit)?))
}

pub fn script_rule(source: SourceText) -> Result<SourceText> {
    let (find, emit) = rule_sequences(&source)?;
    let text = format!("{}\n=>\n{}", find.pattern()?, emit.emission());
    Ok(SourceText::new(source.path(), text.into_bytes())?)
}

fn format_asm_side_preserving_comments(side: &str) -> Result<String> {
    // Validate the whole side as a legal assembly sequence first.
    let _ = Sequence::parse(side)?;
    let mut out = String::new();
    let mut braces = 0usize;
    let mut packet_lines: Vec<String> = Vec::new();

    for raw_line in side.lines() {
        let (code, comment) = match raw_line.split_once("//") {
            Some((c, rest)) => (c, Some(format!("//{}", rest.trim_end()))),
            None => (raw_line, None),
        };
        let was_in_packet = braces > 0;
        for ch in code.chars() {
            match ch {
                '{' => braces += 1,
                '}' => braces = braces.saturating_sub(1),
                _ => {}
            }
        }
        if was_in_packet || braces > 0 {
            packet_lines.push(raw_line.trim_end().to_owned());
            if braces == 0 {
                if !out.is_empty() {
                    out.push('\n');
                }
                out.push_str(&packet_lines.join("\n"));
                packet_lines.clear();
            }
            continue;
        }

        let trimmed_code = code.trim();
        if trimmed_code.is_empty() {
            if let Some(comment) = comment {
                if !out.is_empty() {
                    out.push('\n');
                }
                out.push_str(&comment);
            }
            continue;
        }
        let seq = Sequence::parse(trimmed_code)?;
        let formatted = seq.formatted();
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(&formatted);
        if let Some(comment) = comment {
            out.push(' ');
            out.push_str(&comment);
        }
    }
    if !packet_lines.is_empty() {
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(&packet_lines.join("\n"));
    }
    Ok(out)
}

pub fn format_pattern(source: SourceText) -> Result<SourceText> {
    let body = format_asm_side_preserving_comments(source.text()?)?;
    Ok(SourceText::new(
        source.path(),
        format!("{body}\n").into_bytes(),
    )?)
}

pub fn format_rule(source: SourceText) -> Result<SourceText> {
    let (find, emit) = split_asm_rule_sides(source.text()?)?;
    let find_fmt = format_asm_side_preserving_comments(find)?;
    let emit_fmt = format_asm_side_preserving_comments(emit)?;
    let text = format!("{find_fmt}\n=>\n{emit_fmt}");
    Ok(SourceText::new(source.path(), text.into_bytes())?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_diagnostics_summarize_long_lists() {
        let short = [("x86", ()), ("arm64", ())];
        assert_eq!(names(&short), "x86, arm64");

        let long: Vec<(&str, ())> = ["a1", "a2", "a3", "a4", "a5", "a6", "a7", "a8", "a9", "a10"]
            .into_iter()
            .map(|n| (n, ()))
            .collect();
        assert_eq!(
            names(&long),
            "a1, a2, a3, a4, a5, a6, a7, a8, ... (10 total)"
        );

        let short_diag = vec!["x86: bad".to_owned(), "arm64: bad".to_owned()];
        assert_eq!(
            format_no_arch_error(&short_diag),
            "no supported architecture accepts this assembly:\n  x86: bad\n  arm64: bad"
        );

        let long_diag: Vec<String> = (1..=10).map(|i| format!("a{i}: bad")).collect();
        let summary = format_no_arch_error(&long_diag);
        assert!(summary.contains("10 architectures checked; pass --arch ARCH"));
        assert!(summary.contains("... (2 more)"));
        assert!(!summary.contains("a9: bad"));
    }

    #[cfg(feature = "builtin-isa")]
    #[test]
    fn compile_with_hints_short_circuits_on_matching_header_and_falls_back_on_mismatch() {
        bsed_isa::register();

        // Matching header hint compiles ONLY the hinted architecture.
        let mut tried = Vec::new();
        let selected = Programs::compile_with_hints(
            None,
            false,
            &["arm64".to_owned()],
            false,
            |_, _| false,
            |arch| {
                tried.push(arch.to_owned());
                Ok(arch.to_owned())
            },
        )
        .unwrap();
        assert_eq!(tried, vec!["arm64"]);
        assert!(matches!(selected, Programs::One(ref a) if a == "arm64"));

        // Non-matching header hint falls back without trying the failed hint twice.
        let mut fallback_tried = Vec::new();
        let fallback = Programs::compile_with_hints(
            None,
            false,
            &["x86_64".to_owned()],
            false,
            |_, _| false,
            |arch| {
                fallback_tried.push(arch.to_owned());
                if arch == "arm64" {
                    Ok(arch.to_owned())
                } else {
                    bail!("not {arch}")
                }
            },
        )
        .unwrap();
        assert_eq!(fallback_tried.first().map(String::as_str), Some("x86_64"));
        assert_eq!(
            fallback_tried
                .iter()
                .filter(|a| a.as_str() == "x86_64")
                .count(),
            1
        );
        assert!(matches!(fallback, Programs::One(ref a) if a == "arm64"));

        // Universal keep_ambiguous preserves Programs::Ambiguous for slice-bound checks.
        let mut universal_tried = Vec::new();
        let universal = Programs::compile_with_hints(
            None,
            false,
            &["arm64".to_owned()],
            true,
            |_, _| false,
            |arch| {
                universal_tried.push(arch.to_owned());
                Ok(arch.to_owned())
            },
        )
        .unwrap();
        assert_eq!(universal_tried, vec!["arm64"]);
        assert!(matches!(universal, Programs::Ambiguous(ref v) if v.len() == 1));
    }

    #[test]
    fn format_asm_preserves_comments_and_multiline_packets() {
        let packet = SourceText::new(
            "<test>",
            b"// header\n{\n    r0 = add(r1, r2) // alu\n    r3 = #0\n}\n=>\n{\n    r0 = add(r1, r2)\n    r3 = #1\n} // end\n"
                .to_vec(),
        )
        .unwrap();
        let once = format_rule(packet).unwrap();
        let text = once.text().unwrap();
        assert!(
            text.contains("// header\n{\n    r0 = add(r1, r2) // alu\n    r3 = #0\n}\n=>\n"),
            "{text}"
        );
        let twice = format_rule(once.clone()).unwrap();
        assert_eq!(once.bytes(), twice.bytes());

        let pat = SourceText::new(
            "<test>",
            b"// lead\nadd x0, x1, #1 // inline\nret\n".to_vec(),
        )
        .unwrap();
        let p_once = format_pattern(pat).unwrap();
        assert_eq!(
            p_once.text().unwrap(),
            "// lead\nadd x0, x1, #1 // inline\nret\n"
        );
        let p_twice = format_pattern(p_once.clone()).unwrap();
        assert_eq!(p_once.bytes(), p_twice.bytes());
    }
}
