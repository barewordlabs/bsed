//! Source errors.

use super::{
    Arc, AssemblySyntaxError, CarveEngine, CarveError, CarveLibrary, CarveLimits, CarveParseBudget,
    CarveSyntaxDiagnostic, CarveSyntaxErrorKind, CompiledPattern, CompiledRule, ErrorLocation,
    ErrorPosition, Path, PathBuf, PatternSchema, RuleSchema, SyntaxError, TargetSchema,
    format_library_source_with_syntax_depth, format_pattern,
    format_pattern_source_with_syntax_depth, format_rule_source_with_syntax_depth,
    syntax_depth_requirement, validate_text,
};

pub(super) fn source_error(message: impl Into<String>) -> CarveError {
    CarveError::Evaluation(message.into())
}
pub(super) fn located_syntax_error(source: &SourceText, error: SyntaxError) -> CarveError {
    located_syntax_error_in_range(source, error, 0, source.bytes().len())
}
pub(super) fn located_syntax_error_in_range(
    source: &SourceText,
    error: SyntaxError,
    range_start: usize,
    range_end: usize,
) -> CarveError {
    let SyntaxError::Assembly(detail) = error else {
        return CarveError::Syntax(error);
    };
    let AssemblySyntaxError {
        atom,
        architecture,
        expected,
        actual,
        message,
        location,
        classes,
    } = *detail;
    if location.is_some() {
        return CarveError::Syntax(SyntaxError::Assembly(Box::new(AssemblySyntaxError {
            atom,
            architecture,
            expected,
            actual,
            message,
            location,
            classes,
        })));
    }
    let text = source.text().unwrap_or_default();
    let needle = format!("`{atom}`");
    let bounded_start = range_start.min(text.len());
    let bounded_end = range_end.clamp(bounded_start, text.len());
    let start = text[bounded_start..bounded_end]
        .find(&needle)
        .map_or(bounded_start, |relative| bounded_start + relative);
    let end = start.saturating_add(needle.len()).min(text.len());
    CarveError::Syntax(SyntaxError::Assembly(Box::new(AssemblySyntaxError {
        atom,
        architecture,
        expected,
        actual,
        message,
        location: Some(source_error_location(source, text, start, end)),
        classes,
    })))
}
pub(super) fn located_bounded_syntax_error(source: &SourceText, error: SyntaxError) -> CarveError {
    if let Some((configured, required)) = syntax_depth_requirement(&error) {
        CarveError::ResourceLimit {
            name: "syntax_depth",
            configured,
            required,
        }
    } else {
        located_syntax_error(source, error)
    }
}
pub(super) fn session_error(error: CarveSyntaxDiagnostic) -> CarveError {
    match error.kind {
        CarveSyntaxErrorKind::SyntaxDepth => CarveError::ResourceLimit {
            name: "syntax_depth",
            configured: error.configured.unwrap_or(0),
            required: error.required.unwrap_or(u64::MAX),
        },
        CarveSyntaxErrorKind::Items => CarveError::ResourceLimit {
            name: "items",
            configured: error.configured.unwrap_or(0),
            required: error.required.unwrap_or(u64::MAX),
        },
        CarveSyntaxErrorKind::TextBytes => CarveError::ResourceLimit {
            name: "text_bytes",
            configured: error.configured.unwrap_or(0),
            required: error.required.unwrap_or(u64::MAX),
        },
        _ => CarveError::Syntax(SyntaxError::Token {
            token: error.actual.unwrap_or_else(|| "<source>".into()),
            message: error.message,
        }),
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn located_assembly_error_in_range(
    source: &SourceText,
    range_start: usize,
    range_end: usize,
    atom: &str,
    architecture: Option<&str>,
    expected: Option<&str>,
    actual: Option<&str>,
    reason: &str,
) -> CarveError {
    located_syntax_error_in_range(
        source,
        SyntaxError::Assembly(Box::new(AssemblySyntaxError {
            atom: atom.into(),
            architecture: architecture.map(str::to_owned),
            expected: expected.map(str::to_owned),
            actual: actual.map(str::to_owned),
            message: reason.into(),
            location: None,
            classes: Vec::new(),
        })),
        range_start,
        range_end,
    )
}
pub(super) fn source_error_location(
    source: &SourceText,
    text: &str,
    start: usize,
    end: usize,
) -> ErrorLocation {
    let position = |offset: usize| {
        let prefix = &text[..offset.min(text.len())];
        let line = prefix.bytes().filter(|byte| *byte == b'\n').count() + 1;
        let line_start = prefix.rfind('\n').map_or(0, |index| index + 1);
        let column = prefix[line_start..].chars().count() + 1;
        ErrorPosition {
            line,
            column,
            byte: offset,
        }
    };
    ErrorLocation {
        path: source.path().to_string_lossy().into_owned(),
        start: position(start),
        end: position(end),
    }
}

pub(super) fn located_relocation_error(
    source: &SourceText,
    range_start: usize,
    range_end: usize,
    error: crate::relocation::RelocationError,
) -> CarveError {
    let text = source.text().unwrap_or_default();
    let bounded_start = range_start.min(text.len());
    let bounded_end = range_end.clamp(bounded_start, text.len());
    let bounded = &text[bounded_start..bounded_end];
    let needle = match &error {
        crate::relocation::RelocationError::DuplicateLabel(label) => {
            Some((format!("label {label}"), true))
        }
        crate::relocation::RelocationError::UnknownLabel(label) => {
            Some((format!("local({label}"), false))
        }
        _ => None,
    };
    let (start, end) = needle.map_or((bounded_start, bounded_end), |(needle, last)| {
        let relative = if last {
            bounded.rfind(&needle)
        } else {
            bounded.find(&needle)
        };
        relative.map_or((bounded_start, bounded_end), |relative| {
            let start = bounded_start + relative;
            (start, start + needle.len())
        })
    });
    CarveError::Relocation {
        error: Box::new(error),
        location: Some(Box::new(source_error_location(source, text, start, end))),
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceText {
    pub(super) path: PathBuf,
    pub(super) bytes: Arc<[u8]>,
}
impl SourceText {
    pub fn new(path: impl Into<PathBuf>, bytes: impl Into<Vec<u8>>) -> Result<Self, CarveError> {
        let path = path.into();
        let logical = path
            .to_str()
            .ok_or_else(|| source_error("source path is not valid UTF-8"))?;
        if logical.is_empty() || logical.contains('\0') || logical.contains('\\') {
            return Err(source_error(
                "source path must be nonempty, NUL-free, and slash-separated",
            ));
        }
        let bytes: Vec<u8> = bytes.into();
        Ok(Self {
            path,
            bytes: Arc::from(bytes),
        })
    }

    pub(super) fn from_loaded(
        path: impl Into<PathBuf>,
        bytes: Vec<u8>,
    ) -> Result<Self, CarveError> {
        let text = std::str::from_utf8(&bytes)
            .map_err(|_| source_error("Carve source is not valid UTF-8"))?;
        if text.starts_with('\u{feff}') {
            return Err(source_error(
                "Carve source starts with a forbidden byte-order mark",
            ));
        }
        let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
        Self::new(path, normalized.into_bytes())
    }

    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn text(&self) -> Result<&str, CarveError> {
        let text = std::str::from_utf8(&self.bytes)
            .map_err(|_| source_error("Carve source is not valid UTF-8"))?;
        if text.starts_with('\u{feff}') {
            return Err(source_error(
                "Carve source starts with a forbidden byte-order mark",
            ));
        }
        if text.contains('\r') {
            return Err(source_error("Carve source is not newline-normalized"));
        }
        Ok(text)
    }
}
pub type PatternSource = SourceText;
pub type RuleSource = SourceText;

impl CarveEngine {
    pub fn format_library(&self, source: SourceText) -> Result<SourceText, CarveError> {
        self.admit_source(&source)?;
        let formatted =
            format_library_source_with_syntax_depth(source.text()?, self.inner.limits.syntax_depth)
                .map_err(|error| located_bounded_syntax_error(&source, error))?;
        SourceText::new(source.path.clone(), formatted.into_bytes())
    }

    pub fn format_pattern(&self, source: PatternSource) -> Result<PatternSource, CarveError> {
        self.admit_source(&source)?;
        let formatted =
            format_pattern_source_with_syntax_depth(source.text()?, self.inner.limits.syntax_depth)
                .map_err(|error| located_bounded_syntax_error(&source, error))?;
        SourceText::new(source.path.clone(), formatted.into_bytes())
    }

    pub fn format_rule(&self, source: RuleSource) -> Result<RuleSource, CarveError> {
        self.admit_source(&source)?;
        let formatted =
            format_rule_source_with_syntax_depth(source.text()?, self.inner.limits.syntax_depth)
                .map_err(|error| located_bounded_syntax_error(&source, error))?;
        SourceText::new(source.path.clone(), formatted.into_bytes())
    }

    pub fn format_check_library(&self, source: &SourceText) -> Result<bool, CarveError> {
        Ok(self.format_library(source.clone())?.bytes() == source.bytes())
    }

    pub fn format_check_pattern(&self, source: &PatternSource) -> Result<bool, CarveError> {
        Ok(self.format_pattern(source.clone())?.bytes() == source.bytes())
    }

    pub fn format_check_rule(&self, source: &RuleSource) -> Result<bool, CarveError> {
        Ok(self.format_rule(source.clone())?.bytes() == source.bytes())
    }
}

impl CarveEngine {
    pub(super) fn admit_source(&self, source: &SourceText) -> Result<(), CarveError> {
        if source.bytes().len() as u64 > self.inner.limits.source_bytes {
            return Err(CarveError::ResourceLimit {
                name: "source_bytes",
                configured: self.inner.limits.source_bytes,
                required: source.bytes().len() as u64,
            });
        }
        validate_text(
            source
                .path()
                .to_str()
                .ok_or_else(|| source_error("source path is not valid UTF-8"))?,
            self.inner.limits.text_bytes,
            "source path",
            true,
        )?;
        source.text().map(|_| ())
    }

    pub(super) fn parse_budget(&self, current_syntax_depth: u64) -> CarveParseBudget {
        CarveParseBudget {
            items: self.inner.limits.items,
            text_bytes: self.inner.limits.text_bytes,
            diagnostic_depth: self.inner.limits.diagnostic_depth,
            syntax_depth: self.inner.limits.syntax_depth,
            current_syntax_depth,
        }
    }

    pub(super) fn validate_parsed_identity(
        &self,
        identity: &crate::session::ParsedIdentity,
    ) -> Result<(), CarveError> {
        identity.validate_for_engine(self.inner.limits)
    }
}

impl CarveEngine {
    pub fn load_library(&self, root: &Path) -> Result<CarveLibrary, CarveError> {
        let loader = self
            .inner
            .loader
            .as_ref()
            .ok_or_else(|| source_error("Carve engine has no source loader"))?;
        let source = loader.resolve_root(root)?;
        self.compile_library(source)
    }

    /// Resolve and compile one standalone pattern source file.
    pub fn compile_pattern_path(
        &self,
        path: &Path,
        schema: &PatternSchema,
        library: Option<&CarveLibrary>,
    ) -> Result<CompiledPattern, CarveError> {
        let loader = self
            .inner
            .loader
            .as_ref()
            .ok_or_else(|| source_error("Carve engine has no source loader"))?;
        let source = loader.resolve_root(path)?;
        self.compile_pattern(source, schema, library)
    }

    /// Resolve and compile one standalone rule source file.
    pub fn compile_rule_path(
        &self,
        path: &Path,
        schema: &RuleSchema,
        target_schema: Option<&TargetSchema>,
        library: Option<&CarveLibrary>,
    ) -> Result<CompiledRule, CarveError> {
        let loader = self
            .inner
            .loader
            .as_ref()
            .ok_or_else(|| source_error("Carve engine has no source loader"))?;
        let source = loader.resolve_root(path)?;
        self.compile_rule(source, schema, target_schema, library)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceSpan {
    pub(super) path: PathBuf,
    pub(super) start: u64,
    pub(super) end: u64,
}
impl SourceSpan {
    pub(super) fn whole(source: &SourceText) -> Self {
        Self {
            path: source.path.clone(),
            start: 0,
            end: source.bytes.len() as u64,
        }
    }

    pub(super) fn range(source: &SourceText, start: usize, end: usize) -> Self {
        Self {
            path: source.path.clone(),
            start: start as u64,
            end: end as u64,
        }
    }

    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    #[must_use]
    pub const fn start(&self) -> u64 {
        self.start
    }

    #[must_use]
    pub const fn end(&self) -> u64 {
        self.end
    }
}

pub(super) struct AdmissionUsage {
    pub(super) items: u64,
    pub(super) input_bytes: u64,
}
pub(super) struct AdmissionCharge {
    pub(super) limits: CarveLimits,
    pub(super) items: u64,
    pub(super) input_bytes: u64,
}
impl AdmissionCharge {
    pub(super) const fn new(limits: CarveLimits) -> Self {
        Self {
            limits,
            items: 0,
            input_bytes: 0,
        }
    }

    pub(super) fn items(&mut self, amount: usize) -> Result<(), CarveError> {
        if amount as u64 > self.limits.items {
            return Err(CarveError::ResourceLimit {
                name: "items",
                configured: self.limits.items,
                required: amount as u64,
            });
        }
        let required = self
            .items
            .checked_add(amount as u64)
            .ok_or(CarveError::ResourceLimit {
                name: "items",
                configured: self.limits.items,
                required: u64::MAX,
            })?;
        if required > self.limits.items {
            return Err(CarveError::ResourceLimit {
                name: "items",
                configured: self.limits.items,
                required,
            });
        }
        self.items = required;
        Ok(())
    }

    pub(super) fn input_bytes(&mut self, amount: usize) -> Result<(), CarveError> {
        let required =
            self.input_bytes
                .checked_add(amount as u64)
                .ok_or(CarveError::ResourceLimit {
                    name: "input_bytes",
                    configured: self.limits.input_bytes,
                    required: u64::MAX,
                })?;
        if required > self.limits.input_bytes {
            return Err(CarveError::ResourceLimit {
                name: "input_bytes",
                configured: self.limits.input_bytes,
                required,
            });
        }
        self.input_bytes = required;
        Ok(())
    }
}
