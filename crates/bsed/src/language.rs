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
        let source = assembly::pattern_source(script_source(source)?)?;
        Programs::compile_with_hints(
            self.arch.as_deref(),
            self.syntax_only,
            preferred_hints,
            false,
            |a: &CompiledPattern, b| {
                !boundaries
                    && a.wasm_address_width_independent()
                    && b.wasm_address_width_independent()
            },
            |arch| self.pattern_on(source.clone(), Some(arch)),
        )
    }

    pub fn assembly_rule_with_hints(
        &self,
        source: SourceText,
        boundaries: bool,
        preferred_hints: &[String],
    ) -> Result<Programs<CompiledRule>> {
        Programs::compile_with_hints(
            self.arch.as_deref(),
            self.syntax_only,
            preferred_hints,
            false,
            |a: &CompiledRule, b| {
                !boundaries
                    && a.wasm_address_width_independent()
                    && b.wasm_address_width_independent()
            },
            |arch| self.rule_on(source.clone(), Some(arch)),
        )
    }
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
    if source.bytes().starts_with(b"#!") {
        let mut bytes = source.bytes().to_vec();
        bytes[..2].copy_from_slice(b"//");
        Ok(SourceText::new(source.path(), bytes)?)
    } else {
        Ok(source)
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
    let shebang = source
        .text()?
        .lines()
        .next()
        .filter(|line| line.starts_with("#!"));
    let formatted = match args.source.kind {
        SourceKind::Rule => return crate::script::format(&host.engine, source, args.asm, out),
        SourceKind::Pattern if args.asm => {
            let body = script_source(source.clone())?;
            let sequence = assembly::Sequence::parse(body.text()?)?;
            SourceText::new(
                source.path(),
                format!("{}\n", sequence.formatted()).into_bytes(),
            )?
        }
        SourceKind::Pattern => host.engine.format_pattern(script_source(source.clone())?)?,
        SourceKind::Library => host.engine.format_library(script_source(source.clone())?)?,
    };
    if let Some(line) = shebang {
        writeln!(out, "{line}")?;
    }
    out.write_all(formatted.bytes())?;
    Ok(())
}
