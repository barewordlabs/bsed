//! Expression parser.

#[cfg(feature = "test-instrumentation")]
use super::Cell;
use super::{
    Atom, BTreeMap, BTreeSet, BindingValue, BsedError, Capture, Deserialize, Emission,
    EngineCapture, Pattern, PatternLibrary, ProgramStatement, Repetition, RewriteArm, Rule,
    RuleBody, RuleSchema, Runtime, Serialize, StringEncoding, TargetFacts, TargetMemberSchema,
    Value, apply_operator, arithmetic_failure, capture_value, fact_value, host_operator,
    precedence, resolve_declared_constant, resolve_name, target_unavailable, value_for_host_type,
};
#[cfg(feature = "test-instrumentation")]
use crate::EXPRESSION_PARSER_INVOCATIONS;

/// Return the number of Bsed expression-parser invocations on this thread.
///
/// This diagnostic hook exists so embedding regressions can prove that a
/// retained module tree is executed without reparsing authored expressions.
#[cfg(feature = "test-instrumentation")]
#[doc(hidden)]
#[must_use]
pub fn expression_parser_invocation_count() -> u64 {
    EXPRESSION_PARSER_INVOCATIONS.with(Cell::get)
}

/// Parsed expressions belonging to one rule and its closed named-pattern
/// library. The source spelling is retained only as a stable lookup key.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CompiledExpressionPlan {
    pub(super) expressions: BTreeMap<String, CompiledExpression>,
}
impl CompiledExpressionPlan {
    /// Compile every expression reachable from a rule and its closed pattern library.
    pub fn compile(rule: &Rule, library: &PatternLibrary) -> Result<Self, BsedError> {
        Self::compile_with(rule, library, CompiledExpression::compile)
    }

    /// Compile every reachable expression while retaining its authored source as
    /// the lookup key. Hosts can use this to lower target projections into
    /// immutable bindings without reparsing expressions during execution.
    pub fn compile_with(
        rule: &Rule,
        library: &PatternLibrary,
        mut compile: impl FnMut(&str) -> Result<CompiledExpression, BsedError>,
    ) -> Result<Self, BsedError> {
        let mut plan = Self::default();
        plan.add_rule_with(rule, &mut compile)?;
        for entry in library.patterns.values() {
            plan.add_rule_with(&entry.rule, &mut compile)?;
        }
        Ok(plan)
    }

    /// Project a rule and its closed library from expression trees retained by
    /// the syntax session. Missing expressions reject instead of falling back
    /// to the source parser.
    pub fn from_retained(
        rule: &Rule,
        library: &PatternLibrary,
        retained: &Self,
    ) -> Result<Self, BsedError> {
        Self::compile_with(rule, library, |source| retained.get(source).cloned())
    }

    /// Merge another syntax-session-owned plan into this closed retained set.
    /// Identical authored spellings must denote the same parsed expression.
    pub fn merge_retained(&mut self, retained: &Self) -> Result<(), BsedError> {
        for (source, expression) in &retained.expressions {
            if let Some(existing) = self.expressions.get(source) {
                if existing != expression {
                    return Err(BsedError::SourceExpression(format!(
                        "retained expression `{source}` has conflicting trees"
                    )));
                }
            } else {
                self.expressions.insert(source.clone(), expression.clone());
            }
        }
        Ok(())
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.expressions.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.expressions.is_empty()
    }

    pub(super) fn get(&self, source: &str) -> Result<&CompiledExpression, BsedError> {
        self.expressions.get(source).ok_or_else(|| {
            BsedError::SourceExpression(format!("compiled expression plan is missing `{source}`"))
        })
    }

    pub(super) fn add_with(
        &mut self,
        source: &str,
        compile: &mut impl FnMut(&str) -> Result<CompiledExpression, BsedError>,
    ) -> Result<(), BsedError> {
        if !self.expressions.contains_key(source) {
            self.expressions.insert(source.to_owned(), compile(source)?);
        }
        Ok(())
    }

    pub(super) fn add_rule_with(
        &mut self,
        rule: &Rule,
        compile: &mut impl FnMut(&str) -> Result<CompiledExpression, BsedError>,
    ) -> Result<(), BsedError> {
        self.add_pattern_with(&rule.pattern, compile)?;
        if let Some(predicate) = &rule.predicate {
            self.add_with(predicate, compile)?;
        }
        if let RuleBody::Guarded { arms } = &rule.body {
            for arm in arms {
                if let Some(guard) = &arm.guard {
                    self.add_with(guard, compile)?;
                }
            }
        }
        for emissions in rule_emission_groups(rule) {
            for emission in emissions {
                if let Emission::Scalar { expression, .. } = emission {
                    self.add_with(expression, compile)?;
                }
            }
        }
        Ok(())
    }

    pub(super) fn add_pattern_with(
        &mut self,
        pattern: &Pattern,
        compile: &mut impl FnMut(&str) -> Result<CompiledExpression, BsedError>,
    ) -> Result<(), BsedError> {
        for sequence in &pattern.alternatives {
            for term in sequence {
                if let Repetition::Expression(expression) = &term.repetition {
                    self.add_with(expression, compile)?;
                }
                match &term.atom {
                    Atom::Computed { expression, .. } => self.add_with(expression, compile)?,
                    Atom::Named(reference) => {
                        for argument in &reference.arguments {
                            self.add_with(&argument.expression, compile)?;
                        }
                    }
                    Atom::Group(pattern) | Atom::Assertion { pattern, .. } => {
                        self.add_pattern_with(pattern, compile)?;
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }
}

/// Retained expression plans for one guarded rule.
#[derive(Clone, Debug)]
pub struct CompiledGuardedExpressionPlan {
    pub(super) base: CompiledExpressionPlan,
    pub(super) guards: Vec<Option<CompiledExpression>>,
    pub(super) arms: Vec<CompiledExpressionPlan>,
}
impl CompiledGuardedExpressionPlan {
    /// Compile every match, guard, and emission expression exactly once.
    pub fn compile(
        rule: &Rule,
        library: &PatternLibrary,
        bool_bindings: &BTreeSet<String>,
        allow_target: bool,
    ) -> Result<Self, BsedError> {
        Self::compile_with(
            rule,
            library,
            bool_bindings,
            allow_target,
            CompiledExpression::compile,
        )
    }

    /// Compile every guarded expression with a host-owned expression
    /// compiler while retaining the authored source as the lookup key.
    pub fn compile_with(
        rule: &Rule,
        library: &PatternLibrary,
        bool_bindings: &BTreeSet<String>,
        allow_target: bool,
        mut compile: impl FnMut(&str) -> Result<CompiledExpression, BsedError>,
    ) -> Result<Self, BsedError> {
        let arms = guarded_arms(rule)?;
        if arms.len() < 2 {
            return Err(BsedError::SourceExpression(
                "guarded rewrite requires at least two arms".into(),
            ));
        }
        validate_rule_expressions(rule, allow_target)?;
        let base = CompiledExpressionPlan::compile_with(rule, library, &mut compile)?;
        let mut guards = Vec::with_capacity(arms.len());
        let mut arm_plans = Vec::with_capacity(arms.len());
        for arm in arms {
            let guard = arm.guard.as_deref().map(&mut compile).transpose()?;
            if let Some(guard) = &guard
                && !expression_produces_bool(&guard.expression, bool_bindings)
            {
                return Err(BsedError::SourceExpression(format!(
                    "guarded rewrite arm expression `{}` is not statically Bool",
                    guard.source()
                )));
            }
            let arm_rule = Rule {
                terms: rule.terms.clone(),
                pattern: rule.pattern.clone(),
                predicate: None,
                body: RuleBody::Emission {
                    emission: arm.emission.clone(),
                },
            };
            validate_rule_expressions(&arm_rule, allow_target)?;
            arm_plans.push(CompiledExpressionPlan::compile_with(
                &arm_rule,
                library,
                &mut compile,
            )?);
            guards.push(guard);
        }
        Ok(Self {
            base,
            guards,
            arms: arm_plans,
        })
    }

    /// Build a guarded execution plan exclusively from syntax-session-owned
    /// expression trees. This entry point never invokes the source parser.
    pub fn from_retained(
        rule: &Rule,
        library: &PatternLibrary,
        bool_bindings: &BTreeSet<String>,
        allow_target: bool,
        retained: &CompiledExpressionPlan,
    ) -> Result<Self, BsedError> {
        let arms = guarded_arms(rule)?;
        if arms.len() < 2 {
            return Err(BsedError::SourceExpression(
                "guarded rewrite requires at least two arms".into(),
            ));
        }
        validate_rule_expressions(rule, allow_target)?;
        let base = CompiledExpressionPlan::from_retained(rule, library, retained)?;
        let mut guards = Vec::with_capacity(arms.len());
        let mut arm_plans = Vec::with_capacity(arms.len());
        for arm in arms {
            let guard = arm
                .guard
                .as_deref()
                .map(|source| retained.get(source).cloned())
                .transpose()?;
            if let Some(guard) = &guard
                && !expression_produces_bool(&guard.expression, bool_bindings)
            {
                return Err(BsedError::SourceExpression(format!(
                    "guarded rewrite arm expression `{}` is not statically Bool",
                    guard.source()
                )));
            }
            let arm_rule = Rule {
                terms: rule.terms.clone(),
                pattern: rule.pattern.clone(),
                predicate: None,
                body: RuleBody::Emission {
                    emission: arm.emission.clone(),
                },
            };
            validate_rule_expressions(&arm_rule, allow_target)?;
            arm_plans.push(CompiledExpressionPlan::from_retained(
                &arm_rule, library, retained,
            )?);
            guards.push(guard);
        }
        Ok(Self {
            base,
            guards,
            arms: arm_plans,
        })
    }

    #[must_use]
    pub fn guard_count(&self) -> usize {
        self.guards.iter().flatten().count()
    }

    #[must_use]
    pub fn expression_count(&self) -> usize {
        self.base.len()
            + self.guards.iter().flatten().count()
            + self
                .arms
                .iter()
                .map(CompiledExpressionPlan::len)
                .sum::<usize>()
    }
}
impl Runtime<'_> {
    pub(super) fn add(&mut self, name: &'static str, amount: u64) -> Result<(), BsedError> {
        let (counter, limit) = match name {
            "matcher_steps" => (&mut self.charge.matcher_steps, self.limits.matcher_steps),
            "candidates" => (&mut self.charge.candidates, self.limits.candidates),
            "capture_bytes" => (&mut self.charge.capture_bytes, self.limits.capture_bytes),
            "emitted_bytes" => (&mut self.charge.emitted_bytes, self.limits.emitted_bytes),
            "output_growth_bytes" => (
                &mut self.charge.output_growth_bytes,
                self.limits.output_growth_bytes,
            ),
            "items" => (&mut self.charge.items, self.limits.items),
            _ => {
                return Err(BsedError::Evaluation(format!(
                    "unknown work counter `{name}`"
                )));
            }
        };
        let required = counter
            .checked_add(amount)
            .ok_or(BsedError::ResourceLimit {
                name,
                configured: limit,
                required: u64::MAX,
            })?;
        if required > limit {
            return Err(BsedError::ResourceLimit {
                name,
                configured: limit,
                required,
            });
        }
        *counter = required;
        Ok(())
    }

    pub(super) fn step_branch(&mut self) -> Result<(), BsedError> {
        self.add("matcher_steps", 1)?;
        let next = self.boundary_branches.saturating_add(1);
        if next > self.boundary_branch_limit {
            return Err(BsedError::ResourceLimit {
                name: "matcher_steps",
                configured: self.boundary_branch_limit,
                required: next,
            });
        }
        self.boundary_branches = next;
        if next > crate::pattern_library::BACKTRACK_PER_BOUNDARY_FREE {
            self.step_ambiguous_split()?;
        }
        Ok(())
    }

    /// Charge a true ambiguous backtracking split (overlapping alternation arms
    /// or multi-state repetition fanout) directly against the cumulative
    /// backtrack budget with no per-boundary free pass.
    pub(super) fn step_ambiguous_split(&mut self) -> Result<(), BsedError> {
        self.charge_ambiguous_splits(1)
    }

    pub(super) fn charge_ambiguous_splits(&mut self, amount: u64) -> Result<(), BsedError> {
        let cum = self.cumulative_backtrack.saturating_add(amount);
        if cum > self.cumulative_backtrack_limit {
            return Err(BsedError::ResourceLimit {
                name: "matcher_steps",
                configured: self.cumulative_backtrack_limit,
                required: cum,
            });
        }
        self.cumulative_backtrack = cum;
        Ok(())
    }

    /// Account for actual bytes scanned by a fast-path repetition run or
    /// terminator search. Accumulates sub-16 and sub-256 remainders so there
    /// is no cliff at `254` vs `255`. Rescans (cache eviction, backward jumps,
    /// or reverse/chained scans) and monotonic scan amplification beyond the
    /// per-region allowance charge `cumulative_backtrack` smoothly.
    pub(super) fn charge_scan_work(
        &mut self,
        bytes: u64,
        is_rescan: bool,
    ) -> Result<(), BsedError> {
        if bytes == 0 {
            return Ok(());
        }
        let step_total = self.scan_step_rem.saturating_add(bytes);
        let steps = step_total / 16;
        self.scan_step_rem = step_total % 16;
        if steps > 0 {
            self.add("matcher_steps", steps)?;
        }
        let backtrack_bytes = if is_rescan {
            bytes
        } else {
            let prev = self.monotonic_scan_bytes;
            let next = prev.saturating_add(bytes);
            self.monotonic_scan_bytes = next;
            if next > self.monotonic_scan_allowance {
                next - prev.max(self.monotonic_scan_allowance)
            } else {
                0
            }
        };
        if backtrack_bytes > 0 {
            self.charge_rescan_splits(backtrack_bytes)?;
        }
        Ok(())
    }

    pub(super) fn charge_rescan_splits(&mut self, bytes: u64) -> Result<(), BsedError> {
        if bytes == 0 {
            return Ok(());
        }
        let split_total = self.scan_split_rem.saturating_add(bytes);
        let splits = split_total / 256;
        self.scan_split_rem = split_total % 256;
        if splits > 0 {
            self.charge_ambiguous_splits(splits)?;
        }
        Ok(())
    }
}

pub(super) fn expression_produces_bool(
    expression: &Expression,
    bool_bindings: &BTreeSet<String>,
) -> bool {
    match expression {
        Expression::Literal(Value::Bool(_)) => true,
        Expression::Name(name) => bool_bindings.contains(name),
        Expression::Unary {
            operator: "!",
            value,
        } => expression_produces_bool(value, bool_bindings),
        Expression::Binary {
            operator: "&&" | "||",
            left,
            right,
        } => {
            expression_produces_bool(left, bool_bindings)
                && expression_produces_bool(right, bool_bindings)
        }
        Expression::Binary { operator, .. } => {
            matches!(*operator, "==" | "!=" | "<" | "<=" | ">" | ">=" | "in")
        }
        _ => false,
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum ExprToken {
    Null,
    Float(super::HostValue),
    Int(i128),
    Bool(bool),
    String(String),
    Bytes(Vec<u8>),
    Name(String),
    Dot,
    LParen,
    RParen,
    LBracket,
    RBracket,
    Comma,
    Colon,
    Range,
    Op(&'static str),
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum Expression {
    IntegerContext {
        ty: crate::IntegerType,
        value: Box<Self>,
    },
    Literal(Value),
    Name(String),
    Conditional {
        condition: Box<Self>,
        then_value: Box<Self>,
        else_value: Box<Self>,
    },
    Let {
        binding: String,
        value: Box<Self>,
        body: Box<Self>,
    },
    Program {
        statements: Vec<ProgramStatement<Self>>,
        result: Box<Self>,
    },
    Fold {
        index: String,
        state: String,
        count: Box<Self>,
        initial: Box<Self>,
        maximum: u16,
        condition: Option<Box<Self>>,
        body: Box<Self>,
    },
    Match {
        value: Box<Self>,
        arms: Vec<(HostMatchPattern, Self)>,
    },
    Unary {
        operator: &'static str,
        value: Box<Expression>,
    },
    Binary {
        operator: &'static str,
        left: Box<Expression>,
        right: Box<Expression>,
    },
    List(Vec<Expression>),
    Variant {
        value_type: Box<super::HostType>,
        variant: String,
        fields: Vec<(String, Expression)>,
    },
    Member {
        receiver: Box<Expression>,
        name: String,
    },
    Call {
        callee: Box<Expression>,
        arguments: Vec<(String, Expression)>,
    },
    ListAt {
        receiver: Box<Self>,
        index: Box<Self>,
    },
    Slice {
        receiver: Box<Expression>,
        start: Box<Expression>,
        end: Box<Expression>,
    },
}

/// Retained host-expression tree supplied by an embedding language that has
/// already parsed its source. This is the only non-text entry point into the
/// Bsed evaluator; it deliberately mirrors the evaluator's closed expression
/// algebra so an embedding does not need to serialize and reparse expressions.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum HostExpressionAst {
    IntegerContext {
        ty: crate::IntegerType,
        value: Box<Self>,
    },
    Null,
    F32(u32),
    F64(u64),
    Int(i128),
    Bool(bool),
    String(String),
    Bytes(Vec<u8>),
    Name(String),
    Conditional {
        condition: Box<Self>,
        then_value: Box<Self>,
        else_value: Box<Self>,
    },
    Let {
        binding: String,
        value: Box<Self>,
        body: Box<Self>,
    },
    Program {
        statements: Vec<ProgramStatement<Self>>,
        result: Box<Self>,
    },
    Fold {
        index: String,
        state: String,
        count: Box<Self>,
        initial: Box<Self>,
        maximum: u16,
        condition: Option<Box<Self>>,
        body: Box<Self>,
    },
    Match {
        value: Box<Self>,
        arms: Vec<(HostMatchPattern, Self)>,
    },
    Unary {
        operator: String,
        value: Box<Self>,
    },
    Binary {
        operator: String,
        left: Box<Self>,
        right: Box<Self>,
    },
    List(Vec<Self>),
    Variant {
        value_type: Box<super::HostType>,
        variant: String,
        fields: Vec<(String, Self)>,
    },
    Member {
        receiver: Box<Self>,
        name: String,
    },
    Call {
        callee: Box<Self>,
        arguments: Vec<(String, Self)>,
    },
    ListAt {
        receiver: Box<Self>,
        index: Box<Self>,
    },
    Slice {
        receiver: Box<Self>,
        start: Box<Self>,
        end: Box<Self>,
    },
}

/// Patterns supplied by a type-checked embedding language. Payload labels may
/// be positional; their order follows the retained closed variant schema.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum HostMatchPattern {
    Wildcard,
    Int(i128),
    Bool(bool),
    String(String),
    Variant {
        owner: String,
        variant: String,
        fields: Vec<(Option<String>, String)>,
    },
}
impl HostMatchPattern {
    fn bindings(&self) -> impl Iterator<Item = &String> {
        let fields: &[(Option<String>, String)] = match self {
            Self::Variant { fields, .. } => fields,
            _ => &[],
        };
        fields.iter().map(|(_, binding)| binding)
    }
    fn select(&self, value: &Value) -> Result<Option<BTreeMap<String, Value>>, BsedError> {
        let mut bindings = BTreeMap::new();
        let matches = match (self, value) {
            (Self::Wildcard, _) => true,
            (Self::Int(a), Value::Int(b) | Value::IntegerLiteral(b)) => a == b,
            (Self::Int(a), Value::Integer(b)) => *a == b.value,
            (Self::Bool(a), Value::Bool(b)) => a == b,
            (Self::String(a), Value::String(b, _)) => a == b,
            (
                Self::Variant {
                    owner,
                    variant,
                    fields: patterns,
                },
                Value::Variant {
                    value_type,
                    variant: actual,
                    fields,
                },
            ) => {
                let super::HostType::Variant { name, variants } = value_type.as_ref() else {
                    return Err(BsedError::Evaluation(
                        "owned match lost its variant type".into(),
                    ));
                };
                if owner != name || variant != actual {
                    return Ok(None);
                }
                let layout = variants
                    .get(actual)
                    .ok_or_else(|| BsedError::Evaluation("unknown owned match variant".into()))?;
                if patterns.len() != layout.len() {
                    return Err(BsedError::Evaluation(
                        "owned match has an incorrect payload count".into(),
                    ));
                }
                for ((label, binding), (field, _)) in patterns.iter().zip(layout) {
                    if label.as_ref().is_some_and(|label| label != field) {
                        return Err(BsedError::Evaluation(
                            "owned match payload label differs from its schema".into(),
                        ));
                    }
                    let value = fields.get(field).ok_or_else(|| {
                        BsedError::Evaluation("owned match payload is absent".into())
                    })?;
                    if bindings.insert(binding.clone(), value.clone()).is_some() {
                        return Err(BsedError::Evaluation(
                            "owned match repeats a payload binding".into(),
                        ));
                    }
                }
                true
            }
            _ => false,
        };
        Ok(matches.then_some(bindings))
    }
}
impl HostExpressionAst {
    pub(super) fn into_expression(self) -> Result<Expression, BsedError> {
        Ok(match self {
            Self::IntegerContext { ty, value } => {
                ty.validate()?;
                Expression::IntegerContext {
                    ty,
                    value: Box::new(value.into_expression()?),
                }
            }
            Self::Null => Expression::Literal(Value::Null),
            Self::F32(value) => Expression::Literal(Value::F32(value)),
            Self::F64(value) => Expression::Literal(Value::F64(value)),
            Self::Int(value) => Expression::Literal(Value::IntegerLiteral(value)),
            Self::Bool(value) => Expression::Literal(Value::Bool(value)),
            Self::String(value) => Expression::Literal(Value::String(value, false)),
            Self::Bytes(value) => Expression::Literal(Value::Bytes(value.into())),
            Self::Name(value) => Expression::Name(value),
            Self::Conditional {
                condition,
                then_value,
                else_value,
            } => Expression::Conditional {
                condition: Box::new(condition.into_expression()?),
                then_value: Box::new(then_value.into_expression()?),
                else_value: Box::new(else_value.into_expression()?),
            },
            Self::Let {
                binding,
                value,
                body,
            } => Expression::Let {
                binding,
                value: Box::new(value.into_expression()?),
                body: Box::new(body.into_expression()?),
            },
            Self::Program { statements, result } => Expression::Program {
                statements: statements
                    .into_iter()
                    .map(|statement| statement.try_map(&mut Self::into_expression))
                    .collect::<Result<_, _>>()?,
                result: Box::new(result.into_expression()?),
            },
            Self::Fold {
                index,
                state,
                count,
                initial,
                maximum,
                condition,
                body,
            } => Expression::Fold {
                index,
                state,
                count: Box::new(count.into_expression()?),
                initial: Box::new(initial.into_expression()?),
                maximum,
                condition: condition
                    .map(|value| value.into_expression().map(Box::new))
                    .transpose()?,
                body: Box::new(body.into_expression()?),
            },
            Self::Match { value, arms } => Expression::Match {
                value: Box::new(value.into_expression()?),
                arms: arms
                    .into_iter()
                    .map(|(pattern, body)| Ok((pattern, body.into_expression()?)))
                    .collect::<Result<_, BsedError>>()?,
            },
            Self::Unary { operator, value } => Expression::Unary {
                operator: host_operator(&operator)?,
                value: Box::new(value.into_expression()?),
            },
            Self::Binary {
                operator,
                left,
                right,
            } => Expression::Binary {
                operator: host_operator(&operator)?,
                left: Box::new(left.into_expression()?),
                right: Box::new(right.into_expression()?),
            },
            Self::List(values) => Expression::List(
                values
                    .into_iter()
                    .map(Self::into_expression)
                    .collect::<Result<_, _>>()?,
            ),
            Self::Variant {
                value_type,
                variant,
                fields,
            } => Expression::Variant {
                value_type,
                variant,
                fields: fields
                    .into_iter()
                    .map(|(name, value)| Ok((name, value.into_expression()?)))
                    .collect::<Result<_, BsedError>>()?,
            },
            Self::Member { receiver, name } => Expression::Member {
                receiver: Box::new(receiver.into_expression()?),
                name,
            },
            Self::Call { callee, arguments } => Expression::Call {
                callee: Box::new(callee.into_expression()?),
                arguments: arguments
                    .into_iter()
                    .map(|(name, value)| Ok((name, value.into_expression()?)))
                    .collect::<Result<_, BsedError>>()?,
            },
            Self::ListAt { receiver, index } => Expression::ListAt {
                receiver: Box::new(receiver.into_expression()?),
                index: Box::new(index.into_expression()?),
            },
            Self::Slice {
                receiver,
                start,
                end,
            } => Expression::Slice {
                receiver: Box::new(receiver.into_expression()?),
                start: Box::new(start.into_expression()?),
                end: Box::new(end.into_expression()?),
            },
        })
    }
}

/// Parsed Bsed expression that can be evaluated repeatedly without reparsing
/// its source text.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompiledExpression {
    pub(super) source: String,
    pub(super) expression: Expression,
}
impl CompiledExpression {
    /// Direct first-order call names in this retained tree. Member calls remain
    /// locators and are not mistaken for module-local pure helpers.
    pub fn host_function_names(&self) -> BTreeSet<String> {
        fn visit(expression: &Expression, names: &mut BTreeSet<String>) {
            match expression {
                Expression::Call { callee, arguments } => {
                    if let Expression::Name(name) = callee.as_ref() {
                        names.insert(name.clone());
                    }
                    visit(callee, names);
                    for (_, argument) in arguments {
                        visit(argument, names);
                    }
                }
                Expression::Unary { value, .. } | Expression::IntegerContext { value, .. } => {
                    visit(value, names)
                }
                Expression::Conditional {
                    condition,
                    then_value,
                    else_value,
                } => {
                    visit(condition, names);
                    visit(then_value, names);
                    visit(else_value, names);
                }
                Expression::Let { value, body, .. } => {
                    visit(value, names);
                    visit(body, names);
                }
                Expression::Program { statements, result } => {
                    for statement in statements {
                        statement.any_expression(&mut |expression| {
                            visit(expression, names);
                            false
                        });
                    }
                    visit(result, names);
                }
                Expression::Fold {
                    count,
                    initial,
                    condition,
                    body,
                    ..
                } => {
                    visit(count, names);
                    visit(initial, names);
                    if let Some(condition) = condition {
                        visit(condition, names);
                    }
                    visit(body, names);
                }
                Expression::Match { value, arms } => {
                    visit(value, names);
                    for (_, body) in arms {
                        visit(body, names);
                    }
                }
                Expression::Binary { left, right, .. } => {
                    visit(left, names);
                    visit(right, names);
                }
                Expression::List(values) => {
                    for value in values {
                        visit(value, names);
                    }
                }
                Expression::Variant { fields, .. } => {
                    for (_, value) in fields {
                        visit(value, names);
                    }
                }
                Expression::Member { receiver, .. } => visit(receiver, names),
                Expression::ListAt { receiver, index } => {
                    visit(receiver, names);
                    visit(index, names);
                }
                Expression::Slice {
                    receiver,
                    start,
                    end,
                } => {
                    visit(receiver, names);
                    visit(start, names);
                    visit(end, names);
                }
                Expression::Literal(_) | Expression::Name(_) => {}
            }
        }
        let mut names = BTreeSet::new();
        visit(&self.expression, &mut names);
        names
    }

    /// Bind owned values into the retained tree, preserving snapshot-backed
    /// projections for their ordinary later evaluation.
    pub fn bind_host_values(
        &self,
        bindings: &BTreeMap<String, super::HostValue>,
    ) -> Result<Self, BsedError> {
        let mut result = self.clone();
        if !bindings.is_empty() {
            HostSubstitution::new(bindings).expression(&mut result.expression)?;
        }
        Ok(result)
    }

    /// Retain an already evaluated, owned host value without source parsing.
    pub fn from_host_value(source: String, value: &super::HostValue) -> Result<Self, BsedError> {
        Ok(Self {
            source,
            expression: Expression::Literal(super::host_value(value)?),
        })
    }
    /// Retain an expression tree already parsed by an embedding language.
    pub fn from_host_ast(source: String, expression: HostExpressionAst) -> Result<Self, BsedError> {
        Ok(Self {
            source,
            expression: expression.into_expression()?,
        })
    }

    /// Compile one complete expression.
    pub fn compile(source: &str) -> Result<Self, BsedError> {
        Self::compile_with_syntax_depth(source, 256)
    }

    /// Compile one complete expression with an explicit syntax-depth budget.
    pub fn compile_with_syntax_depth(source: &str, syntax_depth: u64) -> Result<Self, BsedError> {
        Ok(Self {
            source: source.to_owned(),
            expression: parse_expression_with_syntax_depth(source, syntax_depth)?,
        })
    }

    /// Return the exact expression source retained for diagnostics.
    #[must_use]
    pub fn source(&self) -> &str {
        &self.source
    }
}

/// Capture bytes use snapshot coordinates. PC-relative targets use original file coordinates.
#[derive(Clone, Copy, Default)]
pub(super) struct RegionStart<'a> {
    pub(super) captures: Option<&'a crate::file_rewrite::FileCaptures>,
    pub(super) file: u64,
    pub(super) snapshot_origin: u64,
}

#[derive(Clone, Copy)]
pub(super) struct EvalContext<'a> {
    pub(super) captures: crate::CapturesRef<'a>,
    pub(super) bindings: &'a BTreeMap<String, BindingValue>,
    pub(super) region_start: RegionStart<'a>,
    pub(super) target: Option<&'a TargetFacts>,
    pub(super) schema: Option<&'a RuleSchema>,
    pub(super) host_functions: Option<&'a BTreeMap<String, CompiledHostFunction>>,
    pub(super) host_fuel: Option<&'a std::cell::Cell<usize>>,
    pub(super) host_depth: usize,
    pub(super) host_locals: Option<HostLocals<'a>>,
    pub(super) host_type_arguments: Option<&'a BTreeMap<String, super::HostType>>,
    pub(super) target_unavailable: Option<&'a std::cell::Cell<bool>>,
}

/// A local frame owns only the bindings introduced or assigned in that scope.
#[derive(Clone, Copy)]
pub(super) struct HostLocals<'a> {
    values: &'a BTreeMap<String, Value>,
    parent: Option<&'a HostLocals<'a>>,
}

impl HostLocals<'_> {
    pub(super) fn get(&self, name: &str) -> Option<&Value> {
        let mut frame = Some(self);
        while let Some(locals) = frame {
            if let Some(value) = locals.values.get(name) {
                return Some(value);
            }
            frame = locals.parent;
        }
        None
    }

    fn snapshot(&self) -> BTreeMap<String, Value> {
        let mut values = self.parent.map(HostLocals::snapshot).unwrap_or_default();
        values.extend(self.values.clone());
        values
    }
}

impl EvalContext<'_> {
    fn with_locals<'a>(&'a self, values: &'a BTreeMap<String, Value>) -> EvalContext<'a> {
        if values.is_empty() {
            return *self;
        }
        EvalContext {
            host_locals: Some(HostLocals {
                values,
                parent: self.host_locals.as_ref(),
            }),
            ..*self
        }
    }

    fn has_local(&self, name: &str) -> bool {
        self.host_locals
            .as_ref()
            .is_some_and(|scope| scope.get(name).is_some())
    }

    fn charge_expression(&self) -> Result<(), BsedError> {
        if let Some(fuel) = self.host_fuel {
            let remaining = fuel.get().checked_sub(1).ok_or_else(|| {
                BsedError::Evaluation("host expression exceeds its evaluation budget".into())
            })?;
            fuel.set(remaining);
        }
        Ok(())
    }
}

pub(super) fn evaluate_compiled<'a>(
    expression: &Expression,
    captures: impl Into<crate::CapturesRef<'a>>,
    bindings: &BTreeMap<String, BindingValue>,
    region_start: RegionStart,
    target: Option<&TargetFacts>,
    schema: Option<&RuleSchema>,
) -> Result<Value, BsedError> {
    let captures = captures.into();
    let context = EvalContext {
        captures,
        bindings,
        region_start,
        target,
        schema,
        host_functions: None,
        host_fuel: None,
        host_depth: 0,
        host_locals: None,
        host_type_arguments: None,
        target_unavailable: None,
    };
    match expression.evaluate(&context)? {
        Value::Capture(name) => capture_value(&name, captures)?
            .scalar
            .map(Value::Int)
            .ok_or(BsedError::UnknownCapture(name)),
        value => Ok(value),
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn evaluate_compiled_guard<'a>(
    expression: &Expression,
    captures: impl Into<crate::CapturesRef<'a>>,
    bindings: &BTreeMap<String, BindingValue>,
    region_start: RegionStart,
    target: Option<&TargetFacts>,
    schema: Option<&RuleSchema>,
    non_bool_message: &str,
) -> Result<bool, BsedError> {
    let captures = captures.into();
    let missing_target = std::cell::Cell::new(false);
    let context = EvalContext {
        captures,
        bindings,
        region_start,
        target,
        schema,
        host_functions: None,
        host_fuel: None,
        host_depth: 0,
        host_locals: None,
        host_type_arguments: None,
        target_unavailable: Some(&missing_target),
    };
    match expression.evaluate(&context) {
        Ok(Value::Bool(result)) => Ok(result),
        Ok(Value::Capture(name)) => {
            capture_value(&name, captures)?
                .scalar
                .ok_or(BsedError::UnknownCapture(name))?;
            Err(BsedError::Evaluation(non_bool_message.into()))
        }
        Ok(_) => Err(BsedError::Evaluation(non_bool_message.into())),
        Err(_) if missing_target.get() => Ok(false),
        Err(err) => Err(err),
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn evaluate_where<'a>(
    source: &str,
    captures: impl Into<crate::CapturesRef<'a>>,
    bindings: &BTreeMap<String, BindingValue>,
    region_start: RegionStart,
    target: Option<&TargetFacts>,
    schema: Option<&RuleSchema>,
    expressions: &CompiledExpressionPlan,
    non_bool_message: &str,
) -> Result<bool, BsedError> {
    let expression = expressions.get(source)?;
    evaluate_compiled_guard(
        &expression.expression,
        captures,
        bindings,
        region_start,
        target,
        schema,
        non_bool_message,
    )
}
pub(super) fn evaluate<'a>(
    source: &str,
    captures: impl Into<crate::CapturesRef<'a>>,
    bindings: &BTreeMap<String, BindingValue>,
    region_start: RegionStart,
    target: Option<&TargetFacts>,
    schema: Option<&RuleSchema>,
    expressions: &CompiledExpressionPlan,
) -> Result<Value, BsedError> {
    let expression = expressions.get(source)?;
    evaluate_compiled(
        &expression.expression,
        captures,
        bindings,
        region_start,
        target,
        schema,
    )
}
pub fn evaluate_bool_expression(
    source: &str,
    bindings: &BTreeMap<String, BindingValue>,
) -> Result<bool, BsedError> {
    evaluate_compiled_bool_expression(&CompiledExpression::compile(source)?, bindings)
}
pub fn evaluate_int_expression(
    source: &str,
    bindings: &BTreeMap<String, BindingValue>,
) -> Result<i128, BsedError> {
    evaluate_compiled_int_expression(&CompiledExpression::compile(source)?, bindings)
}
/// Evaluate a previously compiled expression as Bool.
pub fn evaluate_compiled_bool_expression(
    expression: &CompiledExpression,
    bindings: &BTreeMap<String, BindingValue>,
) -> Result<bool, BsedError> {
    evaluate_compiled(
        &expression.expression,
        crate::CapturesRef::Empty,
        bindings,
        RegionStart::default(),
        None,
        None,
    )?
    .into_bool()
}
/// Evaluate a previously compiled expression as Int.
pub fn evaluate_compiled_int_expression(
    expression: &CompiledExpression,
    bindings: &BTreeMap<String, BindingValue>,
) -> Result<i128, BsedError> {
    evaluate_compiled(
        &expression.expression,
        crate::CapturesRef::Empty,
        bindings,
        RegionStart::default(),
        None,
        None,
    )?
    .into_int()
}
/// Evaluate a previously compiled expression as a reusable binding value.
pub fn evaluate_compiled_binding_expression(
    expression: &CompiledExpression,
    bindings: &BTreeMap<String, BindingValue>,
) -> Result<BindingValue, BsedError> {
    evaluate_compiled(
        &expression.expression,
        crate::CapturesRef::Empty,
        bindings,
        RegionStart::default(),
        None,
        None,
    )?
    .into_binding()
}

/// Evaluate a scalar phase argument after its target projections have been
/// materialized. Helpers share the same lexical rules and fuel as owned setup
/// expressions; scalar pattern bindings retain their existing representation.
pub fn evaluate_compiled_binding_expression_with_functions(
    expression: &CompiledExpression,
    bindings: &BTreeMap<String, BindingValue>,
    functions: &BTreeMap<String, CompiledHostFunction>,
    fuel: &std::cell::Cell<usize>,
) -> Result<BindingValue, BsedError> {
    let context = EvalContext {
        captures: crate::CapturesRef::Empty,
        bindings,
        region_start: RegionStart::default(),
        target: None,
        schema: None,
        host_functions: Some(functions),
        host_fuel: Some(fuel),
        host_depth: 0,
        host_locals: None,
        host_type_arguments: None,
        target_unavailable: None,
    };
    expression.expression.evaluate(&context)?.into_binding()
}

/// Evaluate one retained expression with owned host bindings, including finite
/// lists. Scalar pattern bindings keep their narrower contract. Substitution
/// changes only exact bound names and never reparses authored text.
pub fn evaluate_compiled_host_expression(
    expression: &CompiledExpression,
    bindings: &BTreeMap<String, super::HostValue>,
    expected: &super::HostType,
) -> Result<super::HostValue, BsedError> {
    evaluate_host_expression(expression, bindings, expected, None, None)
}

/// One typed, first-order pure helper retained by an embedding compiler.
/// Parameters are lexical: a helper never inherits its caller's local values.
#[derive(Clone, Debug)]
pub struct CompiledHostFunction {
    pub parameters: Vec<(String, super::HostType)>,
    pub result: super::HostType,
    pub body: CompiledExpression,
}

/// Evaluate owned setup values and pure helpers under one shared finite budget.
/// Every evaluated expression node consumes fuel, including helper bodies and
/// arguments. Recursive or very deep externally supplied libraries also fail
/// at a bounded call depth instead of exhausting the host stack.
pub fn evaluate_compiled_host_expression_with_functions(
    expression: &CompiledExpression,
    bindings: &BTreeMap<String, super::HostValue>,
    expected: &super::HostType,
    functions: &BTreeMap<String, CompiledHostFunction>,
    fuel: &std::cell::Cell<usize>,
) -> Result<super::HostValue, BsedError> {
    evaluate_host_expression(expression, bindings, expected, Some(functions), Some(fuel))
}

fn evaluate_host_expression(
    expression: &CompiledExpression,
    bindings: &BTreeMap<String, super::HostValue>,
    expected: &super::HostType,
    functions: Option<&BTreeMap<String, CompiledHostFunction>>,
    fuel: Option<&std::cell::Cell<usize>>,
) -> Result<super::HostValue, BsedError> {
    let bound;
    let expression = if bindings.is_empty() {
        expression
    } else {
        bound = expression.bind_host_values(bindings)?;
        &bound
    };
    let scalars = BTreeMap::new();
    let context = EvalContext {
        captures: crate::CapturesRef::Empty,
        bindings: &scalars,
        region_start: RegionStart::default(),
        target: None,
        schema: None,
        host_functions: functions,
        host_fuel: fuel,
        host_depth: 0,
        host_locals: None,
        host_type_arguments: None,
        target_unavailable: None,
    };
    value_for_host_type(
        &expression.expression.evaluate(&context)?,
        expected,
        &context,
    )
}

pub(super) fn parse_expression(source: &str) -> Result<Expression, BsedError> {
    parse_expression_with_syntax_depth(source, 256)
}
pub(super) fn parse_expression_with_syntax_depth(
    source: &str,
    syntax_depth: u64,
) -> Result<Expression, BsedError> {
    #[cfg(feature = "test-instrumentation")]
    EXPRESSION_PARSER_INVOCATIONS.with(|count| count.set(count.get().saturating_add(1)));
    let tokens = lex_expression(source).map_err(source_expression_error)?;
    let mut parser = ExpressionParser {
        tokens: &tokens,
        pos: 0,
        syntax_depth: 0,
        maximum_syntax_depth: syntax_depth,
    };
    let expression = parser.parse(0).map_err(source_expression_error)?;
    if parser.pos != tokens.len() {
        return Err(BsedError::SourceExpression(
            "unexpected expression token".into(),
        ));
    }
    Ok(expression)
}

pub(super) fn validate_rule_expressions(rule: &Rule, allow_target: bool) -> Result<(), BsedError> {
    validate_pattern_expressions(&rule.pattern, allow_target)?;
    if let Some(predicate) = &rule.predicate {
        validate_expression_context(predicate, allow_target)?;
    }
    for emissions in rule_emission_groups(rule) {
        for emission in emissions {
            if let Emission::Scalar { expression, .. } = emission {
                validate_expression_context(expression, allow_target)?;
            }
        }
    }
    Ok(())
}
pub(super) fn rule_emission_groups(rule: &Rule) -> Vec<&[Emission]> {
    match &rule.body {
        RuleBody::Emission { emission } => vec![emission],
        RuleBody::Guarded { arms } => arms.iter().map(|arm| arm.emission.as_slice()).collect(),
        RuleBody::Relocation { .. } => Vec::new(),
    }
}
pub(super) fn ordinary_emission(rule: &Rule) -> Result<&[Emission], BsedError> {
    match &rule.body {
        RuleBody::Emission { emission } => Ok(emission),
        RuleBody::Guarded { .. } => Err(BsedError::SourceExpression(
            "guarded rule requires guarded rewrite execution".into(),
        )),
        RuleBody::Relocation { .. } => Err(BsedError::SourceExpression(
            "relocation rule requires relocation emission execution".into(),
        )),
    }
}
pub(super) fn guarded_arms(rule: &Rule) -> Result<&[RewriteArm], BsedError> {
    match &rule.body {
        RuleBody::Guarded { arms } => Ok(arms),
        _ => Err(BsedError::SourceExpression(
            "guarded rewrite execution requires a guarded rule body".into(),
        )),
    }
}
pub(super) fn validate_pattern_expressions(
    pattern: &Pattern,
    allow_target: bool,
) -> Result<(), BsedError> {
    for alternative in &pattern.alternatives {
        for term in alternative {
            if let Repetition::Expression(expression) = &term.repetition {
                validate_expression_context(expression, allow_target)?;
            }
            match &term.atom {
                Atom::Computed { expression, .. } => {
                    validate_expression_context(expression, allow_target)?;
                }
                Atom::Named(reference) => {
                    for argument in &reference.arguments {
                        validate_expression_context(&argument.expression, allow_target)?;
                    }
                }
                Atom::Group(pattern) | Atom::Assertion { pattern, .. } => {
                    validate_pattern_expressions(pattern, allow_target)?;
                }
                _ => {}
            }
        }
    }
    Ok(())
}
pub(super) fn validate_expression_context(
    source: &str,
    allow_target: bool,
) -> Result<(), BsedError> {
    let expression = parse_expression(source)?;
    if !allow_target && expression.uses_target() {
        return Err(BsedError::SourceExpression(
            "implicit target members require a compiled rule TargetSchema".into(),
        ));
    }
    Ok(())
}
pub(super) fn source_expression_error(error: BsedError) -> BsedError {
    match error {
        BsedError::SourceExpression(_) | BsedError::ResourceLimit { .. } => error,
        error => BsedError::SourceExpression(error.to_string()),
    }
}

pub(super) fn lex_expression(source: &str) -> Result<Vec<ExprToken>, BsedError> {
    let mut output = Vec::new();
    let mut pos = 0;
    let mut expect_value = true;
    while pos < source.len() {
        let rest = &source[pos..];
        let Some(ch) = rest.chars().next() else {
            break;
        };
        if ch.is_whitespace() {
            pos += ch.len_utf8();
            continue;
        }
        if ch == '"' {
            let (value, end) = lex_string(source, pos)?;
            output.push(ExprToken::String(value));
            pos = end;
            expect_value = false;
            continue;
        }
        if ch == '<'
            && expect_value
            && let Some((bytes, end)) = lex_literal_bytes(source, pos)?
        {
            output.push(ExprToken::Bytes(bytes));
            pos = end;
            expect_value = false;
            continue;
        }
        if ch.is_ascii_digit() {
            if let Some(length) = crate::float_literal_prefix_len(rest) {
                output.push(ExprToken::Float(crate::parse_host_float_literal(
                    &rest[..length],
                )?));
                pos += length;
                expect_value = false;
                continue;
            }
            let start = pos;
            if rest.starts_with("0x") || rest.starts_with("0X") {
                pos += 2;
                let digits = pos;
                while pos < source.len()
                    && (source.as_bytes()[pos].is_ascii_hexdigit()
                        || source.as_bytes()[pos] == b'_')
                {
                    pos += 1;
                }
                if digits == pos {
                    return Err(BsedError::Evaluation("invalid integer".into()));
                }
            } else {
                while pos < source.len()
                    && (source.as_bytes()[pos].is_ascii_digit() || source.as_bytes()[pos] == b'_')
                {
                    pos += 1;
                }
            }
            let text = source[start..pos].replace('_', "");
            let value =
                if let Some(hex) = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
                    i128::from_str_radix(hex, 16)
                } else {
                    text.parse()
                }
                .map_err(|_| BsedError::Evaluation("invalid integer".into()))?;
            output.push(ExprToken::Int(value));
            expect_value = false;
            continue;
        }
        if ch == '_' || ch.is_ascii_alphabetic() {
            let start = pos;
            pos += ch.len_utf8();
            while pos < source.len() {
                let Some(next) = source[pos..].chars().next() else {
                    break;
                };
                if next == '_' || next.is_ascii_alphanumeric() {
                    pos += next.len_utf8();
                } else {
                    break;
                }
            }
            match &source[start..pos] {
                "null" => output.push(ExprToken::Null),
                "true" => output.push(ExprToken::Bool(true)),
                "false" => output.push(ExprToken::Bool(false)),
                "in" if !expect_value => {
                    output.push(ExprToken::Op("in"));
                    expect_value = true;
                    continue;
                }
                name => output.push(ExprToken::Name(name.into())),
            }
            expect_value = false;
            continue;
        }
        let (token, width, next_expects_value) = if rest.starts_with("..<") {
            (ExprToken::Range, 3, true)
        } else {
            match ch {
                '.' => (ExprToken::Dot, 1, true),
                '(' => (ExprToken::LParen, 1, true),
                ')' => (ExprToken::RParen, 1, false),
                '[' => (ExprToken::LBracket, 1, true),
                ']' => (ExprToken::RBracket, 1, false),
                ',' => (ExprToken::Comma, 1, true),
                ':' => (ExprToken::Colon, 1, true),
                _ => {
                    const OPS: &[&str] = &[
                        "||", "&&", "==", "!=", "<=", ">=", "<<", ">>", "+", "-", "*", "/", "%",
                        "|", "^", "&", "<", ">", "!", "~",
                    ];
                    let operator = OPS
                        .iter()
                        .find(|operator| rest.starts_with(**operator))
                        .ok_or_else(|| {
                            BsedError::Evaluation(format!("unsupported expression token `{rest}`"))
                        })?;
                    (ExprToken::Op(operator), operator.len(), true)
                }
            }
        };
        output.push(token);
        pos += width;
        expect_value = next_expects_value;
    }
    Ok(output)
}

pub(super) fn lex_string(source: &str, start: usize) -> Result<(String, usize), BsedError> {
    let mut pos = start + 1;
    let mut output = String::new();
    while pos < source.len() {
        let Some(ch) = source[pos..].chars().next() else {
            return Err(BsedError::Evaluation("unterminated string literal".into()));
        };
        pos += ch.len_utf8();
        match ch {
            '"' => return Ok((output, pos)),
            '\n' | '\r' => {
                return Err(BsedError::Evaluation(
                    "raw newline in string literal".into(),
                ));
            }
            '\\' => {
                let escaped = source[pos..]
                    .chars()
                    .next()
                    .ok_or_else(|| BsedError::Evaluation("unterminated string escape".into()))?;
                pos += escaped.len_utf8();
                match escaped {
                    '"' => output.push('"'),
                    '\\' => output.push('\\'),
                    'n' => output.push('\n'),
                    'r' => output.push('\r'),
                    't' => output.push('\t'),
                    '0' => output.push('\0'),
                    'u' => {
                        if !source[pos..].starts_with('{') {
                            return Err(BsedError::Evaluation(
                                "Unicode escape requires braces".into(),
                            ));
                        }
                        pos += 1;
                        let digits_start = pos;
                        while pos < source.len()
                            && source.as_bytes()[pos].is_ascii_hexdigit()
                            && pos - digits_start < 6
                        {
                            pos += 1;
                        }
                        if pos == digits_start || !source[pos..].starts_with('}') {
                            return Err(BsedError::Evaluation(
                                "Unicode escape requires one to six hex digits".into(),
                            ));
                        }
                        let scalar = u32::from_str_radix(&source[digits_start..pos], 16)
                            .ok()
                            .and_then(char::from_u32)
                            .ok_or_else(|| {
                                BsedError::Evaluation("invalid Unicode scalar".into())
                            })?;
                        pos += 1;
                        output.push(scalar);
                    }
                    _ => {
                        return Err(BsedError::Evaluation(format!(
                            "invalid string escape `\\{escaped}`"
                        )));
                    }
                }
            }
            _ => output.push(ch),
        }
    }
    Err(BsedError::Evaluation("unterminated string literal".into()))
}
pub(super) fn lex_literal_bytes(
    source: &str,
    start: usize,
) -> Result<Option<(Vec<u8>, usize)>, BsedError> {
    let Some(relative_end) = source[start + 1..].find('>') else {
        return Ok(None);
    };
    let end = start + 1 + relative_end;
    let body = &source[start + 1..end];
    let mut bytes = Vec::new();
    if body
        .chars()
        .any(|character| !character.is_whitespace() && !character.is_ascii_hexdigit())
    {
        return Ok(None);
    }
    let compact = body
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect::<String>();
    if !compact.len().is_multiple_of(2) {
        return Ok(None);
    }
    for pair in compact.as_bytes().as_chunks::<2>().0 {
        let pair = std::str::from_utf8(pair)
            .map_err(|_| BsedError::Evaluation("invalid byte literal".into()))?;
        bytes.push(
            u8::from_str_radix(pair, 16)
                .map_err(|_| BsedError::Evaluation("invalid byte literal".into()))?,
        );
    }
    Ok(Some((bytes, end + 1)))
}

pub(super) struct ExpressionParser<'a> {
    pub(super) tokens: &'a [ExprToken],
    pub(super) pos: usize,
    pub(super) syntax_depth: u64,
    pub(super) maximum_syntax_depth: u64,
}
impl ExpressionParser<'_> {
    pub(super) fn parse(&mut self, minimum: u8) -> Result<Expression, BsedError> {
        let required = self.syntax_depth.saturating_add(1);
        if required > self.maximum_syntax_depth {
            return Err(BsedError::ResourceLimit {
                name: "syntax_depth",
                configured: self.maximum_syntax_depth,
                required,
            });
        }
        self.syntax_depth = required;
        let result = self.parse_inner(minimum);
        self.syntax_depth -= 1;
        result
    }

    pub(super) fn parse_inner(&mut self, minimum: u8) -> Result<Expression, BsedError> {
        let mut left = self.parse_prefix()?;
        let mut chain_depth = 0_u64;
        loop {
            left = match self.tokens.get(self.pos) {
                Some(ExprToken::Dot) => {
                    chain_depth = chain_depth.saturating_add(1);
                    let required = self.syntax_depth.saturating_add(chain_depth);
                    if required > self.maximum_syntax_depth {
                        return Err(BsedError::ResourceLimit {
                            name: "syntax_depth",
                            configured: self.maximum_syntax_depth,
                            required,
                        });
                    }
                    self.pos += 1;
                    let name = self.take_name("member name")?;
                    Expression::Member {
                        receiver: Box::new(left),
                        name,
                    }
                }
                Some(ExprToken::LParen) => {
                    chain_depth = chain_depth.saturating_add(1);
                    let required = self.syntax_depth.saturating_add(chain_depth);
                    if required > self.maximum_syntax_depth {
                        return Err(BsedError::ResourceLimit {
                            name: "syntax_depth",
                            configured: self.maximum_syntax_depth,
                            required,
                        });
                    }
                    let arguments = self.parse_arguments()?;
                    Expression::Call {
                        callee: Box::new(left),
                        arguments,
                    }
                }
                Some(ExprToken::LBracket) => {
                    chain_depth = chain_depth.saturating_add(1);
                    let required = self.syntax_depth.saturating_add(chain_depth);
                    if required > self.maximum_syntax_depth {
                        return Err(BsedError::ResourceLimit {
                            name: "syntax_depth",
                            configured: self.maximum_syntax_depth,
                            required,
                        });
                    }
                    self.pos += 1;
                    let start = self.parse(0)?;
                    self.expect(&ExprToken::Range, "slice requires `..<`")?;
                    let end = self.parse(0)?;
                    self.expect(&ExprToken::RBracket, "missing closing bracket")?;
                    Expression::Slice {
                        receiver: Box::new(left),
                        start: Box::new(start),
                        end: Box::new(end),
                    }
                }
                _ => break,
            };
        }
        while let Some(ExprToken::Op(operator)) = self.tokens.get(self.pos) {
            let priority = precedence(operator);
            if priority < minimum || priority == 0 {
                break;
            }
            chain_depth = chain_depth.saturating_add(1);
            let required = self.syntax_depth.saturating_add(chain_depth);
            if required > self.maximum_syntax_depth {
                return Err(BsedError::ResourceLimit {
                    name: "syntax_depth",
                    configured: self.maximum_syntax_depth,
                    required,
                });
            }
            let operator = *operator;
            self.pos += 1;
            let right = self.parse(priority + 1)?;
            left = Expression::Binary {
                operator,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    pub(super) fn parse_prefix(&mut self) -> Result<Expression, BsedError> {
        let token = self
            .tokens
            .get(self.pos)
            .cloned()
            .ok_or_else(|| BsedError::Evaluation("missing expression operand".into()))?;
        self.pos += 1;
        Ok(match token {
            ExprToken::Null => Expression::Literal(Value::Null),
            ExprToken::Float(value) => Expression::Literal(super::value_model::host_value(&value)?),
            ExprToken::Int(value) => Expression::Literal(Value::IntegerLiteral(value)),
            ExprToken::Bool(value) => Expression::Literal(Value::Bool(value)),
            ExprToken::Bytes(value) => Expression::Literal(Value::Bytes(value.into())),
            ExprToken::String(value) => {
                if self.tokens.get(self.pos) == Some(&ExprToken::Colon) {
                    self.pos += 1;
                    let encoding = self.take_name("string encoding")?;
                    Expression::Literal(Value::Bytes(
                        parse_string_encoding(&encoding)?.encode(&value)?.into(),
                    ))
                } else {
                    Expression::Literal(Value::String(value, true))
                }
            }
            ExprToken::Name(name) => Expression::Name(name),
            ExprToken::Dot => {
                let name = self.take_name("target member")?;
                Expression::Member {
                    receiver: Box::new(Expression::Name("self".into())),
                    name,
                }
            }
            ExprToken::LParen => {
                let expression = self.parse(0)?;
                self.expect(&ExprToken::RParen, "missing closing parenthesis")?;
                expression
            }
            ExprToken::LBracket => {
                let mut values = Vec::new();
                if self.tokens.get(self.pos) == Some(&ExprToken::RBracket) {
                    self.pos += 1;
                    return Ok(Expression::List(values));
                }
                loop {
                    values.push(self.parse(0)?);
                    match self.tokens.get(self.pos) {
                        Some(ExprToken::Comma) => {
                            self.pos += 1;
                            if self.tokens.get(self.pos) == Some(&ExprToken::RBracket) {
                                self.pos += 1;
                                break;
                            }
                        }
                        Some(ExprToken::RBracket) => {
                            self.pos += 1;
                            break;
                        }
                        _ => {
                            return Err(BsedError::Evaluation(
                                "list elements require a comma".into(),
                            ));
                        }
                    }
                }
                Expression::List(values)
            }
            ExprToken::Op(operator @ ("!" | "-" | "~")) => Expression::Unary {
                operator,
                value: Box::new(self.parse(11)?),
            },
            _ => return Err(BsedError::Evaluation("invalid expression operand".into())),
        })
    }

    pub(super) fn parse_arguments(&mut self) -> Result<Vec<(String, Expression)>, BsedError> {
        self.expect(&ExprToken::LParen, "missing argument list")?;
        let mut arguments = Vec::new();
        let mut labels = BTreeSet::new();
        if self.tokens.get(self.pos) == Some(&ExprToken::RParen) {
            self.pos += 1;
            return Ok(arguments);
        }
        loop {
            let label = self.take_name("argument label")?;
            if !labels.insert(label.clone()) {
                return Err(BsedError::Evaluation(format!(
                    "duplicate locator argument `{label}`"
                )));
            }
            self.expect(&ExprToken::Colon, "locator argument requires `:`")?;
            arguments.push((label, self.parse(0)?));
            match self.tokens.get(self.pos) {
                Some(ExprToken::Comma) => {
                    self.pos += 1;
                    if self.tokens.get(self.pos) == Some(&ExprToken::RParen) {
                        self.pos += 1;
                        break;
                    }
                }
                Some(ExprToken::RParen) => {
                    self.pos += 1;
                    break;
                }
                _ => {
                    return Err(BsedError::Evaluation(
                        "locator arguments require a comma".into(),
                    ));
                }
            }
        }
        Ok(arguments)
    }

    pub(super) fn take_name(&mut self, expected: &str) -> Result<String, BsedError> {
        match self.tokens.get(self.pos).cloned() {
            Some(ExprToken::Name(name)) => {
                self.pos += 1;
                Ok(name)
            }
            _ => Err(BsedError::Evaluation(format!("missing {expected}"))),
        }
    }

    pub(super) fn expect(&mut self, token: &ExprToken, message: &str) -> Result<(), BsedError> {
        if self.tokens.get(self.pos) == Some(token) {
            self.pos += 1;
            Ok(())
        } else {
            Err(BsedError::Evaluation(message.into()))
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum ProgramFlow {
    Next,
    Break,
    Continue,
}

/// Convert an external binding once, then share it across its free uses.
/// Scope entry masks only names actually present in the external bindings.
struct HostSubstitution<'a> {
    inputs: &'a BTreeMap<String, super::HostValue>,
    converted: BTreeMap<&'a str, Value>,
    hidden: BTreeSet<&'a str>,
    scope_stack: Vec<&'a str>,
}

impl<'a> HostSubstitution<'a> {
    fn new(inputs: &'a BTreeMap<String, super::HostValue>) -> Self {
        Self {
            inputs,
            converted: BTreeMap::new(),
            hidden: BTreeSet::new(),
            scope_stack: Vec::new(),
        }
    }

    fn hide(&mut self, name: &str) {
        if let Some((name, _)) = self.inputs.get_key_value(name)
            && self.hidden.insert(name.as_str())
        {
            self.scope_stack.push(name);
        }
    }

    fn scoped(
        &mut self,
        visit: impl FnOnce(&mut Self) -> Result<(), BsedError>,
    ) -> Result<(), BsedError> {
        let mark = self.scope_stack.len();
        let result = visit(self);
        for name in self.scope_stack.drain(mark..) {
            self.hidden.remove(name);
        }
        result
    }

    fn value(&mut self, name: &str) -> Result<Option<Value>, BsedError> {
        if self.hidden.contains(name) {
            return Ok(None);
        }
        if let Some(value) = self.converted.get(name) {
            return Ok(Some(value.clone()));
        }
        let Some((name, input)) = self.inputs.get_key_value(name) else {
            return Ok(None);
        };
        let value = super::host_value(input)?;
        self.converted.insert(name, value.clone());
        Ok(Some(value))
    }

    fn expression(&mut self, expression: &mut Expression) -> Result<(), BsedError> {
        use Expression::*;
        match expression {
            Name(name) => {
                if let Some(value) = self.value(name)? {
                    *expression = Literal(value);
                }
            }
            Unary { value, .. } | IntegerContext { value, .. } => self.expression(value)?,
            Conditional {
                condition,
                then_value,
                else_value,
            } => {
                self.expression(condition)?;
                self.expression(then_value)?;
                self.expression(else_value)?;
            }
            Let {
                binding,
                value,
                body,
            } => {
                self.expression(value)?;
                self.scoped(|scope| {
                    scope.hide(binding);
                    scope.expression(body)
                })?;
            }
            Program { statements, result } => {
                self.scoped(|scope| {
                    scope.program(statements)?;
                    scope.expression(result)
                })?;
            }
            Fold {
                index,
                state,
                count,
                initial,
                condition,
                body,
                ..
            } => {
                self.expression(count)?;
                self.expression(initial)?;
                self.scoped(|scope| {
                    scope.hide(index);
                    scope.hide(state);
                    if let Some(condition) = condition {
                        scope.expression(condition)?;
                    }
                    scope.expression(body)
                })?;
            }
            Match { value, arms } => {
                self.expression(value)?;
                for (pattern, body) in arms {
                    self.scoped(|scope| {
                        for name in pattern.bindings() {
                            scope.hide(name);
                        }
                        scope.expression(body)
                    })?;
                }
            }
            Binary { left, right, .. } => {
                self.expression(left)?;
                self.expression(right)?;
            }
            List(values) => {
                for value in values {
                    self.expression(value)?;
                }
            }
            Variant { fields, .. } => {
                for (_, value) in fields {
                    self.expression(value)?;
                }
            }
            Member { receiver, .. } => self.expression(receiver)?,
            Call { callee, arguments } => {
                self.expression(callee)?;
                for (_, value) in arguments {
                    self.expression(value)?;
                }
            }
            ListAt { receiver, index } => {
                self.expression(receiver)?;
                self.expression(index)?;
            }
            Slice {
                receiver,
                start,
                end,
            } => {
                self.expression(receiver)?;
                self.expression(start)?;
                self.expression(end)?;
            }
            Literal(_) => {}
        }
        Ok(())
    }

    fn program(
        &mut self,
        statements: &mut [ProgramStatement<Expression>],
    ) -> Result<(), BsedError> {
        use ProgramStatement::*;
        for statement in statements {
            match statement {
                Bind { name, value } => {
                    self.expression(value)?;
                    self.hide(name);
                }
                Assign { value, .. } => self.expression(value)?,
                If {
                    condition,
                    then_body,
                    else_body,
                } => {
                    self.expression(condition)?;
                    self.scoped(|scope| scope.program(then_body))?;
                    self.scoped(|scope| scope.program(else_body))?;
                }
                For {
                    index,
                    start,
                    end,
                    item,
                    body,
                    ..
                } => {
                    self.expression(start)?;
                    self.expression(end)?;
                    let binding = if let Some(item) = item {
                        self.scoped(|scope| {
                            scope.hide(index);
                            if let Some(filter) = &mut item.filter {
                                scope.expression(filter)?;
                            }
                            scope.program(&mut item.prepare)?;
                            scope.expression(&mut item.value)
                        })?;
                        &item.name
                    } else {
                        index
                    };
                    self.scoped(|scope| {
                        scope.hide(binding);
                        scope.program(body)
                    })?;
                }
                Break | Continue => {}
            }
        }
        Ok(())
    }
}

/// Evaluate a single fused reader, using the traversal's scratch space to
/// restore any names hidden by a nested traversal of the same pipeline.
fn evaluate_pipeline<'a>(
    item: &'a crate::ProgramItem<Expression>,
    move_item: Option<&str>,
    locals: &mut BTreeMap<String, Value>,
    saved: &mut Vec<(&'a String, Option<Value>)>,
    context: &EvalContext<'_>,
) -> Result<Option<Value>, BsedError> {
    let result = (|| {
        for stage in &item.prepare {
            context.charge_expression()?;
            let evaluate =
                |expression: &Expression| expression.evaluate(&context.with_locals(locals));
            if let ProgramStatement::Bind { name, value } = stage {
                let value = bind_literal(evaluate(value)?);
                saved.push((name, locals.insert(name.clone(), value)));
            } else if !evaluate(stage.iteration_guard().expect("fused reader guard"))?
                .into_bool()?
            {
                return Ok(None);
            }
        }
        let value = if let Some(name) = move_item {
            locals
                .remove(name)
                .ok_or_else(|| BsedError::Evaluation("iterator lost its computed item".into()))?
        } else {
            item.value.evaluate(&context.with_locals(locals))?
        };
        Ok(Some(value))
    })();
    while let Some((name, previous)) = saved.pop() {
        if let Some(previous) = previous {
            locals.insert(name.clone(), previous);
        } else {
            locals.remove(name);
        }
    }
    result
}

fn evaluate_program(
    statements: &[ProgramStatement<Expression>],
    locals: &mut BTreeMap<String, Value>,
    context: &EvalContext<'_>,
) -> Result<ProgramFlow, BsedError> {
    fn evaluate(
        expression: &Expression,
        locals: &BTreeMap<String, Value>,
        context: &EvalContext<'_>,
    ) -> Result<Value, BsedError> {
        expression.evaluate(&context.with_locals(locals))
    }

    fn evaluate_scope(
        statements: &[ProgramStatement<Expression>],
        locals: &mut BTreeMap<String, Value>,
        context: &EvalContext<'_>,
    ) -> Result<ProgramFlow, BsedError> {
        let flow = evaluate_program(statements, locals, context)?;
        for statement in statements {
            if let ProgramStatement::Bind { name, .. } = statement {
                locals.remove(name);
            }
        }
        Ok(flow)
    }

    use ProgramStatement::*;
    for statement in statements {
        context.charge_expression()?;
        match statement {
            Bind { name, value } => {
                let value = bind_literal(evaluate(value, locals, context)?);
                if locals.contains_key(name) || context.has_local(name) {
                    return Err(BsedError::Evaluation(format!(
                        "duplicate local binding `{name}`"
                    )));
                }
                locals.insert(name.clone(), value);
            }
            Assign { name, value } => {
                let value = bind_literal(evaluate(value, locals, context)?);
                if let Some(slot) = locals.get_mut(name) {
                    *slot = value;
                } else if context.has_local(name) {
                    locals.insert(name.clone(), value);
                } else {
                    return Err(BsedError::Evaluation(format!(
                        "unknown local assignment `{name}`"
                    )));
                }
            }
            If {
                condition,
                then_body,
                else_body,
            } => {
                let branch = if evaluate(condition, locals, context)?.into_bool()? {
                    then_body
                } else {
                    else_body
                };
                let flow = evaluate_scope(branch, locals, context)?;
                if flow != ProgramFlow::Next {
                    return Ok(flow);
                }
            }
            For {
                index,
                start,
                end,
                maximum,
                item,
                body,
            } => {
                let bound = |expression| {
                    let value = evaluate(expression, locals, context)?.into_int()?;
                    u64::try_from(value).map_err(|_| {
                        BsedError::Evaluation("for range endpoints must be U64".into())
                    })
                };
                let start = bound(start)?;
                let end = bound(end)?;
                if end
                    .checked_sub(start)
                    .is_none_or(|count| count > u64::from(*maximum))
                {
                    return Err(BsedError::Evaluation(
                        "for range is outside its declared bound".into(),
                    ));
                }
                let binding = item.as_ref().map_or(index, |item| &item.name);
                if locals.contains_key(binding) || context.has_local(binding) {
                    return Err(BsedError::Evaluation(format!(
                        "duplicate loop binding `{binding}`"
                    )));
                }
                let fused = item.as_ref().is_some_and(|item| {
                    item.prepare.iter().all(|stage| {
                        matches!(stage, Bind { .. }) || stage.iteration_guard().is_some()
                    })
                });
                let move_item =
                    item.as_ref().and_then(|item| {
                        let Expression::Name(name) = &item.value else {
                            return None;
                        };
                        // Name references to stage results and the ordinal own
                        // their value for this iteration.
                        (fused && (name == index || item.prepare.iter().any(|stage| {
                        matches!(stage, Bind { name: bound, .. } if name == bound)
                    }))).then_some(name.as_str())
                    });
                let mut saved = Vec::new();
                for i in start..end {
                    context.charge_expression()?;
                    let previous = locals.insert(
                        index.clone(),
                        Value::Integer(crate::OwnedInteger {
                            ty: crate::IntegerType {
                                signed: false,
                                bits: 64,
                            },
                            value: i.into(),
                        }),
                    );
                    if let Some(item) = item {
                        let accepted = item
                            .filter
                            .as_ref()
                            .map(|filter| evaluate(filter, locals, context)?.into_bool())
                            .transpose()?
                            .unwrap_or(true);
                        // Reader temporaries belong to the traversal, including
                        // nested traversals of the same named pipeline.
                        let value = if !accepted {
                            None
                        } else if fused {
                            evaluate_pipeline(item, move_item, locals, &mut saved, context)?
                        } else {
                            let mut reader = context
                                .host_locals
                                .as_ref()
                                .map(HostLocals::snapshot)
                                .unwrap_or_default();
                            reader.extend(locals.clone());
                            let isolated = EvalContext {
                                host_locals: None,
                                ..*context
                            };
                            for stage in &item.prepare {
                                if let Bind { name, .. } = stage {
                                    reader.remove(name);
                                }
                            }
                            match evaluate_program(&item.prepare, &mut reader, &isolated)? {
                                ProgramFlow::Next => {
                                    Some(evaluate(&item.value, &reader, &isolated)?)
                                }
                                ProgramFlow::Continue => None,
                                ProgramFlow::Break => {
                                    return Err(BsedError::Evaluation(
                                        "iterator adapter escaped its reader".into(),
                                    ));
                                }
                            }
                        };
                        if let Some(previous) = previous {
                            locals.insert(index.clone(), previous);
                        } else {
                            locals.remove(index);
                        }
                        let Some(value) = value else { continue };
                        locals.insert(item.name.clone(), bind_literal(value));
                    }
                    let flow = evaluate_scope(body, locals, context)?;
                    locals.remove(binding);
                    if flow == ProgramFlow::Break {
                        break;
                    }
                }
            }
            Break => return Ok(ProgramFlow::Break),
            Continue => return Ok(ProgramFlow::Continue),
        }
    }
    Ok(ProgramFlow::Next)
}

impl Expression {
    pub(super) fn uses_target(&self) -> bool {
        match self {
            Self::Name(name) => name == "self",
            Self::Literal(_) => false,
            Self::Unary { value, .. } | Self::IntegerContext { value, .. } => value.uses_target(),
            Self::Conditional {
                condition,
                then_value,
                else_value,
            } => condition.uses_target() || then_value.uses_target() || else_value.uses_target(),
            Self::Let { value, body, .. } => value.uses_target() || body.uses_target(),
            Self::Program { statements, result } => {
                statements
                    .iter()
                    .any(|statement| statement.any_expression(&mut Self::uses_target))
                    || result.uses_target()
            }
            Self::Fold {
                count,
                initial,
                condition,
                body,
                ..
            } => {
                count.uses_target()
                    || initial.uses_target()
                    || condition.as_deref().is_some_and(Self::uses_target)
                    || body.uses_target()
            }
            Self::Match { value, arms } => {
                value.uses_target() || arms.iter().any(|(_, body)| body.uses_target())
            }
            Self::Binary { left, right, .. } => left.uses_target() || right.uses_target(),
            Self::List(values) => values.iter().any(Self::uses_target),
            Self::Variant { fields, .. } => fields.iter().any(|(_, value)| value.uses_target()),
            Self::Member { receiver, .. } => receiver.uses_target(),
            Self::Call { callee, arguments } => {
                callee.uses_target()
                    || arguments
                        .iter()
                        .any(|(_, expression)| expression.uses_target())
            }
            Self::ListAt { receiver, index } => receiver.uses_target() || index.uses_target(),
            Self::Slice {
                receiver,
                start,
                end,
            } => receiver.uses_target() || start.uses_target() || end.uses_target(),
        }
    }

    pub(super) fn qualified_name(&self) -> Option<String> {
        match self {
            Self::Name(name) => Some(name.clone()),
            Self::Member { receiver, name } => receiver
                .qualified_name()
                .map(|receiver| format!("{receiver}.{name}")),
            _ => None,
        }
    }

    pub(super) fn evaluate(&self, context: &EvalContext<'_>) -> Result<Value, BsedError> {
        context.charge_expression()?;
        match self {
            Self::IntegerContext { ty, value } => {
                let value = value.evaluate(context)?;
                super::host_value(&super::value_for_host_type(
                    &value,
                    &super::HostType::Integer(*ty),
                    context,
                )?)
            }
            Self::Literal(value) => Ok(value.clone()),
            Self::Name(name) => resolve_name(name, context),
            Self::Conditional {
                condition,
                then_value,
                else_value,
            } => {
                if condition.evaluate(context)?.into_bool()? {
                    then_value.evaluate(context)
                } else {
                    else_value.evaluate(context)
                }
            }
            Self::Let {
                binding,
                value,
                body,
            } => Self::evaluate_let_chain(binding, value, body, context),
            Self::Program { statements, result } => {
                if context.host_fuel.is_none() {
                    return Err(BsedError::Evaluation(
                        "local programs require bounded host evaluation".into(),
                    ));
                }
                let mut locals = BTreeMap::new();
                if evaluate_program(statements, &mut locals, context)? != ProgramFlow::Next {
                    return Err(BsedError::Evaluation(
                        "loop control escaped its loop".into(),
                    ));
                }
                result.evaluate(&context.with_locals(&locals))
            }
            Self::Fold {
                index,
                state,
                count,
                initial,
                maximum,
                condition,
                body,
            } => {
                if context.host_fuel.is_none() {
                    return Err(BsedError::Evaluation(
                        "fold requires bounded host evaluation".into(),
                    ));
                }
                let count = count.evaluate(context)?.into_int()?;
                let count = u16::try_from(count)
                    .ok()
                    .filter(|&n| n <= *maximum)
                    .ok_or_else(|| {
                        BsedError::Evaluation("fold count is outside its declared bound".into())
                    })?;
                let mut value = bind_literal(initial.evaluate(context)?);
                if count == 0 {
                    return Ok(value);
                }
                let ordinal_type = crate::IntegerType {
                    signed: false,
                    bits: 64,
                };
                let mut locals = BTreeMap::from([
                    (index.clone(), Value::Int(0)),
                    (state.clone(), Value::Int(0)),
                ]);
                for i in 0..count {
                    *locals.get_mut(index).expect("fold ordinal slot") =
                        Value::Integer(crate::OwnedInteger {
                            ty: ordinal_type,
                            value: i.into(),
                        });
                    *locals.get_mut(state).expect("fold state slot") = value;
                    let iteration = context.with_locals(&locals);
                    if let Some(condition) = condition
                        && !condition.evaluate(&iteration)?.into_bool()?
                    {
                        return Ok(locals.remove(state).expect("bound fold state"));
                    }
                    value = bind_literal(body.evaluate(&iteration)?);
                }
                Ok(value)
            }
            Self::Match { value, arms } => {
                let value = value.evaluate(context)?;
                for (pattern, body) in arms {
                    if let Some(bindings) = pattern.select(&value)? {
                        return body.evaluate(&context.with_locals(&bindings));
                    }
                }
                Err(BsedError::Evaluation(
                    "owned match has no selected arm".into(),
                ))
            }
            Self::Unary { operator, value } => {
                let value = value.evaluate(context)?;
                match *operator {
                    "!" => Ok(Value::Bool(!value.into_bool()?)),
                    "-" | "~" if matches!(value, Value::Integer(_)) => {
                        let Value::Integer(value) = value else {
                            unreachable!()
                        };
                        Ok(Value::Integer(value.unary(operator)?))
                    }
                    "-" if matches!(value, Value::F32(_) | Value::F64(_)) => Ok(match value {
                        Value::F32(bits) => Value::F32(bits ^ (1_u32 << 31)),
                        Value::F64(bits) => Value::F64(bits ^ (1_u64 << 63)),
                        _ => unreachable!(),
                    }),
                    "-" => {
                        let literal = matches!(value, Value::IntegerLiteral(_));
                        value
                            .into_int_in(context)?
                            .checked_neg()
                            .filter(|value| *value != i128::MIN)
                            .map(|value| {
                                if literal {
                                    Value::IntegerLiteral(value)
                                } else {
                                    Value::Int(value)
                                }
                            })
                            .ok_or_else(|| arithmetic_failure(operator))
                    }
                    "~" => {
                        let literal = matches!(value, Value::IntegerLiteral(_));
                        let result = !value.into_int_in(context)?;
                        if result == i128::MIN {
                            Err(arithmetic_failure(operator))
                        } else {
                            Ok(if literal {
                                Value::IntegerLiteral(result)
                            } else {
                                Value::Int(result)
                            })
                        }
                    }
                    _ => Err(BsedError::Evaluation(format!(
                        "unsupported unary operator `{operator}`"
                    ))),
                }
            }
            Self::Binary {
                operator,
                left,
                right,
            } => {
                if *operator == "&&" {
                    let left_missing = match left.evaluate(context) {
                        Ok(value) => {
                            if !value.into_bool()? {
                                return Ok(Value::Bool(false));
                            }
                            false
                        }
                        Err(_) if context.target_unavailable.is_some_and(std::cell::Cell::get) => {
                            context.target_unavailable.unwrap().set(false);
                            true
                        }
                        Err(err) => return Err(err),
                    };
                    let right_val = right.evaluate(context)?.into_bool()?;
                    if !right_val {
                        return Ok(Value::Bool(false));
                    }
                    if left_missing {
                        context.target_unavailable.unwrap().set(true);
                        return Err(BsedError::Range);
                    }
                    return Ok(Value::Bool(true));
                }
                if *operator == "||" {
                    let left_missing = match left.evaluate(context) {
                        Ok(value) => {
                            if value.into_bool()? {
                                return Ok(Value::Bool(true));
                            }
                            false
                        }
                        Err(_) if context.target_unavailable.is_some_and(std::cell::Cell::get) => {
                            context.target_unavailable.unwrap().set(false);
                            true
                        }
                        Err(err) => return Err(err),
                    };
                    let right_val = right.evaluate(context)?.into_bool()?;
                    if right_val {
                        return Ok(Value::Bool(true));
                    }
                    if left_missing {
                        context.target_unavailable.unwrap().set(true);
                        return Err(BsedError::Range);
                    }
                    return Ok(Value::Bool(false));
                }
                apply_operator(
                    operator,
                    left.evaluate(context)?,
                    right.evaluate(context)?,
                    context,
                )
            }
            Self::List(expressions) => {
                let values = expressions
                    .iter()
                    .map(|expression| expression.evaluate(context))
                    .collect::<Result<Vec<_>, _>>()?;
                let element_type = if let Some(first) = values.first() {
                    let expected = first.kind(context)?;
                    for value in values.iter().skip(1) {
                        if value.kind(context)? != expected {
                            return Err(BsedError::Evaluation(
                                "List elements must have one exact type".into(),
                            ));
                        }
                    }
                    Some(expected)
                } else {
                    None
                };
                Ok(Value::List {
                    element_type,
                    values: values.into(),
                })
            }
            Self::Variant {
                value_type,
                variant,
                fields,
            } => {
                let specialized;
                let value_type = if crate::host_generics::is_generic(value_type) {
                    specialized = crate::host_generics::specialize(
                        value_type,
                        context.host_type_arguments.ok_or_else(|| {
                            BsedError::Evaluation(
                                "owned constructor requires a pure function type context".into(),
                            )
                        })?,
                    )?;
                    &specialized
                } else {
                    value_type.as_ref()
                };
                let mut values = BTreeMap::new();
                for (name, expression) in fields {
                    let value = expression.evaluate(context)?;
                    if values.insert(name.clone(), value).is_some() {
                        return Err(BsedError::Evaluation(
                            "duplicate owned variant field".into(),
                        ));
                    }
                }
                let value = Value::Variant {
                    value_type: Box::new(value_type.clone()),
                    variant: variant.clone(),
                    fields: values,
                };
                // Check the exact variant and every payload type before this
                // owned value can be bound, emitted, or passed to a helper.
                owned_value(value, value_type, context)
            }
            Self::Member { receiver, name } => {
                // Only check declared qualified constants (`Enum.Variant` or
                // extended format/arch names) when schema/target can declare them,
                // avoiding per-boundary `String` allocations in `where` clauses.
                let may_have_declared = context.target.is_some()
                    || context.schema.is_some_and(|s| {
                        !s.enums().is_empty()
                            || !s.format_extensions().is_empty()
                            || !s.arch_extensions().is_empty()
                    });
                if may_have_declared
                    && let Some(qualified) = self.qualified_name()
                    && !qualified.starts_with("self.")
                    && let Some(value) = resolve_declared_constant(&qualified, context)?
                {
                    return Ok(value);
                }
                // Zero-allocation fast path for `cap.value` / `cap.len` / `cap.pos`
                // / `cap.end` / `cap.count` / `cap.target` in `where` predicates
                // without materializing `Value::Capture(String)`.
                if let Self::Name(cap_name) = receiver.as_ref()
                    && !context.has_local(cap_name)
                    && cap_name != "self"
                    && !context.bindings.contains_key(cap_name)
                    && context
                        .region_start
                        .captures
                        .and_then(|c| c.arguments.get(cap_name.as_str()))
                        .is_none()
                {
                    if context.captures.contains_key(cap_name) {
                        return evaluate_capture_member(cap_name, name, context);
                    }
                    if let Some((full_name, _)) = context.captures.unique_suffix(cap_name) {
                        return evaluate_capture_member(full_name, name, context);
                    }
                }
                evaluate_member(receiver.evaluate(context)?, name, context)
            }
            Self::Call { callee, arguments } => Self::evaluate_call(callee, arguments, context),
            Self::ListAt { receiver, index } => {
                let Value::List { values, .. } = receiver.evaluate(context)? else {
                    return Err(BsedError::Evaluation(
                        "indexed iterator source is not a List".into(),
                    ));
                };
                let index = usize::try_from(index.evaluate(context)?.into_int()?)
                    .map_err(|_| BsedError::Evaluation("List index is outside its range".into()))?;
                values
                    .get(index)
                    .cloned()
                    .ok_or_else(|| BsedError::Evaluation("List index is outside its range".into()))
            }
            Self::Slice {
                receiver,
                start,
                end,
            } => slice_value(
                receiver.evaluate(context)?,
                start.evaluate(context)?.into_int_in(context)?,
                end.evaluate(context)?.into_int_in(context)?,
            ),
        }
    }

    // A block's consecutive locals share one scope. Each initializer sees
    // the preceding bindings and is charged once under the same budget.
    fn evaluate_let_chain(
        binding: &str,
        value: &Self,
        mut body: &Self,
        context: &EvalContext<'_>,
    ) -> Result<Value, BsedError> {
        let value = bind_literal(value.evaluate(context)?);
        let mut locals = BTreeMap::new();
        locals.insert(binding.to_owned(), value);
        while let Self::Let {
            binding,
            value,
            body: next,
        } = body
        {
            context.charge_expression()?;
            let value = value.evaluate(&context.with_locals(&locals))?;
            locals.insert(binding.clone(), bind_literal(value));
            body = next;
        }
        body.evaluate(&context.with_locals(&locals))
    }

    fn evaluate_call(
        callee: &Self,
        arguments: &[(String, Self)],
        context: &EvalContext<'_>,
    ) -> Result<Value, BsedError> {
        if let Self::Name(name) = callee
            && let Some(function) = context.host_functions.and_then(|f| f.get(name))
        {
            // External function maps can contain recursion even when
            // source checking rejects it. Bound evaluator frames well
            // before an ordinary embedding thread exhausts its stack.
            if context.host_depth >= 32 {
                return Err(BsedError::Evaluation(
                    "pure helper exceeds the host call-depth bound".into(),
                ));
            }
            if arguments.len() != function.parameters.len() {
                return Err(BsedError::Evaluation(format!(
                    "pure helper `{name}` has the wrong argument count"
                )));
            }
            let mut type_arguments = BTreeMap::new();
            let mut bindings = BTreeMap::new();
            // Evaluate once, in authored order, before entering the
            // helper's isolated lexical scope.
            for (label, argument) in arguments {
                let expected = function
                    .parameters
                    .iter()
                    .find(|(n, _)| n == label)
                    .map(|(_, ty)| ty)
                    .ok_or_else(|| {
                        BsedError::Evaluation(format!(
                            "pure helper `{name}` has no parameter `{label}`"
                        ))
                    })?;
                let value = argument.evaluate(context)?;
                let specialized;
                let expected = if crate::host_generics::is_generic(expected) {
                    crate::host_generics::bind(
                        expected,
                        value.kind(context)?,
                        &mut type_arguments,
                    )?;
                    specialized = crate::host_generics::specialize(expected, &type_arguments)?;
                    &specialized
                } else {
                    expected
                };
                let value = owned_value(value, expected, context)?;
                if bindings.insert(label.clone(), value).is_some() {
                    return Err(BsedError::Evaluation(format!(
                        "pure helper `{name}` repeats argument `{label}`"
                    )));
                }
            }
            let scalars = BTreeMap::new();
            let nested = EvalContext {
                captures: crate::CapturesRef::Empty,
                bindings: &scalars,
                region_start: RegionStart::default(),
                target: None,
                schema: None,
                host_functions: context.host_functions,
                host_fuel: context.host_fuel,
                host_depth: context.host_depth + 1,
                host_locals: Some(HostLocals {
                    values: &bindings,
                    parent: None,
                }),
                host_type_arguments: Some(&type_arguments),
                target_unavailable: None,
            };
            return owned_value(
                function.body.expression.evaluate(&nested)?,
                &function.result,
                &nested,
            );
        }
        if let Self::Name(name) = callee
            && let Some(fuel) = context.host_fuel
            && let Some(builtin) = crate::HostBuiltin::find(name)
        {
            let parameters = builtin.parameters();
            let mut values = vec![None; parameters.len()];
            for (label, argument) in arguments {
                let index = parameters
                    .iter()
                    .position(|(name, _)| name == label)
                    .ok_or_else(|| {
                        BsedError::Evaluation(format!("`{name}` has no argument `{label}`"))
                    })?;
                let value = argument.evaluate(context)?;
                if values[index].replace(value).is_some() {
                    return Err(BsedError::Evaluation(format!(
                        "`{name}` repeats argument `{label}`"
                    )));
                }
            }
            let values = values
                .into_iter()
                .collect::<Option<Vec<_>>>()
                .ok_or_else(|| {
                    BsedError::Evaluation(format!("`{name}` needs every declared argument"))
                })?;
            return builtin.evaluate(values, fuel);
        }
        let Self::Member { receiver, name } = callee else {
            return Err(BsedError::Evaluation(
                "only declared target locators are callable".into(),
            ));
        };
        let receiver = receiver.evaluate(context)?;
        let arguments = arguments
            .iter()
            .map(|(label, value)| Ok((label.clone(), value.evaluate(context)?)))
            .collect::<Result<Vec<_>, BsedError>>()?;
        evaluate_locator(receiver, name, &arguments, context)
    }
}

fn bind_literal(value: Value) -> Value {
    match value {
        Value::IntegerLiteral(value) => Value::Int(value),
        value => value,
    }
}

/// Convert context-dependent literals at a lexical boundary without
/// flattening shared byte and list ranges on each pure helper call.
fn owned_value(
    value: Value,
    expected: &crate::HostType,
    context: &EvalContext<'_>,
) -> Result<Value, BsedError> {
    let specialized;
    let expected = if crate::host_generics::is_generic(expected) {
        specialized = crate::host_generics::specialize(
            expected,
            context.host_type_arguments.ok_or_else(|| {
                BsedError::Evaluation("missing pure function type context".into())
            })?,
        )?;
        &specialized
    } else {
        expected
    };
    match (value, expected) {
        (value @ Value::Bytes(_), crate::HostType::Bytes) => Ok(value),
        (
            Value::List {
                element_type: actual,
                values,
            },
            crate::HostType::List(element),
        ) => {
            let kind = crate::host_type_kind(element)?;
            if actual.as_ref().is_some_and(|actual| *actual != kind) {
                return Err(BsedError::Evaluation(
                    "List has the wrong exact element type".into(),
                ));
            }
            let values = if values.is_checked() {
                values
            } else {
                let mut elements = values.into_vec();
                for item in &mut elements {
                    *item = owned_value(std::mem::replace(item, Value::Null), element, context)?;
                }
                crate::value_model::ListValues::checked(elements)
            };
            Ok(Value::List {
                element_type: Some(kind),
                values,
            })
        }
        (
            Value::Variant {
                value_type,
                variant,
                mut fields,
            },
            crate::HostType::Variant { variants, .. },
        ) if value_type.as_ref() == expected => {
            let declared = variants
                .get(&variant)
                .ok_or_else(|| BsedError::Evaluation("unknown owned variant".into()))?;
            if declared.len() != fields.len() {
                return Err(BsedError::Evaluation(
                    "owned variant has the wrong field count".into(),
                ));
            }
            let fields = declared
                .iter()
                .map(|(name, ty)| {
                    let value = fields.remove(name).ok_or_else(|| {
                        BsedError::Evaluation(format!("missing owned variant field {name}"))
                    })?;
                    Ok((name.clone(), owned_value(value, ty, context)?))
                })
                .collect::<Result<_, BsedError>>()?;
            Ok(Value::Variant {
                value_type,
                variant,
                fields,
            })
        }
        (value, expected) => super::host_value(&value_for_host_type(&value, expected, context)?),
    }
}

pub(super) fn parse_string_encoding(name: &str) -> Result<StringEncoding, BsedError> {
    match name {
        "ascii" => Ok(StringEncoding::Ascii),
        "asciiz" => Ok(StringEncoding::AsciiZ),
        "utf8" => Ok(StringEncoding::Utf8),
        "utf8z" => Ok(StringEncoding::Utf8Z),
        "utf16le" => Ok(StringEncoding::Utf16Le),
        "utf16be" => Ok(StringEncoding::Utf16Be),
        _ => Err(BsedError::Evaluation(format!(
            "unknown string encoding `{name}`"
        ))),
    }
}

fn evaluate_capture_member(
    capture_name: &str,
    name: &str,
    context: &EvalContext<'_>,
) -> Result<Value, BsedError> {
    let capture = capture_value(capture_name, context.captures)?;
    let file_bytes = context.region_start.captures.and_then(|c| {
        // A named capture may also be reached through its unqualified suffix.
        c.bytes.get(capture_name).or_else(|| {
            let suffix_len = capture_name.len();
            c.bytes
                .iter()
                .find(|(k, _)| {
                    k.len() > suffix_len
                        && k.as_bytes()[k.len() - suffix_len - 1] == b'.'
                        && k.ends_with(capture_name)
                })
                .map(|(_, v)| v)
        })
    });
    let length = file_bytes.map_or(capture.bytes.len(), |s| s.len);
    match name {
        "bytes" => Ok(file_bytes.map_or_else(
            || Value::Bytes(crate::host_bytes::ByteValue::from_slice(capture.bytes)),
            |s| Value::FileBytes(s.clone()),
        )),
        "value" => capture
            .scalar
            .map(Value::Int)
            .ok_or_else(|| BsedError::UnknownCapture(format!("{capture_name}.value"))),
        "len" => Ok(Value::Int(length as i128)),
        "count" => capture
            .count
            .map(|value| Value::Int(i128::from(value)))
            .ok_or_else(|| BsedError::UnknownCapture(format!("{capture_name}.count"))),
        // The place a position-dependent operand reaches, in the same signed
        // region coordinates as `pos` (negative if reaching before the region).
        // A child capture named `target` keeps its meaning; inside a `where`
        // predicate, a non-position-dependent assembly operand (e.g. `jmp rax`
        // matched by untyped `jmp $t`) rejects the candidate without aborting
        // the scan or allocating.
        "target" if capture.target.is_some() => Ok(Value::Int(
            capture.target.unwrap() - i128::from(context.region_start.file),
        )),
        "target" if capture.assembly_type.is_some() => {
            if let Some(flag) = context.target_unavailable {
                flag.set(true);
                Err(BsedError::Range)
            } else {
                Err(BsedError::UnknownCapture(format!("{capture_name}.target")))
            }
        }
        "pos" => {
            let pos = capture
                .offset
                .checked_add(context.region_start.snapshot_origin)
                .and_then(|abs| abs.checked_sub(context.region_start.file))
                .ok_or(BsedError::Range)?;
            Ok(Value::Int(i128::from(pos)))
        }
        "end" => {
            let pos = capture
                .offset
                .checked_add(context.region_start.snapshot_origin)
                .and_then(|abs| abs.checked_sub(context.region_start.file))
                .ok_or(BsedError::Range)?;
            Ok(Value::Int(i128::from(
                pos.checked_add(length as u64).ok_or(BsedError::Range)?,
            )))
        }
        _ => {
            let child = format!("{capture_name}.{name}");
            if context.captures.contains_key(&child) {
                Ok(Value::Capture(child))
            } else {
                Err(BsedError::UnknownCapture(child))
            }
        }
    }
}

pub(super) fn evaluate_member(
    receiver: Value,
    name: &str,
    context: &EvalContext<'_>,
) -> Result<Value, BsedError> {
    match receiver {
        Value::Capture(capture_name) => evaluate_capture_member(&capture_name, name, context),
        Value::FileBytes(bytes) => match name {
            "bytes" => Ok(Value::FileBytes(bytes)),
            "len" => Ok(Value::Int(bytes.len as i128)),
            _ => Err(BsedError::Evaluation(format!(
                "Bytes has no member `{name}`"
            ))),
        },
        Value::Bytes(bytes) => match name {
            "bytes" => Ok(Value::Bytes(bytes)),
            "len" => Ok(Value::Int(bytes.len() as i128)),
            _ => Err(BsedError::Evaluation(format!(
                "Bytes has no member `{name}`"
            ))),
        },
        Value::List { values, .. } if name == "len" => Ok(Value::Int(values.len() as i128)),
        Value::Variant { fields, .. } => fields
            .get(name)
            .cloned()
            .ok_or_else(|| BsedError::Evaluation(format!("owned variant has no field {name}"))),
        Value::Structural(node) => evaluate_property(&node, name, context),
        _ => Err(BsedError::Evaluation(format!(
            "value has no member `{name}`"
        ))),
    }
}
pub(super) fn evaluate_property(
    node: &str,
    member: &str,
    context: &EvalContext<'_>,
) -> Result<Value, BsedError> {
    let facts = context.target.ok_or_else(target_unavailable)?;
    let node = facts
        .definition()
        .nodes
        .iter()
        .find(|candidate| candidate.id == node)
        .ok_or_else(target_unavailable)?;
    let fact = node
        .properties
        .iter()
        .find(|fact| fact.member == member)
        .ok_or_else(target_unavailable)?;
    fact_value(&fact.result)
}

pub(super) fn evaluate_locator(
    receiver: Value,
    member: &str,
    arguments: &[(String, Value)],
    context: &EvalContext<'_>,
) -> Result<Value, BsedError> {
    let Value::Structural(node_id) = receiver else {
        return Err(BsedError::Evaluation(
            "locator receiver is not a structural target value".into(),
        ));
    };
    let facts = context.target.ok_or_else(target_unavailable)?;
    let node = facts
        .definition()
        .nodes
        .iter()
        .find(|candidate| candidate.id == node_id)
        .ok_or_else(target_unavailable)?;
    let structural = facts
        .schema()
        .definition()
        .structural
        .iter()
        .find(|candidate| candidate.name == node.kind)
        .ok_or_else(target_unavailable)?;
    let mut matches = Vec::new();
    for declaration in &structural.members {
        let TargetMemberSchema::Locator {
            name,
            arguments: expected,
            ..
        } = declaration
        else {
            continue;
        };
        if name != member || expected.len() != arguments.len() {
            continue;
        }
        let mut ordered = Vec::with_capacity(expected.len());
        let mut valid = true;
        for expected_argument in expected {
            let Some((_, actual)) = arguments
                .iter()
                .find(|(label, _)| label == &expected_argument.name)
            else {
                valid = false;
                break;
            };
            if let (Value::FileBytes(span), super::HostType::Bytes) =
                (actual, &expected_argument.kind)
            {
                ordered.push(Err(span));
            } else if let Ok(value) = value_for_host_type(actual, &expected_argument.kind, context)
            {
                ordered.push(Ok(value))
            } else {
                valid = false;
                break;
            }
        }
        if valid {
            matches.push(ordered);
        }
    }
    let [ordered] = matches.as_slice() else {
        return Err(BsedError::Evaluation(format!(
            "locator `{member}` does not resolve to exactly one signature"
        )));
    };
    for fact in &node.locators {
        if fact.member != member || fact.arguments.len() != ordered.len() {
            continue;
        }
        let mut equal = true;
        for (arg, supplied) in ordered.iter().zip(&fact.arguments) {
            equal = match (arg, supplied) {
                (Ok(value), other) => value == other,
                (Err(span), super::HostValue::Bytes(bytes)) => span.equals_bytes(bytes)?,
                _ => false,
            };
            if !equal {
                break;
            }
        }
        if equal {
            return fact_value(&fact.result);
        }
    }
    Err(target_unavailable())
}

pub(super) fn slice_value(value: Value, start: i128, end: i128) -> Result<Value, BsedError> {
    let start = usize::try_from(start)
        .map_err(|_| BsedError::Evaluation("slice start is out of range".into()))?;
    let end = usize::try_from(end)
        .map_err(|_| BsedError::Evaluation("slice end is out of range".into()))?;
    if start > end {
        return Err(BsedError::Evaluation(
            "slice start exceeds slice end".into(),
        ));
    }
    match value {
        Value::FileBytes(bytes) => bytes
            .slice(start..end)
            .map(Value::FileBytes)
            .ok_or_else(|| BsedError::Evaluation("byte slice is out of range".into())),
        Value::Bytes(bytes) => bytes
            .slice(start, end)
            .map(Value::Bytes)
            .ok_or_else(|| BsedError::Evaluation("byte slice is out of range".into())),
        Value::List {
            element_type,
            values,
        } => values
            .slice(start..end)
            .map(|values| Value::List {
                element_type,
                values,
            })
            .ok_or_else(|| BsedError::Evaluation("List slice is out of range".into())),
        _ => Err(BsedError::Evaluation(
            "only Bytes and List values can be sliced".into(),
        )),
    }
}
