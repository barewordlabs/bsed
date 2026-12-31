use anyhow::{Context, Result, bail, ensure};
use bsed_lang::{
    BsedEngine, BsedLibrary, CompiledPattern, CompiledRule, NativeSourceLoader, SourceLoader,
    SourceText,
};
use std::{path::Path, sync::Arc};

use crate::{
    args::{Language, SourceArgs, SourceCommand, SourceKind},
    assembly::{self, Programs},
    diagnostic::SourceDiagnostic,
    files::{read_all, stdin_path},
};

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct TargetInput {
    schema: bsed_lang::TargetSchemaDefinition,
    facts: bsed_lang::TargetFactsDefinition,
}

pub struct Host {
    pub engine: BsedEngine,
    pub target: Option<bsed_lang::TargetFacts>,
    pub bindings: crate::bindings::Bindings,
    pub(crate) library: Option<BsedLibrary>,
    arch: Option<String>,
    syntax_only: bool,
}

impl Host {
    pub fn new(options: &Language) -> Result<Self> {
        Self::with_loader(options, Arc::new(NativeSourceLoader))
    }

    pub(crate) fn with_loader(options: &Language, loader: Arc<dyn SourceLoader>) -> Result<Self> {
        let engine = BsedEngine::with(
            Default::default(),
            Some(loader.clone()),
            options.stdlib.clone(),
        )?;
        let bindings = crate::bindings::Bindings::parse(options)?;
        let library = if options.definitions.is_empty() {
            options
                .library
                .as_ref()
                .map(|path| engine.load_library(path))
                .transpose()?
        } else {
            let source = options
                .library
                .as_ref()
                .map(|path| loader.resolve_root(path))
                .transpose()?;
            let mut text = source
                .as_ref()
                .map(|s| s.text())
                .transpose()?
                .unwrap_or("")
                .to_owned();
            for declaration in &options.definitions {
                text.push('\n');
                text.push_str(declaration);
            }
            let path = source
                .as_ref()
                .map_or(Path::new("<command-line>"), SourceText::path);
            let lib_source = SourceText::new(path, text.into_bytes())?;
            Some(
                engine
                    .compile_library(lib_source.clone())
                    .map_err(|err| SourceDiagnostic::new("library", lib_source, err))?,
            )
        };
        let target = if let Some(json) = &options.target {
            let input: TargetInput = serde_json::from_str(json).context("parse --target JSON")?;
            let schema = engine.target_schema(input.schema)?;
            Some(engine.target_facts(&schema, input.facts)?)
        } else {
            None
        };
        Ok(Self {
            engine,
            target,
            bindings,
            library,
            arch: options.arch.clone(),
            syntax_only: options.syntax_only,
        })
    }

    pub fn pattern(&self, source: SourceText) -> Result<CompiledPattern> {
        self.pattern_on(source, self.arch.as_deref())
    }

    fn pattern_on(&self, source: SourceText, arch: Option<&str>) -> Result<CompiledPattern> {
        let source = script_source(source)?;
        ensure!(
            self.target.is_none(),
            "target facts apply to rules; use --bind for pattern parameters"
        );
        ensure!(
            arch.is_some() || !self.bindings.has_assembly_parameters(),
            "assembly-typed bindings require --arch or --asm"
        );
        let schema = self
            .engine
            .pattern_schema(self.bindings.pattern_schema()?, arch)?;
        let pattern = self
            .engine
            .compile_pattern(source.clone(), &schema, self.library.as_ref())
            .map_err(|err| SourceDiagnostic::new("pattern", source, err))?;
        if !self.bindings.is_empty() {
            pattern.validate_bindings(&self.bindings.pattern_values()?)?;
        }
        Ok(pattern)
    }

    pub fn rule(&self, source: SourceText) -> Result<CompiledRule> {
        self.rule_on(source, self.arch.as_deref())
    }

    fn rule_on(&self, source: SourceText, arch: Option<&str>) -> Result<CompiledRule> {
        ensure!(
            !self.bindings.has_assembly_parameters(),
            "assembly-typed bindings apply to patterns; use Int for rule operands"
        );
        let schema = self.engine.rule_schema(
            Vec::new(),
            Vec::new(),
            self.bindings.enums.clone(),
            self.bindings.rule_schema(),
            arch,
        )?;
        let rule = self
            .engine
            .compile_rule(
                source.clone(),
                &schema,
                self.target.as_ref().map(|t| t.schema()),
                self.library.as_ref(),
            )
            .map_err(|err| SourceDiagnostic::new("rule", source, err))?;
        if !self.bindings.is_empty() {
            rule.validate_bindings(&self.bindings.rule_values(), self.target.as_ref())?;
        }
        Ok(rule)
    }

    pub fn assembly_pattern(
        &self,
        source: SourceText,
        boundaries: bool,
    ) -> Result<Programs<CompiledPattern>> {
        self.assembly_pattern_with_hints(source, boundaries, &[])
    }

    pub fn assembly_pattern_with_hints(
        &self,
        source: SourceText,
        boundaries: bool,
        preferred_hints: &[String],
    ) -> Result<Programs<CompiledPattern>> {
        let raw_source = script_source(source)?;
        let wrapped = assembly::pattern_source(raw_source.clone())?;
        let res = Programs::compile_with_hints(
            self.arch.as_deref(),
            self.syntax_only,
            preferred_hints,
            false,
            |a: &CompiledPattern, b| {
                !boundaries
                    && a.wasm_address_width_independent()
                    && b.wasm_address_width_independent()
            },
            |arch| {
                self.pattern_on(wrapped.clone(), Some(arch)).map_err(|err| {
                    remap_asm_diagnostic(err, &raw_source, false, self.arch.as_deref())
                })
            },
        );
        match res {
            Ok(ok) => Ok(ok),
            Err(err) if self.arch.is_none() => {
                if let Some(no_arch) = err.downcast_ref::<assembly::NoArchMatchError>() {
                    return Err(self.diagnose_no_arch_source(
                        &raw_source,
                        &wrapped,
                        false,
                        preferred_hints,
                        &no_arch.diagnostics,
                    ));
                }
                Err(err)
            }
            Err(err) => Err(err),
        }
    }

    pub fn assembly_script_rule_with_hints(
        &self,
        raw_source: SourceText,
        boundaries: bool,
        preferred_hints: &[String],
    ) -> Result<Programs<CompiledRule>> {
        let raw_source = script_source(raw_source)?;
        let wrapped = assembly::script_rule(raw_source.clone())?;
        let res = Programs::compile_with_hints(
            self.arch.as_deref(),
            self.syntax_only,
            preferred_hints,
            false,
            |a: &CompiledRule, b| {
                !boundaries
                    && a.wasm_address_width_independent()
                    && b.wasm_address_width_independent()
            },
            |arch| {
                self.rule_on(wrapped.clone(), Some(arch)).map_err(|err| {
                    remap_asm_diagnostic(err, &raw_source, true, self.arch.as_deref())
                })
            },
        );
        match res {
            Ok(ok) => Ok(ok),
            Err(err) if self.arch.is_none() => {
                if let Some(no_arch) = err.downcast_ref::<assembly::NoArchMatchError>() {
                    return Err(self.diagnose_no_arch_source(
                        &raw_source,
                        &wrapped,
                        true,
                        preferred_hints,
                        &no_arch.diagnostics,
                    ));
                }
                Err(err)
            }
            Err(err) => Err(err),
        }
    }

    pub fn assembly_rule_with_hints(
        &self,
        source: SourceText,
        boundaries: bool,
        preferred_hints: &[String],
    ) -> Result<Programs<CompiledRule>> {
        let res = Programs::compile_with_hints(
            self.arch.as_deref(),
            self.syntax_only,
            preferred_hints,
            false,
            |a: &CompiledRule, b| {
                !boundaries
                    && a.wasm_address_width_independent()
                    && b.wasm_address_width_independent()
            },
            |arch| {
                self.rule_on(source.clone(), Some(arch))
                    .map_err(|err| remap_asm_rule_diagnostic(err, &source, self.arch.as_deref()))
            },
        );
        match res {
            Ok(ok) => Ok(ok),
            Err(err) if self.arch.is_none() => {
                if let Some(no_arch) = err.downcast_ref::<assembly::NoArchMatchError>() {
                    let clean_raw = strip_synthetic_backticks(&source);
                    return Err(self.diagnose_no_arch_source(
                        &clean_raw,
                        &source,
                        true,
                        preferred_hints,
                        &no_arch.diagnostics,
                    ));
                }
                Err(err)
            }
            Err(err) => Err(err),
        }
    }

    fn diagnose_no_arch_source(
        &self,
        raw_source: &SourceText,
        wrapped: &SourceText,
        is_rule: bool,
        preferred_hints: &[String],
        diagnostics: &[String],
    ) -> anyhow::Error {
        let raw_text = raw_source.text().unwrap_or_default();
        let source_name = raw_source.path().display().to_string();
        let (insns, spans): (Vec<String>, Vec<(usize, usize)>) = if is_rule {
            if let Ok(pair) = assembly::rule_instruction_spans(raw_text)
                && !pair.0.is_empty()
            {
                pair
            } else {
                extract_backtick_atoms(raw_text)
            }
        } else if let Ok(seq) = assembly::Sequence::parse(raw_text) {
            (seq.instructions().to_vec(), seq.spans().to_vec())
        } else {
            (
                vec![raw_text.trim().to_owned()],
                vec![(0, raw_text.trim().len())],
            )
        };
        let headline = assembly::no_arch_headline(diagnostics.len());
        let supported = bsed_lang::assembly_architectures();

        // Check if the failure is an architecture-independent Bsed assembly syntax error
        // (e.g., `:class` restriction on an emitted operand `$r:simdq`), so we pinpoint
        // the exact failing atom once rather than repeating the same error across all targets.
        if let Some(&first_arch) = supported.first() {
            let first_err = if is_rule {
                self.rule_on(wrapped.clone(), Some(first_arch)).err()
            } else {
                self.pattern_on(wrapped.clone(), Some(first_arch)).err()
            };
            if let Some(err) = first_err
                && let Some(src_diag) = err.downcast_ref::<SourceDiagnostic>()
                && let bsed_lang::BsedError::Syntax(bsed_lang::syntax::SyntaxError::Assembly(
                    detail,
                )) = &src_diag.error
                && detail.architecture.is_none()
            {
                return remap_asm_diagnostic(err, raw_source, is_rule, None);
            }
        }

        if let Some((inferred, reason)) =
            assembly::infer_arch_for_instructions(&insns, preferred_hints, supported)
        {
            let probe_err = if is_rule {
                self.rule_on(wrapped.clone(), Some(inferred)).err()
            } else {
                self.pattern_on(wrapped.clone(), Some(inferred)).err()
            };
            if let Some(err) = probe_err
                && let Some(src_diag) = err.downcast_ref::<SourceDiagnostic>()
                && let bsed_lang::BsedError::Syntax(bsed_lang::syntax::SyntaxError::Assembly(
                    detail,
                )) = &src_diag.error
            {
                let insn_offset = find_atom_span(&insns, &spans, &detail.atom, &detail.message)
                    .map(|(s, _)| s)
                    .or_else(|| raw_text.find(&detail.atom))
                    .unwrap_or(0);
                let mut diag = crate::asm_diag::AssemblyDiagnostic::for_arch(
                    source_name,
                    raw_text,
                    inferred,
                    &detail.atom,
                    insn_offset,
                    &detail.message,
                );
                diag.headline_override = Some(headline);
                diag.extra_notes.push(reason);
                return diag.into();
            }
        }

        let failing_insn = insns.first().cloned().unwrap_or_default();
        let insn_offset = spans.first().map_or(0, |(s, _)| *s);
        crate::asm_diag::AssemblyDiagnostic {
            source_name,
            source_text: raw_text.to_owned(),
            arch: None,
            failing_insn,
            insn_offset,
            raw_error: "not recognized by any registered architecture".to_owned(),
            headline_override: Some(headline),
            extra_notes: Vec::new(),
            extra_lines: assembly::summarized_no_arch_lines(diagnostics),
            extra_helps: vec![
                "specify a target with `--arch ARCH` (run `bsed asm --list` to see all targets)"
                    .to_owned(),
            ],
        }
        .into()
    }
}

fn find_atom_span(
    insns: &[String],
    spans: &[(usize, usize)],
    atom: &str,
    message: &str,
) -> Option<(usize, usize)> {
    let prefer_rhs = message.contains("emitted");
    if prefer_rhs {
        insns
            .iter()
            .zip(spans)
            .rev()
            .find(|(text, _)| text.as_str() == atom)
            .map(|(_, &span)| span)
    } else {
        insns
            .iter()
            .zip(spans)
            .find(|(text, _)| text.as_str() == atom)
            .map(|(_, &span)| span)
    }
}

fn error_position_at(text: &str, byte: usize) -> bsed_lang::syntax::ErrorPosition {
    let byte = byte.min(text.len());
    let prefix = &text[..byte];
    let line = prefix.bytes().filter(|&b| b == b'\n').count() + 1;
    let line_start = prefix.rfind('\n').map_or(0, |nl| nl + 1);
    let column = text[line_start..byte].chars().count() + 1;
    bsed_lang::syntax::ErrorPosition { line, column, byte }
}

fn raw_atom_location(
    raw_source: &SourceText,
    atom: &str,
    message: &str,
    is_rule: bool,
) -> Option<bsed_lang::syntax::ErrorLocation> {
    let raw_text = raw_source.text().ok()?;
    let (insns, spans) = if is_rule {
        assembly::rule_instruction_spans(raw_text).ok()?
    } else {
        let seq = assembly::Sequence::parse(raw_text).ok()?;
        (seq.instructions().to_vec(), seq.spans().to_vec())
    };
    let (start, end) = find_atom_span(&insns, &spans, atom, message)?;
    Some(bsed_lang::syntax::ErrorLocation {
        path: raw_source.path().to_string_lossy().into_owned(),
        start: error_position_at(raw_text, start),
        end: error_position_at(raw_text, end),
    })
}

fn strip_synthetic_backticks(source: &SourceText) -> SourceText {
    if let Ok(text) = source.text()
        && text.contains('`')
    {
        // Restore `; ` separators between adjacent synthetic backtick atoms (`a` `b` -> a; b)
        // before removing backticks so multi-instruction sequences remain parseable for diagnostics.
        let restored = text.replace("` `", "; ").replace('`', "");
        if let Ok(clean) = SourceText::new(source.path(), restored.into_bytes()) {
            return clean;
        }
    }
    source.clone()
}

fn remap_asm_diagnostic(
    err: anyhow::Error,
    raw_source: &SourceText,
    is_rule: bool,
    explicit_arch: Option<&str>,
) -> anyhow::Error {
    match err.downcast::<SourceDiagnostic>() {
        Ok(mut diag) => {
            diag.source = raw_source.clone();
            if let bsed_lang::BsedError::Syntax(bsed_lang::syntax::SyntaxError::Assembly(
                ref mut detail,
            )) = diag.error
            {
                if detail.architecture.is_none()
                    && let Some(arch) = explicit_arch
                {
                    detail.architecture = Some(arch.to_owned());
                }
                detail.location =
                    raw_atom_location(raw_source, &detail.atom, &detail.message, is_rule);
            }
            diag.into()
        }
        Err(other) => other,
    }
}

fn remap_asm_rule_diagnostic(
    err: anyhow::Error,
    source: &SourceText,
    explicit_arch: Option<&str>,
) -> anyhow::Error {
    let clean = strip_synthetic_backticks(source);
    remap_asm_diagnostic(err, &clean, true, explicit_arch)
}

fn extract_backtick_atoms(text: &str) -> (Vec<String>, Vec<(usize, usize)>) {
    let mut insns = Vec::new();
    let mut spans = Vec::new();
    let mut open: Option<usize> = None;
    for (idx, ch) in text.char_indices() {
        if ch == '`' {
            if let Some(start) = open.take() {
                let inner_start = start + 1;
                if inner_start < idx {
                    insns.push(text[inner_start..idx].to_owned());
                    spans.push((inner_start, idx));
                }
            } else {
                open = Some(idx);
            }
        }
    }
    if insns.is_empty() && !text.trim().is_empty() {
        insns.push(text.trim().to_owned());
        spans.push((0, text.trim().len()));
    }
    (insns, spans)
}

pub fn source_file(path: &Path) -> Result<SourceText> {
    let source = if stdin_path(path) {
        let text =
            String::from_utf8(read_all(path)?).context("Bsed source on stdin must be UTF-8")?;
        SourceText::new(
            "<stdin>",
            text.replace("\r\n", "\n").replace('\r', "\n").into_bytes(),
        )?
    } else {
        NativeSourceLoader.resolve_root(path)?
    };
    Ok(source)
}

fn script_source(source: SourceText) -> Result<SourceText> {
    // Blank a leading `#!` shebang line while preserving its newline so 1-based
    // diagnostic line numbers stay aligned without turning `#!` into `///` or `//`.
    if source.bytes().starts_with(b"#!") {
        let bytes = source.bytes();
        let line_end = bytes
            .iter()
            .position(|&b| b == b'\n')
            .unwrap_or(bytes.len());
        let mut cleaned = Vec::with_capacity(bytes.len().saturating_sub(line_end));
        cleaned.extend_from_slice(&bytes[line_end..]);
        Ok(SourceText::new(source.path(), cleaned)?)
    } else {
        Ok(source)
    }
}

fn strip_shebang(source: SourceText) -> Result<(Option<String>, SourceText)> {
    let text = source.text()?;
    if text.starts_with("#!") {
        let (line, rest) = match text.split_once('\n') {
            Some((line, rest)) => (line.to_owned(), rest),
            None => (text.to_owned(), ""),
        };
        let body = SourceText::new(source.path(), rest.as_bytes().to_vec())?;
        Ok((Some(line), body))
    } else {
        Ok((None, source))
    }
}

pub fn inline(text: String) -> Result<SourceText> {
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    Ok(SourceText::new("<command-line>", normalized.into_bytes())?)
}

/// CLI hex shorthand is confined to argv. Rule and library files keep their native grammar.
pub fn hex_shorthand(text: &str) -> bool {
    !text.trim().is_empty()
        && text
            .bytes()
            .all(|b| b.is_ascii_hexdigit() || b == b'?' || b.is_ascii_whitespace())
}

pub fn bytes_arg(text: &str, as_text: bool) -> Result<Vec<u8>> {
    if as_text {
        return Ok(text.as_bytes().to_vec());
    }
    let mut bytes = Vec::new();
    for token in text.split_ascii_whitespace() {
        bytes.extend(hex::decode(token).map_err(|err| {
            anyhow::anyhow!(
                "expected pairs of hex digits in '{token}': {err}\nhint: pass even-length hex bytes (e.g. '50 4b 03 04') or use -F/--text for literal UTF-8"
            )
        })?);
    }
    Ok(bytes)
}

pub fn fragment(bytes: &[u8]) -> String {
    let mut result = String::from("<");
    for byte in bytes {
        use std::fmt::Write;
        write!(result, "{byte:02x} ").unwrap();
    }
    result.push('>');
    result
}

pub fn pattern_arg(text: &str) -> Result<String> {
    if !hex_shorthand(text) {
        return Ok(text.to_owned());
    }
    let mut result = String::from("<");
    for token in text.split_ascii_whitespace() {
        ensure!(
            token.len().is_multiple_of(2),
            "incomplete hex byte in '{token}'\nhint: each hex byte needs two hex digits or `?` wildcards (e.g. 'ab ?? c? ?4'); pass -F for literal text"
        );
        for pair in token.as_bytes().as_chunks::<2>().0 {
            // A nibble wildcard is CLI shorthand for a native Bsed bit mask.
            if pair.contains(&b'?') && pair != b"??" {
                result.push_str("0b");
                for &nibble in pair {
                    if nibble == b'?' {
                        result.push_str("????");
                    } else {
                        use std::fmt::Write;
                        write!(result, "{:04b}", (nibble as char).to_digit(16).unwrap()).unwrap();
                    }
                }
            } else {
                result.push_str(std::str::from_utf8(pair)?);
            }
            result.push(' ');
        }
    }
    result.push('>');
    Ok(result)
}

pub fn check(args: SourceCommand) -> Result<()> {
    let host = Host::new(&args.language)?;
    let source = args.source.read()?;
    check_source(&args, &host, source)
}

fn check_source(args: &SourceCommand, host: &Host, source: SourceText) -> Result<()> {
    match args.source.kind {
        SourceKind::Rule => {
            crate::script::check(host, source, args.asm, false)?;
        }
        SourceKind::Pattern => {
            if args.asm {
                host.assembly_pattern(source, false)?;
            } else {
                host.pattern(source)?;
            }
        }
        SourceKind::Library => {
            if args.asm
                || args.language.library.is_some()
                || args.language.arch.is_some()
                || !args.language.definitions.is_empty()
                || !args.language.bindings.is_empty()
                || !args.language.enums.is_empty()
                || args.language.target.is_some()
            {
                bail!("a library declares its own imports and parameter types");
            }
            let lib_source = script_source(source)?;
            host.engine
                .compile_library(lib_source.clone())
                .map_err(|err| SourceDiagnostic::new("library", lib_source, err))?;
        }
    }
    Ok(())
}

impl SourceArgs {
    fn read(&self) -> Result<SourceText> {
        match &self.expression {
            Some(text) => inline(text.clone()),
            None => source_file(self.source.as_deref().context("missing source")?),
        }
    }
}

pub fn format(args: SourceCommand, out: &mut dyn std::io::Write) -> Result<()> {
    let host = Host::new(&args.language)?;
    let source = args.source.read()?;
    if args.asm || !args.language.is_empty() {
        check_source(&args, &host, source.clone())?;
    }
    if matches!(args.source.kind, SourceKind::Rule) {
        return crate::script::format(&host.engine, source, args.asm, out);
    }
    let (shebang, body) = strip_shebang(source)?;
    let formatted = match args.source.kind {
        SourceKind::Rule => unreachable!(),
        SourceKind::Pattern if args.asm => assembly::format_pattern(body)?,
        SourceKind::Pattern => host.engine.format_pattern(body)?,
        SourceKind::Library => host.engine.format_library(body)?,
    };
    if let Some(line) = shebang {
        writeln!(out, "{line}")?;
    }
    out.write_all(formatted.bytes())?;
    if !formatted.bytes().ends_with(b"\n") {
        writeln!(out)?;
    }
    Ok(())
}
