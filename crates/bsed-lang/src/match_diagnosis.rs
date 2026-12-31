//! Diagnostic analysis after an ordinary scan failed its cardinality.
//!
//! Nothing here runs on the matching hot path. A `match_none` failure re-walks
//! the region once, term by term, to find the attempts that came closest; a
//! cardinality failure keeps a bounded prefix of the candidates it already
//! found. Both are best effort: the analysis has a work allowance sized from
//! the region and the pattern, reports when it stopped early, and never
//! changes the outcome class.
//!
//! A pattern that starts with a fixed-width run (byte literals, wildcards,
//! classes, plain scalars) is also compared byte by byte at every boundary, so
//! a signature that drifted by one byte names that byte.

use super::{
    Atom, BTreeMap, BindingValue, BsedLimits, ByteAtom, ByteMatcher, CompiledExpressionPlan,
    MatchRecord, PatternLibrary, Repetition, Rule, RuleSchema, Runtime, State, TargetFacts, Term,
    Value, compare_states, evaluate, match_term,
};
use crate::pattern_library::named_pattern_bindings;
use crate::syntax::ByteClass;
use crate::syntax::format_term;

/// Closest partial attempts retained by one `match_none` analysis.
pub const CLOSEST_PARTIAL_LIMIT: usize = 3;
/// Bytes shown at the position where a partial attempt failed.
pub const PARTIAL_ACTUAL_BYTES: usize = 16;
/// Candidates retained by one cardinality failure.
pub const CARDINALITY_CANDIDATE_LIMIT: usize = 32;
/// Matcher steps allowed per start boundary and top-level term. The ordinary
/// scan already visited every boundary; this budgets a comparable pass for
/// the term-by-term walk, so a larger region or a longer pattern gets a
/// proportionally larger allowance.
pub const DIAGNOSTIC_STEPS_PER_TERM: u64 = 64;
/// Smallest allowance, so a short region is always analysed completely.
pub const DIAGNOSTIC_MINIMUM_STEPS: u64 = 1 << 20;
/// Differing positions listed for one byte-level near miss.
pub const BYTE_DIFFERENCE_LIMIT: usize = 8;
/// Bytes of a leading fixed-width run compared position by position.
const FIXED_RUN_BYTES: usize = 4096;

/// One fixed position whose byte differs at a byte-level near miss.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ByteDifference {
    /// Offset of the position within the pattern.
    pub offset: u64,
    /// Canonical Bsed spelling of the expected byte or class.
    pub expected: String,
    /// The byte found there.
    pub found: u8,
}

/// The byte-level comparison of a pattern's leading fixed-width run.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ByteComparison {
    /// Positions of the run that constrain a byte (wildcards excluded).
    pub fixed_bytes: u64,
    /// Fixed positions whose byte matched.
    pub matched_fixed_bytes: u64,
    /// The first [`BYTE_DIFFERENCE_LIMIT`] differing positions, in order.
    pub differences: Vec<ByteDifference>,
}

/// One attempt that matched a prefix of the pattern and then failed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PartialMatchRecord {
    /// Absolute file offset of the start boundary.
    pub file_offset: u64,
    /// Leading top-level terms fully matched.
    pub matched_atoms: u64,
    /// Top-level terms in the attempted alternative.
    pub total_atoms: u64,
    /// Bytes consumed before the failure.
    pub matched_bytes: u64,
    /// Canonical Bsed text of what failed: the term, a named pattern's
    /// failing inner term, or the `where` predicate.
    pub expected: String,
    /// True when every term matched and the `where` predicate rejected it.
    pub predicate_rejected: bool,
    /// Absolute file offset of `actual`.
    pub actual_offset: u64,
    /// Up to [`PARTIAL_ACTUAL_BYTES`] bytes at the failure position. Empty
    /// for a predicate rejection.
    pub actual: Vec<u8>,
    /// True when the region ended before [`PARTIAL_ACTUAL_BYTES`] bytes.
    pub at_region_end: bool,
    /// Present when the site matched most, but not all, of the pattern's
    /// leading fixed-width run; `expected` then spells that run.
    pub bytes: Option<ByteComparison>,
    /// The instruction decoded at the failure when the failed term is an
    /// assembly atom and the bytes there decode for its architecture.
    pub found_instruction: Option<FoundInstruction>,
}

/// One decoded instruction at a failed assembly atom.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FoundInstruction {
    /// The disassembler's spelling.
    pub text: String,
    /// Encoded length; `actual` starts with these bytes.
    pub length: u64,
}

/// The best byte comparison of a fixed-width run that stayed at or above
/// half of the run's fixed bytes differing, kept to tell "nothing close"
/// from "not analysed".
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NearestFixedRun {
    pub file_offset: u64,
    pub fixed_bytes: u64,
    pub matched_fixed_bytes: u64,
}

/// What a `match_none` analysis found.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct MatchNoneEvidence {
    pub region_start: u64,
    pub region_end: u64,
    /// Best attempts by matched atoms, then matched bytes, then start.
    /// Attempts that did not match even the first term are never listed.
    pub partials: Vec<PartialMatchRecord>,
    /// Canonical text of the first term of each alternative.
    pub first_terms: Vec<String>,
    /// Start boundaries the analysis examined, from the region start.
    pub scanned_boundaries: u64,
    /// Start boundaries in the region.
    pub total_boundaries: u64,
    /// Set when byte comparison ran but no site came within half of the
    /// fixed bytes.
    pub nearest_fixed_run: Option<NearestFixedRun>,
}
impl MatchNoneEvidence {
    /// True when the analysis covered every start boundary.
    #[must_use]
    pub const fn complete(&self) -> bool {
        self.scanned_boundaries >= self.total_boundaries
    }
}

/// The bounded candidate list of a cardinality failure.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CandidateEvidence {
    pub region_start: u64,
    pub region_end: u64,
    /// At most [`CARDINALITY_CANDIDATE_LIMIT`] candidates in ascending order.
    pub candidates: Vec<MatchRecord>,
    /// Every candidate the scan found.
    pub total: u64,
    /// The complete matched bytes of each retained candidate.
    pub bytes: Vec<Vec<u8>>,
}
impl CandidateEvidence {
    #[must_use]
    pub fn new(region_start: u64, region_end: u64, matches: &[MatchRecord], input: &[u8]) -> Self {
        let candidates = matches
            .iter()
            .take(CARDINALITY_CANDIDATE_LIMIT)
            .cloned()
            .collect::<Vec<_>>();
        let bytes = candidates
            .iter()
            .map(|candidate| {
                let start = usize::try_from(candidate.file_offset).unwrap_or(usize::MAX);
                let end = start.saturating_add(usize::try_from(candidate.length).unwrap_or(0));
                input
                    .get(start..end)
                    .map(<[u8]>::to_vec)
                    .unwrap_or_default()
            })
            .collect();
        Self {
            region_start,
            region_end,
            candidates,
            total: matches.len() as u64,
            bytes,
        }
    }
}

/// Canonical text of one cardinality: `1`, `1..3`, or `1..`.
#[must_use]
pub fn describe_cardinality(minimum: u128, maximum: Option<u128>) -> String {
    match maximum {
        Some(maximum) if maximum == minimum => minimum.to_string(),
        Some(maximum) => format!("{minimum}..{maximum}"),
        None => format!("{minimum}.."),
    }
}

/// Coordinates of one file offset in virtual and relative address space.
pub type CoordinateLookup<'a> = &'a dyn Fn(u64) -> (Option<u64>, Option<u64>);

fn no_coordinates(_: u64) -> (Option<u64>, Option<u64>) {
    (None, None)
}

/// Report region of `file_start..file_end` with mapped coordinates.
#[must_use]
pub fn region_report_value(
    file_start: u64,
    file_end: u64,
    lookup: CoordinateLookup<'_>,
) -> serde_json::Value {
    let (va, rva) = lookup(file_start);
    crate::model::report_region_value(file_start, file_end, va, rva)
}

/// One report `closest` entry.
#[must_use]
pub fn partial_report_value(
    partial: &PartialMatchRecord,
    lookup: CoordinateLookup<'_>,
) -> serde_json::Value {
    let mut value = serde_json::json!({
        "region": region_report_value(
            partial.file_offset,
            partial.file_offset.saturating_add(partial.matched_bytes),
            lookup,
        ),
        "matched_atoms": partial.matched_atoms,
        "total_atoms": partial.total_atoms,
        "matched_bytes": partial.matched_bytes,
        "expected": partial.expected,
    });
    if !partial.predicate_rejected {
        value["actual"] = crate::model::report_byte_summary(&partial.actual);
        if partial.at_region_end {
            value["at_region_end"] = serde_json::Value::Bool(true);
        }
    }
    if let Some(found) = &partial.found_instruction {
        value["found_instruction"] = serde_json::json!({
            "text": found.text,
            "length": found.length,
        });
    }
    if let Some(bytes) = &partial.bytes {
        value["fixed_bytes"] = serde_json::json!(bytes.fixed_bytes);
        value["matched_fixed_bytes"] = serde_json::json!(bytes.matched_fixed_bytes);
        value["differences"] = bytes
            .differences
            .iter()
            .map(|difference| {
                serde_json::json!({
                    "offset": difference.offset,
                    "expected": difference.expected,
                    "found": format!("{:02x}", difference.found),
                })
            })
            .collect();
    }
    value
}

/// One report `candidates` entry for a matched site.
#[must_use]
pub fn candidate_report_value(
    record: &MatchRecord,
    bytes: &[u8],
    region_start: u64,
    lookup: CoordinateLookup<'_>,
) -> serde_json::Value {
    let end = record.file_offset.saturating_add(record.length);
    let (va, _) = lookup(record.file_offset);
    let display = va.map_or_else(
        || format!("file {:#x}..{end:#x}", record.file_offset),
        |va| format!("file {:#x}..{end:#x}  va {va:#x}", record.file_offset),
    );
    let mut value = serde_json::json!({
        "kind": "region",
        "display": display,
        "region": region_report_value(record.file_offset, end, lookup),
        "bytes": crate::model::report_byte_preview(bytes, PARTIAL_ACTUAL_BYTES),
    });
    let captures = record
        .captures
        .iter()
        .filter(|(name, _)| !name.contains('.'))
        .map(|(name, _)| {
            (
                name.clone(),
                capture_report_value(name, &record.captures, region_start, lookup),
            )
        })
        .collect::<serde_json::Map<_, _>>();
    if !captures.is_empty() {
        value["captures"] = serde_json::Value::Object(captures);
    }
    value
}

fn capture_report_value(
    name: &str,
    all: &BTreeMap<String, crate::model::EngineCapture>,
    region_start: u64,
    lookup: CoordinateLookup<'_>,
) -> serde_json::Value {
    let capture = &all[name];
    let (va, rva) = lookup(capture.offset);
    let mut value = serde_json::json!({
        "bytes": crate::model::report_byte_preview(&capture.bytes, PARTIAL_ACTUAL_BYTES),
        "pos": format!("{:#x}", capture.offset.saturating_sub(region_start)),
        "file": format!("{:#x}", capture.offset),
    });
    if let Some(va) = va {
        value["va"] = serde_json::json!(format!("{va:#x}"));
    }
    if let Some(rva) = rva {
        value["rva"] = serde_json::json!(format!("{rva:#x}"));
    }
    if let Some(count) = capture.count {
        value["count"] = serde_json::json!(count);
    }
    if let Some(scalar) = capture.scalar {
        value["value_decimal"] = serde_json::json!(scalar.to_string());
    }
    if let Some(kind) = &capture.assembly_type {
        value["assembly_type"] = serde_json::json!(kind);
        if let Some(text) = capture
            .scalar
            .and_then(|scalar| crate::assembly::capture_spelling(kind, scalar))
        {
            value["text"] = serde_json::json!(text);
        }
    }
    let prefix = format!("{name}.");
    let fields = all
        .keys()
        .filter_map(|child| {
            let field = child.strip_prefix(&prefix)?;
            (!field.contains('.')).then(|| {
                (
                    field.to_owned(),
                    capture_report_value(child, all, region_start, lookup),
                )
            })
        })
        .collect::<serde_json::Map<_, _>>();
    if !fields.is_empty() {
        value["fields"] = serde_json::Value::Object(fields);
    }
    value
}

/// Plain-language notes about how complete a `match_none` analysis is: the
/// first-term miss when nothing came close, and a scanned-prefix note when
/// the allowance ended early.
#[must_use]
pub fn match_none_notes(evidence: &MatchNoneEvidence) -> Vec<String> {
    let mut notes = Vec::new();
    if evidence.partials.is_empty() && !evidence.first_terms.is_empty() {
        notes.push(format!(
            "no site matched the first term {}",
            evidence.first_terms.join(" or ")
        ));
        if let Some(nearest) = evidence.nearest_fixed_run {
            notes.push(format!(
                "byte comparison of the {}-byte fixed run found no site within half of it; the best, file {:#x}, matched {} of {}",
                nearest.fixed_bytes,
                nearest.file_offset,
                nearest.matched_fixed_bytes,
                nearest.fixed_bytes
            ));
        }
    }
    if !evidence.complete() {
        notes.push(format!(
            "closest matches cover only the first {} of {} start positions; the diagnostic work allowance ended",
            evidence.scanned_boundaries, evidence.total_boundaries
        ));
    }
    notes
}

/// Bsed's standalone `match_none` diagnostic.
#[must_use]
pub fn match_none_diagnostic(
    minimum: u128,
    maximum: Option<u128>,
    evidence: &MatchNoneEvidence,
) -> crate::model::Diagnostic {
    let mut diagnostic = crate::model::Diagnostic::error(
        crate::model::DiagnosticCode::MatchNone,
        format!(
            "pattern matched 0 times, expected {}",
            describe_cardinality(minimum, maximum)
        ),
    );
    diagnostic.subject = Some(region_subject(evidence.region_start, evidence.region_end));
    diagnostic.expected = Some(crate::model::report_cardinality_value(minimum, maximum));
    diagnostic.actual = Some(crate::model::report_int_value(0));
    diagnostic.closest = evidence
        .partials
        .iter()
        .map(|partial| partial_report_value(partial, &no_coordinates))
        .collect();
    let notes = match_none_notes(evidence);
    if !notes.is_empty() {
        diagnostic.detail = Some(notes.join("; "));
    }
    diagnostic
}

/// Bsed's standalone `cardinality_mismatch` diagnostic.
#[must_use]
pub fn cardinality_diagnostic(
    minimum: u128,
    maximum: Option<u128>,
    actual: u64,
    evidence: &CandidateEvidence,
) -> crate::model::Diagnostic {
    let mut diagnostic = crate::model::Diagnostic::error(
        crate::model::DiagnosticCode::CardinalityMismatch,
        format!(
            "pattern matched {actual} times, expected {}",
            describe_cardinality(minimum, maximum)
        ),
    );
    diagnostic.subject = Some(region_subject(evidence.region_start, evidence.region_end));
    diagnostic.expected = Some(crate::model::report_cardinality_value(minimum, maximum));
    diagnostic.actual = Some(crate::model::report_int_value(u128::from(actual)));
    diagnostic.candidates = evidence
        .candidates
        .iter()
        .zip(&evidence.bytes)
        .map(|(record, bytes)| {
            candidate_report_value(record, bytes, evidence.region_start, &no_coordinates)
        })
        .collect();
    if evidence.total > evidence.candidates.len() as u64 {
        diagnostic.detail = Some(format!(
            "showing the first {} of {} candidates",
            evidence.candidates.len(),
            evidence.total
        ));
    }
    diagnostic
}

fn region_subject(start: u64, end: u64) -> crate::model::DiagnosticSubject {
    crate::model::DiagnosticSubject {
        kind: "region".into(),
        display: format!(
            "file {start:#x}..{end:#x} ({} bytes)",
            end.saturating_sub(start)
        ),
        reference: None,
        target: None,
        region: Some(crate::model::report_region_value(start, end, None, None)),
        locator: None,
        integrity: None,
    }
}

/// Find the closest partial attempts of `rule` over `input[start..end]`.
///
/// Call this only after an ordinary scan produced zero candidates. It charges
/// its own fixed allowance and never fails: an exhausted allowance or a
/// failing expression ends or skips that part of the analysis.
#[allow(clippy::too_many_arguments)]
#[must_use]
pub fn diagnose_match_none(
    rule: &Rule,
    library: &PatternLibrary,
    input: &[u8],
    start: usize,
    end: usize,
    bindings: &BTreeMap<String, BindingValue>,
    limits: BsedLimits,
    expressions: &CompiledExpressionPlan,
) -> MatchNoneEvidence {
    diagnose_match_none_with_target(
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
        &Default::default(),
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn diagnose_match_none_with_target(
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
    layout: &crate::pattern_library::ScanLayout,
) -> MatchNoneEvidence {
    let mut evidence = MatchNoneEvidence {
        region_start: start as u64,
        region_end: end as u64,
        partials: Vec::new(),
        first_terms: rule
            .pattern
            .alternatives
            .iter()
            .filter_map(|sequence| sequence.first().map(format_term))
            .collect(),
        scanned_boundaries: 0,
        total_boundaries: (end.saturating_sub(start) as u64).saturating_add(1),
        nearest_fixed_run: None,
    };
    if start > end || end > input.len() {
        evidence.total_boundaries = 0;
        return evidence;
    }
    let terms = rule
        .pattern
        .alternatives
        .iter()
        .map(|sequence| sequence.len() as u64 + 1)
        .sum::<u64>();
    let mut limits = limits;
    /// Hard ceiling on diagnostic work so a failed match on a large binary
    /// never triggers an unbudgeted quadratic byte-comparison cliff.
    const DIAGNOSTIC_MAX_STEPS: u64 = 32_000_000;
    limits.matcher_steps = limits.matcher_steps.min(
        evidence
            .total_boundaries
            .saturating_mul(terms)
            .saturating_mul(DIAGNOSTIC_STEPS_PER_TERM)
            .clamp(DIAGNOSTIC_MINIMUM_STEPS, DIAGNOSTIC_MAX_STEPS),
    );
    let runs = rule
        .pattern
        .alternatives
        .iter()
        .map(|sequence| fixed_run(sequence))
        .collect::<Vec<_>>();
    let mut ranked = Vec::new();
    let mut runtime = Runtime {
        file: None,
        boundary_file: None,
        layout,
        library,
        expressions,
        input,
        region_start: start,
        region_end: end,
        limits,
        charge: super::BsedWorkCharge::default(),
        boundary_branches: 0,
        boundary_branch_limit: crate::pattern_library::DEFAULT_BOUNDARY_BRANCH_LIMIT
            .min(limits.matcher_steps),
        cumulative_backtrack: 0,
        cumulative_backtrack_limit: crate::pattern_library::DEFAULT_CUMULATIVE_BACKTRACK_LIMIT
            .min(limits.matcher_steps),
        repeat_depth: 0,
        active_range_depth: 0,
        in_assertion: 0,
        range_splits: 0,
        boundary_alt_overlaps: 0,
        scan_step_rem: 0,
        scan_split_rem: 0,
        monotonic_scan_bytes: 0,
        monotonic_scan_allowance: ((end.saturating_sub(start)) as u64)
            .max(65_536)
            .saturating_mul(4),
        run_cache: Default::default(),
        search_cache: Default::default(),
        follow_cache: Default::default(),
        target,
        schema,
    };
    let mut skipped_boundaries = 0_u64;
    for boundary in start..=end {
        if !layout.admits(boundary) {
            skipped_boundaries += 1;
            continue;
        }
        // Captures and items are charged per attempt; matcher steps are the
        // analysis' single shared allowance.
        runtime.charge.items = 0;
        runtime.charge.capture_bytes = 0;
        runtime.boundary_branches = 0;
        runtime.boundary_alt_overlaps = 0;
        match diagnose_boundary(
            rule,
            &runs,
            boundary,
            &mut runtime,
            bindings,
            &mut evidence.nearest_fixed_run,
        ) {
            Ok(Some(partial)) => retain_closest(&mut ranked, partial),
            Ok(None) => {}
            Err(super::BsedError::ResourceLimit {
                name: "matcher_steps",
                ..
            }) => break,
            Err(_) => {}
        }
        evidence.scanned_boundaries += 1;
    }
    evidence.total_boundaries = evidence.total_boundaries.saturating_sub(skipped_boundaries);
    evidence.partials = ranked.into_iter().map(|(_, partial)| partial).collect();
    evidence
}

/// How close one attempt came. Attempts that passed the whole fixed-width
/// run rank first, then byte-level near misses by fewest differing bytes,
/// then attempts that failed inside the run.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Closeness {
    PastFixedRun,
    ByteNearMiss { differing: u64 },
    InsideFixedRun,
}

fn retain_closest(
    partials: &mut Vec<(Closeness, PartialMatchRecord)>,
    partial: (Closeness, PartialMatchRecord),
) {
    partials.push(partial);
    partials.sort_by(|(left_class, left), (right_class, right)| {
        left_class.cmp(right_class).then_with(|| {
            let atoms = if matches!(left_class, Closeness::ByteNearMiss { .. }) {
                std::cmp::Ordering::Equal
            } else {
                right
                    .matched_atoms
                    .cmp(&left.matched_atoms)
                    .then_with(|| right.matched_bytes.cmp(&left.matched_bytes))
            };
            atoms.then_with(|| left.file_offset.cmp(&right.file_offset))
        })
    });
    partials.truncate(CLOSEST_PARTIAL_LIMIT);
}

/// One position of a leading fixed-width run.
#[derive(Clone, Debug)]
enum FixedPosition {
    Byte(ByteAtom),
    Class(ByteClass),
    Any,
}
impl FixedPosition {
    fn matches(&self, byte: u8) -> bool {
        match self {
            Self::Byte(atom) => atom.matches(byte),
            Self::Class(class) => class.matches(byte),
            Self::Any => true,
        }
    }

    fn spelling(&self) -> String {
        match self {
            Self::Byte(atom) if atom.mask == u8::MAX => format!("{:02X}", atom.value),
            Self::Byte(atom) => (0..8)
                .rev()
                .map(|shift| {
                    let bit = 1 << shift;
                    if atom.mask & bit == 0 {
                        '?'
                    } else if atom.value & bit == 0 {
                        '0'
                    } else {
                        '1'
                    }
                })
                .fold(String::from("0b"), |mut text, bit| {
                    if text.len() == 6 {
                        text.push('_');
                    }
                    text.push(bit);
                    text
                }),
            Self::Class(class) => format!(
                "[{}{}]",
                if class.complemented { "!" } else { "" },
                class
                    .ranges
                    .iter()
                    .map(|range| if range.start == range.end {
                        format!("{:02X}", range.start)
                    } else {
                        format!("{:02X}..{:02X}", range.start, range.end)
                    })
                    .collect::<Vec<_>>()
                    .join(" ")
            ),
            Self::Any => "??".into(),
        }
    }
}

/// The leading run of terms whose width and bytes do not depend on captures.
struct FixedRun {
    positions: Vec<FixedPosition>,
    /// Byte offset where each run term ends.
    term_ends: Vec<usize>,
    /// Canonical text of the run's terms.
    text: String,
    fixed_bytes: u64,
}

fn fixed_run(sequence: &[Term]) -> FixedRun {
    let mut positions = Vec::new();
    let mut term_ends = Vec::new();
    let mut texts = Vec::new();
    for term in sequence {
        let count = match term.repetition {
            Repetition::Once => 1,
            Repetition::Fixed(count) => count,
            _ => break,
        };
        let one = match &term.atom {
            Atom::Bytes(atoms) => atoms
                .iter()
                .map(|atom| {
                    if atom.mask == 0 {
                        FixedPosition::Any
                    } else {
                        FixedPosition::Byte(*atom)
                    }
                })
                .collect::<Vec<_>>(),
            Atom::Fragment(items) => items
                .iter()
                .map(|item| match item {
                    ByteMatcher::Atom(atom) if atom.mask == 0 => FixedPosition::Any,
                    ByteMatcher::Atom(atom) => FixedPosition::Byte(*atom),
                    ByteMatcher::Class(class) => FixedPosition::Class(class.clone()),
                })
                .collect(),
            Atom::Wildcard => vec![FixedPosition::Any],
            Atom::Class(class) => vec![FixedPosition::Class(class.clone())],
            Atom::Scalar(kind) => vec![FixedPosition::Any; kind.width()],
            Atom::EncodedString { value, encoding } => match encoding.encode(value) {
                Ok(bytes) => bytes
                    .into_iter()
                    .map(|value| {
                        FixedPosition::Byte(ByteAtom {
                            value,
                            mask: u8::MAX,
                        })
                    })
                    .collect(),
                Err(_) => break,
            },
            _ => break,
        };
        let width = usize::try_from(count)
            .ok()
            .and_then(|count| one.len().checked_mul(count));
        let Some(width) = width.filter(|width| positions.len() + width <= FIXED_RUN_BYTES) else {
            break;
        };
        for _ in 0..count {
            positions.extend(one.iter().cloned());
        }
        debug_assert_eq!(
            positions.len(),
            term_ends.last().copied().unwrap_or(0) + width
        );
        term_ends.push(positions.len());
        texts.push(format_term(term));
    }
    FixedRun {
        fixed_bytes: positions
            .iter()
            .filter(|position| !matches!(position, FixedPosition::Any))
            .count() as u64,
        positions,
        term_ends,
        text: texts.join(" "),
    }
}

/// Compare the fixed run at one boundary. `Ok(None)` when it matched completely
/// or does not fit; otherwise the comparison, near miss or not. Charges fixed-run
/// byte comparisons to `runtime.matcher_steps` so diagnosis cannot run unbounded.
fn compare_fixed_run(
    run: &FixedRun,
    boundary: usize,
    runtime: &mut Runtime<'_>,
) -> Result<Option<(u64, PartialMatchRecord)>, super::BsedError> {
    let width = run.positions.len();
    if run.fixed_bytes == 0 || boundary + width > runtime.region_end {
        return Ok(None);
    }
    runtime.add("matcher_steps", (width as u64).div_ceil(8).max(1))?;
    let window = &runtime.input[boundary..boundary + width];
    let mut differing = 0_u64;
    let mut differences = Vec::new();
    let mut first = None;
    for (offset, (position, byte)) in run.positions.iter().zip(window).enumerate() {
        if position.matches(*byte) {
            continue;
        }
        differing += 1;
        first.get_or_insert(offset);
        if differences.len() < BYTE_DIFFERENCE_LIMIT {
            differences.push(ByteDifference {
                offset: offset as u64,
                expected: position.spelling(),
                found: *byte,
            });
        }
    }
    let Some(first) = first else {
        return Ok(None);
    };
    let shown = width.min(PARTIAL_ACTUAL_BYTES);
    Ok(Some((
        differing,
        PartialMatchRecord {
            file_offset: boundary as u64,
            matched_atoms: run.term_ends.iter().filter(|end| **end <= first).count() as u64,
            total_atoms: 0,
            matched_bytes: first as u64,
            expected: run.text.clone(),
            predicate_rejected: false,
            actual_offset: boundary as u64,
            actual: window[..shown].to_vec(),
            at_region_end: false,
            bytes: Some(ByteComparison {
                fixed_bytes: run.fixed_bytes,
                matched_fixed_bytes: run.fixed_bytes - differing,
                differences,
            }),
            found_instruction: None,
        },
    )))
}

/// Walk every alternative from one start boundary, keeping the furthest
/// failure. Returns `None` when no alternative matched its first term.
fn diagnose_boundary(
    rule: &Rule,
    runs: &[FixedRun],
    boundary: usize,
    runtime: &mut Runtime<'_>,
    bindings: &BTreeMap<String, BindingValue>,
    nearest: &mut Option<NearestFixedRun>,
) -> Result<Option<(Closeness, PartialMatchRecord)>, super::BsedError> {
    let mut best: Option<(Closeness, PartialMatchRecord)> = None;
    let mut complete = Vec::new();
    let mut consider = |candidate: (Closeness, PartialMatchRecord)| {
        let better = best.as_ref().is_none_or(|(class, current)| {
            (candidate.0 < *class) || (candidate.0 == *class && closer(&candidate.1, current))
        });
        if better {
            best = Some(candidate);
        }
    };
    for (arm, sequence) in rule.pattern.alternatives.iter().enumerate() {
        let run = &runs[arm];
        let inside_run = match compare_fixed_run(run, boundary, runtime)? {
            // Fewer than half of the fixed bytes differ: name those bytes.
            Some((differing, mut partial)) if differing * 2 < run.fixed_bytes => {
                partial.total_atoms = sequence.len() as u64;
                consider((Closeness::ByteNearMiss { differing }, partial));
                continue;
            }
            Some((differing, _)) => {
                let matched = run.fixed_bytes - differing;
                if nearest.is_none_or(|best| matched > best.matched_fixed_bytes) {
                    *nearest = Some(NearestFixedRun {
                        file_offset: boundary as u64,
                        fixed_bytes: run.fixed_bytes,
                        matched_fixed_bytes: matched,
                    });
                }
                true
            }
            // A run that does not fit before the region end cannot pass.
            None => run.fixed_bytes > 0 && boundary + run.positions.len() > runtime.region_end,
        };
        let mut initial = State::at(boundary);
        initial.alternation_priority.push(arm as u64, None)?;
        match walk_sequence(sequence, initial, runtime, bindings, None)? {
            Walk::Complete(states) => complete.extend(states),
            Walk::Failed {
                index,
                furthest,
                term,
            } => {
                if index == 0 {
                    continue;
                }
                let (expected, cursor, failed) =
                    describe_failure(term, &furthest, runtime, bindings)?;
                let mut partial =
                    failure_record(boundary, index, sequence.len(), expected, cursor, runtime);
                partial.found_instruction = failed;
                consider((
                    if inside_run {
                        Closeness::InsideFixedRun
                    } else {
                        Closeness::PastFixedRun
                    },
                    partial,
                ));
            }
        }
    }
    let Some(selected) = complete
        .into_iter()
        .max_by(|left, right| compare_states(left, right, boundary))
    else {
        return Ok(best);
    };
    let Some(predicate) = &rule.predicate else {
        return Ok(best);
    };
    if crate::expression_parser::evaluate_where(
        predicate,
        &selected.captures,
        bindings,
        runtime.layout.region_start(runtime.region_start),
        runtime.target,
        runtime.schema,
        runtime.expressions,
        "where expression is not Bool",
    )? {
        return Ok(best);
    }
    let total = rule
        .pattern
        .alternatives
        .get(
            selected
                .alternation_priority
                .as_slice()
                .first()
                .copied()
                .unwrap_or_default() as usize,
        )
        .map_or(0, Vec::len) as u64;
    Ok(Some((
        Closeness::PastFixedRun,
        PartialMatchRecord {
            file_offset: boundary as u64,
            matched_atoms: total,
            total_atoms: total,
            matched_bytes: (selected.cursor - boundary) as u64,
            expected: format!("where {}", predicate.trim()),
            predicate_rejected: true,
            actual_offset: boundary as u64,
            actual: Vec::new(),
            at_region_end: false,
            bytes: None,
            found_instruction: None,
        },
    )))
}

fn closer(left: &PartialMatchRecord, right: &PartialMatchRecord) -> bool {
    (left.matched_atoms, left.matched_bytes) > (right.matched_atoms, right.matched_bytes)
}

fn failure_record(
    boundary: usize,
    index: usize,
    total: usize,
    expected: String,
    cursor: usize,
    runtime: &Runtime<'_>,
) -> PartialMatchRecord {
    let cursor = cursor.min(runtime.region_end);
    let available = runtime.region_end - cursor;
    let shown = available.min(PARTIAL_ACTUAL_BYTES);
    PartialMatchRecord {
        file_offset: boundary as u64,
        matched_atoms: index as u64,
        total_atoms: total as u64,
        matched_bytes: (cursor - boundary) as u64,
        expected,
        predicate_rejected: false,
        actual_offset: cursor as u64,
        actual: runtime.input[cursor..cursor + shown].to_vec(),
        at_region_end: available < PARTIAL_ACTUAL_BYTES,
        bytes: None,
        found_instruction: None,
    }
}

enum Walk<'r> {
    Complete(Vec<State>),
    Failed {
        index: usize,
        furthest: State,
        term: &'r Term,
    },
}

/// Match `sequence` one term at a time over a bounded derivation set.
fn walk_sequence<'r>(
    sequence: &'r [Term],
    initial: State,
    runtime: &mut Runtime<'_>,
    bindings: &BTreeMap<String, BindingValue>,
    prefix: Option<&str>,
) -> Result<Walk<'r>, super::BsedError> {
    let boundary = initial.cursor;
    let mut states = vec![initial];
    for (index, term) in sequence.iter().enumerate() {
        let mut next = Vec::new();
        for state in &states {
            let mut stack = crate::pattern_library::NameStack::default();
            next.extend(
                match_term(term, state.clone(), runtime, bindings, prefix, &mut stack)?
                    .snapshot_states(),
            );
        }
        if next.is_empty() {
            let furthest = states
                .into_iter()
                .max_by_key(|state| state.cursor)
                .unwrap_or_else(|| State::at(boundary));
            return Ok(Walk::Failed {
                index,
                furthest,
                term,
            });
        }
        // The step allowance bounds the derivation set; no width cut-off.
        states = next;
    }
    Ok(Walk::Complete(states))
}

/// Describe a failed term. For a once-only named pattern reference, walk its
/// body to name the failing inner term and the position it reached.
fn describe_failure(
    term: &Term,
    state: &State,
    runtime: &mut Runtime<'_>,
    bindings: &BTreeMap<String, BindingValue>,
) -> Result<(String, usize, Option<FoundInstruction>), super::BsedError> {
    let text = format_term(term);
    let (Atom::Named(reference), Repetition::Once) = (&term.atom, &term.repetition) else {
        let found = found_instruction(term, state.cursor, runtime);
        return Ok((text, state.cursor, found));
    };
    let library = runtime.library;
    let Some(entry) = library.entry(&reference.name) else {
        return Ok((text, state.cursor, None));
    };
    let Ok((local, _)) = named_pattern_bindings(reference, entry, state, runtime, bindings) else {
        return Ok((text, state.cursor, None));
    };
    let target = runtime.target.take();
    let schema = runtime.schema.take();
    let mut furthest: Option<(String, usize, Option<FoundInstruction>)> = None;
    let mut walked = Ok(());
    for sequence in &entry.rule.pattern.alternatives {
        match walk_sequence(
            sequence,
            state.clone(),
            runtime,
            &local,
            term.capture.as_deref(),
        ) {
            Ok(Walk::Failed {
                furthest: reached,
                term: inner,
                ..
            }) => {
                if furthest
                    .as_ref()
                    .is_none_or(|(_, cursor, _)| reached.cursor > *cursor)
                {
                    let found = found_instruction(inner, reached.cursor, runtime);
                    furthest = Some((format_term(inner), reached.cursor, found));
                }
            }
            Ok(Walk::Complete(_)) => {}
            Err(error) => {
                walked = Err(error);
                break;
            }
        }
    }
    runtime.target = target;
    runtime.schema = schema;
    walked?;
    Ok(furthest.map_or_else(
        || {
            let reason = entry.rule.predicate.as_deref().map_or_else(
                || text.clone(),
                |predicate| format!("{text} (where {})", predicate.trim()),
            );
            (reason, state.cursor, None)
        },
        |(inner, cursor, found)| (format!("{inner} in {text}"), cursor, found),
    ))
}

/// Decode the instruction at a failed assembly atom.
fn found_instruction(
    term: &Term,
    cursor: usize,
    runtime: &Runtime<'_>,
) -> Option<FoundInstruction> {
    let Atom::Assembly { architecture, .. } = &term.atom else {
        return None;
    };
    let arch = crate::assembly::Architecture::parse(architecture).ok()?;
    let bytes = runtime.input.get(cursor..runtime.region_end)?;
    let described = crate::assembly::active_backend()?.describe_instruction(arch.key(), bytes)?;
    Some(FoundInstruction {
        text: described.text,
        length: described.len as u64,
    })
}

/// The instruction-start alignment of the first assembly atom's architecture
/// in `rule`, which is also the shortest instruction; `None` when the rule
/// has no assembly atom.
#[must_use]
pub fn rule_instruction_alignment(rule: &Rule) -> Option<usize> {
    fn visit(pattern: &crate::syntax::Pattern) -> Option<usize> {
        pattern
            .alternatives
            .iter()
            .flatten()
            .find_map(|term| match &term.atom {
                Atom::Assembly { architecture, .. } => {
                    crate::assembly::Architecture::parse(architecture)
                        .ok()
                        .map(|architecture| architecture.alignment())
                }
                Atom::Group(pattern) | Atom::Assertion { pattern, .. } => visit(pattern),
                _ => None,
            })
    }
    visit(&rule.pattern)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BsedError, Cardinality, match_rule, syntax::parse_rule};

    fn exactly_one() -> Cardinality {
        Cardinality::new(1, Some(1)).unwrap()
    }

    fn match_none(rule: &str, library: &PatternLibrary, input: &[u8]) -> MatchNoneEvidence {
        let rule = parse_rule(rule).unwrap();
        match match_rule(
            &rule,
            library,
            input,
            0,
            input.len(),
            exactly_one(),
            &BTreeMap::new(),
            BsedLimits::default(),
        ) {
            Err(BsedError::MatchNone { evidence, .. }) => *evidence,
            other => panic!("expected match_none, got {other:?}"),
        }
    }

    const AUTHORIZE: &[u8] = &[0x85, 0xc0, 0x75, 0x05, 0x48, 0x83, 0xc4, 0x08, 0xc3];

    #[test]
    fn two_of_three_terms_reports_the_failing_term_and_bytes_found() {
        // The group ends the fixed-width run, so the story is term-level.
        let evidence = match_none(
            "<85 C0> <75 05> (<90 90>) => <CC>",
            &PatternLibrary::new(),
            AUTHORIZE,
        );
        assert!(evidence.complete());
        let [closest] = evidence.partials.as_slice() else {
            panic!("{evidence:?}");
        };
        assert_eq!(
            (
                closest.file_offset,
                closest.matched_atoms,
                closest.total_atoms,
                closest.matched_bytes
            ),
            (0, 2, 3, 4)
        );
        assert_eq!(closest.expected, "(<90 90>)");
        assert_eq!(closest.actual, [0x48, 0x83, 0xc4, 0x08, 0xc3]);
        assert_eq!(closest.actual_offset, 4);
        assert!(closest.at_region_end);
        assert!(closest.bytes.is_none());
        let diagnostic = BsedError::MatchNone {
            minimum: 1,
            maximum: Some(1),
            evidence: Box::new(evidence),
        }
        .diagnostic();
        assert_eq!(diagnostic.summary, "pattern matched 0 times, expected 1");
        assert_eq!(diagnostic.closest[0]["expected"], "(<90 90>)");
        assert_eq!(diagnostic.closest[0]["actual"]["hex"], "4883c408c3");
        assert_eq!(diagnostic.closest[0]["at_region_end"], true);
        assert_eq!(
            diagnostic.expected.unwrap()["fields"]["minimum"]["decimal"],
            "1"
        );
        assert_eq!(diagnostic.actual.unwrap()["decimal"], "0");
        assert_eq!(diagnostic.subject.unwrap().kind, "region");
    }

    #[test]
    fn one_changed_byte_in_a_literal_signature_is_named() {
        let evidence = match_none(
            "<85 C0 75 05 48 83 C4 10 C3> => <CC>",
            &PatternLibrary::new(),
            AUTHORIZE,
        );
        let [closest] = evidence.partials.as_slice() else {
            panic!("{evidence:?}");
        };
        let bytes = closest.bytes.as_ref().unwrap();
        assert_eq!((bytes.fixed_bytes, bytes.matched_fixed_bytes), (9, 8));
        assert_eq!(
            bytes.differences,
            [ByteDifference {
                offset: 7,
                expected: "10".into(),
                found: 0x08,
            }]
        );
        assert_eq!((closest.file_offset, closest.matched_bytes), (0, 7));
        let value = partial_report_value(closest, &no_coordinates);
        assert_eq!(value["fixed_bytes"], 9);
        assert_eq!(value["matched_fixed_bytes"], 8);
        assert_eq!(value["differences"][0]["offset"], 7);
        assert_eq!(value["differences"][0]["expected"], "10");
        assert_eq!(value["differences"][0]["found"], "08");
    }

    #[test]
    fn a_leading_run_of_fixed_terms_is_compared_bytewise_and_wildcards_never_count() {
        let evidence = match_none(
            "<85 C0> <75 05> <90 90> => <CC>",
            &PatternLibrary::new(),
            AUTHORIZE,
        );
        let closest = &evidence.partials[0];
        let bytes = closest.bytes.as_ref().unwrap();
        assert_eq!((bytes.fixed_bytes, bytes.matched_fixed_bytes), (6, 4));
        assert_eq!(
            bytes
                .differences
                .iter()
                .map(|difference| (difference.offset, difference.found))
                .collect::<Vec<_>>(),
            [(4, 0x48), (5, 0x83)]
        );
        assert_eq!(closest.matched_atoms, 2);
        assert_eq!(closest.expected, "<85 C0> <75 05> <90 90>");

        let evidence = match_none(
            "<85 C0 ?? ?? 48 83 C4 10 C3> => <CC>",
            &PatternLibrary::new(),
            AUTHORIZE,
        );
        let bytes = evidence.partials[0].bytes.as_ref().unwrap();
        assert_eq!((bytes.fixed_bytes, bytes.matched_fixed_bytes), (7, 6));
    }

    #[test]
    fn sites_differing_in_half_the_fixed_bytes_are_not_close() {
        let evidence = match_none(
            "<00 00 00 00 00 83 C4 08 C3> => <CC>",
            &PatternLibrary::new(),
            AUTHORIZE,
        );
        assert!(evidence.partials.is_empty(), "{evidence:?}");
    }

    #[test]
    fn listed_byte_differences_are_bounded_and_counted() {
        let input = [0_u8; 24];
        let pattern = format!("<{}{}> => <CC>", "00 ".repeat(11), ["01"; 9].join(" "));
        let evidence = match_none(&pattern, &PatternLibrary::new(), &input);
        let closest = &evidence.partials[0];
        let bytes = closest.bytes.as_ref().unwrap();
        assert_eq!((bytes.fixed_bytes, bytes.matched_fixed_bytes), (20, 11));
        assert_eq!(bytes.differences.len(), BYTE_DIFFERENCE_LIMIT);
        assert_eq!(closest.file_offset, 0);
    }

    #[test]
    fn sites_that_miss_the_first_term_are_not_close() {
        let evidence = match_none("<90 90> <C3> => <CC>", &PatternLibrary::new(), AUTHORIZE);
        assert!(evidence.partials.is_empty());
        assert_eq!(evidence.first_terms, ["<90 90>"]);
        let notes = match_none_notes(&evidence);
        assert_eq!(notes[0], "no site matched the first term <90 90>");
        assert!(notes[1].contains("matched 1 of 3"), "{notes:?}");
    }

    #[test]
    fn a_where_predicate_rejecting_a_complete_match_is_the_closest_partial() {
        let evidence = match_none(
            "<85 C0> <75> offset=u8 where { offset.value == 7 } => <CC>",
            &PatternLibrary::new(),
            AUTHORIZE,
        );
        let closest = &evidence.partials[0];
        assert!(closest.predicate_rejected);
        assert_eq!((closest.matched_atoms, closest.total_atoms), (3, 3));
        assert_eq!(closest.matched_bytes, 4);
        assert!(
            closest.expected.starts_with("where"),
            "{}",
            closest.expected
        );
        assert!(closest.expected.contains("offset.value == 7"));
        assert!(closest.actual.is_empty());
    }

    #[test]
    fn actual_bytes_stop_at_the_region_end_with_a_marker() {
        let mut input = vec![0x55, 0x48];
        input.extend(std::iter::repeat_n(0x11, 40));
        let evidence = match_none("<55 48> <89 E5> => <CC>", &PatternLibrary::new(), &input);
        let closest = &evidence.partials[0];
        assert_eq!(closest.actual.len(), PARTIAL_ACTUAL_BYTES);
        assert!(!closest.at_region_end);
        let rule = parse_rule("<55 48> <89 E5> => <CC>").unwrap();
        let Err(BsedError::MatchNone { evidence, .. }) = match_rule(
            &rule,
            &PatternLibrary::new(),
            &input,
            0,
            5,
            exactly_one(),
            &BTreeMap::new(),
            BsedLimits::default(),
        ) else {
            panic!("expected match_none");
        };
        let closest = &evidence.partials[0];
        assert_eq!(closest.actual, [0x11, 0x11, 0x11]);
        assert!(closest.at_region_end);
    }

    #[test]
    fn a_named_pattern_reports_its_failing_inner_term() {
        let mut library = PatternLibrary::new();
        library.define("epilogue", "<48 83 C4 08> <90>").unwrap();
        let evidence = match_none("<85 C0 75 05> epilogue => <CC>", &library, AUTHORIZE);
        let closest = &evidence.partials[0];
        assert_eq!((closest.matched_atoms, closest.total_atoms), (1, 2));
        assert_eq!(closest.matched_bytes, 8);
        assert_eq!(closest.expected, "<90> in epilogue");
        assert_eq!(closest.actual, [0xc3]);
    }

    #[test]
    fn a_repeated_term_is_one_term_and_reports_where_it_started() {
        let evidence = match_none(
            "<85 C0> ??#2 <90>#2 => <CC>",
            &PatternLibrary::new(),
            AUTHORIZE,
        );
        let closest = &evidence.partials[0];
        assert_eq!((closest.matched_atoms, closest.matched_bytes), (2, 4));
        assert_eq!(closest.expected, "<90>#2");
        assert_eq!(closest.actual[0], 0x48);
    }

    #[test]
    fn closest_partials_are_bounded_and_ordered() {
        let input = [0xaa, 0x01, 0xaa, 0x02, 0xaa, 0xbb, 0x03, 0xaa, 0x04];
        let evidence = match_none("<AA> <BB> <CC> => <CC>", &PatternLibrary::new(), &input);
        let starts = evidence
            .partials
            .iter()
            .map(|partial| (partial.matched_atoms, partial.file_offset))
            .collect::<Vec<_>>();
        assert_eq!(starts, [(2, 4), (1, 0), (1, 2)]);
    }

    #[test]
    fn nothing_close_says_how_close_the_best_site_came() {
        let evidence = match_none(
            "<00 00 00 00 00 83 C4 08 C3> => <CC>",
            &PatternLibrary::new(),
            AUTHORIZE,
        );
        let nearest = evidence.nearest_fixed_run.unwrap();
        assert_eq!((nearest.fixed_bytes, nearest.matched_fixed_bytes), (9, 4));
        assert!(
            match_none_notes(&evidence)
                .iter()
                .any(|note| note.contains("9-byte fixed run") && note.contains("matched 4 of 9"))
        );
    }

    #[test]
    fn the_allowance_grows_with_the_region() {
        // Far more work than the old fixed allowance covered, all of it
        // proportional to the region and the pattern.
        let input = vec![0xaa; 1 << 16];
        let rule = parse_rule("<AA>#1..8 <BB> => <CC>").unwrap();
        let evidence = diagnose_match_none(
            &rule,
            &PatternLibrary::new(),
            &input,
            0,
            input.len(),
            &BTreeMap::new(),
            BsedLimits::default(),
            &CompiledExpressionPlan::compile(&rule, &PatternLibrary::new()).unwrap(),
        );
        assert!(evidence.complete(), "{evidence:?}");
        assert_eq!(evidence.partials.len(), CLOSEST_PARTIAL_LIMIT);
    }

    #[test]
    fn an_exhausted_allowance_reports_the_scanned_prefix() {
        let input = vec![0xaa; 64];
        let rule = parse_rule("<AA>#1..8 <BB> => <CC>").unwrap();
        let limits = BsedLimits {
            matcher_steps: 40,
            ..BsedLimits::default()
        };
        let evidence = diagnose_match_none(
            &rule,
            &PatternLibrary::new(),
            &input,
            0,
            input.len(),
            &BTreeMap::new(),
            limits,
            &CompiledExpressionPlan::compile(&rule, &PatternLibrary::new()).unwrap(),
        );
        assert!(!evidence.complete());
        assert!(evidence.scanned_boundaries < evidence.total_boundaries);
        assert!(
            match_none_notes(&evidence)
                .iter()
                .any(|note| note.contains("cover only the first"))
        );
    }

    #[test]
    fn cardinality_failures_carry_bounded_candidates_with_captures() {
        let input = [0xe8, 0x01, 0x90, 0xe8, 0x02, 0x90, 0xe8, 0x03];
        let rule = parse_rule("<E8> value=u8 => <E8> value").unwrap();
        let error = match_rule(
            &rule,
            &PatternLibrary::new(),
            &input,
            0,
            input.len(),
            exactly_one(),
            &BTreeMap::new(),
            BsedLimits::default(),
        )
        .unwrap_err();
        let BsedError::CardinalityMismatch {
            actual, evidence, ..
        } = &error
        else {
            panic!("{error:?}");
        };
        assert_eq!(*actual, 3);
        assert_eq!(evidence.total, 3);
        assert_eq!(
            evidence
                .candidates
                .iter()
                .map(|candidate| candidate.file_offset)
                .collect::<Vec<_>>(),
            [0, 3, 6]
        );
        let diagnostic = error.diagnostic();
        assert_eq!(diagnostic.summary, "pattern matched 3 times, expected 1");
        assert_eq!(diagnostic.candidates.len(), 3);
        assert_eq!(diagnostic.candidates[1]["bytes"]["hex"], "e802");
        assert_eq!(
            diagnostic.candidates[1]["captures"]["value"]["value_decimal"],
            "2"
        );
        assert_eq!(diagnostic.actual.unwrap()["decimal"], "3");

        let many = vec![0x90; 40];
        let rule = parse_rule("<90> => <90>").unwrap();
        let Err(BsedError::CardinalityMismatch { evidence, .. }) = match_rule(
            &rule,
            &PatternLibrary::new(),
            &many,
            0,
            many.len(),
            exactly_one(),
            &BTreeMap::new(),
            BsedLimits::default(),
        ) else {
            panic!("expected cardinality_mismatch");
        };
        assert_eq!(evidence.candidates.len(), CARDINALITY_CANDIDATE_LIMIT);
        assert_eq!(evidence.total, 40);
    }
}
