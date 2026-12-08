//! Align unchanged spans in two raw byte sequences. Monotonic unique anchors
//! (Patience/LIS alignment with multi-scale resynchronization) keep shifted or
//! moved blocks aligned without exposing large dissimilar buffers to quadratic work.
use similar::{
    Algorithm, DiffTag,
    algorithms::{Capture, diff_slices},
};
use std::{collections::HashMap, ops::Range};

pub(super) struct Hunk {
    pub old: Range<usize>,
    pub new: Range<usize>,
}

const SMALL_GAP: usize = 1024;
const MAX_ANCHOR_DEPTH: usize = 3;

pub(super) fn hunks(old: &[u8], new: &[u8], merge_gap: usize) -> Vec<Hunk> {
    let mut result = Vec::<Hunk>::new();
    let mut add = |a: Range<usize>, b: Range<usize>| {
        if let Some(last) = result.last_mut()
            && a.start - last.old.end <= merge_gap
        {
            last.old.end = a.end;
            last.new.end = b.end;
        } else {
            result.push(Hunk { old: a, new: b });
        }
    };
    align_range(old, new, 0..old.len(), 0..new.len(), 0, &mut add);
    result
}

fn align_range(
    old: &[u8],
    new: &[u8],
    mut a_range: Range<usize>,
    mut b_range: Range<usize>,
    depth: usize,
    add: &mut impl FnMut(Range<usize>, Range<usize>),
) {
    let prefix = common_prefix(&old[a_range.clone()], &new[b_range.clone()]);
    a_range.start += prefix;
    b_range.start += prefix;
    let suffix = common_suffix(&old[a_range.clone()], &new[b_range.clone()]);
    a_range.end -= suffix;
    b_range.end -= suffix;
    if a_range.is_empty() && b_range.is_empty() {
        return;
    }

    let a_len = a_range.len();
    let b_len = b_range.len();
    if a_len > SMALL_GAP && b_len > SMALL_GAP && depth < MAX_ANCHOR_DEPTH {
        let block = match depth {
            0 => 16usize,
            1 => 12usize,
            _ => 8usize,
        };
        let min_stride = match depth {
            0 => 64usize,
            1 => 16usize,
            _ => 8usize,
        };
        let stride = (a_len / 65536).max(min_stride);
        if a_len >= block && b_len >= block {
            let anchors = find_monotonic_anchors(old, new, &a_range, &b_range, block, stride);
            if !anchors.is_empty() {
                let mut left = a_range.start;
                let mut right = b_range.start;
                for (at, probe) in anchors {
                    if at < left || probe < right {
                        continue;
                    }
                    let leading = common_suffix(&old[left..at], &new[right..probe]);
                    let match_a_start = at - leading;
                    let match_b_start = probe - leading;
                    if match_a_start > left || match_b_start > right {
                        align_range(
                            old,
                            new,
                            left..match_a_start,
                            right..match_b_start,
                            depth + 1,
                            add,
                        );
                    }
                    let same = block
                        + common_prefix(
                            &old[at + block..a_range.end],
                            &new[probe + block..b_range.end],
                        );
                    left = at + same;
                    right = probe + same;
                }
                if left < a_range.end || right < b_range.end {
                    align_range(
                        old,
                        new,
                        left..a_range.end,
                        right..b_range.end,
                        depth + 1,
                        add,
                    );
                }
                return;
            }
        }
    }

    gap(old, new, a_range, b_range, add);
}

/// Collect unique matching `block`-byte anchors across `a_range` and `b_range`,
/// then select the longest monotonic chain via O(M log M) patience/LIS so a single
/// moved block near the start cannot collapse alignment for the rest of the file.
fn find_monotonic_anchors(
    old: &[u8],
    new: &[u8],
    a_range: &Range<usize>,
    b_range: &Range<usize>,
    block: usize,
    stride: usize,
) -> Vec<(usize, usize)> {
    let mut index: HashMap<&[u8], Option<usize>> = HashMap::new();
    let mut off = a_range.start;
    while off + block <= a_range.end {
        index
            .entry(&old[off..off + block])
            .and_modify(|at| *at = None)
            .or_insert(Some(off));
        off += stride;
    }
    if index.is_empty() {
        return Vec::new();
    }

    // Scan `b_range` for hits of unique `a` blocks. Deduplicate matches in `b`
    // so blocks occurring multiple times in `b` do not bias the LIS.
    let mut b_counts: HashMap<usize, Option<usize>> = HashMap::new();
    let mut probe = b_range.start;
    while probe + block <= b_range.end {
        if let Some(&Some(a_pos)) = index.get(&new[probe..probe + block]) {
            b_counts
                .entry(a_pos)
                .and_modify(|entry| *entry = None)
                .or_insert(Some(probe));
        }
        probe += 1;
    }

    let mut pairs: Vec<(usize, usize)> = b_counts
        .into_iter()
        .filter_map(|(a_pos, b_pos)| b_pos.map(|b| (a_pos, b)))
        .collect();
    if pairs.is_empty() {
        return Vec::new();
    }
    // Sort by `b_pos` ascending, then compute LIS on `a_pos` in O(M log M).
    pairs.sort_unstable_by_key(|&(_, b_pos)| b_pos);

    let mut tails: Vec<usize> = Vec::new(); // indices into `pairs`
    let mut prev: Vec<Option<usize>> = vec![None; pairs.len()];
    for i in 0..pairs.len() {
        let a_pos = pairs[i].0;
        let slot = tails.partition_point(|&idx| pairs[idx].0 < a_pos);
        if slot > 0 {
            prev[i] = Some(tails[slot - 1]);
        }
        if slot == tails.len() {
            tails.push(i);
        } else {
            tails[slot] = i;
        }
    }

    let mut chain = Vec::with_capacity(tails.len());
    let mut cur = tails.last().copied();
    while let Some(i) = cur {
        chain.push(pairs[i]);
        cur = prev[i];
    }
    chain.reverse();
    chain
}

fn common_prefix(a: &[u8], b: &[u8]) -> usize {
    a.iter().zip(b).take_while(|(x, y)| x == y).count()
}
fn common_suffix(a: &[u8], b: &[u8]) -> usize {
    a.iter()
        .rev()
        .zip(b.iter().rev())
        .take_while(|(x, y)| x == y)
        .count()
}

fn gap(
    old: &[u8],
    new: &[u8],
    mut a: Range<usize>,
    mut b: Range<usize>,
    add: &mut impl FnMut(Range<usize>, Range<usize>),
) {
    let prefix = common_prefix(&old[a.clone()], &new[b.clone()]);
    a.start += prefix;
    b.start += prefix;
    let suffix = common_suffix(&old[a.clone()], &new[b.clone()]);
    a.end -= suffix;
    b.end -= suffix;
    if a.is_empty() && b.is_empty() {
        return;
    }
    if !a.is_empty() && !b.is_empty() && a.len().max(b.len()) <= SMALL_GAP {
        let mut script = Capture::new();
        diff_slices(
            Algorithm::Myers,
            &mut script,
            &old[a.clone()],
            &new[b.clone()],
        )
        .expect("the diff capture is infallible");
        // An insert consumes no old bytes and a deletion consumes no new bytes.
        // Use the cursors on the edit path for both sides of each replayable span.
        for op in script.into_ops() {
            let (tag, x, y) = op.as_tag_tuple();
            let left = a.start..a.start + x.len();
            let right = b.start..b.start + y.len();
            a.start = left.end;
            b.start = right.end;
            if tag != DiffTag::Equal {
                add(left, right);
            }
        }
    } else if a.len() == b.len() {
        // Repetitive data may have no unique anchors. Preserve positional
        // equal runs even in this case, with linear time and constant scratch.
        let mut start = None;
        for (i, (x, y)) in old[a.clone()].iter().zip(&new[b.clone()]).enumerate() {
            if x != y {
                start.get_or_insert(i);
            } else if let Some(first) = start.take() {
                add(a.start + first..a.start + i, b.start + first..b.start + i);
            }
        }
        if let Some(i) = start {
            add(a.start + i..a.end, b.start + i..b.end);
        }
    } else {
        add(a, b);
    }
}
