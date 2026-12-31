//! Pattern library.

use super::{
    Atom, BTreeMap, BTreeSet, BindingValue, BsedError, BsedLimits, BsedWorkCharge, ByteAtom,
    ByteMatcher, Cardinality, CompiledExpressionPlan, Emission, EngineCapture, Expression,
    MatchExecution, MatchRecord, Ordering, ParsedBsedPattern, Pattern, PatternParameterType,
    PatternReference, Plan, PlanStatus, Repetition, Rule, RuleBody, RuleSchema, ScalarKind,
    TargetFacts, Term, Value, WidthPolicy, assembly, capture_value, evaluate, parse_pattern,
    rewrite_rule, syntax, validate_rule_expressions,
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

    pub(super) fn entry_with_name(&self, name: &str) -> Option<(&str, &PatternEntry)> {
        self.patterns
            .get_key_value(name)
            .map(|(k, v)| (k.as_str(), v))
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

/// Stack-allocated cycle guard for named-pattern references (zero heap
/// allocations up to depth 16, falling back to a `Vec` only for deeper nesting).
#[derive(Default)]
pub(super) struct NameStack<'a> {
    inline: [&'a str; 16],
    inline_len: usize,
    overflow: Vec<&'a str>,
}

impl<'a> NameStack<'a> {
    fn contains(&self, name: &str) -> bool {
        self.inline[..self.inline_len].contains(&name) || self.overflow.contains(&name)
    }

    fn push(&mut self, name: &'a str) {
        if self.inline_len < self.inline.len() {
            self.inline[self.inline_len] = name;
            self.inline_len += 1;
        } else {
            self.overflow.push(name);
        }
    }

    fn pop(&mut self) {
        if !self.overflow.is_empty() {
            self.overflow.pop();
        } else if self.inline_len > 0 {
            self.inline_len -= 1;
        }
    }

    fn format_cycle(&self, next: &str) -> String {
        let mut out = String::new();
        for name in self.inline[..self.inline_len]
            .iter()
            .chain(self.overflow.iter())
        {
            out.push_str(name);
            out.push_str(" -> ");
        }
        out.push_str(next);
        out
    }
}

#[derive(Clone, Debug)]
pub(super) struct State {
    pub(super) cursor: usize,
    pub(super) captures: crate::CaptureMap,
    pub(super) file_captures: crate::file_rewrite::FileCaptures,
    pub(super) repetition_priority: Priority,
    pub(super) alternation_priority: Priority,
}
impl State {
    pub(super) fn at(cursor: usize) -> Self {
        Self {
            cursor,
            captures: crate::CaptureMap::new(),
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
    pub(crate) region_origin: Option<u64>,
    boundaries: Option<(usize, std::sync::Arc<[u64]>)>,
}

impl ScanLayout {
    pub(crate) fn region_start(
        &self,
        snapshot: usize,
    ) -> crate::expression_parser::RegionStart<'static> {
        crate::expression_parser::RegionStart {
            captures: None,
            file: self
                .region_origin
                .unwrap_or_else(|| self.origin + snapshot as u64),
            snapshot_origin: self.origin,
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

/// Per-boundary branching ceiling applied under proportional default limits so
/// exponential backtracking at one offset cannot exhaust CPU or memory even on
/// large inputs whose linear total step budget is huge.
pub(crate) const DEFAULT_BOUNDARY_BRANCH_LIMIT: u64 = 65_536;

/// Branches per boundary allowed freely for non-fast-path compound matching
/// before charging the cumulative backtracking budget.
pub(crate) const BACKTRACK_PER_BOUNDARY_FREE: u64 = 1_024;

/// Cumulative excess-backtracking ceiling across all boundaries under
/// proportional default limits so ambiguous / exponential patterns cannot
/// burn seconds or minutes across large inputs or periodic-match pages.
pub(crate) const DEFAULT_CUMULATIVE_BACKTRACK_LIMIT: u64 = 32_768;

const INLINE_CACHE_SLOTS: usize = 4;
const MAX_SCAN_CACHE_OVERFLOW: usize = 256;
const MAX_FOLLOW_CACHE_OVERFLOW: usize = 512;

#[derive(Clone, Copy, Default)]
pub(super) struct RunCacheEntry {
    tag: usize,
    width: usize,
    phase: usize,
    start: usize,
    end: usize,
    stopped_at_mismatch: bool,
}

#[derive(Default)]
pub(super) struct RunCache {
    inline: [RunCacheEntry; INLINE_CACHE_SLOTS],
    inline_len: usize,
    overflow: Vec<RunCacheEntry>,
    evict_cursor: usize,
}

impl RunCache {
    #[inline]
    fn key(e: &RunCacheEntry) -> (usize, usize, usize) {
        (e.tag, e.width, e.phase)
    }

    fn get_mut(&mut self, key: (usize, usize, usize)) -> Option<&mut RunCacheEntry> {
        for entry in &mut self.inline[..self.inline_len] {
            if Self::key(entry) == key {
                return Some(entry);
            }
        }
        if !self.overflow.is_empty()
            && let Ok(idx) = self.overflow.binary_search_by_key(&key, Self::key)
        {
            return Some(&mut self.overflow[idx]);
        }
        None
    }

    /// Insert or update an entry; returns `true` if an existing cache entry was evicted.
    fn insert(&mut self, entry: RunCacheEntry) -> bool {
        let key = Self::key(&entry);
        for slot in &mut self.inline[..self.inline_len] {
            if Self::key(slot) == key {
                *slot = entry;
                return false;
            }
        }
        if self.inline_len < INLINE_CACHE_SLOTS {
            self.inline[self.inline_len] = entry;
            self.inline_len += 1;
            return false;
        }
        match self.overflow.binary_search_by_key(&key, Self::key) {
            Ok(idx) => {
                self.overflow[idx] = entry;
                false
            }
            Err(idx) => {
                if self.overflow.len() < MAX_SCAN_CACHE_OVERFLOW {
                    self.overflow.insert(idx, entry);
                    false
                } else {
                    let evict = self.evict_cursor % self.overflow.len();
                    self.evict_cursor = self.evict_cursor.wrapping_add(1);
                    self.overflow.remove(evict);
                    let pos = self
                        .overflow
                        .binary_search_by_key(&key, Self::key)
                        .unwrap_or_else(|p| p);
                    self.overflow.insert(pos, entry);
                    true
                }
            }
        }
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct SearchCacheEntry {
    tag: usize,
    width: usize,
    phase: usize,
    from: usize,
    to: usize,
    hit: Option<usize>,
}

#[derive(Default)]
pub(super) struct SearchCache {
    inline: [SearchCacheEntry; INLINE_CACHE_SLOTS],
    inline_len: usize,
    overflow: Vec<SearchCacheEntry>,
    evict_cursor: usize,
}

impl SearchCache {
    #[inline]
    fn key(e: &SearchCacheEntry) -> (usize, usize, usize) {
        (e.tag, e.width, e.phase)
    }

    fn get(&self, key: (usize, usize, usize)) -> Option<SearchCacheEntry> {
        for entry in &self.inline[..self.inline_len] {
            if Self::key(entry) == key {
                return Some(*entry);
            }
        }
        if !self.overflow.is_empty()
            && let Ok(idx) = self.overflow.binary_search_by_key(&key, Self::key)
        {
            return Some(self.overflow[idx]);
        }
        None
    }

    fn get_mut(&mut self, key: (usize, usize, usize)) -> Option<&mut SearchCacheEntry> {
        for entry in &mut self.inline[..self.inline_len] {
            if Self::key(entry) == key {
                return Some(entry);
            }
        }
        if !self.overflow.is_empty()
            && let Ok(idx) = self.overflow.binary_search_by_key(&key, Self::key)
        {
            return Some(&mut self.overflow[idx]);
        }
        None
    }

    /// Insert or update an entry; returns `true` if an existing cache entry was evicted.
    fn insert(&mut self, entry: SearchCacheEntry) -> bool {
        let key = Self::key(&entry);
        for slot in &mut self.inline[..self.inline_len] {
            if Self::key(slot) == key {
                *slot = entry;
                return false;
            }
        }
        if self.inline_len < INLINE_CACHE_SLOTS {
            self.inline[self.inline_len] = entry;
            self.inline_len += 1;
            return false;
        }
        match self.overflow.binary_search_by_key(&key, Self::key) {
            Ok(idx) => {
                self.overflow[idx] = entry;
                false
            }
            Err(idx) => {
                if self.overflow.len() < MAX_SCAN_CACHE_OVERFLOW {
                    self.overflow.insert(idx, entry);
                    false
                } else {
                    let evict = self.evict_cursor % self.overflow.len();
                    self.evict_cursor = self.evict_cursor.wrapping_add(1);
                    self.overflow.remove(evict);
                    let pos = self
                        .overflow
                        .binary_search_by_key(&key, Self::key)
                        .unwrap_or_else(|p| p);
                    self.overflow.insert(pos, entry);
                    true
                }
            }
        }
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct FollowFilterEntry {
    tag: usize,
    constant_width: bool,
    start: Option<([u64; 4], Option<crate::scan_filter::FollowSearch>)>,
}

#[derive(Default)]
pub(super) struct FollowCache {
    inline: [FollowFilterEntry; INLINE_CACHE_SLOTS],
    inline_len: usize,
    overflow: Vec<FollowFilterEntry>,
}

impl FollowCache {
    fn get(&self, tag: usize) -> Option<FollowFilterEntry> {
        for entry in &self.inline[..self.inline_len] {
            if entry.tag == tag {
                return Some(*entry);
            }
        }
        if !self.overflow.is_empty()
            && let Ok(idx) = self.overflow.binary_search_by_key(&tag, |e| e.tag)
        {
            return Some(self.overflow[idx]);
        }
        None
    }

    fn insert(&mut self, entry: FollowFilterEntry) {
        if self.inline_len < INLINE_CACHE_SLOTS {
            self.inline[self.inline_len] = entry;
            self.inline_len += 1;
            return;
        }
        if let Err(idx) = self.overflow.binary_search_by_key(&entry.tag, |e| e.tag)
            && self.overflow.len() < MAX_FOLLOW_CACHE_OVERFLOW
        {
            self.overflow.insert(idx, entry);
        }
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
    pub(super) boundary_branches: u64,
    pub(super) boundary_branch_limit: u64,
    pub(super) cumulative_backtrack: u64,
    pub(super) cumulative_backtrack_limit: u64,
    pub(super) repeat_depth: u32,
    pub(super) active_range_depth: u32,
    pub(super) in_assertion: u32,
    pub(super) range_splits: u64,
    pub(super) boundary_alt_overlaps: u64,
    pub(super) scan_step_rem: u64,
    pub(super) scan_split_rem: u64,
    pub(super) monotonic_scan_bytes: u64,
    pub(super) monotonic_scan_allowance: u64,
    pub(super) run_cache: RunCache,
    pub(super) search_cache: SearchCache,
    pub(super) follow_cache: FollowCache,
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
        self.boundary_branches = 0;
        self.boundary_alt_overlaps = 0;
        let mut stack = NameStack::default();
        let states = match_pattern_inner(
            &rule.pattern,
            State::at(boundary),
            self,
            bindings,
            None,
            &mut stack,
            true,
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
        if let Some(predicate) = &rule.predicate
            && !crate::evaluate_where(
                predicate,
                &selected.captures,
                bindings,
                self.region_for(&selected),
                self.target,
                self.schema,
                self.expressions,
                "where expression is not Bool",
            )?
        {
            return Ok(None);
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
    fn capture_bytes(
        &self,
        state: &mut State,
        name: &str,
        start: usize,
        end: usize,
    ) -> Result<crate::CaptureBytes, BsedError> {
        if let Some(file) = self.file {
            let len = end - start;
            if len <= crate::capture_map::INLINE_BYTES {
                if !state.file_captures.bytes.is_empty() {
                    state.file_captures.bytes.remove(name);
                }
                return file.bytes(start, len, crate::CaptureBytes::from_slice);
            }
            state
                .file_captures
                .bytes
                .insert(name.to_owned(), file.span(start..end));
            Ok(crate::CaptureBytes::empty())
        } else {
            Ok(crate::CaptureBytes::from_slice(&self.input[start..end]))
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
        None,
    )
    .map(|(execution, _)| execution)
}

/// Zero-allocation streaming scan invoking `on_match(start, end, captures)`
/// directly on each matched state without materializing `BTreeMap`s or vectors.
/// Returning `Ok(false)` stops scanning immediately and returns the next
/// unvisited boundary.
#[allow(clippy::too_many_arguments)]
pub(crate) fn scan_region_visit_with_target_compiled(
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
    budget: Option<&crate::ScanBudget>,
    mut on_match: impl FnMut(usize, usize, &crate::CaptureMap) -> Result<bool, BsedError>,
) -> Result<(BsedWorkCharge, Option<usize>), BsedError> {
    scan_region_visit_core(
        rule,
        library,
        input,
        start,
        end,
        first_boundary,
        max_boundaries,
        max_candidates,
        bindings,
        limits,
        target,
        schema,
        expressions,
        layout,
        budget,
        true,
        &mut on_match,
    )
}

/// Capture-free streaming scan invoking `on_match(start, end)` directly.
/// For single-atom assembly rules without `where` predicates, bypasses the
/// pattern VM and capture map construction entirely.
#[allow(clippy::too_many_arguments)]
pub(crate) fn scan_region_visit_spans_compiled(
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
    budget: Option<&crate::ScanBudget>,
    mut on_match: impl FnMut(usize, usize) -> Result<bool, BsedError>,
) -> Result<(BsedWorkCharge, Option<usize>), BsedError> {
    scan_region_visit_core(
        rule,
        library,
        input,
        start,
        end,
        first_boundary,
        max_boundaries,
        max_candidates,
        bindings,
        limits,
        target,
        schema,
        expressions,
        layout,
        budget,
        false,
        &mut |boundary, cursor, _| on_match(boundary, cursor),
    )
}

#[allow(clippy::too_many_arguments)]
fn scan_region_visit_core(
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
    budget: Option<&crate::ScanBudget>,
    need_captures: bool,
    on_match: &mut dyn FnMut(usize, usize, &crate::CaptureMap) -> Result<bool, BsedError>,
) -> Result<(BsedWorkCharge, Option<usize>), BsedError> {
    let proportional_steps = limits.matcher_steps == crate::PROPORTIONAL_LIMIT;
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

    // Fast path: single-alternative, single-atom Assembly rule with no `where`
    // predicate, no outer byte capture, and no external bindings. Runs directly
    // on the compiled template without constructing `Runtime`/`State`/`States`
    // per hit, and without building `CaptureMap` at all when `!need_captures`.
    if rule.predicate.is_none()
        && bindings.is_empty()
        && let [sequence] = rule.pattern.alternatives.as_slice()
        && let [term] = sequence.as_slice()
        && matches!(term.repetition, Repetition::Once)
        && term.capture.is_none()
        && let Atom::Assembly {
            program: Some(program),
            ..
        } = &term.atom
        && let Ok(fast) = program.compiled_fast()
    {
        let alignment = fast.alignment() as u64;
        let filter = crate::scan_filter::StartFilter::of(&rule.pattern, library);
        let filter_disabled = crate::scan_filter::disabled();
        let mut matched = 0_usize;
        let mut scanned = 0_usize;
        let mut next = None;
        let mut cursor = first_boundary;
        let mut bound = Vec::new();
        let mut captures = crate::CaptureMap::default();
        let empty_captures = crate::CaptureMap::default();
        let mut charge = BsedWorkCharge {
            scan_bytes: scan,
            ..BsedWorkCharge::default()
        };
        let mut items_used = 0_u64;
        let mut candidates_used = 0_u64;
        let mut capture_bytes_used = 0_u64;

        while cursor <= end {
            if max_boundaries.is_some_and(|bound| scanned == bound)
                || max_candidates.is_some_and(|bound| matched == bound)
            {
                next = Some(cursor);
                break;
            }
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
            let address = layout.origin + boundary as u64;
            if !layout.admits(boundary) || !address.is_multiple_of(alignment) {
                continue;
            }
            let window = &input[boundary..end];
            crate::assembly::count_attempt();
            if !filter_disabled && !fast.could_match(window) {
                continue;
            }
            crate::assembly::count_template_match();
            let width = if need_captures {
                let Some(w) = fast.match_into_captures(
                    input,
                    boundary,
                    end,
                    boundary as u64,
                    address,
                    &mut bound,
                    &mut captures,
                ) else {
                    continue;
                };
                w
            } else {
                let Some(w) = fast.match_span_only(window, &mut bound) else {
                    continue;
                };
                w
            };
            let match_end = boundary + width;
            if !layout.admits(match_end) {
                continue;
            }
            if need_captures && !captures.is_empty() {
                let n_caps = captures.len() as u64;
                let cap_bytes = (width as u64).saturating_mul(n_caps);
                crate::add_external(
                    &mut capture_bytes_used,
                    limits.capture_bytes,
                    "capture_bytes",
                    cap_bytes,
                )?;
                crate::add_external(&mut items_used, limits.items, "items", n_caps)?;
            }
            crate::add_external(&mut candidates_used, limits.candidates, "candidates", 1)?;
            crate::add_external(&mut items_used, limits.items, "items", 1)?;
            matched += 1;
            let caps_ref = if need_captures {
                &captures
            } else {
                &empty_captures
            };
            match on_match(boundary, match_end, caps_ref) {
                Ok(true) => {}
                Ok(false) => {
                    if cursor <= end {
                        next = Some(cursor);
                    }
                    break;
                }
                Err(err) => return Err(err),
            }
        }
        charge.candidates = candidates_used;
        charge.items = items_used;
        charge.capture_bytes = capture_bytes_used;
        charge.scan_bytes = if max_boundaries.is_some() {
            scanned as u64
        } else {
            scan
        };
        return Ok((charge, next));
    }

    let leading_asm = if let [sequence] = rule.pattern.alternatives.as_slice()
        && let Some(Term {
            atom:
                Atom::Assembly {
                    program: Some(program),
                    ..
                },
            repetition: Repetition::Once,
            ..
        }) = sequence.first()
    {
        program.compiled_fast().ok()
    } else {
        None
    };
    let filter_disabled = crate::scan_filter::disabled();

    let (monotonic_scan_bytes, scan_split_rem) =
        budget.map_or((0, 0), crate::ScanBudget::load_scan_state);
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
        boundary_branches: 0,
        boundary_branch_limit: if proportional_steps {
            DEFAULT_BOUNDARY_BRANCH_LIMIT
        } else {
            limits.matcher_steps
        },
        cumulative_backtrack: budget.map_or(0, crate::ScanBudget::load),
        cumulative_backtrack_limit: if proportional_steps {
            DEFAULT_CUMULATIVE_BACKTRACK_LIMIT
        } else {
            limits.matcher_steps
        },
        repeat_depth: 0,
        active_range_depth: 0,
        in_assertion: 0,
        range_splits: 0,
        boundary_alt_overlaps: 0,
        scan_step_rem: 0,
        scan_split_rem,
        monotonic_scan_bytes,
        monotonic_scan_allowance: ((end.saturating_sub(start)) as u64)
            .max(65_536)
            .saturating_mul(4),
        run_cache: RunCache::default(),
        search_cache: SearchCache::default(),
        follow_cache: FollowCache::default(),
        target,
        schema,
        charge: BsedWorkCharge {
            scan_bytes: scan,
            ..BsedWorkCharge::default()
        },
    };
    let mut matched = 0_usize;
    let mut scanned = 0_usize;
    let mut next = None;
    let alignment = start_alignment(&rule.pattern);
    let filter = crate::scan_filter::StartFilter::of(&rule.pattern, library);
    let mut cursor = first_boundary;
    while cursor <= end {
        if max_boundaries.is_some_and(|bound| scanned == bound)
            || max_candidates.is_some_and(|bound| matched == bound)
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
        if !filter_disabled
            && let Some(fast) = &leading_asm
            && !fast.could_match(&input[boundary..end])
        {
            crate::assembly::count_attempt();
            continue;
        }
        let selected = match runtime.candidate(rule, boundary, bindings) {
            Ok(Some(selected)) => selected,
            Ok(None) => continue,
            Err(err) => {
                if let Some(b) = budget {
                    b.store(runtime.cumulative_backtrack);
                    b.store_scan_state(runtime.monotonic_scan_bytes, runtime.scan_split_rem);
                }
                return Err(err);
            }
        };
        matched += 1;
        match on_match(boundary, selected.cursor, &selected.captures) {
            Ok(true) => {}
            Ok(false) => {
                if cursor <= end {
                    next = Some(cursor);
                }
                break;
            }
            Err(err) => {
                if let Some(b) = budget {
                    b.store(runtime.cumulative_backtrack);
                    b.store_scan_state(runtime.monotonic_scan_bytes, runtime.scan_split_rem);
                }
                return Err(err);
            }
        }
    }
    if let Some(b) = budget {
        b.store(runtime.cumulative_backtrack);
        b.store_scan_state(runtime.monotonic_scan_bytes, runtime.scan_split_rem);
    }
    runtime.charge.scan_bytes = if max_boundaries.is_some() {
        scanned as u64
    } else {
        scan
    };
    Ok((runtime.charge, next))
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
    budget: Option<&crate::ScanBudget>,
) -> Result<(MatchExecution, Option<usize>), BsedError> {
    let mut matches = Vec::new();
    let (charge, next) = scan_region_visit_with_target_compiled(
        rule,
        library,
        input,
        start,
        end,
        first_boundary,
        max_boundaries,
        max_candidates,
        bindings,
        limits,
        target,
        schema,
        expressions,
        layout,
        budget,
        |boundary, cursor, captures| {
            matches.push(MatchRecord {
                file_offset: boundary as u64,
                length: (cursor - boundary) as u64,
                captures: captures.clone().into_engine_map(),
            });
            Ok(true)
        },
    )?;
    Ok((MatchExecution { matches, charge }, next))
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
        None,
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
                left.repetition_priority.as_slice(),
                right.repetition_priority.as_slice(),
            )
        })
        .then_with(|| {
            lex_smallest(
                left.alternation_priority.as_slice(),
                right.alternation_priority.as_slice(),
            )
        })
}
pub(super) fn lex_greatest<T: Ord>(left: &[T], right: &[T]) -> Ordering {
    left.iter().cmp(right.iter())
}
pub(super) fn lex_smallest<T: Ord>(left: &[T], right: &[T]) -> Ordering {
    right.iter().cmp(left.iter())
}

pub(super) fn match_pattern<'a>(
    pattern: &Pattern,
    state: State,
    runtime: &mut Runtime<'a>,
    bindings: &BTreeMap<String, BindingValue>,
    prefix: Option<&str>,
    stack: &mut NameStack<'a>,
) -> Result<States, BsedError> {
    match_pattern_inner(pattern, state, runtime, bindings, prefix, stack, false)
}

fn match_pattern_inner<'a>(
    pattern: &Pattern,
    state: State,
    runtime: &mut Runtime<'a>,
    bindings: &BTreeMap<String, BindingValue>,
    prefix: Option<&str>,
    stack: &mut NameStack<'a>,
    only_longest_tail: bool,
) -> Result<States, BsedError> {
    if let [sequence] = pattern.alternatives.as_slice() {
        return match_sequence_inner(
            sequence,
            0,
            state,
            runtime,
            bindings,
            prefix,
            stack,
            only_longest_tail,
        );
    }
    let mut output = States::default();
    let mut this_alt_overlapped = false;
    for (arm, sequence) in pattern.alternatives.iter().enumerate() {
        runtime.step_branch()?;
        let mut branch = state.clone();
        branch.alternation_priority.push(arm as u64, runtime.file)?;
        let matched = match_sequence_inner(
            sequence,
            0,
            branch,
            runtime,
            bindings,
            prefix,
            stack,
            only_longest_tail,
        )?;
        if !output.is_empty() && !matched.is_empty() {
            if !this_alt_overlapped {
                this_alt_overlapped = true;
                runtime.boundary_alt_overlaps = runtime.boundary_alt_overlaps.saturating_add(1);
            }
            if runtime.repeat_depth > 0 || runtime.boundary_alt_overlaps >= 3 {
                runtime.step_ambiguous_split()?;
            }
        }
        output.append(matched, runtime.file)?;
        if runtime.in_assertion > 0 && !output.is_empty() {
            break;
        }
    }
    output.dedup_equivalent(runtime.file)
}

#[derive(Clone, Copy)]
enum SimpleDeterministic<'a> {
    Skip(usize),
    Class(&'a crate::syntax::ByteClass),
    Bytes(&'a [ByteAtom]),
    Fragment(&'a [ByteMatcher]),
}

impl<'a> SimpleDeterministic<'a> {
    fn of(atom: &'a Atom) -> Option<Self> {
        match atom {
            Atom::Wildcard => Some(Self::Skip(1)),
            Atom::Scalar(kind) => Some(Self::Skip(kind.width())),
            Atom::Class(class) => Some(Self::Class(class)),
            Atom::Bytes(atoms) if !atoms.is_empty() => Some(Self::Bytes(atoms)),
            Atom::Fragment(items) if !items.is_empty() => Some(Self::Fragment(items)),
            Atom::Group(inner) => {
                if let [seq] = inner.alternatives.as_slice()
                    && let [single] = seq.as_slice()
                    && single.capture.is_none()
                    && matches!(single.repetition, Repetition::Once)
                {
                    Self::of(&single.atom)
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    fn width(self) -> usize {
        match self {
            Self::Skip(w) => w,
            Self::Class(_) => 1,
            Self::Bytes(atoms) => atoms.len(),
            Self::Fragment(items) => items.len(),
        }
    }

    fn cache_tag(self) -> usize {
        match self {
            Self::Skip(_) => 0,
            Self::Class(class) => std::ptr::from_ref(class) as usize,
            Self::Bytes(atoms) => atoms.as_ptr() as usize,
            Self::Fragment(items) => items.as_ptr() as usize,
        }
    }

    fn scan_slice_run(self, input: &[u8], region_end: usize, start: usize, max_count: u64) -> u64 {
        match self {
            Self::Skip(_) => max_count,
            Self::Class(class) => {
                let end = start + max_count as usize;
                input[start..end]
                    .iter()
                    .take_while(|&&b| class.matches(b))
                    .count() as u64
            }
            Self::Bytes(atoms) => {
                let w = atoms.len();
                if w == 1 {
                    let a = atoms[0];
                    let end = start + max_count as usize;
                    return input[start..end]
                        .iter()
                        .take_while(|&&b| a.matches(b))
                        .count() as u64;
                }
                let mut done = 0u64;
                while done < max_count {
                    let pos = start + done as usize * w;
                    if !match_bytes(atoms, input, pos, region_end) {
                        break;
                    }
                    done += 1;
                }
                done
            }
            Self::Fragment(items) => {
                let w = items.len();
                let mut done = 0u64;
                while done < max_count {
                    let pos = start + done as usize * w;
                    let ok = items
                        .iter()
                        .zip(&input[pos..pos + w])
                        .all(|(m, &b)| match m {
                            ByteMatcher::Atom(atom) => atom.matches(b),
                            ByteMatcher::Class(class) => class.matches(b),
                        });
                    if !ok {
                        break;
                    }
                    done += 1;
                }
                done
            }
        }
    }

    fn scan_run(
        self,
        runtime: &Runtime<'_>,
        start: usize,
        max_count: u64,
    ) -> Result<u64, BsedError> {
        if runtime.file.is_none() {
            return Ok(self.scan_slice_run(runtime.input, runtime.region_end, start, max_count));
        }
        let w = self.width();
        match self {
            Self::Skip(_) => Ok(max_count),
            Self::Class(class) => {
                let mut done = 0u64;
                while done < max_count {
                    let chunk = (max_count - done).min(4096) as usize;
                    let got = runtime.bytes(start + done as usize, chunk, |buf| {
                        buf.iter().take_while(|&&b| class.matches(b)).count()
                    })?;
                    done += got as u64;
                    if got < chunk {
                        break;
                    }
                }
                Ok(done)
            }
            Self::Bytes(atoms) => {
                let reps_per_chunk = (4096 / w).max(1) as u64;
                let mut done = 0u64;
                while done < max_count {
                    let reps = (max_count - done).min(reps_per_chunk) as usize;
                    let got = runtime.bytes(start + done as usize * w, reps * w, |buf| {
                        let mut k = 0usize;
                        while k < reps && match_bytes(atoms, buf, k * w, buf.len()) {
                            k += 1;
                        }
                        k
                    })?;
                    done += got as u64;
                    if got < reps {
                        break;
                    }
                }
                Ok(done)
            }
            Self::Fragment(items) => {
                let matches_one = |buf: &[u8], off: usize| {
                    items.iter().zip(&buf[off..off + w]).all(|(m, &b)| match m {
                        ByteMatcher::Atom(atom) => atom.matches(b),
                        ByteMatcher::Class(class) => class.matches(b),
                    })
                };
                let reps_per_chunk = (4096 / w).max(1) as u64;
                let mut done = 0u64;
                while done < max_count {
                    let reps = (max_count - done).min(reps_per_chunk) as usize;
                    let got = runtime.bytes(start + done as usize * w, reps * w, |buf| {
                        let mut k = 0usize;
                        while k < reps && matches_one(buf, k * w) {
                            k += 1;
                        }
                        k
                    })?;
                    done += got as u64;
                    if got < reps {
                        break;
                    }
                }
                Ok(done)
            }
        }
    }

    /// Count how many consecutive repetitions (up to `max_count`) match starting
    /// at `start` without allocating or cloning any matcher `State`. Uses a
    /// non-thrashing monotonic run cache on both slice and file inputs for O(N)
    /// scanning and charges every uncached scanned byte against `matcher_steps`.
    fn max_run(
        self,
        runtime: &mut Runtime<'_>,
        start: usize,
        max_count: u64,
    ) -> Result<u64, BsedError> {
        if max_count == 0 {
            return Ok(0);
        }
        if matches!(self, Self::Skip(_)) {
            return Ok(max_count);
        }
        let w = self.width();
        let tag = self.cache_tag();
        let phase = if w > 1 { start % w } else { 0 };
        let key = (tag, w, phase);
        if let Some(entry) = runtime.run_cache.get_mut(key).copied() {
            if start >= entry.start && start <= entry.end {
                let avail = ((entry.end - start) / w) as u64;
                if avail >= max_count {
                    return Ok(max_count);
                }
                if entry.stopped_at_mismatch {
                    return Ok(avail);
                }
                let need = max_count - avail;
                let extra = self.scan_run(runtime, entry.end, need)?;
                let stopped = extra < need;
                runtime.charge_scan_work(extra.max(1).saturating_mul(w as u64), false)?;
                if let Some(slot) = runtime.run_cache.get_mut(key) {
                    slot.end = entry.end + extra as usize * w;
                    slot.stopped_at_mismatch = stopped;
                }
                return Ok(avail + extra);
            }
            let is_rescan = start < entry.start;
            let matched = self.scan_run(runtime, start, max_count)?;
            runtime.charge_scan_work(matched.max(1).saturating_mul(w as u64), is_rescan)?;
            if let Some(slot) = runtime.run_cache.get_mut(key) {
                slot.start = start;
                slot.end = start + matched as usize * w;
                slot.stopped_at_mismatch = matched < max_count;
            }
            return Ok(matched);
        }
        let matched = self.scan_run(runtime, start, max_count)?;
        let evicted = runtime.run_cache.insert(RunCacheEntry {
            tag,
            width: w,
            phase,
            start,
            end: start + matched as usize * w,
            stopped_at_mismatch: matched < max_count,
        });
        runtime.charge_scan_work(matched.max(1).saturating_mul(w as u64), evicted)?;
        Ok(matched)
    }
}

fn find_aligned(
    search: &crate::scan_filter::FollowSearch,
    input: &[u8],
    start: usize,
    end: usize,
    region_end: usize,
    width: usize,
    phase: usize,
) -> Option<usize> {
    let needle_len = search.needle_len();
    let max_start = end.min(region_end.saturating_sub(needle_len).saturating_add(1));
    if start >= max_start {
        return None;
    }
    let slice_end = max_start - 1 + needle_len;
    if width <= 1 {
        return search.find(&input[start..slice_end]).map(|r| start + r);
    }
    let mut pos = start;
    while pos < max_start {
        let rel = search.find(&input[pos..slice_end])?;
        let hit = pos + rel;
        if hit % width == phase {
            return Some(hit);
        }
        pos = hit + 1;
    }
    None
}

fn find_aligned_runtime(
    runtime: &Runtime<'_>,
    search: &crate::scan_filter::FollowSearch,
    start: usize,
    end: usize,
    width: usize,
    phase: usize,
) -> Result<Option<usize>, BsedError> {
    if runtime.file.is_none() {
        return Ok(find_aligned(
            search,
            runtime.input,
            start,
            end,
            runtime.region_end,
            width,
            phase,
        ));
    }
    let needle_len = search.needle_len();
    let max_start = end.min(
        runtime
            .region_end
            .saturating_sub(needle_len)
            .saturating_add(1),
    );
    let mut pos = start;
    while pos < max_start {
        let chunk = (max_start - pos).min(16_384);
        let read_len = (chunk + needle_len - 1).min(runtime.region_end - pos);
        let found = runtime.bytes(pos, read_len, |win| {
            if width <= 1 {
                search.find(win).map(|rel| pos + rel)
            } else {
                let mut cur = 0usize;
                while cur < chunk {
                    let rel = search.find(&win[cur..])?;
                    let hit = pos + cur + rel;
                    if hit >= pos + chunk {
                        return None;
                    }
                    if hit % width == phase {
                        return Some(hit);
                    }
                    cur += rel + 1;
                }
                None
            }
        })?;
        if let Some(hit) = found {
            return Ok(Some(hit));
        }
        pos += chunk;
    }
    Ok(None)
}

/// Find the earliest `width`-aligned offset in `lo..hi` matching `search`,
/// reusing a non-thrashing monotonic cache on both slice and file inputs
/// (including cross-phase no-hit sharing for `width > 1`) while charging all
/// scanned bytes smoothly to `matcher_steps` and rescan amplification budgets.
fn cached_next_search(
    runtime: &mut Runtime<'_>,
    term_key: usize,
    search: &crate::scan_filter::FollowSearch,
    lo: usize,
    hi: usize,
    width: usize,
    chained_range: bool,
) -> Result<Option<usize>, BsedError> {
    let needle_len = search.needle_len();
    let hi = hi.min(
        runtime
            .region_end
            .saturating_sub(needle_len)
            .saturating_add(1),
    );
    if lo >= hi {
        return Ok(None);
    }
    if chained_range {
        runtime.charge_rescan_splits((hi - lo) as u64)?;
    }
    let phase = if width > 1 { lo % width } else { 0 };
    // For multi-byte repeated terms (`width > 1`), maintain an unaligned
    // `(term_key, 0, 0)` no-hit / first-hit summary so absent terminators scan
    // each byte once across ALL phases instead of once per phase.
    if width > 1 {
        let any_key = (term_key, 0, 0);
        if let Some(any) = runtime.search_cache.get(any_key)
            && lo >= any.from
        {
            if let Some(h) = any.hit {
                if h >= hi {
                    return Ok(None);
                }
                if h >= lo && h % width == phase {
                    return Ok(Some(h - lo));
                }
            } else if hi <= any.to {
                return Ok(None);
            } else if lo <= any.to {
                let found = find_aligned_runtime(runtime, search, any.to, hi, 1, 0)?;
                let scanned = found.map_or(hi - any.to, |h| h - any.to + 1);
                runtime.charge_scan_work(scanned as u64, false)?;
                if let Some(slot) = runtime.search_cache.get_mut(any_key) {
                    slot.to = hi;
                    slot.hit = found;
                }
                match found {
                    None => return Ok(None),
                    Some(h) if h % width == phase => return Ok(Some(h - lo)),
                    Some(_) => {}
                }
            }
        }
    }
    let key = (term_key, width, phase);
    if let Some(entry) = runtime.search_cache.get(key)
        && lo >= entry.from
    {
        if let Some(hit) = entry.hit {
            if hit >= lo {
                return Ok((hit < hi).then_some(hit - lo));
            }
        } else if lo <= entry.to {
            if hi <= entry.to {
                return Ok(None);
            }
            let found = find_aligned_runtime(runtime, search, entry.to, hi, width, phase)?;
            let scanned = found.map_or(hi - entry.to, |h| h - entry.to + 1);
            runtime.charge_scan_work(scanned as u64, false)?;
            if let Some(slot) = runtime.search_cache.get_mut(key) {
                slot.to = hi;
                slot.hit = found;
            }
            return Ok(found.map(|hit| hit - lo));
        }
        let found = find_aligned_runtime(runtime, search, lo, hi, width, phase)?;
        let scanned = found.map_or(hi - lo, |h| h - lo + 1);
        runtime.charge_scan_work(scanned as u64, false)?;
        if let Some(slot) = runtime.search_cache.get_mut(key) {
            slot.from = lo;
            slot.to = hi;
            slot.hit = found;
        }
        return Ok(found.map(|hit| hit - lo));
    }
    let is_backward = runtime
        .search_cache
        .get(key)
        .is_some_and(|entry| lo < entry.from);
    if width > 1 && !is_backward {
        let first_any = find_aligned_runtime(runtime, search, lo, hi, 1, 0)?;
        let scanned = first_any.map_or(hi - lo, |h| h - lo + 1);
        let evicted = runtime.search_cache.insert(SearchCacheEntry {
            tag: term_key,
            width: 0,
            phase: 0,
            from: lo,
            to: hi,
            hit: first_any,
        });
        runtime.charge_scan_work(scanned as u64, evicted)?;
        let Some(h) = first_any else {
            return Ok(None);
        };
        if h % width == phase {
            runtime.search_cache.insert(SearchCacheEntry {
                tag: term_key,
                width,
                phase,
                from: lo,
                to: hi,
                hit: Some(h),
            });
            return Ok(Some(h - lo));
        }
        let aligned = find_aligned_runtime(runtime, search, h + 1, hi, width, phase)?;
        let extra_scanned = aligned.map_or(hi - (h + 1), |x| x - (h + 1) + 1);
        let evicted_phase = runtime.search_cache.insert(SearchCacheEntry {
            tag: term_key,
            width,
            phase,
            from: lo,
            to: hi,
            hit: aligned,
        });
        runtime.charge_scan_work(extra_scanned as u64, evicted_phase)?;
        return Ok(aligned.map(|hit| hit - lo));
    }
    let found = find_aligned_runtime(runtime, search, lo, hi, width, phase)?;
    let scanned = found.map_or(hi - lo, |h| h - lo + 1);
    let evicted = runtime.search_cache.insert(SearchCacheEntry {
        tag: term_key,
        width,
        phase,
        from: lo,
        to: hi,
        hit: found,
    });
    runtime.charge_scan_work(scanned as u64, is_backward || evicted)?;
    Ok(found.map(|hit| hit - lo))
}

fn cached_follow_filter(
    runtime: &mut Runtime<'_>,
    term_key: usize,
    tail: &[Term],
) -> (
    bool,
    Option<([u64; 4], Option<crate::scan_filter::FollowSearch>)>,
) {
    if let Some(entry) = runtime.follow_cache.get(term_key) {
        return (entry.constant_width, entry.start);
    }
    let constant_width = crate::scan_filter::sequence_has_constant_width(tail, runtime.library);
    let start = crate::scan_filter::sequence_start_fast(tail, runtime.library);
    runtime.follow_cache.insert(FollowFilterEntry {
        tag: term_key,
        constant_width,
        start,
    });
    (constant_width, start)
}

/// Unwrap an uncaptured `Repetition::Once` term that is (possibly through
/// single-term uncaptured parenthesized groups) a lookahead assertion.
#[inline]
fn unwrap_uncaptured_assertion(term: &Term) -> Option<(bool, &Pattern)> {
    if term.capture.is_some() || !matches!(term.repetition, Repetition::Once) {
        return None;
    }
    let mut atom = &term.atom;
    loop {
        match atom {
            Atom::Assertion { positive, pattern } => return Some((*positive, pattern)),
            Atom::Group(inner) => {
                let [seq] = inner.alternatives.as_slice() else {
                    return None;
                };
                let [only] = seq.as_slice() else {
                    return None;
                };
                if only.capture.is_some() || !matches!(only.repetition, Repetition::Once) {
                    return None;
                }
                atom = &only.atom;
            }
            _ => return None,
        }
    }
}

/// Zero-`State` boolean fast path for common lookahead assertions (`(?=...)` /
/// `(?!...)`) whose body is a deterministic fixed-width repeated term followed
/// by a consuming tail (`??#min..max [class]`, `<00...>#min..max <AA>`, etc.)
/// or a single literal/class check. Returns `Ok(Some(matched))` when
/// definitively decided, or `Ok(None)` to fall back to full `match_pattern`.
fn assertion_matches_fast(
    pattern: &Pattern,
    cursor: usize,
    runtime: &mut Runtime<'_>,
) -> Result<Option<bool>, BsedError> {
    let mut pat = pattern;
    while let [seq] = pat.alternatives.as_slice() {
        if let [
            Term {
                atom: Atom::Group(inner),
                repetition: Repetition::Once,
                capture: None,
                ..
            },
        ] = seq.as_slice()
        {
            pat = inner;
        } else {
            break;
        }
    }
    let [seq] = pat.alternatives.as_slice() else {
        return Ok(None);
    };
    if let [single] = seq.as_slice()
        && single.capture.is_none()
        && matches!(single.repetition, Repetition::Once)
    {
        match &single.atom {
            Atom::Bytes(atoms) => {
                runtime.add("matcher_steps", 1)?;
                let ok = atoms.len() <= runtime.region_end - cursor
                    && runtime.bytes(cursor, atoms.len(), |b| match_bytes(atoms, b, 0, b.len()))?;
                return Ok(Some(ok));
            }
            Atom::Class(class) => {
                runtime.add("matcher_steps", 1)?;
                let ok = cursor < runtime.region_end
                    && runtime.bytes(cursor, 1, |b| class.matches(b[0]))?;
                return Ok(Some(ok));
            }
            _ => {}
        }
    }
    let [first, rest @ ..] = seq.as_slice() else {
        return Ok(None);
    };
    if rest.is_empty() || first.capture.is_some() {
        return Ok(None);
    }
    let (minimum_count, mut maximum_count) = match first.repetition {
        Repetition::Fixed(n) => (n, n),
        Repetition::Range { minimum, maximum } => (minimum, maximum),
        _ => return Ok(None),
    };
    let Some(det) = SimpleDeterministic::of(&first.atom) else {
        return Ok(None);
    };
    let width = det.width();
    let avail = runtime.region_end.saturating_sub(cursor);
    maximum_count = maximum_count.min((avail / width) as u64);
    if minimum_count > maximum_count {
        return Ok(Some(false));
    }
    let term_key = std::ptr::from_ref(first) as usize;
    let (_, next_fast) = cached_follow_filter(runtime, term_key, rest);
    let Some((_, Some(search))) = next_fast else {
        return Ok(None);
    };
    let min_next_len = search.needle_len();
    let Some(avail_before_next) = runtime
        .region_end
        .checked_sub(cursor.saturating_add(min_next_len))
    else {
        return Ok(Some(false));
    };
    maximum_count = maximum_count.min((avail_before_next / width) as u64);
    if minimum_count > maximum_count {
        return Ok(Some(false));
    }
    runtime.add("matcher_steps", 1)?;
    let chained_range = maximum_count > minimum_count && runtime.active_range_depth > 0;
    let lo = cursor + minimum_count as usize * width;
    let hi = cursor + maximum_count as usize * width + 1;
    let found = cached_next_search(runtime, term_key, &search, lo, hi, width, chained_range)?;
    if found.is_none() {
        return Ok(Some(false));
    }
    if matches!(det, SimpleDeterministic::Skip(_))
        && let [single_tail] = rest
        && single_tail.capture.is_none()
        && matches!(single_tail.repetition, Repetition::Once)
    {
        let exact_match = match &single_tail.atom {
            Atom::Class(_) => true,
            Atom::Bytes(atoms) => {
                atoms.len() <= 8
                    && atoms.iter().all(|a| a.mask == 0xff)
                    && matches!(
                        search,
                        crate::scan_filter::FollowSearch::Byte(
                            crate::scan_filter::ByteSearch::One(_)
                        ) | crate::scan_filter::FollowSearch::Literal { .. }
                    )
                    && search.needle_len() == atoms.len()
            }
            Atom::EncodedString { value, encoding } => {
                matches!(
                    search,
                    crate::scan_filter::FollowSearch::Byte(crate::scan_filter::ByteSearch::One(_))
                        | crate::scan_filter::FollowSearch::Literal { .. }
                ) && encoding
                    .encoded_len(value)
                    .is_ok_and(|len| len == search.needle_len())
            }
            _ => false,
        };
        if exact_match {
            return Ok(Some(true));
        }
    }
    Ok(None)
}

#[allow(clippy::too_many_arguments)]
fn match_sequence_inner<'a>(
    sequence: &[Term],
    mut index: usize,
    mut state: State,
    runtime: &mut Runtime<'a>,
    bindings: &BTreeMap<String, BindingValue>,
    prefix: Option<&str>,
    stack: &mut NameStack<'a>,
    only_longest_tail: bool,
) -> Result<States, BsedError> {
    loop {
        if index == sequence.len() {
            return Ok(States::one(state));
        }
        let term = &sequence[index];
        let is_tail = index + 1 == sequence.len();

        // Zero-`State` inline fast path for uncaptured lookahead assertions
        // (including parenthesized `(?!(...))`) and uncaptured byte literals:
        // avoids constructing/returning `States` across every term in chains.
        if let Some((positive, inner_pat)) = unwrap_uncaptured_assertion(term) {
            runtime.step_branch()?;
            let matched =
                if let Some(fast) = assertion_matches_fast(inner_pat, state.cursor, runtime)? {
                    fast
                } else {
                    let probe = if state.captures.is_empty()
                        && state.file_captures.bytes.is_empty()
                        && state.file_captures.arguments.is_empty()
                    {
                        State::at(state.cursor)
                    } else {
                        state.clone()
                    };
                    runtime.in_assertion += 1;
                    let res = match_pattern(inner_pat, probe, runtime, bindings, None, stack);
                    runtime.in_assertion -= 1;
                    !res?.is_empty()
                };
            if matched != positive {
                return Ok(States::default());
            }
            index += 1;
            continue;
        }
        if term.capture.is_none()
            && matches!(term.repetition, Repetition::Once)
            && let Atom::Bytes(atoms) = &term.atom
        {
            runtime.step_branch()?;
            if atoms.len() <= runtime.region_end - state.cursor
                && runtime.bytes(state.cursor, atoms.len(), |b| {
                    match_bytes(atoms, b, 0, b.len())
                })?
            {
                state.cursor += atoms.len();
                index += 1;
                continue;
            }
            return Ok(States::default());
        }

        // Zero-allocation fast path for repeated deterministic fixed-width terms
        // (`??#min..max`, `u8#min..max`, `<00>#min..max`, `[class]#min..max`, etc.).
        // Uses SIMD lookahead against the next consuming term before scanning runs
        // or cloning any matcher `State`, preserving exact greedy/priority semantics.
        if !matches!(term.repetition, Repetition::Once)
            && let Some(det) = SimpleDeterministic::of(&term.atom)
        {
            return match_deterministic_repeated_in_sequence(
                sequence,
                index,
                det,
                state,
                runtime,
                bindings,
                prefix,
                stack,
                only_longest_tail,
            );
        }

        let before_range_splits = runtime.range_splits;
        let states = match_term(term, state, runtime, bindings, prefix, stack)?;
        if is_tail {
            return Ok(states);
        }
        // Common deterministic case (0 or 1 surviving state): advance iteratively
        // without recursive stack frames or `States::append` moves.
        let states = match states.into_single() {
            Ok(None) => return Ok(States::default()),
            Ok(Some(single)) => {
                state = single;
                index += 1;
                continue;
            }
            Err(many) => many,
        };
        let produced_range_split = states.len() > 1 && runtime.range_splits > before_range_splits;
        if produced_range_split {
            runtime.active_range_depth += 1;
        }
        let result = (|| -> Result<States, BsedError> {
            let mut output = States::default();
            states.visit(runtime.file, |state| {
                output.append(
                    match_sequence_inner(
                        sequence,
                        index + 1,
                        state,
                        runtime,
                        bindings,
                        prefix,
                        stack,
                        only_longest_tail,
                    )?,
                    runtime.file,
                )
            })?;
            Ok(output)
        })();
        if produced_range_split {
            runtime.active_range_depth -= 1;
        }
        return result;
    }
}

#[allow(clippy::too_many_arguments)]
fn match_deterministic_repeated_in_sequence<'a>(
    sequence: &[Term],
    index: usize,
    det: SimpleDeterministic<'_>,
    state: State,
    runtime: &mut Runtime<'a>,
    bindings: &BTreeMap<String, BindingValue>,
    prefix: Option<&str>,
    stack: &mut NameStack<'a>,
    only_longest: bool,
) -> Result<States, BsedError> {
    let term = &sequence[index];
    let is_tail = index + 1 == sequence.len();
    let counts = repetition_counts(
        &term.repetition,
        &state.captures,
        bindings,
        runtime.region_for(&state),
        runtime.target,
        runtime.schema,
        runtime.expressions,
    )?;
    let width = det.width();
    let mut minimum_count = *counts.start();
    let mut maximum_count =
        (*counts.end()).min((runtime.region_end - state.cursor) as u64 / width as u64);
    if minimum_count > maximum_count {
        return Ok(States::default());
    }
    runtime.add("matcher_steps", 1)?;
    let before = state.cursor;
    let is_range = maximum_count > minimum_count;
    let chained_range = is_range && runtime.active_range_depth > 0;
    if chained_range {
        runtime.step_ambiguous_split()?;
    }

    // Fast path 1: top-level tail of a rule pattern — longest match strictly wins.
    if is_tail && only_longest {
        let matched_max = det.max_run(runtime, before, maximum_count)?;
        if chained_range {
            runtime.charge_rescan_splits(matched_max)?;
        }
        if matched_max < minimum_count {
            return Ok(States::default());
        }
        let mut branch = state;
        branch.cursor = before + matched_max as usize * width;
        let mut output = States::default();
        finalize_term_branch(
            term,
            matched_max,
            before,
            branch,
            None,
            true,
            false,
            prefix,
            runtime,
            &mut output,
        )?;
        return Ok(output);
    }

    // Fast path 2: interior term followed by `&sequence[index + 1..]`.
    if !is_tail {
        let next_bytes = match &sequence[index + 1] {
            Term {
                atom: Atom::Bytes(atoms),
                repetition: Repetition::Once,
                ..
            } if !atoms.is_empty() => Some(atoms.as_slice()),
            _ => None,
        };
        let term_key = std::ptr::from_ref(term) as usize;
        let (tail_const_width, next_fast) =
            cached_follow_filter(runtime, term_key, &sequence[index + 1..]);
        let stop_on_first_hit = (only_longest && tail_const_width) || runtime.in_assertion > 0;
        if let Some((set, next_search)) = next_fast {
            let min_next_len = next_search.as_ref().map_or(1, |s| s.needle_len());
            // The following term must consume at least `min_next_len` bytes.
            let Some(avail_before_next) = runtime
                .region_end
                .checked_sub(before.saturating_add(min_next_len))
            else {
                return Ok(States::default());
            };
            maximum_count = maximum_count.min((avail_before_next / width) as u64);
            if minimum_count > maximum_count {
                return Ok(States::default());
            }
            if let Some(search) = &next_search {
                let lo = before + minimum_count as usize * width;
                let hi = before + maximum_count as usize * width + 1;
                let Some(first_rel) =
                    cached_next_search(runtime, term_key, search, lo, hi, width, chained_range)?
                else {
                    return Ok(States::default());
                };
                minimum_count += (first_rel / width) as u64;
            }
            let matched_max = det.max_run(runtime, before, maximum_count)?;
            if chained_range {
                runtime.charge_rescan_splits(matched_max)?;
            }
            if matched_max < minimum_count {
                return Ok(States::default());
            }
            // Fixed single-count fast path (e.g. `??#{n.value}`): avoid cloning `state`!
            if minimum_count == matched_max {
                let after = before + matched_max as usize * width;
                if let Some(atoms) = next_bytes
                    && (atoms.len() > runtime.region_end - after
                        || !runtime
                            .bytes(after, atoms.len(), |b| match_bytes(atoms, b, 0, b.len()))?)
                {
                    return Ok(States::default());
                }
                if !runtime.bytes(after, 1, |b| crate::scan_filter::contains(&set, b[0]))? {
                    return Ok(States::default());
                }
                runtime.step_branch()?;
                let mut branch = state;
                branch.cursor = after;
                let branch = finalize_branch_state(
                    term,
                    matched_max,
                    before,
                    branch,
                    None,
                    true,
                    false,
                    prefix,
                    runtime,
                )?;
                return match_sequence_inner(
                    sequence,
                    index + 1,
                    branch,
                    runtime,
                    bindings,
                    prefix,
                    stack,
                    only_longest,
                );
            }
            if is_range {
                runtime.active_range_depth += 1;
            }
            let result = (|| -> Result<States, BsedError> {
                let mut output = States::default();
                let mut range_attempts = 0u64;
                // SIMD reverse search jumps directly between matching suffix prefixes for any width.
                if let Some(search) = &next_search {
                    let needle_len = search.needle_len();
                    let lo = before + minimum_count as usize * width;
                    let mut hi_excl = before + matched_max as usize * width + 1;
                    while hi_excl > lo {
                        let win_len = (hi_excl - lo).min(16_384);
                        let win_start = hi_excl - win_len;
                        let read_len = (win_len + needle_len - 1)
                            .min(runtime.region_end.saturating_sub(win_start));
                        let found = if read_len < needle_len {
                            None
                        } else {
                            runtime.bytes(win_start, read_len, |win| search.rfind(win))?
                        };
                        let Some(rel) = found else {
                            runtime.charge_scan_work(win_len as u64, true)?;
                            hi_excl = win_start;
                            continue;
                        };
                        let scanned = win_len.saturating_sub(rel);
                        runtime.charge_scan_work(scanned as u64, true)?;
                        let hit_pos = win_start + rel;
                        hi_excl = hit_pos;
                        if width > 1 && !(hit_pos - before).is_multiple_of(width) {
                            runtime.step_branch()?;
                            if is_range {
                                range_attempts += 1;
                                if range_attempts > 1 {
                                    runtime.step_ambiguous_split()?;
                                }
                            }
                            continue;
                        }
                        if let Some(atoms) = next_bytes
                            && (atoms.len() > runtime.region_end - hit_pos
                                || !runtime.bytes(hit_pos, atoms.len(), |b| {
                                    match_bytes(atoms, b, 0, b.len())
                                })?)
                        {
                            runtime.step_branch()?;
                            if is_range {
                                range_attempts += 1;
                                if range_attempts > 1 {
                                    runtime.step_ambiguous_split()?;
                                }
                            }
                            continue;
                        }
                        let count = ((hit_pos - before) / width) as u64;
                        if chained_range {
                            runtime.step_ambiguous_split()?;
                        }
                        if is_range {
                            range_attempts += 1;
                            if range_attempts > 1 {
                                runtime.step_ambiguous_split()?;
                            }
                        }
                        runtime.step_branch()?;
                        let mut branch = state.clone();
                        branch.cursor = hit_pos;
                        let branch = finalize_branch_state(
                            term, count, before, branch, None, true, false, prefix, runtime,
                        )?;
                        let suffix = match_sequence_inner(
                            sequence,
                            index + 1,
                            branch,
                            runtime,
                            bindings,
                            prefix,
                            stack,
                            only_longest,
                        )?;
                        let matched_any = !suffix.is_empty();
                        output.append(suffix, runtime.file)?;
                        if stop_on_first_hit && matched_any {
                            break;
                        }
                    }
                    return Ok(output);
                }

                for count in (minimum_count..=matched_max).rev() {
                    let after = before + count as usize * width;
                    if !runtime.bytes(after, 1, |b| crate::scan_filter::contains(&set, b[0]))? {
                        runtime.charge_scan_work(1, true)?;
                        continue;
                    }
                    if let Some(atoms) = next_bytes
                        && (atoms.len() > runtime.region_end - after
                            || !runtime
                                .bytes(after, atoms.len(), |b| match_bytes(atoms, b, 0, b.len()))?)
                    {
                        runtime.step_branch()?;
                        if is_range {
                            range_attempts += 1;
                            if range_attempts > 1 {
                                runtime.step_ambiguous_split()?;
                            }
                        }
                        continue;
                    }
                    if chained_range {
                        runtime.step_ambiguous_split()?;
                    }
                    if is_range {
                        range_attempts += 1;
                        if range_attempts > 1 {
                            runtime.step_ambiguous_split()?;
                        }
                    }
                    runtime.step_branch()?;
                    let mut branch = state.clone();
                    branch.cursor = after;
                    let branch = finalize_branch_state(
                        term, count, before, branch, None, true, false, prefix, runtime,
                    )?;
                    let suffix = match_sequence_inner(
                        sequence,
                        index + 1,
                        branch,
                        runtime,
                        bindings,
                        prefix,
                        stack,
                        only_longest,
                    )?;
                    let matched_any = !suffix.is_empty();
                    output.append(suffix, runtime.file)?;
                    if stop_on_first_hit && matched_any {
                        break;
                    }
                }
                Ok(output)
            })();
            if is_range {
                runtime.active_range_depth -= 1;
            }
            return result;
        }

        // Next term can match empty (e.g. `@$` or optional term): scan exact run
        // without `layers` and step through counts directly.
        let matched_max = det.max_run(runtime, before, maximum_count)?;
        if chained_range {
            runtime.charge_rescan_splits(matched_max)?;
        }
        if matched_max < minimum_count {
            return Ok(States::default());
        }
        if minimum_count == matched_max {
            runtime.step_branch()?;
            let mut branch = state;
            branch.cursor = before + matched_max as usize * width;
            let branch = finalize_branch_state(
                term,
                matched_max,
                before,
                branch,
                None,
                true,
                false,
                prefix,
                runtime,
            )?;
            return match_sequence_inner(
                sequence,
                index + 1,
                branch,
                runtime,
                bindings,
                prefix,
                stack,
                only_longest && !is_range,
            );
        }
        if is_range {
            runtime.active_range_depth += 1;
        }
        let result = (|| -> Result<States, BsedError> {
            let mut output = States::default();
            let mut range_attempts = 0u64;
            for count in (minimum_count..=matched_max).rev() {
                if chained_range {
                    runtime.step_ambiguous_split()?;
                }
                if is_range {
                    range_attempts += 1;
                    if range_attempts > 1 {
                        runtime.step_ambiguous_split()?;
                    }
                }
                runtime.step_branch()?;
                let mut branch = state.clone();
                branch.cursor = before + count as usize * width;
                let branch = finalize_branch_state(
                    term, count, before, branch, None, true, false, prefix, runtime,
                )?;
                output.append(
                    match_sequence_inner(
                        sequence,
                        index + 1,
                        branch,
                        runtime,
                        bindings,
                        prefix,
                        stack,
                        only_longest && !is_range,
                    )?,
                    runtime.file,
                )?;
                if runtime.in_assertion > 0 && !output.is_empty() {
                    break;
                }
            }
            Ok(output)
        })();
        if is_range {
            runtime.active_range_depth -= 1;
        }
        return result;
    }

    // Fast path 3: tail inside a group/named/assertion where caller may backtrack.
    let matched_max = det.max_run(runtime, before, maximum_count)?;
    if chained_range {
        runtime.charge_rescan_splits(matched_max)?;
    }
    if matched_max < minimum_count {
        return Ok(States::default());
    }
    if is_range && matched_max > minimum_count {
        runtime.range_splits = runtime.range_splits.saturating_add(1);
    }
    if minimum_count == matched_max {
        runtime.step_branch()?;
        let mut branch = state;
        branch.cursor = before + matched_max as usize * width;
        let mut output = States::default();
        finalize_term_branch(
            term,
            matched_max,
            before,
            branch,
            None,
            true,
            false,
            prefix,
            runtime,
            &mut output,
        )?;
        return Ok(output);
    }
    let mut output = States::default();
    let mut range_attempts = 0u64;
    for count in (minimum_count..=matched_max).rev() {
        if chained_range {
            runtime.step_ambiguous_split()?;
        }
        if is_range {
            range_attempts += 1;
            if range_attempts > 1 {
                runtime.step_ambiguous_split()?;
            }
        }
        runtime.step_branch()?;
        let mut branch = state.clone();
        branch.cursor = before + count as usize * width;
        finalize_term_branch(
            term,
            count,
            before,
            branch,
            None,
            true,
            false,
            prefix,
            runtime,
            &mut output,
        )?;
    }
    Ok(output)
}

pub(super) fn match_term<'a>(
    term: &Term,
    state: State,
    runtime: &mut Runtime<'a>,
    bindings: &BTreeMap<String, BindingValue>,
    prefix: Option<&str>,
    stack: &mut NameStack<'a>,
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
    let capture_namespace = term
        .capture
        .as_ref()
        .map(|name| crate::SmallStr::<22>::from_qualified(prefix, name));
    let is_repeated = !matches!(term.repetition, Repetition::Once);
    let minimum_count = *counts.start();
    let mut maximum_count = *counts.end();
    if is_repeated
        && maximum_count > 1
        && let Some(width) = minimum_atom_width_top(&term.atom, runtime.library)
        && width > 0
    {
        maximum_count = maximum_count.min((runtime.region_end - state.cursor) as u64 / width);
    }
    if minimum_count > maximum_count {
        return Ok(States::default());
    }
    let old_keys =
        (is_repeated && !state.captures.is_empty()).then(|| state.captures.snapshot_keys());
    let before = state.cursor;
    let mut output = States::default();
    if !is_repeated {
        // Common case (`Repetition::Once`, count == 1): zero Vec/BTreeSet overhead.
        runtime.step_branch()?;
        let states = match_atom(
            &term.atom,
            state,
            runtime,
            bindings,
            capture_namespace
                .as_ref()
                .map(crate::SmallStr::as_str)
                .or(prefix),
            term.capture.is_some(),
            stack,
        )?;
        states.visit(runtime.file, |branch| {
            finalize_term_branch(
                term,
                1,
                before,
                branch,
                None,
                false,
                false,
                prefix,
                runtime,
                &mut output,
            )
        })?;
    } else if let Some(det) = SimpleDeterministic::of(&term.atom) {
        runtime.add("matcher_steps", 1)?;
        let is_range = maximum_count > minimum_count;
        let chained_range = is_range && runtime.active_range_depth > 0;
        if chained_range {
            runtime.step_ambiguous_split()?;
        }
        let width = det.width();
        let matched_max = det.max_run(runtime, before, maximum_count)?;
        if chained_range {
            runtime.charge_rescan_splits(matched_max)?;
        }
        if matched_max < minimum_count {
            return Ok(States::default());
        }
        if is_range && matched_max > minimum_count {
            runtime.range_splits = runtime.range_splits.saturating_add(1);
        }
        for count in (minimum_count..=matched_max).rev() {
            if chained_range {
                runtime.step_ambiguous_split()?;
            }
            runtime.add("matcher_steps", 1)?;
            let mut branch = state.clone();
            branch.cursor = before + count as usize * width;
            finalize_term_branch(
                term,
                count,
                before,
                branch,
                old_keys.as_ref(),
                true,
                true,
                prefix,
                runtime,
                &mut output,
            )?;
        }
    } else {
        // Compound repeated atom (Group/Named/etc.): track repetition nesting so
        // overlapping alternations and nested-repetition fanout charge the
        // cumulative backtracking budget immediately.
        let is_range = maximum_count > minimum_count;
        let chained_range = is_range && runtime.active_range_depth > 0;
        if chained_range {
            runtime.step_ambiguous_split()?;
        }
        runtime.repeat_depth += 1;
        let compound_result = (|| -> Result<States, BsedError> {
            let mut layers: Vec<(u64, States)> = Vec::new();
            let mut current = States::one(state);
            for count in 0..=maximum_count {
                if chained_range {
                    runtime.step_ambiguous_split()?;
                }
                runtime.add("matcher_steps", 1)?;
                if count == maximum_count {
                    if count >= minimum_count {
                        layers.push((count, current));
                    }
                    break;
                }
                let mut next_states = States::default();
                let mut saved = (count >= minimum_count).then(States::default);
                let fanout = current.len() > 1;
                current.visit(runtime.file, |branch| {
                    runtime.step_branch()?;
                    if fanout {
                        runtime.step_ambiguous_split()?;
                    }
                    if let Some(kept) = &mut saved {
                        kept.push(branch.clone(), runtime.file)?;
                    }
                    next_states.append(
                        match_atom(
                            &term.atom,
                            branch,
                            runtime,
                            bindings,
                            capture_namespace
                                .as_ref()
                                .map(crate::SmallStr::as_str)
                                .or(prefix),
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
                current = next_states.dedup_equivalent(runtime.file)?;
                if current.is_empty() {
                    break;
                }
            }
            // Emit layers in descending count order to preserve greedy tie-breaking.
            let mut out = States::default();
            for (count, states) in layers.into_iter().rev() {
                states.visit(runtime.file, |branch| {
                    runtime.step_branch()?;
                    finalize_term_branch(
                        term,
                        count,
                        before,
                        branch,
                        old_keys.as_ref(),
                        true,
                        true,
                        prefix,
                        runtime,
                        &mut out,
                    )
                })?;
            }
            if is_range && out.len() > 1 {
                runtime.range_splits = runtime.range_splits.saturating_add(1);
            }
            Ok(out)
        })();
        runtime.repeat_depth -= 1;
        return compound_result;
    }
    Ok(output)
}

#[allow(clippy::too_many_arguments)]
fn finalize_branch_state(
    term: &Term,
    count: u64,
    before: usize,
    mut branch: State,
    old_keys: Option<&crate::CaptureKeys>,
    is_repeated: bool,
    prune_inner_captures: bool,
    prefix: Option<&str>,
    runtime: &mut Runtime<'_>,
) -> Result<State, BsedError> {
    if is_repeated {
        branch.repetition_priority.push(count, runtime.file)?;
        // Captures inside a repeated primary do not escape.
        if prune_inner_captures {
            if let Some(old_keys) = old_keys {
                branch.captures.retain(|key| old_keys.contains(key));
                branch
                    .file_captures
                    .bytes
                    .retain(|key, _| old_keys.contains(key));
            } else {
                branch.captures.clear();
                branch.file_captures.bytes.clear();
            }
        }
    }
    if let Some(name) = &term.capture {
        let key = crate::SmallStr::<22>::from_qualified(prefix, name);
        let end = branch.cursor;
        let bytes = runtime.capture_bytes(&mut branch, key.as_str(), before, end)?;
        runtime.add("capture_bytes", (end - before) as u64)?;
        runtime.add("items", 1)?;
        let scalar = if count == 1 && matches!(term.atom, Atom::Scalar(_) | Atom::Computed { .. }) {
            runtime.bytes(before, end - before, |b| scalar_for_atom(&term.atom, b))?
        } else {
            None
        };
        branch.captures.insert(
            key,
            crate::StateCapture::new(
                before as u64,
                bytes,
                scalar,
                is_repeated.then_some(count),
                None,
                None,
            ),
        );
    }
    Ok(branch)
}

#[allow(clippy::too_many_arguments)]
fn finalize_term_branch(
    term: &Term,
    count: u64,
    before: usize,
    branch: State,
    old_keys: Option<&crate::CaptureKeys>,
    is_repeated: bool,
    prune_inner_captures: bool,
    prefix: Option<&str>,
    runtime: &mut Runtime<'_>,
    output: &mut States,
) -> Result<(), BsedError> {
    let branch = finalize_branch_state(
        term,
        count,
        before,
        branch,
        old_keys,
        is_repeated,
        prune_inner_captures,
        prefix,
        runtime,
    )?;
    output.push(branch, runtime.file)
}

pub(super) fn match_atom<'a>(
    atom: &Atom,
    mut state: State,
    runtime: &mut Runtime<'a>,
    bindings: &BTreeMap<String, BindingValue>,
    prefix: Option<&str>,
    expose_named_captures: bool,
    stack: &mut NameStack<'a>,
) -> Result<States, BsedError> {
    runtime.step_branch()?;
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
            let len = encoding.encoded_len(value)?;
            let Some(end) = state
                .cursor
                .checked_add(len)
                .filter(|end| *end <= runtime.region_end)
            else {
                return Ok(States::default());
            };
            if runtime.bytes(state.cursor, len, |b| {
                encoding.matches_encoded_bytes(value, b)
            })? {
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
                let lookup = |name: &str| {
                    if let Some(p) = prefix {
                        let key = crate::SmallStr::<22>::from_pair(p, name);
                        if let Some(cap) = state.captures.get(key.as_str()) {
                            return Some(crate::assembly::HoleValueRef {
                                value: cap.scalar()?,
                                class: cap.assembly_type_str(),
                                target: cap.target(),
                            });
                        }
                    }
                    if let Some(cap) = state.captures.get(name) {
                        return Some(crate::assembly::HoleValueRef {
                            value: cap.scalar()?,
                            class: cap.assembly_type_str(),
                            target: cap.target(),
                        });
                    }
                    match bindings.get(name) {
                        Some(BindingValue::Int(value)) => Some(crate::assembly::HoleValueRef {
                            value: *value,
                            class: None,
                            target: None,
                        }),
                        _ => None,
                    }
                };
                crate::assembly::match_program(program, window, address, lookup)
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
            let mut rejected = false;
            matched
                .captures
                .drain_into(|capture| -> Result<(), BsedError> {
                    if rejected {
                        return Ok(());
                    }
                    let key = crate::SmallStr::<22>::from_qualified(prefix, capture.name.as_str());
                    if let Some(existing) = state.captures.get(key.as_str()) {
                        if existing.scalar() != Some(capture.value)
                            || existing.assembly_type_str() != Some(capture.kind.as_str())
                        {
                            rejected = true;
                        }
                        return Ok(());
                    }
                    let bytes = runtime.capture_bytes(&mut state, key.as_str(), before, end)?;
                    runtime.add("capture_bytes", (end - before) as u64)?;
                    runtime.add("items", 1)?;
                    state.captures.insert(
                        key,
                        crate::StateCapture::new(
                            before as u64,
                            bytes,
                            Some(capture.value),
                            None,
                            Some(capture.kind),
                            capture.target,
                        ),
                    );
                    Ok(())
                })?;
            if rejected {
                return Ok(States::default());
            }
            state.cursor = end;
            Ok(States::one(state))
        }
        Atom::AnchorStart => {
            if state.cursor == runtime.region_start {
                Ok(States::one(state))
            } else {
                Ok(States::default())
            }
        }
        Atom::AnchorEnd => {
            if state.cursor == runtime.region_end {
                Ok(States::one(state))
            } else {
                Ok(States::default())
            }
        }
        Atom::Align(alignment) => {
            if ((state.cursor - runtime.region_start) as u64).is_multiple_of(*alignment) {
                Ok(States::one(state))
            } else {
                Ok(States::default())
            }
        }
        Atom::Group(pattern) => {
            let mut pattern = pattern;
            while let [seq] = pattern.alternatives.as_slice()
                && let [inner_term] = seq.as_slice()
                && inner_term.capture.is_none()
                && matches!(inner_term.repetition, Repetition::Once)
                && let Atom::Group(inner) = &inner_term.atom
            {
                pattern = inner;
            }
            match_pattern(pattern, state, runtime, bindings, prefix, stack)
        }
        Atom::Assertion { positive, pattern } => {
            let matched =
                if let Some(fast) = assertion_matches_fast(pattern, state.cursor, runtime)? {
                    fast
                } else {
                    let probe = if state.captures.is_empty()
                        && state.file_captures.bytes.is_empty()
                        && state.file_captures.arguments.is_empty()
                    {
                        State::at(state.cursor)
                    } else {
                        state.clone()
                    };
                    runtime.in_assertion += 1;
                    let res = match_pattern(pattern, probe, runtime, bindings, None, stack);
                    runtime.in_assertion -= 1;
                    !res?.is_empty()
                };
            if matched == *positive {
                Ok(States::one(state))
            } else {
                Ok(States::default())
            }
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

pub(super) fn match_named<'a>(
    reference: &PatternReference,
    state: State,
    runtime: &mut Runtime<'a>,
    bindings: &BTreeMap<String, BindingValue>,
    prefix: Option<&str>,
    expose_captures: bool,
    stack: &mut NameStack<'a>,
) -> Result<States, BsedError> {
    let visible_keys =
        (!expose_captures && !state.captures.is_empty()).then(|| state.captures.snapshot_keys());
    let (entry_name, entry) = runtime
        .library
        .entry_with_name(&reference.name)
        .ok_or_else(|| BsedError::UnknownPattern(reference.name.clone()))?;
    if stack.contains(entry_name) {
        return Err(BsedError::PatternCycle(stack.format_cycle(entry_name)));
    }
    let has_outer_args = !state.file_captures.arguments.is_empty();
    let outer_args = has_outer_args.then(|| state.file_captures.arguments.clone());
    let (local, file_args) = if entry.parameters.is_empty() && reference.arguments.is_empty() {
        (BTreeMap::new(), BTreeMap::new())
    } else {
        named_pattern_bindings(reference, entry, &state, runtime, bindings)?
    };
    let mut state = state;
    if !file_args.is_empty() || has_outer_args {
        state.file_captures.arguments = file_args;
    }
    stack.push(entry_name);
    let target = runtime.target.take();
    let schema = runtime.schema.take();
    let matched = match_pattern(&entry.rule.pattern, state, runtime, &local, prefix, stack);
    runtime.target = target;
    runtime.schema = schema;
    stack.pop();
    let mut states = States::default();
    matched?.visit(runtime.file, |mut state| {
        if let Some(predicate) = &entry.rule.predicate
            && !crate::evaluate_where(
                predicate,
                &state.captures,
                &local,
                runtime.region_for(&state),
                None,
                None,
                runtime.expressions,
                "named-pattern where expression is not Bool",
            )?
        {
            return Ok(());
        }
        if let Some(outer_args) = &outer_args {
            state.file_captures.arguments.clone_from(outer_args);
        } else if !state.file_captures.arguments.is_empty() {
            state.file_captures.arguments.clear();
        }
        if !expose_captures {
            if let Some(visible_keys) = &visible_keys {
                state.captures.retain(|key| visible_keys.contains(key));
                state
                    .file_captures
                    .bytes
                    .retain(|key, _| visible_keys.contains(key));
            } else {
                state.captures.clear();
                state.file_captures.bytes.clear();
            }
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

pub(super) fn repetition_counts<'a>(
    repetition: &Repetition,
    captures: impl Into<crate::CapturesRef<'a>>,
    bindings: &BTreeMap<String, BindingValue>,
    region_start: crate::expression_parser::RegionStart,
    target: Option<&TargetFacts>,
    schema: Option<&RuleSchema>,
    expressions: &CompiledExpressionPlan,
) -> Result<std::ops::RangeInclusive<u64>, BsedError> {
    let captures = captures.into();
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

fn encoded_string_len(value: &str, encoding: crate::syntax::StringEncoding) -> Option<u64> {
    use crate::syntax::StringEncoding;
    match encoding {
        StringEncoding::Ascii => value.is_ascii().then_some(value.len() as u64),
        StringEncoding::AsciiZ => {
            (value.is_ascii() && !value.contains('\0')).then_some(value.len() as u64 + 1)
        }
        StringEncoding::Utf8 => Some(value.len() as u64),
        StringEncoding::Utf8Z => (!value.contains('\0')).then_some(value.len() as u64 + 1),
        StringEncoding::Utf16Le | StringEncoding::Utf16Be => {
            Some((value.encode_utf16().count() * 2) as u64)
        }
    }
}

#[inline(never)]
fn minimum_atom_width_top(atom: &Atom, library: &PatternLibrary) -> Option<u64> {
    let mut active = NameStack::default();
    let mut budget = 64usize;
    minimum_atom_width_bounded(atom, library, &mut active, &mut budget)
}

fn minimum_atom_width_bounded<'a>(
    mut atom: &Atom,
    library: &'a PatternLibrary,
    active: &mut NameStack<'a>,
    budget: &mut usize,
) -> Option<u64> {
    loop {
        if *budget == 0 {
            return None;
        }
        *budget -= 1;
        match atom {
            Atom::Group(pattern)
                if matches!(
                    pattern.alternatives.as_slice(),
                    [seq] if matches!(
                        seq.as_slice(),
                        [term] if matches!(term.repetition, Repetition::Once)
                    )
                ) =>
            {
                atom = &pattern.alternatives[0][0].atom;
            }
            _ => break,
        }
    }
    Some(match atom {
        Atom::Bytes(bytes) => bytes.len() as u64,
        Atom::Fragment(items) => items.len() as u64,
        Atom::Wildcard | Atom::Class(_) => 1,
        Atom::Scalar(kind) | Atom::Computed { kind, .. } => kind.width() as u64,
        Atom::EncodedString { value, encoding } => encoded_string_len(value, *encoding)?,
        Atom::Assembly { program, .. } => program.as_ref()?.min_width() as u64,
        Atom::Group(pattern) => minimum_pattern_width_bounded(pattern, library, active, budget)?,
        Atom::AnchorStart | Atom::AnchorEnd | Atom::Align(_) | Atom::Assertion { .. } => 0,
        Atom::Named(reference) => {
            let (entry_name, entry) = library.entry_with_name(&reference.name)?;
            if active.contains(entry_name) || active.inline_len >= active.inline.len() {
                return None;
            }
            active.push(entry_name);
            let width = minimum_pattern_width_bounded(&entry.rule.pattern, library, active, budget);
            active.pop();
            width?
        }
    })
}

fn minimum_pattern_width_bounded<'a>(
    pattern: &Pattern,
    library: &'a PatternLibrary,
    active: &mut NameStack<'a>,
    budget: &mut usize,
) -> Option<u64> {
    let mut best: Option<u64> = None;
    for sequence in &pattern.alternatives {
        let mut total = 0_u64;
        for term in sequence {
            let width = minimum_atom_width_bounded(&term.atom, library, active, budget)?;
            let count = match term.repetition {
                Repetition::Once => 1,
                Repetition::Fixed(count) => count,
                Repetition::Range { minimum, .. } => minimum,
                Repetition::Expression(_) | Repetition::CaptureValue(_) => 0,
            };
            total = total.checked_add(width.checked_mul(count)?)?;
        }
        best = Some(best.map_or(total, |current| current.min(total)));
    }
    best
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
