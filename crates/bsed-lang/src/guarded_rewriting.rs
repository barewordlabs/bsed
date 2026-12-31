//! Guarded rewriting.

use super::{
    BTreeMap, BindingValue, Capture, CompiledExpressionPlan, CompiledGuardedExpressionPlan,
    Deserialize, Diagnostic, DiagnosticCode, Edit, Emission, EngineCapture, Error, MatchRecord,
    PatternLibrary, Rule, RuleSchema, ScalarKind, Serialize, SyntaxError, TargetFacts,
    add_external, assembly, encode_scalar, evaluate, evaluate_compiled_guard, guarded_arms,
    match_rule_with_target_compiled, ordinary_emission, relocation, syntax,
};

#[derive(Debug, Error, Clone, Eq, PartialEq)]
pub enum BsedError {
    #[error(transparent)]
    Syntax(#[from] SyntaxError),
    #[error("unknown named pattern `{0}`")]
    UnknownPattern(String),
    #[error("named pattern cycle: {0}")]
    PatternCycle(String),
    #[error("capture or binding `{0}` is unavailable")]
    UnknownCapture(String),
    #[error("expression failed: {0}")]
    Evaluation(String),
    #[error("invalid expression: {0}")]
    SourceExpression(String),
    #[error("canonical instruction fill failed: {0}")]
    InstructionFill(String),
    #[error("integer value cannot be encoded as {0:?}")]
    ScalarOverflow(ScalarKind),
    #[error("Bsed edit range exceeds the target")]
    Range,
    #[error("resource limit `{name}` exceeded: configured {configured}, required {required}")]
    ResourceLimit {
        name: &'static str,
        configured: u64,
        required: u64,
    },
    #[error("pattern `{0}` can succeed without consuming bytes")]
    ZeroWidth(String),
    #[error("pattern `{pattern}` argument mismatch: {message}")]
    Argument { pattern: String, message: String },
    #[error(
        "no candidates matched cardinality {}",
        crate::describe_cardinality(*minimum, *maximum)
    )]
    MatchNone {
        minimum: u128,
        maximum: Option<u128>,
        /// Searched region and bounded closest partial attempts.
        evidence: Box<crate::MatchNoneEvidence>,
    },
    #[error(
        "candidate count {actual} is outside cardinality {}",
        crate::describe_cardinality(*minimum, *maximum)
    )]
    CardinalityMismatch {
        minimum: u128,
        maximum: Option<u128>,
        actual: u64,
        /// Searched region and the bounded candidate list.
        evidence: Box<crate::CandidateEvidence>,
    },
    #[error("replacement at {start} has width {actual}, expected {expected}")]
    ReplacementSize {
        start: u64,
        expected: u64,
        actual: u64,
    },
    #[error("candidate spans {first_start}..{first_end} and {second_start}..{second_end} overlap")]
    EditOverlap {
        first_start: u64,
        first_end: u64,
        second_start: u64,
        second_end: u64,
    },
    #[error("value belongs to a different Bsed engine")]
    ForeignEngine,
    #[error("{error}")]
    Relocation {
        error: Box<relocation::RelocationError>,
        location: Option<Box<crate::syntax::ErrorLocation>>,
    },
}
impl BsedError {
    #[must_use]
    pub fn diagnostic(&self) -> Diagnostic {
        match self {
            Self::Syntax(SyntaxError::Assembly(detail)) => {
                let crate::syntax::AssemblySyntaxError {
                    atom,
                    architecture,
                    expected,
                    actual,
                    message,
                    location: Some(location),
                    classes,
                } = detail.as_ref()
                else {
                    return Diagnostic::error(DiagnosticCode::SourceInvalid, self.to_string());
                };
                let mut diagnostic =
                    Diagnostic::error(DiagnosticCode::SourceInvalid, self.to_string());
                let position = |position: &crate::syntax::ErrorPosition| {
                    serde_json::json!({
                        "line":position.line,
                        "column":position.column,
                        "byte":position.byte,
                    })
                };
                let source = serde_json::json!({
                    "path":location.path,
                    "start":position(&location.start),
                    "end":position(&location.end),
                });
                diagnostic.source = Some(source.clone());
                diagnostic.expected = expected
                    .as_ref()
                    .map(|value| serde_json::json!({"type":"String", "value":value}));
                diagnostic.actual = actual
                    .as_ref()
                    .map(|value| serde_json::json!({"type":"String", "value":value}));
                let mut detail = format!(
                    "architecture: {}; instruction: `{atom}`; reason: {message}",
                    architecture.as_deref().unwrap_or("unresolved")
                );
                // An unknown operand class lists each class with what it holds.
                for (class, kind, summary) in classes {
                    detail.push_str(&format!("\n  {class} ({kind}): {summary}"));
                }
                diagnostic.detail = Some(detail);
                diagnostic.actions.push(crate::model::Action {
                    kind: "source_change".into(),
                    text: "correct the assembly atom, its operand types, or its compile-time architecture".into(),
                    argv: Vec::new(),
                    source: Some(source),
                    replacement: None,
                });
                diagnostic
            }
            Self::ResourceLimit { .. } => {
                Diagnostic::error(DiagnosticCode::ResourceLimit, self.to_string())
            }
            Self::MatchNone {
                minimum,
                maximum,
                evidence,
            } => crate::match_diagnosis::match_none_diagnostic(*minimum, *maximum, evidence),
            Self::CardinalityMismatch {
                minimum,
                maximum,
                actual,
                evidence,
            } => crate::match_diagnosis::cardinality_diagnostic(
                *minimum, *maximum, *actual, evidence,
            ),
            Self::ReplacementSize { .. } => {
                Diagnostic::error(DiagnosticCode::ReplacementSize, self.to_string())
            }
            Self::EditOverlap { .. } => {
                Diagnostic::error(DiagnosticCode::EditOverlap, self.to_string())
            }
            Self::Evaluation(_)
            | Self::UnknownCapture(_)
            | Self::ScalarOverflow(_)
            | Self::ForeignEngine
            | Self::InstructionFill(_) => {
                Diagnostic::error(DiagnosticCode::TargetMismatch, self.to_string())
            }
            Self::Relocation { error, location } => {
                let mut diagnostic = error.diagnostic();
                if let Some(source) = location {
                    let position = |position: &crate::syntax::ErrorPosition| {
                        serde_json::json!({
                            "line":position.line,
                            "column":position.column,
                            "byte":position.byte,
                        })
                    };
                    diagnostic.source = Some(serde_json::json!({
                        "path": source.path,
                        "start": position(&source.start),
                        "end": position(&source.end),
                    }));
                }
                diagnostic
            }
            _ => Diagnostic::error(DiagnosticCode::SourceInvalid, self.to_string()),
        }
    }
}

/// Emit Bsed's canonical, width-preserving no-operation sequence for one
/// supported instruction architecture.
pub fn canonical_nop_fill(architecture: &str, width: usize) -> Result<Vec<u8>, BsedError> {
    let architecture = crate::assembly::Architecture::parse(architecture)
        .map_err(|error| BsedError::InstructionFill(error.to_string()))?;
    crate::assembly::fill(architecture, width)
        .map_err(|error| BsedError::InstructionFill(error.to_string()))
}

/// Error family owned by guarded rewriting.
#[derive(Debug, Error, Clone, Eq, PartialEq)]
pub enum GuardedRewriteError {
    #[error(transparent)]
    Core(#[from] BsedError),
    #[error("candidate at {start} selected no guarded rewrite arm")]
    ArmAbsent { start: u64 },
    #[error("candidate at {start} selected multiple guarded rewrite arms {arms:?}")]
    ArmAmbiguous { start: u64, arms: Vec<u64> },
}
impl GuardedRewriteError {
    #[must_use]
    pub fn diagnostic(&self) -> Diagnostic {
        match self {
            Self::Core(error) => error.diagnostic(),
            Self::ArmAbsent { start } => {
                let mut diagnostic =
                    Diagnostic::error(DiagnosticCode::RewriteArmAbsent, self.to_string());
                diagnostic.subject = Some(crate::model::DiagnosticSubject {
                    kind: "rewrite_candidate".into(),
                    display: format!("candidate at {start}"),
                    reference: Some(serde_json::json!({"start": start})),
                    target: None,
                    region: None,
                    locator: None,
                    integrity: None,
                });
                diagnostic
            }
            Self::ArmAmbiguous { start, arms } => {
                let mut diagnostic =
                    Diagnostic::error(DiagnosticCode::RewriteArmAmbiguous, self.to_string());
                diagnostic.subject = Some(crate::model::DiagnosticSubject {
                    kind: "rewrite_candidate".into(),
                    display: format!("candidate at {start}"),
                    reference: Some(serde_json::json!({"start": start, "arm_indexes": arms})),
                    target: None,
                    region: None,
                    locator: None,
                    integrity: None,
                });
                diagnostic
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BsedLimits {
    pub scan_bytes: u64,
    pub matcher_steps: u64,
    pub candidates: u64,
    pub capture_bytes: u64,
    pub emitted_bytes: u64,
    pub output_growth_bytes: u64,
    pub guarded_arms: u64,
    pub guard_evaluations: u64,
    pub items: u64,
    pub source_bytes: u64,
    pub input_bytes: u64,
    pub text_bytes: u64,
    pub diagnostic_depth: u64,
    pub syntax_depth: u64,
    pub import_depth: u64,
    pub value_depth: u64,
}
/// The default for limits that follow the input: scan bytes, candidates,
/// items, capture bytes, emitted and growth bytes, guarded arms, guard
/// evaluations, source, input and text bytes are bounded by the data itself,
/// and matcher steps by the region size times the pattern's size
/// ([`BsedLimits::resolved_for`]). An explicit caller value is honored as
/// given. Only the depth limits keep finite defaults, for stack safety.
pub const PROPORTIONAL_LIMIT: u64 = u64::MAX;

impl Default for BsedLimits {
    fn default() -> Self {
        Self {
            scan_bytes: PROPORTIONAL_LIMIT,
            matcher_steps: PROPORTIONAL_LIMIT,
            candidates: PROPORTIONAL_LIMIT,
            capture_bytes: PROPORTIONAL_LIMIT,
            emitted_bytes: PROPORTIONAL_LIMIT,
            output_growth_bytes: PROPORTIONAL_LIMIT,
            guarded_arms: PROPORTIONAL_LIMIT,
            guard_evaluations: PROPORTIONAL_LIMIT,
            items: PROPORTIONAL_LIMIT,
            source_bytes: PROPORTIONAL_LIMIT,
            input_bytes: PROPORTIONAL_LIMIT,
            text_bytes: PROPORTIONAL_LIMIT,
            diagnostic_depth: 16,
            syntax_depth: 256,
            import_depth: 64,
            value_depth: 64,
        }
    }
}
impl BsedLimits {
    /// Matcher steps allowed per region byte for each unit of pattern
    /// weight: enough for every boundary to try every term, so a
    /// pathological backtracking pattern still stops.
    pub const STEPS_PER_BYTE_AND_TERM: u64 = 16;

    /// These limits for one scan of `region_bytes` with a pattern of
    /// `pattern_weight`: a proportional matcher-step default becomes
    /// `(region_bytes + 1) * pattern_weight * STEPS_PER_BYTE_AND_TERM`.
    #[must_use]
    pub fn resolved_for(mut self, region_bytes: u64, pattern_weight: u64) -> Self {
        if self.matcher_steps == PROPORTIONAL_LIMIT {
            self.matcher_steps = region_bytes
                .saturating_add(1)
                .saturating_mul(pattern_weight.max(1))
                .saturating_mul(Self::STEPS_PER_BYTE_AND_TERM)
                .min(PROPORTIONAL_LIMIT - 1);
        }
        self
    }

    /// Validate every closed member before engine construction or matcher work.
    pub fn validate(self) -> Result<Self, BsedError> {
        for (name, configured, minimum, maximum) in [
            ("scan_bytes", self.scan_bytes, 1, u64::MAX),
            ("matcher_steps", self.matcher_steps, 1, u64::MAX),
            ("candidates", self.candidates, 1, u64::MAX),
            ("capture_bytes", self.capture_bytes, 1, u64::MAX),
            ("emitted_bytes", self.emitted_bytes, 1, u64::MAX),
            ("output_growth_bytes", self.output_growth_bytes, 1, u64::MAX),
            ("guarded_arms", self.guarded_arms, 2, u64::MAX),
            ("guard_evaluations", self.guard_evaluations, 1, u64::MAX),
            ("items", self.items, 16, u64::MAX),
            ("source_bytes", self.source_bytes, 1, u64::MAX),
            ("input_bytes", self.input_bytes, 1, u64::MAX),
            ("text_bytes", self.text_bytes, 1_024, u64::MAX),
            ("diagnostic_depth", self.diagnostic_depth, 1, 32),
            ("syntax_depth", self.syntax_depth, 1, 1_024),
            ("import_depth", self.import_depth, 1, 256),
            ("value_depth", self.value_depth, 4, 256),
        ] {
            if configured < minimum || configured > maximum {
                return Err(BsedError::ResourceLimit {
                    name,
                    configured,
                    required: if configured < minimum {
                        minimum
                    } else {
                        maximum
                    },
                });
            }
        }
        Ok(self)
    }
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct BsedWorkCharge {
    pub scan_bytes: u64,
    pub matcher_steps: u64,
    pub candidates: u64,
    pub capture_bytes: u64,
    pub emitted_bytes: u64,
    pub output_growth_bytes: u64,
    pub items: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Cardinality {
    pub(super) minimum: u128,
    pub(super) maximum: Option<u128>,
    pub(super) owner: u64,
}
impl Cardinality {
    pub fn new(minimum: i128, maximum: Option<i128>) -> Result<Self, BsedError> {
        if minimum < 0 || maximum.is_some_and(|maximum| maximum < 0) {
            return Err(BsedError::Evaluation(
                "cardinality bounds must be in 0..2^127-1".into(),
            ));
        }
        let minimum = minimum as u128;
        let maximum = maximum.map(|value| value as u128);
        if maximum.is_some_and(|maximum| minimum > maximum) {
            return Err(BsedError::Evaluation(
                "cardinality lower bound exceeds upper bound".into(),
            ));
        }
        Ok(Self {
            minimum,
            maximum,
            owner: 0,
        })
    }

    pub(crate) fn for_owner(
        owner: u64,
        minimum: i128,
        maximum: Option<i128>,
    ) -> Result<Self, BsedError> {
        let mut value = Self::new(minimum, maximum)?;
        value.owner = owner;
        Ok(value)
    }

    #[must_use]
    pub const fn minimum(self) -> u128 {
        self.minimum
    }

    #[must_use]
    pub const fn maximum(self) -> Option<u128> {
        self.maximum
    }

    pub(crate) const fn owner(self) -> u64 {
        self.owner
    }

    #[must_use]
    pub fn admits(self, count: u64) -> bool {
        let count = u128::from(count);
        count >= self.minimum && self.maximum.is_none_or(|maximum| count <= maximum)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WidthPolicy {
    Flexible,
    Preserve,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MatchExecution {
    pub matches: Vec<MatchRecord>,
    pub charge: BsedWorkCharge,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RewriteExecution {
    pub matches: Vec<MatchRecord>,
    pub edits: Vec<Edit>,
    pub output: Vec<u8>,
    pub charge: BsedWorkCharge,
}
/// One guarded edit with its exact selected arm.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GuardedEdit {
    pub arm_index: u64,
    pub edit: Edit,
}
/// Additional work owned by guarded dispatch.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct GuardedWorkCharge {
    pub core: BsedWorkCharge,
    pub guarded_arms: u64,
    pub guard_evaluations: u64,
}
/// Pure immutable rewrite result for a guarded rule.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GuardedRewriteExecution {
    pub matches: Vec<MatchRecord>,
    pub edits: Vec<GuardedEdit>,
    pub output: Vec<u8>,
    pub selected_arms: Vec<u64>,
    pub charge: GuardedWorkCharge,
}

#[allow(clippy::too_many_arguments)]
pub fn rewrite_rule(
    rule: &Rule,
    library: &PatternLibrary,
    input: &[u8],
    start: usize,
    end: usize,
    cardinality: Cardinality,
    width: WidthPolicy,
    bindings: &BTreeMap<String, BindingValue>,
    limits: BsedLimits,
) -> Result<RewriteExecution, BsedError> {
    rewrite_rule_with_target(
        rule,
        library,
        input,
        start,
        end,
        cardinality,
        width,
        bindings,
        limits,
        None,
        None,
    )
}
/// Rewrite with a rule expression plan compiled before execution.
#[allow(clippy::too_many_arguments)]
pub fn rewrite_rule_compiled(
    rule: &Rule,
    library: &PatternLibrary,
    input: &[u8],
    start: usize,
    end: usize,
    cardinality: Cardinality,
    width: WidthPolicy,
    bindings: &BTreeMap<String, BindingValue>,
    limits: BsedLimits,
    expressions: &CompiledExpressionPlan,
) -> Result<RewriteExecution, BsedError> {
    rewrite_rule_with_target_compiled(
        rule,
        library,
        input,
        start,
        end,
        cardinality,
        width,
        bindings,
        limits,
        None,
        None,
        expressions,
        &Default::default(),
    )
}

/// Rewrite with guarded emission arms.
///
/// Every candidate selects exactly one arm before any replacement bytes are
/// emitted. Existing single-emission entrypoints never call this function.
#[allow(clippy::too_many_arguments)]
pub fn rewrite_guarded_rule(
    rule: &Rule,
    library: &PatternLibrary,
    input: &[u8],
    start: usize,
    end: usize,
    cardinality: Cardinality,
    width: WidthPolicy,
    bindings: &BTreeMap<String, BindingValue>,
    limits: BsedLimits,
) -> Result<GuardedRewriteExecution, GuardedRewriteError> {
    let bool_bindings = bindings
        .iter()
        .filter_map(|(name, value)| matches!(value, BindingValue::Bool(_)).then_some(name.clone()))
        .collect();
    let expressions = CompiledGuardedExpressionPlan::compile(rule, library, &bool_bindings, false)?;
    rewrite_guarded_rule_compiled(
        rule,
        library,
        input,
        start,
        end,
        cardinality,
        width,
        bindings,
        limits,
        None,
        None,
        &expressions,
    )
}
#[allow(clippy::too_many_arguments)]
pub fn rewrite_guarded_rule_compiled(
    rule: &Rule,
    library: &PatternLibrary,
    input: &[u8],
    start: usize,
    end: usize,
    cardinality: Cardinality,
    width: WidthPolicy,
    bindings: &BTreeMap<String, BindingValue>,
    limits: BsedLimits,
    target: Option<&TargetFacts>,
    schema: Option<&RuleSchema>,
    expressions: &CompiledGuardedExpressionPlan,
) -> Result<GuardedRewriteExecution, GuardedRewriteError> {
    rewrite_guarded_rule_in(
        rule,
        library,
        input,
        start,
        end,
        cardinality,
        width,
        bindings,
        limits,
        target,
        schema,
        expressions,
        &Default::default(),
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn select_arm<'a>(
    start: u64,
    captures: impl Into<crate::CapturesRef<'a>>,
    bindings: &BTreeMap<String, BindingValue>,
    region_start: crate::expression_parser::RegionStart,
    target: Option<&TargetFacts>,
    schema: Option<&RuleSchema>,
    expressions: &CompiledGuardedExpressionPlan,
    guard_evaluations: &mut u64,
    limits: BsedLimits,
) -> Result<usize, GuardedRewriteError> {
    let captures = captures.into();
    let mut selected = Vec::new();
    let mut fallback = None;
    for (index, guard) in expressions.guards.iter().enumerate() {
        let Some(guard) = guard else {
            fallback = Some(index);
            continue;
        };
        add_external(
            guard_evaluations,
            limits.guard_evaluations,
            "guard_evaluations",
            1,
        )?;
        if evaluate_compiled_guard(
            &guard.expression,
            captures,
            bindings,
            region_start,
            target,
            schema,
            "expected Bool",
        )? {
            selected.push(index);
        }
    }
    let selected = match selected.as_slice() {
        [selected] => *selected,
        [] if fallback.is_some() => fallback.expect("checked fallback"),
        [] => {
            return Err(GuardedRewriteError::ArmAbsent { start });
        }
        _ => {
            return Err(GuardedRewriteError::ArmAmbiguous {
                start,
                arms: selected
                    .into_iter()
                    .map(|index| u64::try_from(index).unwrap_or(u64::MAX))
                    .collect(),
            });
        }
    };
    Ok(selected)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn rewrite_guarded_rule_in(
    rule: &Rule,
    library: &PatternLibrary,
    input: &[u8],
    start: usize,
    end: usize,
    cardinality: Cardinality,
    width: WidthPolicy,
    bindings: &BTreeMap<String, BindingValue>,
    limits: BsedLimits,
    target: Option<&TargetFacts>,
    schema: Option<&RuleSchema>,
    expressions: &CompiledGuardedExpressionPlan,
    layout: &crate::pattern_library::ScanLayout,
) -> Result<GuardedRewriteExecution, GuardedRewriteError> {
    let arms = guarded_arms(rule)?;
    let guarded_arms = u64::try_from(arms.len()).unwrap_or(u64::MAX);
    if guarded_arms > limits.guarded_arms {
        return Err(BsedError::ResourceLimit {
            name: "guarded_arms",
            configured: limits.guarded_arms,
            required: guarded_arms,
        }
        .into());
    }
    let execution = match_rule_with_target_compiled(
        rule,
        library,
        input,
        start,
        end,
        cardinality,
        bindings,
        limits,
        target,
        schema,
        &expressions.base,
        layout,
    )?;
    for pair in execution.matches.windows(2) {
        let left_end = pair[0]
            .file_offset
            .checked_add(pair[0].length)
            .ok_or(BsedError::Range)?;
        if left_end > pair[1].file_offset {
            return Err(BsedError::EditOverlap {
                first_start: pair[0].file_offset,
                first_end: left_end,
                second_start: pair[1].file_offset,
                second_end: pair[1].file_offset + pair[1].length,
            }
            .into());
        }
    }

    let mut guard_evaluations = 0_u64;
    let mut selected_arms = Vec::with_capacity(execution.matches.len());
    for candidate in &execution.matches {
        let selected = select_arm(
            candidate.file_offset,
            &candidate.captures,
            bindings,
            layout.region_start(start),
            target,
            schema,
            expressions,
            &mut guard_evaluations,
            limits,
        )?;
        selected_arms.push(
            u64::try_from(selected).map_err(|_| BsedError::ResourceLimit {
                name: "items",
                configured: limits.items,
                required: u64::MAX,
            })?,
        );
    }

    let mut charge = execution.charge;
    let mut edits = Vec::new();
    let mut output = Vec::with_capacity(input.len());
    let mut input_end = 0;
    for (candidate, selected) in execution.matches.iter().zip(&selected_arms) {
        let arm_index = usize::try_from(*selected).map_err(|_| BsedError::Range)?;
        let arm = &arms[arm_index];
        let first = candidate.file_offset as usize;
        output.extend_from_slice(input.get(input_end..first).ok_or(BsedError::Range)?);
        let mut replacement = emit(
            &arm.emission,
            &candidate.captures,
            bindings,
            layout.region_start(start),
            layout
                .origin
                .checked_add(output.len() as u64)
                .ok_or(BsedError::Range)?,
            target,
            schema,
            &expressions.arms[arm_index],
        )?;
        if matches!(width, WidthPolicy::Preserve)
            && replacement.len() < candidate.length as usize
            && let Some(architecture) = arm.emission.iter().find_map(|item| match item {
                Emission::Assembly { architecture, .. } => Some(architecture.as_str()),
                _ => None,
            })
        {
            let architecture = crate::assembly::Architecture::parse(architecture)
                .map_err(|error| BsedError::Evaluation(error.to_string()))?;
            replacement.extend_from_slice(
                &crate::assembly::fill(architecture, candidate.length as usize - replacement.len())
                    .map_err(|error| BsedError::Evaluation(error.to_string()))?,
            );
        }
        add_external(
            &mut charge.emitted_bytes,
            limits.emitted_bytes,
            "emitted_bytes",
            replacement.len() as u64,
        )?;
        if matches!(width, WidthPolicy::Preserve) && replacement.len() as u64 != candidate.length {
            return Err(BsedError::ReplacementSize {
                start: candidate.file_offset,
                expected: candidate.length,
                actual: replacement.len() as u64,
            }
            .into());
        }
        if replacement.len() as u64 > candidate.length {
            add_external(
                &mut charge.output_growth_bytes,
                limits.output_growth_bytes,
                "output_growth_bytes",
                replacement.len() as u64 - candidate.length,
            )?;
        }
        input_end = first
            .checked_add(candidate.length as usize)
            .ok_or(BsedError::Range)?;
        let before = input.get(first..input_end).ok_or(BsedError::Range)?;
        output.extend_from_slice(&replacement);
        if before != replacement.as_slice() {
            edits.push(GuardedEdit {
                arm_index: *selected,
                edit: Edit {
                    file_start: candidate.file_offset,
                    before: before.to_vec(),
                    after: replacement,
                },
            });
        }
    }
    output.extend_from_slice(&input[input_end..]);
    Ok(GuardedRewriteExecution {
        matches: execution.matches,
        edits,
        output,
        selected_arms,
        charge: GuardedWorkCharge {
            core: charge,
            guarded_arms,
            guard_evaluations,
        },
    })
}

#[allow(clippy::too_many_arguments)]
pub(super) fn rewrite_rule_with_target(
    rule: &Rule,
    library: &PatternLibrary,
    input: &[u8],
    start: usize,
    end: usize,
    cardinality: Cardinality,
    width: WidthPolicy,
    bindings: &BTreeMap<String, BindingValue>,
    limits: BsedLimits,
    target: Option<&TargetFacts>,
    schema: Option<&RuleSchema>,
) -> Result<RewriteExecution, BsedError> {
    let expressions = CompiledExpressionPlan::compile(rule, library)?;
    rewrite_rule_with_target_compiled(
        rule,
        library,
        input,
        start,
        end,
        cardinality,
        width,
        bindings,
        limits,
        target,
        schema,
        &expressions,
        &Default::default(),
    )
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn rewrite_rule_with_target_compiled(
    rule: &Rule,
    library: &PatternLibrary,
    input: &[u8],
    start: usize,
    end: usize,
    cardinality: Cardinality,
    width: WidthPolicy,
    bindings: &BTreeMap<String, BindingValue>,
    limits: BsedLimits,
    target: Option<&TargetFacts>,
    schema: Option<&RuleSchema>,
    expressions: &CompiledExpressionPlan,
    layout: &crate::pattern_library::ScanLayout,
) -> Result<RewriteExecution, BsedError> {
    let execution = match_rule_with_target_compiled(
        rule,
        library,
        input,
        start,
        end,
        cardinality,
        bindings,
        limits,
        target,
        schema,
        expressions,
        layout,
    )?;
    materialize_matches(
        input,
        execution,
        width,
        limits,
        |candidate, output_start| {
            let emission = ordinary_emission(rule)?;
            let mut replacement = emit(
                emission,
                &candidate.captures,
                bindings,
                layout.region_start(start),
                layout
                    .origin
                    .checked_add(output_start)
                    .ok_or(BsedError::Range)?,
                target,
                schema,
                expressions,
            )?;
            if matches!(width, WidthPolicy::Preserve)
                && replacement.len() < candidate.length as usize
                && let Some(architecture) = emission.iter().find_map(|item| match item {
                    Emission::Assembly { architecture, .. } => Some(architecture.as_str()),
                    _ => None,
                })
            {
                let architecture = crate::assembly::Architecture::parse(architecture)
                    .map_err(|error| BsedError::Evaluation(error.to_string()))?;
                let padding = crate::assembly::fill(
                    architecture,
                    candidate.length as usize - replacement.len(),
                )
                .map_err(|error| BsedError::Evaluation(error.to_string()))?;
                replacement.extend_from_slice(&padding);
            }
            Ok(replacement)
        },
    )
}

/// Apply emissions selected against the original snapshot. The callback also
/// receives the final output offset, including earlier size changes.
pub(crate) fn materialize_matches(
    input: &[u8],
    mut execution: MatchExecution,
    width: WidthPolicy,
    limits: BsedLimits,
    mut replacement_for: impl FnMut(&MatchRecord, u64) -> Result<Vec<u8>, BsedError>,
) -> Result<RewriteExecution, BsedError> {
    for pair in execution.matches.windows(2) {
        let left_end = pair[0]
            .file_offset
            .checked_add(pair[0].length)
            .ok_or(BsedError::Range)?;
        if left_end > pair[1].file_offset {
            return Err(BsedError::EditOverlap {
                first_start: pair[0].file_offset,
                first_end: left_end,
                second_start: pair[1].file_offset,
                second_end: pair[1].file_offset + pair[1].length,
            });
        }
    }
    let mut edits = Vec::new();
    let (mut input_end, mut output_end) = (0u64, 0u64);
    for candidate in &execution.matches {
        let output_start = output_end
            .checked_add(candidate.file_offset - input_end)
            .ok_or(BsedError::Range)?;
        let replacement = replacement_for(candidate, output_start)?;
        input_end = candidate
            .file_offset
            .checked_add(candidate.length)
            .ok_or(BsedError::Range)?;
        output_end = output_start
            .checked_add(replacement.len() as u64)
            .ok_or(BsedError::Range)?;
        add_external(
            &mut execution.charge.emitted_bytes,
            limits.emitted_bytes,
            "emitted_bytes",
            replacement.len() as u64,
        )?;
        if matches!(width, WidthPolicy::Preserve) && replacement.len() as u64 != candidate.length {
            return Err(BsedError::ReplacementSize {
                start: candidate.file_offset,
                expected: candidate.length,
                actual: replacement.len() as u64,
            });
        }
        if replacement.len() as u64 > candidate.length {
            add_external(
                &mut execution.charge.output_growth_bytes,
                limits.output_growth_bytes,
                "output_growth_bytes",
                replacement.len() as u64 - candidate.length,
            )?;
        }
        let first = candidate.file_offset as usize;
        let last = first
            .checked_add(candidate.length as usize)
            .ok_or(BsedError::Range)?;
        let before = input.get(first..last).ok_or(BsedError::Range)?.to_vec();
        if before != replacement {
            edits.push(Edit {
                file_start: candidate.file_offset,
                before,
                after: replacement,
            });
        }
    }
    let output = apply_non_overlapping(input, &edits)
        .ok_or_else(|| BsedError::Evaluation("edit_overlap".into()))?;
    Ok(RewriteExecution {
        matches: execution.matches,
        edits,
        output,
        charge: execution.charge,
    })
}

#[allow(clippy::too_many_arguments)]
pub(super) fn emit_into<'a>(
    emissions: &[Emission],
    captures: impl Into<crate::CapturesRef<'a>>,
    bindings: &BTreeMap<String, BindingValue>,
    region_start: crate::expression_parser::RegionStart,
    // Absolute output offset where this replacement starts.
    at: u64,
    target: Option<&TargetFacts>,
    schema: Option<&RuleSchema>,
    expressions: &CompiledExpressionPlan,
    output: &mut Vec<u8>,
) -> Result<(), BsedError> {
    let captures = captures.into();
    let start_len = output.len();
    for emission in emissions {
        match emission {
            Emission::Capture(name) => {
                if let Some(capture) = captures.get(name.strip_suffix(".bytes").unwrap_or(name)) {
                    output.extend_from_slice(capture.bytes);
                } else if let Some(BindingValue::Bytes(bytes)) = bindings.get(name) {
                    output.extend_from_slice(bytes);
                } else {
                    return Err(BsedError::UnknownCapture(name.clone()));
                }
            }
            Emission::Bytes(bytes) => output.extend_from_slice(bytes),
            Emission::EncodedString { value, encoding } => {
                output.extend_from_slice(&encoding.encode(value)?);
            }
            Emission::Assembly { program, .. } => {
                let program = program
                    .as_ref()
                    .ok_or_else(|| BsedError::Evaluation("unresolved assembly emission".into()))?;
                crate::assembly::emit_program_first_into(
                    program,
                    |name| {
                        crate::value_model::lookup_assembly_value(captures, bindings, None, name)
                    },
                    Some(
                        at.checked_add((output.len() - start_len) as u64)
                            .ok_or(BsedError::Range)?,
                    ),
                    output,
                )
                .map_err(|error| BsedError::Evaluation(error.to_string()))?;
            }
            Emission::Scalar { expression, kind } => output.extend_from_slice(&encode_scalar(
                evaluate(
                    expression,
                    captures,
                    bindings,
                    region_start,
                    target,
                    schema,
                    expressions,
                )?
                .into_int()?,
                *kind,
            )?),
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub(super) fn emit<'a>(
    emissions: &[Emission],
    captures: impl Into<crate::CapturesRef<'a>>,
    bindings: &BTreeMap<String, BindingValue>,
    region_start: crate::expression_parser::RegionStart,
    // Absolute output offset where this replacement starts.
    at: u64,
    target: Option<&TargetFacts>,
    schema: Option<&RuleSchema>,
    expressions: &CompiledExpressionPlan,
) -> Result<Vec<u8>, BsedError> {
    let mut output = Vec::new();
    emit_into(
        emissions,
        captures,
        bindings,
        region_start,
        at,
        target,
        schema,
        expressions,
        &mut output,
    )?;
    Ok(output)
}

pub(super) fn apply_non_overlapping(input: &[u8], edits: &[Edit]) -> Option<Vec<u8>> {
    let mut cursor = 0;
    let mut output = Vec::new();
    for edit in edits {
        let start = edit.file_start as usize;
        let end = start.checked_add(edit.before.len())?;
        if start < cursor || input.get(start..end) != Some(edit.before.as_slice()) {
            return None;
        }
        output.extend_from_slice(&input[cursor..start]);
        output.extend_from_slice(&edit.after);
        cursor = end;
    }
    output.extend_from_slice(&input[cursor..]);
    Some(output)
}
