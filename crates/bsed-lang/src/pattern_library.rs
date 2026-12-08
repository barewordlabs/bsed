//! Pattern library.

use super::{
    Atom, BTreeMap, BTreeSet, BindingValue, BsedError, BsedLimits, BsedWorkCharge, ByteAtom,
    ByteMatcher, Cardinality, CompiledExpressionPlan, Emission, EngineCapture, Expression,
    MatchExecution, MatchRecord, Ordering, ParsedBsedPattern, Pattern, PatternParameterType,
    PatternReference, Plan, PlanStatus, Repetition, Rule, RuleBody, RuleSchema, ScalarKind,
    TargetFacts, Term, Value, WidthPolicy, assembly, assembly_values, capture_value, evaluate,
    parse_pattern, rewrite_rule, syntax, validate_rule_expressions,
};

#[derive(Clone, Debug)]
pub(super) struct PatternEntry {
    pub(super) rule: Rule,
    pub(super) parameters: Vec<String>,
    pub(super) assembly_types: BTreeMap<String, String>,
}
#[derive(Clone, Debug, Default)]
pub struct PatternLibrary {
    pub(super) patterns: BTreeMap<String, PatternEntry>,
}
impl PatternLibrary {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn define(&mut self, name: impl Into<String>, body: &str) -> Result<(), BsedError> {
        self.define_with_parameters(name, &[] as &[&str], body)
    }

    pub fn define_with_parameters(
        &mut self,
        name: impl Into<String>,
        parameters: &[impl AsRef<str>],
        body: &str,
    ) -> Result<(), BsedError> {
        let (pattern, predicate) = parse_pattern(body)?;
        let parameters = parameters
            .iter()
            .map(|parameter| parameter.as_ref().to_owned())
            .collect::<Vec<_>>();
        self.insert_parsed(name.into(), parameters, BTreeMap::new(), pattern, predicate)
    }

    pub fn define_with_typed_parameters(
        &mut self,
        name: impl Into<String>,
        parameters: &[crate::syntax::PatternParameter],
        body: &str,
    ) -> Result<(), BsedError> {
        let name = name.into();
        let names = parameters
            .iter()
            .map(|parameter| parameter.name.clone())
            .collect::<Vec<_>>();
        let (pattern, predicate) = parse_pattern(body)?;
        let assembly_types = parameters
            .iter()
            .filter_map(|parameter| match &parameter.kind {
                PatternParameterType::Assembly(kind) => {
                    Some((parameter.name.clone(), kind.clone()))
                }
                _ => None,
            })
            .collect();
        self.insert_parsed(name, names, assembly_types, pattern, predicate)
    }

    /// Define a named pattern from an identity-bound parsed artifact.
    pub fn define_parsed_with_typed_parameters(
        &mut self,
        name: impl Into<String>,
        parameters: &[crate::syntax::PatternParameter],
        parsed: &ParsedBsedPattern,
    ) -> Result<(), BsedError> {
        let names = parameters
            .iter()
            .map(|parameter| parameter.name.clone())
            .collect::<Vec<_>>();
        let assembly_types = parameters
            .iter()
            .filter_map(|parameter| match &parameter.kind {
                PatternParameterType::Assembly(kind) => {
                    Some((parameter.name.clone(), kind.clone()))
                }
                _ => None,
            })
            .collect();
        self.insert_parsed(
            name.into(),
            names,
            assembly_types,
            parsed.ast().clone(),
            parsed.predicate().map(str::to_owned),
        )
    }

    pub(super) fn insert_parsed(
        &mut self,
        name: String,
        parameters: Vec<String>,
        assembly_types: BTreeMap<String, String>,
        pattern: Pattern,
        predicate: Option<String>,
    ) -> Result<(), BsedError> {
        if self.patterns.contains_key(&name) {
            return Err(BsedError::Argument {
                pattern: name,
                message: "duplicate definition".into(),
            });
        }
        let unique = parameters.iter().collect::<BTreeSet<_>>();
        if unique.len() != parameters.len() {
            return Err(BsedError::Argument {
                pattern: name,
                message: "duplicate parameter".into(),
            });
        }
        let rule = Rule {
            terms: pattern.alternatives[0].clone(),
            pattern,
            predicate,
            body: RuleBody::Emission {
                emission: Vec::new(),
            },
        };
        validate_rule_expressions(&rule, false)?;
        let inserted_name = name.clone();
        self.patterns.insert(
            name,
            PatternEntry {
                rule,
                parameters,
                assembly_types,
            },
        );
        if let Err(error) = self.validate_cycles() {
            self.patterns.remove(&inserted_name);
            return Err(error);
        }
        Ok(())
    }

    #[must_use]
    pub fn get(&self, name: &str) -> Option<&Rule> {
        self.patterns.get(name).map(|entry| &entry.rule)
    }

    /// Return whether any named pattern contains an assembly atom.
    #[must_use]
    pub fn has_assembly(&self) -> bool {
        self.patterns
            .values()
            .any(|entry| syntax::rule_has_assembly(&entry.rule))
    }

    /// Check every named-pattern argument in `rule` where it is written:
    /// an Int literal against its assembly-typed parameter's range or class,
    /// a capture against the parameter's kind and classes.
    pub fn check_arguments(&self, rule: &Rule, architecture: &str) -> Result<(), BsedError> {
        let parsed = assembly::Architecture::parse(architecture)
            .map_err(|error| BsedError::Evaluation(error.to_string()))?;
        self.check_pattern_arguments(&rule.pattern, parsed, &BTreeMap::new())
    }

    fn check_pattern_arguments(
        &self,
        pattern: &Pattern,
        architecture: assembly::Architecture,
        inherited: &BTreeMap<String, assembly::StaticType>,
    ) -> Result<(), BsedError> {
        for sequence in &pattern.alternatives {
            let mut scope = inherited.clone();
            for term in sequence {
                match &term.atom {
                    Atom::Scalar(kind) | Atom::Computed { kind, .. } => {
                        if let Some(capture) = &term.capture {
                            scope.insert(
                                capture.clone(),
                                assembly::StaticType::integer(format!(
                                    "{capture}={}",
                                    kind.spelling()
                                )),
                            );
                        }
                    }
                    Atom::Assembly {
                        text,
                        program: Some(program),
                        ..
                    } => {
                        for (name, classes) in program.hole_types() {
                            scope.entry(name).or_insert(assembly::StaticType {
                                classes: Some(classes),
                                origin: text.clone(),
                                values: None,
                            });
                        }
                    }
                    Atom::Group(nested)
                    | Atom::Assertion {
                        pattern: nested, ..
                    } => {
                        self.check_pattern_arguments(nested, architecture, &scope)?;
                    }
                    Atom::Named(reference) => {
                        let Some(entry) = self.entry(&reference.name) else {
                            continue;
                        };
                        for argument in &reference.arguments {
                            let Some(spec) = entry.assembly_types.get(&argument.name) else {
                                continue;
                            };
                            let expression = argument.expression.trim();
                            let reject = |message: String| BsedError::Argument {
                                pattern: reference.name.clone(),
                                message: format!(
                                    "argument `{}: {expression}`: {message}",
                                    argument.name
                                ),
                            };
                            if let Some(value) = integer_literal(expression) {
                                assembly::validate_value(architecture, spec, value)
                                    .map_err(|error| reject(error.to_string()))?;
                            } else if let Some(bound) = scope.get(expression) {
                                let parameter = assembly::StaticType::from_spec(
                                    architecture,
                                    spec,
                                    &format!("parameter `{}: {spec}`", argument.name),
                                );
                                let meets = match (&parameter.classes, &bound.classes) {
                                    (Some(wanted), _) => !assembly::meet(
                                        architecture,
                                        bound.classes.as_deref(),
                                        wanted,
                                    )
                                    .is_empty(),
                                    (None, Some(held)) => {
                                        !assembly::meet(architecture, None, held).is_empty()
                                    }
                                    (None, None) => true,
                                };
                                if !meets {
                                    return Err(reject(format!(
                                        "`{expression}` is {} ({}), but `{}` is {}",
                                        assembly::describe(architecture, bound.classes.as_deref()),
                                        bound.origin,
                                        argument.name,
                                        assembly::describe(
                                            architecture,
                                            parameter.classes.as_deref()
                                        ),
                                    )));
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }

    /// Every named pattern that contains assembly atoms, with their text.
    #[must_use]
    pub fn assembly_atoms(&self) -> Vec<(String, Vec<String>)> {
        self.patterns
            .iter()
            .map(|(name, entry)| (name.clone(), syntax::rule_assembly_atoms(&entry.rule)))
            .filter(|(_, atoms)| !atoms.is_empty())
            .collect()
    }

    /// Resolve every assembly atom in this library for one compile-time architecture.
    pub fn resolve_assembly(&mut self, architecture: &str) -> Result<(), BsedError> {
        for entry in self.patterns.values_mut() {
            syntax::resolve_rule_assembly_with_parameters(
                &mut entry.rule,
                architecture,
                &entry.assembly_types,
            )?;
        }
        // Named patterns that call other named patterns check their
        // arguments once every atom is typed.
        for entry in self.patterns.values() {
            self.check_arguments(&entry.rule, architecture)?;
        }
        Ok(())
    }

    pub(super) fn entry(&self, name: &str) -> Option<&PatternEntry> {
        self.patterns.get(name)
    }

    pub(super) fn validate_cycles(&self) -> Result<(), BsedError> {
        fn visit(
            name: &str,
            library: &PatternLibrary,
            active: &mut Vec<String>,
            done: &mut BTreeSet<String>,
        ) -> Result<(), BsedError> {
            if let Some(at) = active.iter().position(|item| item == name) {
                let mut cycle = active[at..].to_vec();
                cycle.push(name.into());
                return Err(BsedError::PatternCycle(cycle.join(" -> ")));
            }
            if done.contains(name) {
                return Ok(());
            }
            let Some(entry) = library.entry(name) else {
                return Ok(());
            };
            active.push(name.into());
            let mut references = Vec::new();
            collect_references(&entry.rule.pattern, &mut references);
            for reference in references {
                if library.entry(&reference).is_some() {
                    visit(&reference, library, active, done)?;
                }
            }
            active.pop();
            done.insert(name.into());
            Ok(())
        }
        let mut done = BTreeSet::new();
        for name in self.patterns.keys() {
            visit(name, self, &mut Vec::new(), &mut done)?;
        }
        Ok(())
    }

    pub(crate) fn validate_pattern_references(&self, pattern: &Pattern) -> Result<(), BsedError> {
        let mut references = Vec::new();
        collect_references(pattern, &mut references);
        for reference in references {
            if self.entry(&reference).is_none() {
                return Err(BsedError::UnknownPattern(reference));
            }
        }
        Ok(())
    }
}

pub(super) fn collect_references(pattern: &Pattern, output: &mut Vec<String>) {
    for sequence in &pattern.alternatives {
        for term in sequence {
            match &term.atom {
                Atom::Named(reference) => output.push(reference.name.clone()),
                Atom::Group(pattern) | Atom::Assertion { pattern, .. } => {
                    collect_references(pattern, output);
                }
                _ => {}
            }
        }
    }
}

use crate::file_rewrite::{Priority, States};

#[derive(Clone, Debug)]
pub(super) struct State {
    pub(super) cursor: usize,
    pub(super) captures: BTreeMap<String, EngineCapture>,
    pub(super) file_captures: crate::file_rewrite::FileCaptures,
    pub(super) repetition_priority: Priority,
    pub(super) alternation_priority: Priority,
}
impl State {
    pub(super) fn at(cursor: usize) -> Self {
        Self {
            cursor,
            captures: BTreeMap::new(),
            file_captures: Default::default(),
            repetition_priority: Default::default(),
            alternation_priority: Default::default(),
        }
    }
}

/// Offsets into a scan snapshot and its optional linear disassembly.
#[derive(Clone, Debug, Default)]
pub(crate) struct ScanLayout {
    pub(crate) origin: u64,
    boundaries: Option<(usize, std::sync::Arc<[u64]>)>,
}

impl ScanLayout {
    pub(crate) fn region_start(
        &self,
        snapshot: usize,
    ) -> crate::expression_parser::RegionStart<'static> {
        crate::expression_parser::RegionStart {
            snapshot,
            captures: None,
            file: self.origin + snapshot as u64,
        }
    }

    pub(crate) fn decode_boundaries(
        &mut self,
        input: &[u8],
        arch: &str,
        anchor: u64,
        end: u64,
    ) -> Result<(), BsedError> {
        let arch = crate::assembly::Architecture::parse(arch)
            .map_err(|e| BsedError::Evaluation(e.to_string()))?;
        let anchor = usize::try_from(anchor).map_err(|_| BsedError::Range)?;
        let end = usize::try_from(end).map_err(|_| BsedError::Range)?;
        if end > input.len() {
            return Err(BsedError::Range);
        }
        if anchor > end {
            self.boundaries = Some((anchor, Default::default()));
            return Ok(());
        }
        let address = self.origin + anchor as u64;
        arch.check_alignment(address)?;
        let backend = crate::assembly::active_backend()
            .ok_or_else(|| BsedError::Evaluation("no assembly backend is registered".into()))?;
        let mut bits = vec![0_u64; end.saturating_sub(anchor) / 64 + 1];
        let mut cursor = anchor;
        while cursor <= end {
            let bit = cursor - anchor;
            bits[bit / 64] |= 1_u64 << (bit % 64);
            if cursor == end {
                break;
            }
            let address = self.origin + cursor as u64;
            let outcome = backend.template_instruction_len(arch.key(), &input[cursor..end]);
            let Some(width) = arch.decoded_width(address, (end - cursor) as u64, outcome)? else {
                break;
            };
            cursor += width as usize;
        }
        self.boundaries = Some((anchor, bits.into()));
        Ok(())
    }

    pub(crate) fn admits(&self, offset: usize) -> bool {
        self.boundaries.is_none() || self.is_instruction_boundary(offset)
    }

    pub(crate) fn is_instruction_boundary(&self, offset: usize) -> bool {
        self.boundaries.as_ref().is_some_and(|(anchor, bits)| {
            offset.checked_sub(*anchor).is_some_and(|bit| {
                bits.get(bit / 64)
                    .is_some_and(|word| word & (1_u64 << (bit % 64)) != 0)
            })
        })
    }
}

pub(super) struct Runtime<'a> {
    pub(super) layout: &'a ScanLayout,
    pub(super) library: &'a PatternLibrary,
    pub(super) expressions: &'a CompiledExpressionPlan,
    pub(super) input: &'a [u8],
    pub(super) file: Option<&'a crate::file_rewrite::FileInput>,
    pub(super) boundary_file: Option<&'a crate::file_rewrite::Boundaries>,
    pub(super) region_start: usize,
    pub(super) region_end: usize,
    pub(super) limits: BsedLimits,
    pub(super) charge: BsedWorkCharge,
    pub(super) target: Option<&'a TargetFacts>,
    pub(super) schema: Option<&'a RuleSchema>,
}

impl Runtime<'_> {
    pub(super) fn region_for<'a>(
        &self,
        state: &'a State,
    ) -> crate::expression_parser::RegionStart<'a> {
        crate::expression_parser::RegionStart {
            captures: self.file.map(|_| &state.file_captures),
            ..self.layout.region_start(self.region_start)
        }
    }

    pub(super) fn candidate(
        &mut self,
        rule: &Rule,
        boundary: usize,
        bindings: &BTreeMap<String, BindingValue>,
    ) -> Result<Option<State>, BsedError> {
        let states = match_pattern(
            &rule.pattern,
            State::at(boundary),
            self,
            bindings,
            None,
            &mut Vec::new(),
        )?;
        let mut best: Option<State> = None;
        states.visit(self.file, |state| {
            let order = match &best {
                None => Ordering::Greater,
                Some(old) if self.file.is_some() && state.cursor == old.cursor => {
                    let file = self.file.unwrap();
                    let rep = state
                        .repetition_priority
                        .compare(&old.repetition_priority, file)?;
                    if rep != Ordering::Equal {
                        rep
                    } else {
                        old.alternation_priority
                            .compare(&state.alternation_priority, file)?
                    }
                }
                Some(old) => compare_states(&state, old, boundary),
            };
            if order != Ordering::Less {
                best = Some(state);
            }
            Ok(())
        })?;
        let Some(selected) = best else {
            return Ok(None);
        };
        if let Some(predicate) = &rule.predicate {
            let value = evaluate(
                predicate,
                &selected.captures,
                bindings,
                self.region_for(&selected),
                self.target,
                self.schema,
                self.expressions,
            )?;
            match value {
                Value::Bool(false) => return Ok(None),
                Value::Bool(true) => {}
                _ => {
                    return Err(BsedError::Evaluation("where expression is not Bool".into()));
                }
            }
        }
        self.add("candidates", 1)?;
        self.add("items", 1)?;
        Ok(Some(selected))
    }

    fn bytes<T>(
        &self,
        at: usize,
        n: usize,
        visit: impl FnOnce(&[u8]) -> T,
    ) -> Result<T, BsedError> {
        match self.file {
            Some(file) => file.bytes(at, n, visit),
            None => Ok(visit(&self.input[at..at + n])),
        }
    }

    pub(super) fn admits(&self, at: usize) -> Result<bool, BsedError> {
        match self.boundary_file {
            Some(boundaries) => boundaries.admits(at),
            None => Ok(self.layout.admits(at)),
        }
    }
    fn capture_bytes(&self, state: &mut State, name: &str, start: usize, end: usize) -> Vec<u8> {
        if let Some(file) = self.file {
            state
                .file_captures
                .bytes
                .insert(name.to_owned(), file.span(start..end));
            Vec::new()
        } else {
            self.input[start..end].to_vec()
        }
    }
}

pub fn find_matches(
    rule: &Rule,
    library: &PatternLibrary,
    input: &[u8],
    start: usize,
    end: usize,
) -> Result<Vec<MatchRecord>, BsedError> {
    find_matches_with(
        rule,
        library,
        input,
        start,
        end,
        &BTreeMap::new(),
        BsedLimits::default(),
    )
    .map(|execution| execution.matches)
}
pub fn find_matches_with(
    rule: &Rule,
    library: &PatternLibrary,
    input: &[u8],
    start: usize,
    end: usize,
    bindings: &BTreeMap<String, BindingValue>,
    limits: BsedLimits,
) -> Result<MatchExecution, BsedError> {
    find_matches_with_target(
        rule, library, input, start, end, bindings, limits, None, None,
    )
}
/// Match with a rule expression plan compiled before execution.
#[allow(clippy::too_many_arguments)]
pub fn find_matches_with_compiled(
    rule: &Rule,
    library: &PatternLibrary,
    input: &[u8],
    start: usize,
    end: usize,
    bindings: &BTreeMap<String, BindingValue>,
    limits: BsedLimits,
    expressions: &CompiledExpressionPlan,
) -> Result<MatchExecution, BsedError> {
    find_matches_with_target_compiled(
        rule,
        library,
        input,
        start,
        end,
        bindings,
        limits,
        None,
        None,
        expressions,
    )
}
#[allow(clippy::too_many_arguments)]
pub(super) fn find_matches_with_target(
    rule: &Rule,
    library: &PatternLibrary,
    input: &[u8],
    start: usize,
    end: usize,
    bindings: &BTreeMap<String, BindingValue>,
    limits: BsedLimits,
    target: Option<&TargetFacts>,
    schema: Option<&RuleSchema>,
) -> Result<MatchExecution, BsedError> {
    let expressions = CompiledExpressionPlan::compile(rule, library)?;
    find_matches_with_target_compiled(
        rule,
        library,
        input,
        start,
        end,
        bindings,
        limits,
        target,
        schema,
        &expressions,
    )
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn find_matches_with_target_compiled(
    rule: &Rule,
    library: &PatternLibrary,
    input: &[u8],
    start: usize,
    end: usize,
    bindings: &BTreeMap<String, BindingValue>,
    limits: BsedLimits,
    target: Option<&TargetFacts>,
    schema: Option<&RuleSchema>,
    expressions: &CompiledExpressionPlan,
) -> Result<MatchExecution, BsedError> {
    scan_match_page_with_target_compiled(
        rule,
        library,
        input,
        start,
        end,
        start,
        None,
        None,
        bindings,
        limits,
        target,
        schema,
        expressions,
        &ScanLayout::default(),
    )
    .map(|(execution, _)| execution)
}

/// Resume at an absolute boundary and stop after a bounded number of tested
/// boundaries or retained candidates. Pattern matching still sees the full
/// original region, so a match crossing a page boundary is never lost.
#[allow(clippy::too_many_arguments)]
pub(crate) fn scan_match_page_with_target_compiled(
    rule: &Rule,
    library: &PatternLibrary,
    input: &[u8],
    start: usize,
    end: usize,
    first_boundary: usize,
    max_boundaries: Option<usize>,
    max_candidates: Option<usize>,
    bindings: &BTreeMap<String, BindingValue>,
    limits: BsedLimits,
    target: Option<&TargetFacts>,
    schema: Option<&RuleSchema>,
    expressions: &CompiledExpressionPlan,
    layout: &ScanLayout,
) -> Result<(MatchExecution, Option<usize>), BsedError> {
    let limits = limits.validate()?.resolved_for(
        end.saturating_sub(start) as u64,
        crate::scan_filter::pattern_weight(&rule.pattern, library, end.saturating_sub(start)),
    );
    if start > end
        || end > input.len()
        || first_boundary < start
        || first_boundary > end.saturating_add(1)
        || max_boundaries.is_some_and(|value| value == 0)
        || max_candidates.is_some_and(|value| value == 0)
    {
        return Err(BsedError::Range);
    }
    let scan = max_boundaries.map_or(end - start, |bound| {
        bound.min(end.saturating_sub(first_boundary).saturating_add(1))
    }) as u64;
    if scan > limits.scan_bytes {
        return Err(BsedError::ResourceLimit {
            name: "scan_bytes",
            configured: limits.scan_bytes,
            required: scan,
        });
    }
    let mut runtime = Runtime {
        layout,
        library,
        expressions,
        input,
        file: None,
        boundary_file: None,
        region_start: start,
        region_end: end,
        limits,
        target,
        schema,
        charge: BsedWorkCharge {
            scan_bytes: scan,
            ..BsedWorkCharge::default()
        },
    };
    let mut matches = Vec::new();
    let mut scanned = 0_usize;
    let mut next = None;
    let alignment = start_alignment(&rule.pattern);
    let filter = crate::scan_filter::StartFilter::of(&rule.pattern, library);
    let mut cursor = first_boundary;
    while cursor <= end {
        if max_boundaries.is_some_and(|bound| scanned == bound)
            || max_candidates.is_some_and(|bound| matches.len() == bound)
        {
            next = Some(cursor);
            break;
        }
        // Boundaries the start filter skips still count toward the page.
        let admitted = filter.next(input, cursor, end);
        if admitted != cursor {
            let room = max_boundaries.map_or(usize::MAX, |bound| bound - scanned);
            let skip = (admitted - cursor).min(room);
            scanned += skip;
            cursor += skip;
            continue;
        }
        let boundary = cursor;
        cursor += 1;
        scanned += 1;
        if !layout.admits(boundary)
            || !(layout.origin + boundary as u64).is_multiple_of(alignment as u64)
        {
            continue;
        }
        let Some(selected) = runtime.candidate(rule, boundary, bindings)? else {
            continue;
        };
        matches.push(MatchRecord {
            file_offset: boundary as u64,
            length: (selected.cursor - boundary) as u64,
            captures: selected.captures,
        });
    }
    runtime.charge.scan_bytes = if max_boundaries.is_some() {
        scanned as u64
    } else {
        scan
    };
    Ok((
        MatchExecution {
            matches,
            charge: runtime.charge,
        },
        next,
    ))
}

/// An Int literal argument (`2`, `-8`, `0x10`, `1_000`).
fn integer_literal(text: &str) -> Option<i128> {
    let (negative, digits) = text
        .strip_prefix('-')
        .map_or((false, text), |rest| (true, rest));
    if digits.starts_with(['-', '+']) || digits.is_empty() {
        return None;
    }
    let digits = digits.replace('_', "");
    let magnitude = match digits
        .strip_prefix("0x")
        .or_else(|| digits.strip_prefix("0X"))
    {
        Some(hex) => u128::from_str_radix(hex, 16).ok()?,
        None => digits.parse::<u128>().ok()?,
    };
    if negative {
        if magnitude == (i128::MAX as u128) + 1 {
            Some(i128::MIN)
        } else {
            i128::try_from(magnitude).ok()?.checked_neg()
        }
    } else {
        i128::try_from(magnitude).ok()
    }
}

/// The alignment every match of `pattern` starts at: an A64 atom as the
/// first term of every alternative matches only at instruction alignment.
pub(super) fn start_alignment(pattern: &Pattern) -> usize {
    pattern
        .alternatives
        .iter()
        .map(|sequence| match sequence.first() {
            Some(Term {
                atom:
                    Atom::Assembly {
                        program: Some(program),
                        ..
                    },
                repetition: Repetition::Once,
                ..
            }) => program.alignment(),
            _ => 1,
        })
        .min()
        .unwrap_or(1)
}

#[allow(clippy::too_many_arguments)]
pub fn match_rule(
    rule: &Rule,
    library: &PatternLibrary,
    input: &[u8],
    start: usize,
    end: usize,
    cardinality: Cardinality,
    bindings: &BTreeMap<String, BindingValue>,
    limits: BsedLimits,
) -> Result<MatchExecution, BsedError> {
    match_rule_with_target(
        rule,
        library,
        input,
        start,
        end,
        cardinality,
        bindings,
        limits,
        None,
        None,
    )
}
#[allow(clippy::too_many_arguments)]
pub(super) fn match_rule_with_target(
    rule: &Rule,
    library: &PatternLibrary,
    input: &[u8],
    start: usize,
    end: usize,
    cardinality: Cardinality,
    bindings: &BTreeMap<String, BindingValue>,
    limits: BsedLimits,
    target: Option<&TargetFacts>,
    schema: Option<&RuleSchema>,
) -> Result<MatchExecution, BsedError> {
    let expressions = CompiledExpressionPlan::compile(rule, library)?;
    match_rule_with_target_compiled(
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
        &expressions,
        &ScanLayout::default(),
    )
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn match_rule_with_target_compiled(
    rule: &Rule,
    library: &PatternLibrary,
    input: &[u8],
    start: usize,
    end: usize,
    cardinality: Cardinality,
    bindings: &BTreeMap<String, BindingValue>,
    limits: BsedLimits,
    target: Option<&TargetFacts>,
    schema: Option<&RuleSchema>,
    expressions: &CompiledExpressionPlan,
    layout: &ScanLayout,
) -> Result<MatchExecution, BsedError> {
    let (execution, _) = scan_match_page_with_target_compiled(
        rule,
        library,
        input,
        start,
        end,
        start,
        None,
        None,
        bindings,
        limits,
        target,
        schema,
        expressions,
        layout,
    )?;
    let count = execution.matches.len() as u64;
    if !cardinality.admits(count) {
        return Err(if count == 0 && cardinality.minimum > 0 {
            // Diagnostic analysis runs only after the ordinary scan failed and
            // never changes its outcome.
            BsedError::MatchNone {
                minimum: cardinality.minimum,
                maximum: cardinality.maximum,
                evidence: Box::new(crate::match_diagnosis::diagnose_match_none_with_target(
                    rule,
                    library,
                    input,
                    start,
                    end,
                    bindings,
                    limits,
                    target,
                    schema,
                    expressions,
                    layout,
                )),
            }
        } else {
            BsedError::CardinalityMismatch {
                minimum: cardinality.minimum,
                maximum: cardinality.maximum,
                actual: count,
                evidence: Box::new(crate::match_diagnosis::CandidateEvidence::new(
                    start as u64,
                    end as u64,
                    &execution.matches,
                    input,
                )),
            }
        });
    }
    Ok(execution)
}

pub fn plan_rule(
    rule: &Rule,
    library: &PatternLibrary,
    input: &[u8],
    start: usize,
    end: usize,
) -> Result<Plan, BsedError> {
    let cardinality = Cardinality::new(0, None).map_err(|error| {
        BsedError::Evaluation(format!("invalid built-in planning cardinality: {error}"))
    })?;
    match rewrite_rule(
        rule,
        library,
        input,
        start,
        end,
        cardinality,
        WidthPolicy::Flexible,
        &BTreeMap::new(),
        BsedLimits::default(),
    ) {
        Ok(execution) => Ok(Plan {
            status: PlanStatus::Ready,
            matches: execution.matches,
            edits: execution.edits,
            output: Some(execution.output),
            diagnostics: Vec::new(),
            extensions: BTreeMap::new(),
        }),
        Err(error @ BsedError::EditOverlap { .. }) => Ok(Plan {
            status: PlanStatus::Rejected,
            matches: Vec::new(),
            edits: Vec::new(),
            output: None,
            diagnostics: vec![error.diagnostic()],
            extensions: BTreeMap::new(),
        }),
        Err(error) => Err(error),
    }
}

pub(super) fn compare_states(left: &State, right: &State, boundary: usize) -> Ordering {
    let left_width = left.cursor - boundary;
    let right_width = right.cursor - boundary;
    left_width
        .cmp(&right_width)
        .then_with(|| {
            lex_greatest(
                &left.repetition_priority.tail,
                &right.repetition_priority.tail,
            )
        })
        .then_with(|| {
            lex_smallest(
                &left.alternation_priority.tail,
                &right.alternation_priority.tail,
            )
        })
}
pub(super) fn lex_greatest<T: Ord>(left: &[T], right: &[T]) -> Ordering {
    left.iter().cmp(right.iter())
}
pub(super) fn lex_smallest<T: Ord>(left: &[T], right: &[T]) -> Ordering {
    right.iter().cmp(left.iter())
}

pub(super) fn match_pattern(
    pattern: &Pattern,
    state: State,
    runtime: &mut Runtime<'_>,
    bindings: &BTreeMap<String, BindingValue>,
    prefix: Option<&str>,
    stack: &mut Vec<String>,
) -> Result<States, BsedError> {
    let mut output = States::default();
    for (arm, sequence) in pattern.alternatives.iter().enumerate() {
        let mut branch = state.clone();
        branch.alternation_priority.push(arm as u64, runtime.file)?;
        output.append(
            match_sequence(sequence, 0, branch, runtime, bindings, prefix, stack)?,
            runtime.file,
        )?;
    }
    Ok(output)
}
pub(super) fn match_sequence(
    sequence: &[Term],
    index: usize,
    state: State,
    runtime: &mut Runtime<'_>,
    bindings: &BTreeMap<String, BindingValue>,
    prefix: Option<&str>,
    stack: &mut Vec<String>,
) -> Result<States, BsedError> {
    if index == sequence.len() {
        return Ok(States::one(state));
    }
    let states = match_term(&sequence[index], state, runtime, bindings, prefix, stack)?;
    let mut output = States::default();
    states.visit(runtime.file, |state| {
        output.append(
            match_sequence(sequence, index + 1, state, runtime, bindings, prefix, stack)?,
            runtime.file,
        )
    })?;
    Ok(output)
}
pub(super) fn match_term(
    term: &Term,
    state: State,
    runtime: &mut Runtime<'_>,
    bindings: &BTreeMap<String, BindingValue>,
    prefix: Option<&str>,
    stack: &mut Vec<String>,
) -> Result<States, BsedError> {
    let counts = repetition_counts(
        &term.repetition,
        &state.captures,
        bindings,
        runtime.region_for(&state),
        runtime.target,
        runtime.schema,
        runtime.expressions,
    )?;
    let capture_namespace = term.capture.as_ref().map(|name| qualify(prefix, name));
    let minimum_count = *counts.start();
    let mut maximum_count = *counts.end();
    if let Some(width) = minimum_atom_width(&term.atom, runtime.library, &mut BTreeSet::new())
        && width > 0
    {
        maximum_count = maximum_count.min((runtime.region_end - state.cursor) as u64 / width);
    }
    if minimum_count > maximum_count {
        return Ok(States::default());
    }
    let is_repeated = !matches!(term.repetition, Repetition::Once);
    let old_keys = is_repeated.then(|| state.captures.keys().cloned().collect::<BTreeSet<_>>());
    let before = state.cursor;
    let skip_width = match &term.atom {
        Atom::Wildcard => Some(1),
        Atom::Scalar(kind) => Some(kind.width()),
        _ => None,
    };
    let mut output = States::default();
    if let Some(width) = skip_width {
        for count in (minimum_count..=maximum_count).rev() {
            runtime.add("matcher_steps", 1)?;
            runtime.add("matcher_steps", count)?;
            let mut branch = state.clone();
            branch.cursor += count as usize * width;
            finalize_term_branch(
                term,
                count,
                before,
                branch,
                old_keys.as_ref(),
                prefix,
                runtime,
                &mut output,
            )?;
        }
    } else if !is_repeated {
        // Common case (`Repetition::Once`, count == 1): zero Vec/BTreeSet overhead.
        runtime.add("matcher_steps", 1)?;
        let states = match_atom(
            &term.atom,
            state,
            runtime,
            bindings,
            capture_namespace.as_deref().or(prefix),
            term.capture.is_some(),
            stack,
        )?;
        states.visit(runtime.file, |branch| {
            finalize_term_branch(term, 1, before, branch, None, prefix, runtime, &mut output)
        })?;
    } else {
        // Incremental O(N) stepping across `0..=maximum_count` instead of
        // re-matching from scratch for every count (`O(N^2)`).
        let mut layers: Vec<(u64, States)> = Vec::new();
        let mut current = States::one(state);
        for count in 0..=maximum_count {
            runtime.add("matcher_steps", 1)?;
            if count == maximum_count {
                if count >= minimum_count {
                    layers.push((count, current));
                }
                break;
            }
            let mut next_states = States::default();
            let mut saved = (count >= minimum_count).then(States::default);
            current.visit(runtime.file, |branch| {
                if let Some(kept) = &mut saved {
                    kept.push(branch.clone(), runtime.file)?;
                }
                next_states.append(
                    match_atom(
                        &term.atom,
                        branch,
                        runtime,
                        bindings,
                        capture_namespace.as_deref().or(prefix),
                        term.capture.is_some(),
                        stack,
                    )?,
                    runtime.file,
                )
            })?;
            if let Some(kept) = saved
                && !kept.is_empty()
            {
                layers.push((count, kept));
            }
            current = next_states;
            if current.is_empty() {
                break;
            }
        }
        // Emit layers in descending count order to preserve greedy tie-breaking.
        for (count, states) in layers.into_iter().rev() {
            states.visit(runtime.file, |branch| {
                finalize_term_branch(
                    term,
                    count,
                    before,
                    branch,
                    old_keys.as_ref(),
                    prefix,
                    runtime,
                    &mut output,
                )
            })?;
        }
    }
    Ok(output)
}

#[allow(clippy::too_many_arguments)]
fn finalize_term_branch(
    term: &Term,
    count: u64,
    before: usize,
    mut branch: State,
    old_keys: Option<&BTreeSet<String>>,
    prefix: Option<&str>,
    runtime: &mut Runtime<'_>,
    output: &mut States,
) -> Result<(), BsedError> {
    if let Some(old_keys) = old_keys {
        branch.repetition_priority.push(count, runtime.file)?;
        // Captures inside a repeated primary do not escape.
        branch.captures.retain(|key, _| old_keys.contains(key));
        branch
            .file_captures
            .bytes
            .retain(|key, _| old_keys.contains(key));
    }
    if let Some(name) = &term.capture {
        let key = qualify(prefix, name);
        let end = branch.cursor;
        let bytes = runtime.capture_bytes(&mut branch, &key, before, end);
        runtime.add("capture_bytes", (end - before) as u64)?;
        runtime.add("items", 1)?;
        let scalar = if count == 1 && matches!(term.atom, Atom::Scalar(_) | Atom::Computed { .. }) {
            runtime.bytes(before, end - before, |b| scalar_for_atom(&term.atom, b))?
        } else {
            None
        };
        branch.captures.insert(
            key,
            EngineCapture {
                offset: before as u64,
                bytes,
                scalar,
                count: old_keys.is_some().then_some(count),
                assembly_type: None,
                target: None,
            },
        );
    }
    output.push(branch, runtime.file)
}

pub(super) fn match_atom(
    atom: &Atom,
    mut state: State,
    runtime: &mut Runtime<'_>,
    bindings: &BTreeMap<String, BindingValue>,
    prefix: Option<&str>,
    expose_named_captures: bool,
    stack: &mut Vec<String>,
) -> Result<States, BsedError> {
    runtime.add("matcher_steps", 1)?;
    match atom {
        Atom::Bytes(atoms) => {
            if atoms.len() <= runtime.region_end - state.cursor
                && runtime.bytes(state.cursor, atoms.len(), |b| {
                    match_bytes(atoms, b, 0, b.len())
                })?
            {
                state.cursor += atoms.len();
                Ok(States::one(state))
            } else {
                Ok(States::default())
            }
        }
        Atom::Fragment(items) => {
            let Some(end) = state
                .cursor
                .checked_add(items.len())
                .filter(|end| *end <= runtime.region_end)
            else {
                return Ok(States::default());
            };
            if runtime.bytes(state.cursor, items.len(), |b| {
                items.iter().zip(b).all(|(matcher, byte)| match matcher {
                    ByteMatcher::Atom(atom) => atom.matches(*byte),
                    ByteMatcher::Class(class) => class.matches(*byte),
                })
            })? {
                state.cursor = end;
                Ok(States::one(state))
            } else {
                Ok(States::default())
            }
        }
        Atom::Wildcard => {
            if state.cursor < runtime.region_end {
                state.cursor += 1;
                Ok(States::one(state))
            } else {
                Ok(States::default())
            }
        }
        Atom::Class(class) => {
            if state.cursor < runtime.region_end
                && runtime.bytes(state.cursor, 1, |b| class.matches(b[0]))?
            {
                state.cursor += 1;
                Ok(States::one(state))
            } else {
                Ok(States::default())
            }
        }
        Atom::Scalar(kind) => match_scalar(*kind, None, state, runtime, bindings),
        Atom::Computed { expression, kind } => {
            match_scalar(*kind, Some(expression), state, runtime, bindings)
        }
        Atom::EncodedString { value, encoding } => {
            let bytes = encoding.encode(value)?;
            let Some(end) = state
                .cursor
                .checked_add(bytes.len())
                .filter(|end| *end <= runtime.region_end)
            else {
                return Ok(States::default());
            };
            if runtime.bytes(state.cursor, bytes.len(), |b| b == bytes)? {
                state.cursor = end;
                Ok(States::one(state))
            } else {
                Ok(States::default())
            }
        }
        Atom::Assembly { program, .. } => {
            // An atom left unresolved (no compile-time architecture) matches
            // nothing.
            let Some(program) = program else {
                return Ok(States::default());
            };
            let before = state.cursor;
            if !runtime.admits(before)? {
                return Ok(States::default());
            }
            let address = runtime.layout.origin + before as u64;
            let match_atom = |window: &[u8]| {
                crate::assembly::count_attempt();
                if !crate::scan_filter::disabled() && !program.could_match(window, address) {
                    return Ok(None);
                }
                crate::assembly::count_template_match();
                let values =
                    assembly_values(&state.captures, bindings, prefix, program.hole_names());
                crate::assembly::match_program(program, window, address, &values)
                    .map_err(|e| BsedError::Evaluation(e.to_string()))
            };
            let matched = if let Some(file) = runtime.file {
                program.match_file(file, before..runtime.region_end, match_atom)?
            } else {
                match_atom(&runtime.input[before..runtime.region_end])?
            };
            let Some(matched) = matched else {
                return Ok(States::default());
            };
            let end = before + matched.width;
            if !runtime.admits(end)? {
                return Ok(States::default());
            }
            for capture in matched.captures {
                let key = qualify(prefix, &capture.name);
                if let Some(existing) = state.captures.get(&key) {
                    if existing.scalar != Some(capture.value)
                        || existing.assembly_type.as_deref() != Some(&capture.kind)
                    {
                        return Ok(States::default());
                    }
                    continue;
                }
                let bytes = runtime.capture_bytes(&mut state, &key, before, end);
                runtime.add("capture_bytes", (end - before) as u64)?;
                runtime.add("items", 1)?;
                state.captures.insert(
                    key,
                    EngineCapture {
                        offset: before as u64,
                        bytes,
                        scalar: Some(capture.value),
                        count: None,
                        assembly_type: Some(capture.kind),
                        target: capture.target,
                    },
                );
            }
            state.cursor = end;
            Ok(States::one(state))
        }
        Atom::AnchorStart => Ok((state.cursor == runtime.region_start)
            .then_some(state)
            .into_iter()
            .collect()),
        Atom::AnchorEnd => Ok((state.cursor == runtime.region_end)
            .then_some(state)
            .into_iter()
            .collect()),
        Atom::Align(alignment) => Ok((((state.cursor - runtime.region_start) as u64)
            .is_multiple_of(*alignment))
        .then_some(state)
        .into_iter()
        .collect()),
        Atom::Group(pattern) => match_pattern(pattern, state, runtime, bindings, prefix, stack),
        Atom::Assertion { positive, pattern } => {
            let original = state.clone();
            let matched =
                !match_pattern(pattern, state, runtime, bindings, None, stack)?.is_empty();
            Ok((matched == *positive)
                .then_some(original)
                .into_iter()
                .collect())
        }
        Atom::Named(reference) => match_named(
            reference,
            state,
            runtime,
            bindings,
            prefix,
            expose_named_captures,
            stack,
        ),
    }
}

pub(super) fn match_scalar(
    kind: ScalarKind,
    expression: Option<&str>,
    mut state: State,
    runtime: &mut Runtime<'_>,
    bindings: &BTreeMap<String, BindingValue>,
) -> Result<States, BsedError> {
    let width = kind.width();
    let Some(end) = state
        .cursor
        .checked_add(width)
        .filter(|end| *end <= runtime.region_end)
    else {
        return Ok(States::default());
    };
    if let Some(expression) = expression {
        let expected = evaluate(
            expression,
            &state.captures,
            bindings,
            runtime.region_for(&state),
            runtime.target,
            runtime.schema,
            runtime.expressions,
        )?
        .into_int()?;
        if !runtime.bytes(state.cursor, width, |b| {
            encode_scalar(expected, kind).map(|val| val == b)
        })?? {
            return Ok(States::default());
        }
    }
    state.cursor = end;
    Ok(States::one(state))
}

pub(super) fn match_named(
    reference: &PatternReference,
    state: State,
    runtime: &mut Runtime<'_>,
    bindings: &BTreeMap<String, BindingValue>,
    prefix: Option<&str>,
    expose_captures: bool,
    stack: &mut Vec<String>,
) -> Result<States, BsedError> {
    let visible_keys = state.captures.keys().cloned().collect::<BTreeSet<_>>();
    let entry = runtime
        .library
        .entry(&reference.name)
        .ok_or_else(|| BsedError::UnknownPattern(reference.name.clone()))?;
    if stack.contains(&reference.name) {
        return Err(BsedError::PatternCycle(format!(
            "{} -> {}",
            stack.join(" -> "),
            reference.name
        )));
    }
    let outer_args = state.file_captures.arguments.clone();
    let (local, file_args) = named_pattern_bindings(reference, entry, &state, runtime, bindings)?;
    let mut state = state;
    state.file_captures.arguments = file_args;
    stack.push(reference.name.clone());
    let target = runtime.target.take();
    let schema = runtime.schema.take();
    let matched = match_pattern(&entry.rule.pattern, state, runtime, &local, prefix, stack);
    runtime.target = target;
    runtime.schema = schema;
    stack.pop();
    let mut states = States::default();
    matched?.visit(runtime.file, |mut state| {
        if let Some(predicate) = &entry.rule.predicate {
            match evaluate(
                predicate,
                &state.captures,
                &local,
                runtime.region_for(&state),
                None,
                None,
                runtime.expressions,
            )? {
                Value::Bool(true) => {}
                Value::Bool(false) => return Ok(()),
                _ => {
                    return Err(BsedError::Evaluation(
                        "named-pattern where expression is not Bool".into(),
                    ));
                }
            }
        }
        state.file_captures.arguments.clone_from(&outer_args);
        if !expose_captures {
            state.captures.retain(|key, _| visible_keys.contains(key));
            state
                .file_captures
                .bytes
                .retain(|key, _| visible_keys.contains(key));
        }
        states.push(state, runtime.file)
    })?;
    Ok(states)
}

/// Evaluate a named reference's arguments into the bindings its body sees.
pub(super) fn named_pattern_bindings(
    reference: &PatternReference,
    entry: &PatternEntry,
    state: &State,
    runtime: &Runtime<'_>,
    bindings: &BTreeMap<String, BindingValue>,
) -> Result<
    (
        BTreeMap<String, BindingValue>,
        BTreeMap<String, crate::file_rewrite::FileSpan>,
    ),
    BsedError,
> {
    if reference.arguments.len() != entry.parameters.len() {
        return Err(BsedError::Argument {
            pattern: reference.name.clone(),
            message: format!(
                "expected {} named arguments, got {}",
                entry.parameters.len(),
                reference.arguments.len()
            ),
        });
    }
    let mut local = bindings.clone();
    let mut file_args = state.file_captures.arguments.clone();
    let mut seen = BTreeSet::new();
    for argument in &reference.arguments {
        if !entry.parameters.contains(&argument.name) || !seen.insert(argument.name.clone()) {
            return Err(BsedError::Argument {
                pattern: reference.name.clone(),
                message: format!("unknown or duplicate argument `{}`", argument.name),
            });
        }
        let value = evaluate(
            &argument.expression,
            &state.captures,
            bindings,
            runtime.region_for(state),
            runtime.target,
            runtime.schema,
            runtime.expressions,
        )?;
        if let Value::FileBytes(span) = value {
            local.remove(&argument.name);
            file_args.insert(argument.name.clone(), span);
        } else {
            file_args.remove(&argument.name);
            local.insert(argument.name.clone(), value.into_binding()?);
        }
    }
    if let Some(missing) = entry.parameters.iter().find(|name| !seen.contains(*name)) {
        return Err(BsedError::Argument {
            pattern: reference.name.clone(),
            message: format!("missing argument `{missing}`"),
        });
    }
    Ok((local, file_args))
}

pub(super) fn repetition_counts(
    repetition: &Repetition,
    captures: &BTreeMap<String, EngineCapture>,
    bindings: &BTreeMap<String, BindingValue>,
    region_start: crate::expression_parser::RegionStart,
    target: Option<&TargetFacts>,
    schema: Option<&RuleSchema>,
    expressions: &CompiledExpressionPlan,
) -> Result<std::ops::RangeInclusive<u64>, BsedError> {
    let (minimum, maximum) = match repetition {
        Repetition::Once => (1, 1),
        Repetition::Fixed(value) => (*value, *value),
        Repetition::Range { minimum, maximum } => (*minimum, *maximum),
        Repetition::CaptureValue(name) => {
            let value = capture_value(name, captures)?
                .scalar
                .ok_or_else(|| BsedError::UnknownCapture(name.clone()))?;
            let count = u64::try_from(value).map_err(|_| {
                BsedError::Evaluation("computed repetition count is negative or too large".into())
            })?;
            (count, count)
        }
        Repetition::Expression(expression) => {
            let value = evaluate(
                expression,
                captures,
                bindings,
                region_start,
                target,
                schema,
                expressions,
            )?
            .into_int()?;
            let count = u64::try_from(value).map_err(|_| {
                BsedError::Evaluation("computed repetition count is negative or too large".into())
            })?;
            (count, count)
        }
    };
    Ok(minimum..=maximum)
}

pub(super) fn match_bytes(atoms: &[ByteAtom], input: &[u8], cursor: usize, end: usize) -> bool {
    cursor
        .checked_add(atoms.len())
        .is_some_and(|last| last <= end)
        && atoms
            .iter()
            .zip(&input[cursor..])
            .all(|(atom, byte)| atom.matches(*byte))
}

pub(super) fn minimum_atom_width(
    atom: &Atom,
    library: &PatternLibrary,
    active: &mut BTreeSet<String>,
) -> Option<u64> {
    Some(match atom {
        Atom::Bytes(bytes) => bytes.len() as u64,
        Atom::Fragment(items) => items.len() as u64,
        Atom::Wildcard | Atom::Class(_) => 1,
        Atom::Scalar(kind) | Atom::Computed { kind, .. } => kind.width() as u64,
        Atom::EncodedString { value, encoding } => encoding.encode(value).ok()?.len() as u64,
        Atom::Assembly { program, .. } => program.as_ref()?.min_width() as u64,
        Atom::Group(pattern) => minimum_pattern_width(pattern, library, active)?,
        Atom::AnchorStart | Atom::AnchorEnd | Atom::Align(_) | Atom::Assertion { .. } => 0,
        Atom::Named(reference) => {
            if !active.insert(reference.name.clone()) {
                return None;
            }
            let width = library
                .entry(&reference.name)
                .and_then(|entry| minimum_pattern_width(&entry.rule.pattern, library, active));
            active.remove(&reference.name);
            width?
        }
    })
}
pub(super) fn minimum_pattern_width(
    pattern: &Pattern,
    library: &PatternLibrary,
    active: &mut BTreeSet<String>,
) -> Option<u64> {
    pattern
        .alternatives
        .iter()
        .map(|sequence| {
            sequence.iter().try_fold(0_u64, |total, term| {
                let width = minimum_atom_width(&term.atom, library, active)?;
                let count = match term.repetition {
                    Repetition::Once => 1,
                    Repetition::Fixed(count) => count,
                    Repetition::Range { minimum, .. } => minimum,
                    Repetition::Expression(_) | Repetition::CaptureValue(_) => 0,
                };
                total.checked_add(width.checked_mul(count)?)
            })
        })
        .collect::<Option<Vec<_>>>()
        .and_then(|widths| widths.into_iter().min())
}

pub(super) fn scalar_for_atom(atom: &Atom, bytes: &[u8]) -> Option<i128> {
    match atom {
        Atom::Scalar(kind) | Atom::Computed { kind, .. } => decode_scalar(*kind, bytes),
        _ => None,
    }
}
pub(super) fn decode_scalar(kind: ScalarKind, bytes: &[u8]) -> Option<i128> {
    Some(match kind {
        ScalarKind::U8 => i128::from(*bytes.first()?),
        ScalarKind::I8 => i128::from(i8::from_ne_bytes([*bytes.first()?])),
        ScalarKind::U16Le => i128::from(u16::from_le_bytes(bytes.try_into().ok()?)),
        ScalarKind::I16Le => i128::from(i16::from_le_bytes(bytes.try_into().ok()?)),
        ScalarKind::U16Be => i128::from(u16::from_be_bytes(bytes.try_into().ok()?)),
        ScalarKind::I16Be => i128::from(i16::from_be_bytes(bytes.try_into().ok()?)),
        ScalarKind::U32Le => i128::from(u32::from_le_bytes(bytes.try_into().ok()?)),
        ScalarKind::I32Le => i128::from(i32::from_le_bytes(bytes.try_into().ok()?)),
        ScalarKind::U32Be => i128::from(u32::from_be_bytes(bytes.try_into().ok()?)),
        ScalarKind::I32Be => i128::from(i32::from_be_bytes(bytes.try_into().ok()?)),
        ScalarKind::U64Le => i128::from(u64::from_le_bytes(bytes.try_into().ok()?)),
        ScalarKind::I64Le => i128::from(i64::from_le_bytes(bytes.try_into().ok()?)),
        ScalarKind::U64Be => i128::from(u64::from_be_bytes(bytes.try_into().ok()?)),
        ScalarKind::I64Be => i128::from(i64::from_be_bytes(bytes.try_into().ok()?)),
    })
}
pub(super) fn encode_scalar(value: i128, kind: ScalarKind) -> Result<Vec<u8>, BsedError> {
    Ok(match kind {
        ScalarKind::U8 => u8::try_from(value)
            .map_err(|_| BsedError::ScalarOverflow(kind))?
            .to_ne_bytes()
            .to_vec(),
        ScalarKind::I8 => i8::try_from(value)
            .map_err(|_| BsedError::ScalarOverflow(kind))?
            .to_ne_bytes()
            .to_vec(),
        ScalarKind::U16Le => u16::try_from(value)
            .map_err(|_| BsedError::ScalarOverflow(kind))?
            .to_le_bytes()
            .to_vec(),
        ScalarKind::I16Le => i16::try_from(value)
            .map_err(|_| BsedError::ScalarOverflow(kind))?
            .to_le_bytes()
            .to_vec(),
        ScalarKind::U16Be => u16::try_from(value)
            .map_err(|_| BsedError::ScalarOverflow(kind))?
            .to_be_bytes()
            .to_vec(),
        ScalarKind::I16Be => i16::try_from(value)
            .map_err(|_| BsedError::ScalarOverflow(kind))?
            .to_be_bytes()
            .to_vec(),
        ScalarKind::U32Le => u32::try_from(value)
            .map_err(|_| BsedError::ScalarOverflow(kind))?
            .to_le_bytes()
            .to_vec(),
        ScalarKind::I32Le => i32::try_from(value)
            .map_err(|_| BsedError::ScalarOverflow(kind))?
            .to_le_bytes()
            .to_vec(),
        ScalarKind::U32Be => u32::try_from(value)
            .map_err(|_| BsedError::ScalarOverflow(kind))?
            .to_be_bytes()
            .to_vec(),
        ScalarKind::I32Be => i32::try_from(value)
            .map_err(|_| BsedError::ScalarOverflow(kind))?
            .to_be_bytes()
            .to_vec(),
        ScalarKind::U64Le => u64::try_from(value)
            .map_err(|_| BsedError::ScalarOverflow(kind))?
            .to_le_bytes()
            .to_vec(),
        ScalarKind::I64Le => i64::try_from(value)
            .map_err(|_| BsedError::ScalarOverflow(kind))?
            .to_le_bytes()
            .to_vec(),
        ScalarKind::U64Be => u64::try_from(value)
            .map_err(|_| BsedError::ScalarOverflow(kind))?
            .to_be_bytes()
            .to_vec(),
        ScalarKind::I64Be => i64::try_from(value)
            .map_err(|_| BsedError::ScalarOverflow(kind))?
            .to_be_bytes()
            .to_vec(),
    })
}

pub(super) fn qualify(prefix: Option<&str>, name: &str) -> String {
    prefix.map_or_else(
        || name.into(),
        |prefix| {
            if prefix == name {
                name.into()
            } else {
                format!("{prefix}.{name}")
            }
        },
    )
}
