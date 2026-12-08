//! Start filter: the bytes a rule's match can begin with, built once per
//! scan so the boundary loop skips offsets the matcher would reject.

use std::collections::BTreeSet;

use memchr::memmem::Finder;

use crate::PatternLibrary;
use crate::syntax::{Atom, ByteMatcher, Pattern, Repetition, Term};

/// A 256-bit byte set: bit `b` of word `b / 64`.
type ByteSet = [u64; 4];

const ALL: ByteSet = [u64::MAX; 4];

fn contains(set: &ByteSet, byte: u8) -> bool {
    set[usize::from(byte) / 64] >> (byte % 64) & 1 == 1
}

fn set_of(predicate: impl Fn(u8) -> bool) -> ByteSet {
    let mut set = [0; 4];
    for byte in 0..=u8::MAX {
        if predicate(byte) {
            set[usize::from(byte) / 64] |= 1 << (byte % 64);
        }
    }
    set
}

fn union(left: ByteSet, right: ByteSet) -> ByteSet {
    [
        left[0] | right[0],
        left[1] | right[1],
        left[2] | right[2],
        left[3] | right[3],
    ]
}

#[cfg(feature = "test-instrumentation")]
thread_local! {
    static DISABLED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Turn the start filter and the atom prefilter off on this thread, for
/// before/after measurement in one run.
#[cfg(all(
    any(test, feature = "isa-test-support"),
    feature = "test-instrumentation"
))]
pub(crate) fn set_disabled(disabled: bool) {
    DISABLED.with(|cell| cell.set(disabled));
}

/// Whether the filters are off on this thread.
pub(crate) fn disabled() -> bool {
    #[cfg(feature = "test-instrumentation")]
    {
        DISABLED.with(std::cell::Cell::get)
    }
    #[cfg(not(feature = "test-instrumentation"))]
    {
        false
    }
}

#[derive(Clone, Debug)]
pub(crate) struct StartFilter {
    /// `None`: a match may start anywhere, including at the region end.
    bytes: Option<ByteSet>,
    /// A fixed literal every match starts with.
    literal: Option<Finder<'static>>,
}

impl StartFilter {
    /// The filter for `pattern`: never rejects a boundary a match starts at.
    pub(crate) fn of(pattern: &Pattern, library: &PatternLibrary) -> Self {
        if disabled() {
            return Self {
                bytes: None,
                literal: None,
            };
        }
        let literal = match pattern.alternatives.as_slice() {
            [sequence] => first_consuming_term(sequence).and_then(|term| {
                let repeats_at_least_once = match &term.repetition {
                    Repetition::Once => true,
                    Repetition::Fixed(n) => *n >= 1,
                    Repetition::Range { minimum, .. } => *minimum >= 1,
                    Repetition::Expression(_) | Repetition::CaptureValue(_) => false,
                };
                if !repeats_at_least_once {
                    return None;
                }
                match &term.atom {
                    Atom::Bytes(atoms)
                        if !atoms.is_empty() && atoms.iter().all(|atom| atom.mask == 0xff) =>
                    {
                        let bytes: Vec<_> = atoms.iter().map(|atom| atom.value).collect();
                        Some(Finder::new(&bytes).into_owned())
                    }
                    Atom::EncodedString { value, encoding } => {
                        let bytes = encoding.encode(value).ok()?;
                        (!bytes.is_empty()).then(|| Finder::new(&bytes).into_owned())
                    }
                    _ => None,
                }
            }),
            _ => None,
        };
        Self {
            bytes: pattern_start(pattern, library, &mut BTreeSet::new()),
            literal,
        }
    }

    /// Search whole literals in the block, keeping possible partial starts at
    /// the right edge for the matcher to check against subsequent blocks.
    pub(crate) fn first_in_block(&self, bytes: &[u8]) -> Option<usize> {
        if let Some(literal) = &self.literal {
            let needle = literal.needle();
            if let Some(hit) = literal.find(bytes) {
                return Some(hit);
            }
            let tail = bytes.len().saturating_sub(needle.len() - 1);
            return memchr::memchr(needle[0], &bytes[tail..]).map(|i| tail + i);
        }
        self.bytes
            .map_or(Some(0), |set| bytes.iter().position(|&b| contains(&set, b)))
    }

    pub(crate) fn accepts_eof(&self) -> bool {
        self.bytes.is_none()
    }

    /// The first boundary in `boundary..=end` the filter admits, or `end + 1`.
    pub(crate) fn next(&self, input: &[u8], boundary: usize, end: usize) -> usize {
        if let Some(literal) = &self.literal {
            return literal
                .find(&input[boundary.min(end)..end])
                .map_or(end + 1, |offset| boundary + offset);
        }
        match &self.bytes {
            None => boundary,
            Some(set) => input[boundary.min(end)..end]
                .iter()
                .position(|byte| contains(set, *byte))
                .map_or(end + 1, |offset| boundary + offset),
        }
    }
}

fn first_consuming_term(sequence: &[Term]) -> Option<&Term> {
    sequence.iter().find(|term| {
        !matches!(
            term.atom,
            Atom::AnchorStart | Atom::Align(_) | Atom::Assertion { .. }
        )
    })
}

fn pattern_start(
    pattern: &Pattern,
    library: &PatternLibrary,
    active: &mut BTreeSet<String>,
) -> Option<ByteSet> {
    let mut set = [0; 4];
    for sequence in &pattern.alternatives {
        set = union(
            set,
            term_start(first_consuming_term(sequence)?, library, active)?,
        );
    }
    Some(set)
}

fn term_start(
    term: &Term,
    library: &PatternLibrary,
    active: &mut BTreeSet<String>,
) -> Option<ByteSet> {
    let consumes = match &term.repetition {
        Repetition::Once => true,
        Repetition::Fixed(count) => *count > 0,
        Repetition::Range { minimum, .. } => *minimum > 0,
        Repetition::Expression(_) | Repetition::CaptureValue(_) => false,
    };
    if !consumes {
        return None;
    }
    match &term.atom {
        Atom::Bytes(atoms) => atoms
            .first()
            .map(|first| set_of(|byte| first.matches(byte))),
        Atom::Fragment(items) => items.first().map(|first| match first {
            ByteMatcher::Atom(atom) => set_of(|byte| atom.matches(byte)),
            ByteMatcher::Class(class) => set_of(|byte| class.matches(byte)),
        }),
        Atom::Class(class) => Some(set_of(|byte| class.matches(byte))),
        Atom::Wildcard | Atom::Scalar(_) | Atom::Computed { .. } => Some(ALL),
        Atom::EncodedString { value, encoding } => {
            let first = *encoding.encode(value).ok()?.first()?;
            Some(set_of(|byte| byte == first))
        }
        Atom::Assembly {
            program: Some(program),
            ..
        } => Some(program.first_bytes()),
        Atom::Group(pattern) => pattern_start(pattern, library, active),
        Atom::Named(reference) => {
            if !active.insert(reference.name.clone()) {
                return None;
            }
            let set = library
                .entry(&reference.name)
                .and_then(|entry| pattern_start(&entry.rule.pattern, library, active));
            active.remove(&reference.name);
            set
        }
        Atom::Assembly { program: None, .. }
        | Atom::AnchorStart
        | Atom::AnchorEnd
        | Atom::Align(_)
        | Atom::Assertion { .. } => None,
    }
}

/// Cap proportional pattern weight so nested range repetitions cannot disarm
/// default ReDoS step limits by saturating `matcher_steps` to `u64::MAX`.
const MAX_PATTERN_WEIGHT: u64 = 1_048_576;

/// The pattern's size for the proportional matcher-step budget: one per
/// term, times how many times a repetition may try it.
pub(crate) fn pattern_weight(pattern: &Pattern, library: &PatternLibrary, region: usize) -> u64 {
    weight(pattern, library, region as u64, &mut BTreeSet::new()).min(MAX_PATTERN_WEIGHT)
}

fn weight(
    pattern: &Pattern,
    library: &PatternLibrary,
    region: u64,
    active: &mut BTreeSet<String>,
) -> u64 {
    pattern
        .alternatives
        .iter()
        .flatten()
        .map(|term| {
            let atom = match &term.atom {
                Atom::Group(nested)
                | Atom::Assertion {
                    pattern: nested, ..
                } => weight(nested, library, region, active),
                Atom::Named(reference) if active.insert(reference.name.clone()) => {
                    let named = library.entry(&reference.name).map_or(1, |entry| {
                        weight(&entry.rule.pattern, library, region, active)
                    });
                    active.remove(&reference.name);
                    named
                }
                _ => 1,
            };
            // `match_term` steps linearly across counts `0..=max`.
            let tries = match &term.repetition {
                Repetition::Once => 1,
                Repetition::Fixed(count) => (*count).max(1),
                Repetition::Range { maximum, .. } => (*maximum).min(region).saturating_add(1),
                Repetition::Expression(_) | Repetition::CaptureValue(_) => region.saturating_add(1),
            };
            atom.max(1).saturating_mul(tries).min(MAX_PATTERN_WEIGHT)
        })
        .fold(0_u64, u64::saturating_add)
        .clamp(1, MAX_PATTERN_WEIGHT)
}

#[cfg(all(test, feature = "test-instrumentation"))]
mod tests {
    use super::*;
    use crate::syntax::parse_rule;
    use crate::{BindingValue, BsedLimits, Cardinality, match_rule};
    use std::collections::BTreeMap;

    /// Deterministic noise with the instructions the rules look for.
    fn buffer() -> Vec<u8> {
        let mut state = 0x2545_f491_4f6c_dd1d_u64;
        let mut input = (0..4 * 1024 * 1024)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                (state >> 24) as u8
            })
            .collect::<Vec<_>>();
        for at in (0..input.len() - 64).step_by(4096) {
            input[at..at + 4].copy_from_slice(&[0x48, 0x83, 0xc4, 0x08]);
            input[at + 16..at + 20].copy_from_slice(&0x9400_0002_u32.to_le_bytes());
        }
        input
    }

    fn run(rule: &crate::Rule, input: &[u8], disabled: bool) -> (Vec<(u64, u64)>, u64, (u64, u64)) {
        set_disabled(disabled);
        crate::assembly::take_atom_work();
        let execution = match_rule(
            rule,
            &PatternLibrary::new(),
            input,
            0,
            input.len(),
            Cardinality::new(0, None).unwrap(),
            &BTreeMap::<String, BindingValue>::new(),
            BsedLimits::default(),
        )
        .unwrap();
        set_disabled(false);
        let matches = execution
            .matches
            .iter()
            .map(|found| (found.file_offset, found.length))
            .collect();
        (
            matches,
            execution.charge.matcher_steps,
            crate::assembly::take_atom_work(),
        )
    }

    #[test]
    fn start_filter_skips_only_boundaries_the_matcher_rejects() {
        let input = buffer();
        let bytes = input.len() as f64;
        let rule = parse_rule("<48 83 C4 08> => <>").unwrap();
        let (before, before_steps, before_atoms) = run(&rule, &input, true);
        let (after, after_steps, after_atoms) = run(&rule, &input, false);
        assert_eq!(before, after, "bytes: the filter changed the matches");
        assert!(!after.is_empty());
        eprintln!(
            "SCAN bytes: matches {}; matcher steps/byte {:.4} -> {:.4} ({:.1}x fewer); \
             atom attempts/byte {:.4} -> {:.4}; full template matches/byte {:.4} -> {:.4}",
            after.len(),
            before_steps as f64 / bytes,
            after_steps as f64 / bytes,
            before_steps as f64 / after_steps.max(1) as f64,
            before_atoms.0 as f64 / bytes,
            after_atoms.0 as f64 / bytes,
            before_atoms.1 as f64 / bytes,
            after_atoms.1 as f64 / bytes,
        );
        assert!(after_steps < before_steps, "bytes");
    }

    #[test]
    fn literal_and_byte_filters_find_the_next_admitted_boundary() {
        let library = PatternLibrary::new();
        let literal = StartFilter::of(&parse_rule("<AA BB> => <>").unwrap().pattern, &library);
        let input = [0, 0xaa, 0, 0xaa, 0xbb, 0];
        assert_eq!(literal.next(&input, 0, input.len()), 3);
        assert_eq!(literal.next(&input, 4, input.len()), input.len() + 1);
        let class = StartFilter::of(&parse_rule("[12 13] => <>").unwrap().pattern, &library);
        assert_eq!(class.next(&[0, 0x12], 0, 2), 1);
        let optional = StartFilter::of(
            &parse_rule("<AA>#0..1 <BB> => <>").unwrap().pattern,
            &library,
        );
        assert_eq!(optional.next(&[0, 0], 0, 2), 0);
    }
}
