//! Start filter: the bytes a rule's match can begin with, built once per
//! scan so the boundary loop skips offsets the matcher would reject.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};

use memchr::memmem::Finder;

use crate::PatternLibrary;
use crate::syntax::{Atom, ByteMatcher, Pattern, Repetition, Term};

/// A 256-bit byte set: bit `b` of word `b / 64`.
pub(crate) type ByteSet = [u64; 4];

const ALL: ByteSet = [u64::MAX; 4];

#[inline]
pub(crate) fn contains(set: &ByteSet, byte: u8) -> bool {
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

#[derive(Clone, Copy, Debug)]
pub(crate) enum ByteSearch {
    One(u8),
    Two(u8, u8),
    Three(u8, u8, u8),
    Set(ByteSet),
}

impl ByteSearch {
    pub(crate) fn from_set(set: ByteSet) -> Option<Self> {
        if set == ALL {
            return None;
        }
        let count: u32 = set.iter().map(|w| w.count_ones()).sum();
        if count == 0 || count > 3 {
            return Some(Self::Set(set));
        }
        let mut bytes = [0u8; 3];
        let mut n = 0usize;
        for (word_idx, &word) in set.iter().enumerate() {
            let mut bits = word;
            while bits != 0 {
                let tz = bits.trailing_zeros() as usize;
                bytes[n] = (word_idx * 64 + tz) as u8;
                n += 1;
                bits &= bits - 1;
            }
        }
        Some(match n {
            1 => Self::One(bytes[0]),
            2 => Self::Two(bytes[0], bytes[1]),
            _ => Self::Three(bytes[0], bytes[1], bytes[2]),
        })
    }

    #[inline]
    pub(crate) fn find(&self, haystack: &[u8]) -> Option<usize> {
        match *self {
            Self::One(a) => memchr::memchr(a, haystack),
            Self::Two(a, b) => memchr::memchr2(a, b, haystack),
            Self::Three(a, b, c) => memchr::memchr3(a, b, c, haystack),
            Self::Set(set) => find_in_set(&set, haystack),
        }
    }

    #[inline]
    pub(crate) fn rfind(&self, haystack: &[u8]) -> Option<usize> {
        match *self {
            Self::One(a) => memchr::memrchr(a, haystack),
            Self::Two(a, b) => memchr::memrchr2(a, b, haystack),
            Self::Three(a, b, c) => memchr::memrchr3(a, b, c, haystack),
            Self::Set(set) => haystack.iter().rposition(|&b| contains(&set, b)),
        }
    }
}

#[inline]
fn find_in_set(set: &ByteSet, haystack: &[u8]) -> Option<usize> {
    if haystack.len() < 256 {
        return haystack.iter().position(|&b| contains(set, b));
    }
    let mut lut = [0u8; 256];
    for (w_idx, &word) in set.iter().enumerate() {
        let mut bits = word;
        let base = w_idx * 64;
        while bits != 0 {
            let tz = bits.trailing_zeros() as usize;
            lut[base + tz] = 1;
            bits &= bits - 1;
        }
    }
    let mut i = 0usize;
    let end = haystack.len();
    while i + 8 <= end {
        let c = &haystack[i..i + 8];
        if (lut[usize::from(c[0])]
            | lut[usize::from(c[1])]
            | lut[usize::from(c[2])]
            | lut[usize::from(c[3])]
            | lut[usize::from(c[4])]
            | lut[usize::from(c[5])]
            | lut[usize::from(c[6])]
            | lut[usize::from(c[7])])
            != 0
        {
            for (j, &b) in c.iter().enumerate() {
                if lut[usize::from(b)] != 0 {
                    return Some(i + j);
                }
            }
        }
        i += 8;
    }
    while i < end {
        if lut[usize::from(haystack[i])] != 0 {
            return Some(i);
        }
        i += 1;
    }
    None
}

/// Fast zero-allocation follow-term search supporting both single-byte sets and
/// multi-byte exact literal prefixes (up to 8 bytes) via SIMD `memmem`.
#[derive(Clone, Copy, Debug)]
pub(crate) enum FollowSearch {
    Byte(ByteSearch),
    Literal { buf: [u8; 8], len: u8 },
}

impl FollowSearch {
    #[inline]
    pub(crate) fn needle_len(&self) -> usize {
        match *self {
            Self::Byte(_) => 1,
            Self::Literal { len, .. } => usize::from(len),
        }
    }

    #[inline]
    pub(crate) fn find(&self, haystack: &[u8]) -> Option<usize> {
        match *self {
            Self::Byte(search) => search.find(haystack),
            Self::Literal { ref buf, len } => {
                memchr::memmem::find(haystack, &buf[..usize::from(len)])
            }
        }
    }

    #[inline]
    pub(crate) fn rfind(&self, haystack: &[u8]) -> Option<usize> {
        match *self {
            Self::Byte(search) => search.rfind(haystack),
            Self::Literal { ref buf, len } => {
                memchr::memmem::rfind(haystack, &buf[..usize::from(len)])
            }
        }
    }
}

#[derive(Clone, Debug)]
struct OffsetFilter {
    min_offset: usize,
    max_offset: usize,
    min_len: usize,
    rank: (u32, bool, bool),
    search: ByteSearch,
}

#[derive(Clone, Debug)]
struct RequiredByteFilter {
    min_offset: usize,
    tail_reserve: usize,
    search: ByteSearch,
    cache: Cell<(usize, usize, Option<Option<usize>>)>,
}

/// Rank a byte-set prefilter candidate (smaller is better). `0x00` accounts for
/// 20-50% of real executables (and 100% of zero-padded regions) and `0xFF` is
/// common in padding/negative immediates, so penalize them strongly so any small
/// non-zero opcode set beats `{0x00}`.
pub(crate) fn byte_set_rank(set: ByteSet) -> (u32, bool, bool) {
    let pop: u32 = set.iter().map(|w| w.count_ones()).sum();
    if pop == 0 {
        return (0, false, false);
    }
    if pop >= 256 {
        return (u32::MAX, true, true);
    }
    let has_zero = (set[0] & 1) != 0;
    let has_ff = (set[3] & (1u64 << 63)) != 0;
    let score = pop + if has_zero { 64 } else { 0 } + if has_ff { 16 } else { 0 };
    (score, has_zero, has_ff)
}

fn bounded_atom_width<'a>(
    atom: &Atom,
    library: &'a PatternLibrary,
    active: &mut BTreeSet<&'a str>,
    memo: &mut BTreeMap<&'a str, Option<(usize, usize)>>,
) -> Option<(usize, usize)> {
    match atom {
        Atom::Bytes(atoms) => Some((atoms.len(), atoms.len())),
        Atom::Fragment(items) => Some((items.len(), items.len())),
        Atom::Wildcard | Atom::Class(_) => Some((1, 1)),
        Atom::Scalar(kind) | Atom::Computed { kind, .. } => {
            let w = kind.width();
            Some((w, w))
        }
        Atom::EncodedString { value, encoding } => {
            let w = encoding.encode(value).ok()?.len();
            Some((w, w))
        }
        Atom::AnchorStart | Atom::AnchorEnd | Atom::Align(_) | Atom::Assertion { .. } => {
            Some((0, 0))
        }
        Atom::Group(inner) => bounded_pattern_width(inner, library, active, memo),
        Atom::Named(reference) => {
            let (entry_name, entry) = library.entry_with_name(&reference.name)?;
            if let Some(&cached) = memo.get(entry_name) {
                return cached;
            }
            if !active.insert(entry_name) {
                return None;
            }
            let width = bounded_pattern_width(&entry.rule.pattern, library, active, memo);
            active.remove(entry_name);
            memo.insert(entry_name, width);
            width
        }
        Atom::Assembly { .. } => None,
    }
}

fn bounded_pattern_width<'a>(
    pattern: &Pattern,
    library: &'a PatternLibrary,
    active: &mut BTreeSet<&'a str>,
    memo: &mut BTreeMap<&'a str, Option<(usize, usize)>>,
) -> Option<(usize, usize)> {
    let mut lo: Option<usize> = None;
    let mut hi: Option<usize> = None;
    for seq in &pattern.alternatives {
        let mut seq_lo = 0usize;
        let mut seq_hi = 0usize;
        for term in seq {
            let (t_lo, t_hi) = bounded_term_width(term, library, active, memo)?;
            seq_lo = seq_lo.checked_add(t_lo)?;
            seq_hi = seq_hi.checked_add(t_hi)?;
        }
        lo = Some(lo.map_or(seq_lo, |prev| prev.min(seq_lo)));
        hi = Some(hi.map_or(seq_hi, |prev| prev.max(seq_hi)));
    }
    Some((lo?, hi?))
}

fn bounded_term_width<'a>(
    term: &Term,
    library: &'a PatternLibrary,
    active: &mut BTreeSet<&'a str>,
    memo: &mut BTreeMap<&'a str, Option<(usize, usize)>>,
) -> Option<(usize, usize)> {
    let (atom_lo, atom_hi) = bounded_atom_width(&term.atom, library, active, memo)?;
    match &term.repetition {
        Repetition::Once => Some((atom_lo, atom_hi)),
        Repetition::Fixed(n) => {
            let n = usize::try_from(*n).ok()?;
            Some((atom_lo.checked_mul(n)?, atom_hi.checked_mul(n)?))
        }
        Repetition::Range { minimum, maximum } => {
            let min = usize::try_from(*minimum).ok()?;
            let max = usize::try_from(*maximum).ok()?;
            Some((atom_lo.checked_mul(min)?, atom_hi.checked_mul(max)?))
        }
        _ => None,
    }
}

fn best_offset_filter(
    pattern: &Pattern,
    library: &PatternLibrary,
) -> (Option<OffsetFilter>, Option<RequiredByteFilter>) {
    let [sequence] = pattern.alternatives.as_slice() else {
        return (None, None);
    };
    let mut best: Option<(usize, usize, ByteSet, usize, (u32, bool, bool), usize)> = None;
    let mut best_unbounded: Option<(usize, usize, ByteSet, (u32, bool, bool))> = None;
    let consider = |best: &mut Option<(usize, usize, ByteSet, usize, (u32, bool, bool), usize)>,
                    min_offset: usize,
                    max_offset: usize,
                    set: ByteSet,
                    min_len: usize| {
        if set == ALL {
            return;
        }
        let mut rank = byte_set_rank(set);
        let span = max_offset.saturating_sub(min_offset);
        rank.0 = rank.0.saturating_add((span / 32) as u32);
        let min_len = min_len.max(min_offset.saturating_add(1));
        if best
            .is_none_or(|(_, _, _, _, best_rank, best_span)| (rank, span) < (best_rank, best_span))
        {
            *best = Some((min_offset, max_offset, set, min_len, rank, span));
        }
    };
    let consider_unbounded = |best_u: &mut Option<(usize, usize, ByteSet, (u32, bool, bool))>,
                              min_offset: usize,
                              tail_after: usize,
                              set: ByteSet| {
        if set == ALL {
            return;
        }
        let rank = byte_set_rank(set);
        if best_u.is_none_or(|(_, _, _, best_rank)| rank < best_rank) {
            *best_u = Some((min_offset, tail_after, set, rank));
        }
    };

    let mut base_min = 0usize;
    let mut base_max = 0usize;
    let mut unbounded = false;
    let mut saw_variable_term = false;
    let mut active = BTreeSet::new();
    let mut start_memo = BTreeMap::new();
    let mut width_memo = BTreeMap::new();
    for term in sequence {
        if matches!(
            term.atom,
            Atom::AnchorStart | Atom::Align(_) | Atom::Assertion { .. }
        ) {
            continue;
        }
        if matches!(term.atom, Atom::AnchorEnd) {
            break;
        }
        let repeats_at_least_once = match &term.repetition {
            Repetition::Once => true,
            Repetition::Fixed(n) => *n >= 1,
            Repetition::Range { minimum, .. } => *minimum >= 1,
            Repetition::Expression(_) | Repetition::CaptureValue(_) => false,
        };
        if repeats_at_least_once {
            match &term.atom {
                Atom::Assembly {
                    program: Some(program),
                    ..
                } => {
                    let (offset, set, min_len) = program.start_byte_filter();
                    if !unbounded
                        && let (Some(abs_min_off), Some(abs_max_off), Some(abs_min_len)) = (
                            base_min.checked_add(offset),
                            base_max.checked_add(offset),
                            base_min.checked_add(min_len),
                        )
                    {
                        consider(&mut best, abs_min_off, abs_max_off, set, abs_min_len);
                    } else if let Some(abs_min_off) = base_min.checked_add(offset) {
                        consider_unbounded(
                            &mut best_unbounded,
                            abs_min_off,
                            min_len.saturating_sub(offset.saturating_add(1)),
                            set,
                        );
                    }
                }
                Atom::Bytes(atoms) if !atoms.is_empty() => {
                    for (i, atom) in atoms.iter().enumerate() {
                        let set = set_of(|b| atom.matches(b));
                        if !unbounded
                            && let (Some(abs_min_off), Some(abs_max_off), Some(abs_min_len)) = (
                                base_min.checked_add(i),
                                base_max.checked_add(i),
                                base_min.checked_add(atoms.len()),
                            )
                        {
                            consider(&mut best, abs_min_off, abs_max_off, set, abs_min_len);
                        } else if let Some(abs_min_off) = base_min.checked_add(i) {
                            consider_unbounded(
                                &mut best_unbounded,
                                abs_min_off,
                                atoms.len() - 1 - i,
                                set,
                            );
                        }
                    }
                }
                Atom::Fragment(items) if !items.is_empty() => {
                    for (i, item) in items.iter().enumerate() {
                        let set = match item {
                            ByteMatcher::Atom(atom) => set_of(|b| atom.matches(b)),
                            ByteMatcher::Class(class) => set_of(|b| class.matches(b)),
                        };
                        if !unbounded
                            && let (Some(abs_min_off), Some(abs_max_off), Some(abs_min_len)) = (
                                base_min.checked_add(i),
                                base_max.checked_add(i),
                                base_min.checked_add(items.len()),
                            )
                        {
                            consider(&mut best, abs_min_off, abs_max_off, set, abs_min_len);
                        } else if let Some(abs_min_off) = base_min.checked_add(i) {
                            consider_unbounded(
                                &mut best_unbounded,
                                abs_min_off,
                                items.len() - 1 - i,
                                set,
                            );
                        }
                    }
                }
                Atom::EncodedString { value, encoding } => {
                    if let Ok(bytes) = encoding.encode(value)
                        && !bytes.is_empty()
                    {
                        for (i, &b) in bytes.iter().enumerate() {
                            let set = set_of(|x| x == b);
                            if !unbounded
                                && let (Some(abs_min_off), Some(abs_max_off), Some(abs_min_len)) = (
                                    base_min.checked_add(i),
                                    base_max.checked_add(i),
                                    base_min.checked_add(bytes.len()),
                                )
                            {
                                consider(&mut best, abs_min_off, abs_max_off, set, abs_min_len);
                            } else if let Some(abs_min_off) = base_min.checked_add(i) {
                                consider_unbounded(
                                    &mut best_unbounded,
                                    abs_min_off,
                                    bytes.len() - 1 - i,
                                    set,
                                );
                            }
                        }
                    }
                }
                _ => {
                    if let Some(set) = term_start(term, library, &mut active, &mut start_memo) {
                        if !unbounded && let Some(abs_min_len) = base_min.checked_add(1) {
                            consider(&mut best, base_min, base_max, set, abs_min_len);
                        } else {
                            consider_unbounded(&mut best_unbounded, base_min, 0, set);
                        }
                    }
                }
            }
        }
        if !unbounded {
            if let Some((step_lo, step_hi)) =
                bounded_term_width(term, library, &mut active, &mut width_memo)
            {
                if step_lo < step_hi {
                    if saw_variable_term || step_hi - step_lo > 256 {
                        unbounded = true;
                        base_min = base_min.saturating_add(step_lo);
                    } else {
                        saw_variable_term = true;
                        if let (Some(next_min), Some(next_max)) =
                            (base_min.checked_add(step_lo), base_max.checked_add(step_hi))
                        {
                            base_min = next_min;
                            base_max = next_max;
                            if base_max > 512 || base_max - base_min > 256 {
                                unbounded = true;
                            }
                        } else {
                            unbounded = true;
                            base_min = base_min.saturating_add(step_lo);
                        }
                    }
                } else if let (Some(next_min), Some(next_max)) =
                    (base_min.checked_add(step_lo), base_max.checked_add(step_hi))
                {
                    base_min = next_min;
                    base_max = next_max;
                    if base_max > 512 || base_max - base_min > 256 {
                        unbounded = true;
                    }
                } else {
                    unbounded = true;
                    base_min = base_min.saturating_add(step_lo);
                }
                if best.is_some_and(|(_, _, _, _, (score, _, _), span)| score <= 1 && span == 0) {
                    break;
                }
            } else {
                unbounded = true;
            }
        } else if let Some((step_lo, _)) =
            bounded_term_width(term, library, &mut active, &mut width_memo)
        {
            base_min = base_min.saturating_add(step_lo);
        }
    }

    let offset_filter = best.and_then(|(min_offset, max_offset, set, min_len, rank, _)| {
        Some(OffsetFilter {
            min_offset,
            max_offset,
            min_len,
            rank,
            search: ByteSearch::from_set(set)?,
        })
    });
    let required_filter = if offset_filter.is_none() {
        best_unbounded.and_then(|(min_offset, tail_reserve, set, _)| {
            Some(RequiredByteFilter {
                min_offset,
                tail_reserve,
                search: ByteSearch::from_set(set)?,
                cache: Cell::new((0, 0, None)),
            })
        })
    } else {
        None
    };
    (offset_filter, required_filter)
}

#[derive(Clone, Debug)]
pub(crate) struct StartFilter {
    /// Whether an empty match may start at region end.
    accepts_eof: bool,
    /// Byte-0 filter when selective (`None` means any byte is accepted).
    bytes: Option<ByteSearch>,
    /// Fixed-offset selective byte filter (e.g. high opcode byte on LE RISC).
    offset_filter: Option<OffsetFilter>,
    /// Required byte anywhere after an unbounded gap (monotonic O(N) scan in `next`).
    required_filter: Option<RequiredByteFilter>,
    /// A fixed literal every match starts with.
    literal: Option<Finder<'static>>,
}

impl StartFilter {
    /// The filter for `pattern`: never rejects a boundary a match starts at.
    pub(crate) fn of(pattern: &Pattern, library: &PatternLibrary) -> Self {
        if disabled() {
            return Self {
                accepts_eof: true,
                bytes: None,
                offset_filter: None,
                required_filter: None,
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
        let start_set = pattern_start(pattern, library, &mut BTreeSet::new(), &mut BTreeMap::new());
        let accepts_eof = start_set.is_none();
        let bytes = start_set.and_then(ByteSearch::from_set);
        let (candidate_offset, candidate_required) = best_offset_filter(pattern, library);
        // If the literal is a single common byte or an all-`0x00`/all-`0xFF` run
        // and a fixed/bounded-offset filter finds a strictly rarer byte further
        // into the pattern (e.g. `<00> <AA>`, `<00 00> ?? <AA>`, `<FF FF> ?? <AA>`),
        // prefer the offset filter over scanning every common byte.
        let use_offset_over_literal = match (&literal, &candidate_offset) {
            (Some(lit), Some(off)) => {
                let needle = lit.needle();
                let all_zero = needle.iter().all(|&b| b == 0x00);
                let all_ff = needle.iter().all(|&b| b == 0xff);
                if needle.len() == 1 || all_zero || all_ff {
                    let lit_rank = if all_zero {
                        byte_set_rank(set_of(|x| x == 0x00))
                    } else if all_ff {
                        byte_set_rank(set_of(|x| x == 0xff))
                    } else {
                        byte_set_rank(set_of(|x| x == needle[0]))
                    };
                    off.rank < lit_rank
                } else {
                    false
                }
            }
            _ => false,
        };
        let (literal, offset_filter, required_filter) =
            if use_offset_over_literal || literal.is_none() {
                (None, candidate_offset, candidate_required)
            } else {
                (literal, None, None)
            };
        Self {
            accepts_eof,
            bytes,
            offset_filter,
            required_filter,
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
        if let Some(f) = &self.offset_filter {
            if bytes.len() <= f.min_offset {
                return (!bytes.is_empty()).then_some(0);
            }
            if let Some(rel) = f.search.find(&bytes[f.min_offset..]) {
                let hit = f.min_offset + rel;
                return Some(hit.saturating_sub(f.max_offset));
            }
            if f.max_offset == 0 {
                return None;
            }
            let tail = bytes.len().saturating_sub(f.max_offset);
            return match &self.bytes {
                None => Some(tail),
                Some(search) => search.find(&bytes[tail..]).map(|i| tail + i),
            };
        }
        match &self.bytes {
            None => Some(0),
            Some(search) => search.find(bytes),
        }
    }

    pub(crate) fn accepts_eof(&self) -> bool {
        self.accepts_eof
    }

    /// The first boundary in `boundary..=end` the filter admits, or `end + 1`.
    pub(crate) fn next(&self, input: &[u8], boundary: usize, end: usize) -> usize {
        if let Some(literal) = &self.literal {
            return literal
                .find(&input[boundary.min(end)..end])
                .map_or(end + 1, |offset| boundary + offset);
        }
        if let Some(f) = &self.offset_filter {
            let start = boundary.min(end);
            if start.saturating_add(f.min_len) > end {
                return end + 1;
            }
            let tail_reserve = f.min_len - 1 - f.min_offset;
            let haystack = &input[start + f.min_offset..end - tail_reserve];
            return f.search.find(haystack).map_or(end + 1, |offset| {
                let hit = start + f.min_offset + offset;
                hit.saturating_sub(f.max_offset).max(start)
            });
        }
        if let Some(req) = &self.required_filter {
            let start = boundary.min(end);
            let search_from = start.saturating_add(req.min_offset);
            let search_end = end.saturating_sub(req.tail_reserve);
            if search_from >= search_end {
                return end + 1;
            }
            let ptr = input.as_ptr() as usize;
            let (cached_ptr, cached_end, cached_hit) = req.cache.get();
            let hit = if cached_ptr == ptr && cached_end == end {
                match cached_hit {
                    Some(None) => None,
                    Some(Some(pos)) if pos >= search_from && pos < search_end => Some(pos),
                    _ => {
                        let next = req
                            .search
                            .find(&input[search_from..search_end])
                            .map(|rel| search_from + rel);
                        req.cache.set((ptr, end, Some(next)));
                        next
                    }
                }
            } else {
                let next = req
                    .search
                    .find(&input[search_from..search_end])
                    .map(|rel| search_from + rel);
                req.cache.set((ptr, end, Some(next)));
                next
            };
            if hit.is_none() {
                return end + 1;
            }
        }
        match &self.bytes {
            None => {
                if self.accepts_eof || boundary < end {
                    boundary
                } else {
                    end + 1
                }
            }
            Some(search) => search
                .find(&input[boundary.min(end)..end])
                .map_or(end + 1, |offset| boundary + offset),
        }
    }
}

pub(crate) fn sequence_start_fast(
    sequence: &[Term],
    library: &PatternLibrary,
) -> Option<(ByteSet, Option<FollowSearch>)> {
    let term = first_consuming_term(sequence)?;
    let consumes = match &term.repetition {
        Repetition::Once => true,
        Repetition::Fixed(count) => *count > 0,
        Repetition::Range { minimum, .. } => *minimum > 0,
        Repetition::Expression(_) | Repetition::CaptureValue(_) => false,
    };
    if !consumes {
        return None;
    }
    if let Atom::Bytes(atoms) = &term.atom
        && let Some(first) = atoms.first()
        && first.mask == 0xff
    {
        let mut set = [0u64; 4];
        set[usize::from(first.value) / 64] = 1 << (first.value % 64);
        let mut buf = [0u8; 8];
        let mut len = 0usize;
        for atom in atoms.iter().take(8) {
            if atom.mask != 0xff {
                break;
            }
            buf[len] = atom.value;
            len += 1;
        }
        let search = if len >= 2 {
            FollowSearch::Literal {
                buf,
                len: len as u8,
            }
        } else {
            FollowSearch::Byte(ByteSearch::One(first.value))
        };
        return Some((set, Some(search)));
    }
    if let Atom::EncodedString { value, encoding } = &term.atom
        && let Ok(bytes) = encoding.encode(value)
        && let Some(&first) = bytes.first()
    {
        let mut set = [0u64; 4];
        set[usize::from(first) / 64] = 1 << (first % 64);
        let search = if bytes.len() >= 2 {
            let len = bytes.len().min(8);
            let mut buf = [0u8; 8];
            buf[..len].copy_from_slice(&bytes[..len]);
            FollowSearch::Literal {
                buf,
                len: len as u8,
            }
        } else {
            FollowSearch::Byte(ByteSearch::One(first))
        };
        return Some((set, Some(search)));
    }
    let set = term_start(term, library, &mut BTreeSet::new(), &mut BTreeMap::new())?;
    let search = ByteSearch::from_set(set).map(FollowSearch::Byte);
    Some((set, search))
}

pub(crate) fn sequence_has_constant_width(sequence: &[Term], library: &PatternLibrary) -> bool {
    let mut active = BTreeSet::new();
    let mut memo = BTreeMap::new();
    sequence.iter().all(|term| {
        bounded_term_width(term, library, &mut active, &mut memo).is_some_and(|(lo, hi)| lo == hi)
    })
}

fn first_consuming_term(sequence: &[Term]) -> Option<&Term> {
    sequence.iter().find(|term| {
        !matches!(
            term.atom,
            Atom::AnchorStart | Atom::Align(_) | Atom::Assertion { .. }
        )
    })
}

fn pattern_start<'a>(
    pattern: &Pattern,
    library: &'a PatternLibrary,
    active: &mut BTreeSet<&'a str>,
    memo: &mut BTreeMap<&'a str, Option<ByteSet>>,
) -> Option<ByteSet> {
    let mut set = [0; 4];
    for sequence in &pattern.alternatives {
        set = union(
            set,
            term_start(first_consuming_term(sequence)?, library, active, memo)?,
        );
    }
    Some(set)
}

fn term_start<'a>(
    term: &Term,
    library: &'a PatternLibrary,
    active: &mut BTreeSet<&'a str>,
    memo: &mut BTreeMap<&'a str, Option<ByteSet>>,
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
        Atom::Group(pattern) => pattern_start(pattern, library, active, memo),
        Atom::Named(reference) => {
            let (entry_name, entry) = library.entry_with_name(&reference.name)?;
            if let Some(&cached) = memo.get(entry_name) {
                return cached;
            }
            if !active.insert(entry_name) {
                return None;
            }
            let set = pattern_start(&entry.rule.pattern, library, active, memo);
            active.remove(entry_name);
            memo.insert(entry_name, set);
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
/// default ReDoS step limits by inflating `matcher_steps` exponentially.
const MAX_PATTERN_WEIGHT: u64 = 256;

/// The pattern's size for the proportional matcher-step budget: one per
/// term, plus how many times a repetition may try it (additive across nested
/// groups so nested repetitions cannot grant exponential step budgets).
pub(crate) fn pattern_weight(pattern: &Pattern, library: &PatternLibrary, region: usize) -> u64 {
    weight(
        pattern,
        library,
        region as u64,
        &mut BTreeSet::new(),
        &mut BTreeMap::new(),
    )
    .min(MAX_PATTERN_WEIGHT)
}

fn weight<'a>(
    pattern: &Pattern,
    library: &'a PatternLibrary,
    region: u64,
    active: &mut BTreeSet<&'a str>,
    memo: &mut BTreeMap<&'a str, u64>,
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
                } => weight(nested, library, region, active, memo),
                Atom::Named(reference) => {
                    if let Some((entry_name, entry)) = library.entry_with_name(&reference.name) {
                        if let Some(&cached) = memo.get(entry_name) {
                            cached
                        } else if active.insert(entry_name) {
                            let named = weight(&entry.rule.pattern, library, region, active, memo);
                            active.remove(entry_name);
                            memo.insert(entry_name, named);
                            named
                        } else {
                            1
                        }
                    } else {
                        1
                    }
                }
                _ => 1,
            };
            // `match_term` steps linearly across counts `0..=max`. Combine nested
            // weights additively so nested range repetitions cannot explode `weight`.
            let tries = match &term.repetition {
                Repetition::Once => 1,
                Repetition::Fixed(count) => (*count).max(1),
                Repetition::Range { maximum, .. } => (*maximum).min(region).saturating_add(1),
                Repetition::Expression(_) | Repetition::CaptureValue(_) => region.saturating_add(1),
            };
            let combined = if atom > 1 {
                atom.saturating_add(tries)
            } else {
                tries.max(1)
            };
            combined.min(MAX_PATTERN_WEIGHT)
        })
        .fold(0_u64, u64::saturating_add)
        .clamp(1, MAX_PATTERN_WEIGHT)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::syntax::parse_rule;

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
        assert_eq!(optional.next(&[0, 0], 0, 2), 3);
        assert_eq!(optional.next(&[0, 0xbb], 0, 2), 0);
        assert_eq!(optional.next(&[0, 0, 0xbb], 0, 3), 1);
        let masked = StartFilter::of(
            &parse_rule("<?? ?? 03 D5> => <>").unwrap().pattern,
            &library,
        );
        let code = [0x00, 0x00, 0x00, 0x00, 0x1f, 0x20, 0x03, 0xd5, 0x00];
        assert_eq!(masked.next(&code, 0, code.len()), 4);
        assert_eq!(masked.next(&code, 5, code.len()), code.len() + 1);
        assert_eq!(masked.first_in_block(&code), Some(4));
        // Tail partial match: last 2 bytes of a block when offset == 2.
        let tail_only = [0x11, 0x22, 0x33, 0x44, 0x55];
        assert_eq!(masked.first_in_block(&tail_only), Some(3));
    }
}

#[cfg(all(test, feature = "test-instrumentation"))]
mod instrumentation_tests {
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
}
