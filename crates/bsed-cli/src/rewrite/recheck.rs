//! Re-evaluate portable preview preconditions with the same compiler and rewrite executor.
use std::{
    collections::BTreeMap,
    ffi::OsString,
    path::{Path, PathBuf},
    sync::Arc,
};

use anyhow::{Context, Result, ensure};
use bsed_lang::{BsedError, Cardinality, CompiledRule, SourceLoader, SourceText, WidthPolicy};
use serde::{Deserialize, Serialize};

use super::{Rules, cardinality, check_boundaries};
use crate::{
    args::{Language, RangeArgs, RewriteOptions},
    language::{self, Host},
    symbols::Symbols,
};

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind", deny_unknown_fields)]
pub(super) enum Precondition {
    Bytes {
        offset: u64,
        #[serde(with = "super::delta::hex_bytes")]
        expected: Vec<u8>,
        arch: Option<String>,
        code_start: Option<u64>,
    },
    Rule(Box<RuleCheck>),
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RuleCheck {
    source: String,
    arch: Option<String>,
    range: RangeArgs,
    code_start: Option<u64>,
    expect: String,
    resize: bool,
    bindings: Vec<String>,
    enums: Vec<String>,
    target: Option<String>,
    // Root first, followed by all resolved imports. Replay reads only these sources.
    library: Vec<(SavedPath, String)>,
    stdlib: Option<SavedPath>,
    base: u64,
    symbols: Vec<String>,
}

/// Preserve the original string wire format for portable paths. Serde's OS string
/// representation preserves native units when a path cannot be expressed in UTF-8.
#[derive(Clone, Serialize, Deserialize)]
#[serde(untagged)]
enum SavedPath {
    Text(String),
    Native(OsString),
}

impl SavedPath {
    fn new(path: &Path) -> Self {
        match path.to_str() {
            Some(text) => Self::Text(text.to_owned()),
            None => Self::Native(path.as_os_str().to_owned()),
        }
    }

    fn to_path(&self) -> PathBuf {
        match self {
            Self::Text(text) => PathBuf::from(text),
            Self::Native(path) => PathBuf::from(path),
        }
    }
}

struct EmbeddedSources(BTreeMap<PathBuf, String>);

impl SourceLoader for EmbeddedSources {
    fn resolve_root(&self, path: &Path) -> Result<SourceText, BsedError> {
        let text = self.0.get(path).ok_or_else(|| {
            BsedError::Evaluation(format!(
                "missing embedded library source {}",
                path.display()
            ))
        })?;
        SourceText::new(path, text.as_bytes().to_vec())
    }
}

impl Precondition {
    pub(super) fn arch(&self) -> Option<&str> {
        match self {
            Self::Bytes { arch, .. } => arch.as_deref(),
            Self::Rule(rule) => rule.arch.as_deref(),
        }
    }

    pub(super) fn for_rule(
        rules: &Rules<'_>,
        rule: &CompiledRule,
        count: Cardinality,
        width: WidthPolicy,
    ) -> Result<Self> {
        let language = rules.language;
        let library = rules
            .host
            .library
            .iter()
            .flat_map(|lib| lib.sources())
            .map(|s| Ok((SavedPath::new(s.path()), s.text()?.to_owned())))
            .collect::<Result<Vec<_>>>()?;
        let expect = format!(
            "{}..{}",
            count.minimum(),
            count.maximum().map(|v| v.to_string()).unwrap_or_default()
        );
        Ok(Self::Rule(Box::new(RuleCheck {
            source: bsed_lang::syntax::format_rule(rule.ast()),
            arch: rule
                .schema()
                .assembly_arch()
                .or_else(|| {
                    rule.relocation_program()
                        .map(|p| crate::container::relocation_arch_name(p.architecture()))
                })
                .map(str::to_owned),
            range: rules.options.range.clone(),
            code_start: rules.options.code_start,
            expect,
            resize: matches!(width, WidthPolicy::Flexible),
            bindings: language.bindings.clone(),
            enums: language.enums.clone(),
            target: language.target.clone(),
            stdlib: language.stdlib.as_deref().map(SavedPath::new),
            library,
            base: rules.base,
            symbols: rules.symbol_args.to_vec(),
        })))
    }

    pub(super) fn verify(&self, before: &[u8], after: &[u8], matched: usize) -> Result<()> {
        match self {
            Self::Bytes {
                offset,
                expected,
                code_start,
                arch,
            } => {
                let start = usize::try_from(*offset)?;
                let end = start
                    .checked_add(expected.len())
                    .context("offset precondition overflow")?;
                ensure!(
                    before.get(start..end) == Some(expected.as_slice()),
                    "original bytes at {offset:#x} differ from the preview precondition"
                );
                if let Some(anchor) = code_start {
                    let host = Host::new(&Language::default())?;
                    let snapshot = host.engine.snapshot(before.to_vec())?;
                    check_boundaries(
                        &host,
                        &snapshot,
                        0,
                        arch.as_deref(),
                        *anchor,
                        *offset,
                        end as u64,
                    )?;
                }
                Ok(())
            }
            Self::Rule(check) => check.verify(before, after, matched),
        }
    }
}

impl RuleCheck {
    fn verify(&self, before: &[u8], after: &[u8], matched: usize) -> Result<()> {
        let language = Language {
            bindings: self.bindings.clone(),
            enums: self.enums.clone(),
            arch: self.arch.clone(),
            target: self.target.clone(),
            stdlib: self.stdlib.as_ref().map(SavedPath::to_path),
            library: self.library.first().map(|(path, _)| path.to_path()),
            ..Default::default()
        };
        let sources = self
            .library
            .iter()
            .map(|(path, text)| (path.to_path(), text.clone()))
            .collect::<BTreeMap<_, _>>();
        ensure!(
            sources.len() == self.library.len(),
            "duplicate embedded library source"
        );
        let host = Host::with_loader(&language, Arc::new(EmbeddedSources(sources)))?;
        let options = RewriteOptions {
            range: self.range.clone(),
            code_start: self.code_start,
            expect: Some(self.expect.clone()),
            resize: self.resize,
            ..Default::default()
        };
        let rule = host.rule(language::inline(self.source.clone())?)?;
        let mut symbols = Symbols::parse(&self.symbols)?;
        let fallback_arch = if rule.relocation_program().is_some() {
            let reloc_arch = self.arch.as_deref().or_else(|| {
                rule.relocation_program()
                    .map(|p| crate::container::relocation_arch_name(p.architecture()))
            });
            let fallback = crate::container::load_symbols_bytes_for_arch(before, reloc_arch);
            symbols = symbols.with_fallback(fallback);
            reloc_arch.map(str::to_owned)
        } else {
            None
        };
        let rules = Rules {
            host: &host,
            language: &language,
            options: &options,
            expected: cardinality(&host, &options)?,
            base: self.base,
            symbol_args: &self.symbols,
            symbols,
            fallback_arch,
        };
        let snapshot = host.engine.snapshot(before.to_vec())?;
        if rule.relocation_program().is_none() {
            let range = rules.range(snapshot.len())?;
            let mut region = host
                .engine
                .region(&snapshot, range.start, range.end, None)?;
            if let Some(anchor) = options.code_start {
                region = region.with_instruction_boundaries(
                    rule.schema()
                        .assembly_arch()
                        .context("missing instruction architecture")?,
                    anchor,
                )?;
            }
            let width = rules.width();
            let expected = rules.expected;
            let bindings = host.bindings.rule_values();
            let target = host.target.clone();
            let (got_matched, got_bytes) =
                if matches!(rule.ast().body, bsed_lang::syntax::RuleBody::Guarded { .. }) {
                    let request = bsed_lang::GuardedRewriteRequest::new(
                        rule, region, expected, width, bindings, target,
                    )?;
                    host.engine
                        .rewrite_guarded_bytes(&request)
                        .context("re-evaluate saved rule")?
                } else {
                    let request = bsed_lang::RewriteRequest::new(
                        rule, region, expected, width, bindings, target,
                    )?;
                    host.engine
                        .rewrite_bytes(&request)
                        .context("re-evaluate saved rule")?
                };
            ensure!(
                got_matched == matched && got_bytes.as_slice() == after,
                "re-evaluated rule produced different matches or output from the saved preview"
            );
            return Ok(());
        }
        let mut previews = Vec::new();
        let output = rules
            .apply(rule, None, None, snapshot, Some(&mut previews))
            .context("re-evaluate saved rule")?;
        ensure!(
            previews[0].matched == matched && output.bytes() == after,
            "re-evaluated rule produced different matches or output from the saved preview"
        );
        Ok(())
    }
}
