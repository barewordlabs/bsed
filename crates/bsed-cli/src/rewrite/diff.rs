//! Align unchanged spans in two raw byte sequences. Exact anchors keep shifted
//! data aligned without exposing large dissimilar buffers to quadratic work.
use similar::{
    Algorithm, DiffTag,
    algorithms::{Capture, diff_slices},
};
use std::{collections::HashMap, ops::Range};

pub(super) struct Hunk {
    pub old: Range<usize>,
    pub new: Range<usize>,
}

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
    let prefix = common_prefix(old, new);
    let suffix = common_suffix(&old[prefix..], &new[prefix..]);
    let a = &old[..old.len() - suffix];
    let b = &new[..new.len() - suffix];
    let mut left = prefix;
    let mut right = prefix;
    const BLOCK: usize = 16;
    const SMALL: usize = 1024;
    if a.len() - left > SMALL && b.len() - right > SMALL {
        let stride = ((a.len() - left) / 65536).max(64);
        let mut index = HashMap::new();
        for offset in (left..=a.len() - BLOCK).step_by(stride) {
            index
                .entry(&a[offset..offset + BLOCK])
                .and_modify(|at| *at = None)
                .or_insert(Some(offset));
        }
        let mut probe = right;
        while probe <= b.len() - BLOCK {
            let Some(&Some(at)) = index.get(&b[probe..probe + BLOCK]) else {
                probe += 1;
                continue;
            };
            if at < left {
                probe += 1;
                continue;
            }
            let leading = common_suffix(&a[left..at], &b[right..probe]);
            gap(
                old,
                new,
                left..at - leading,
                right..probe - leading,
                &mut add,
            );
            let same = BLOCK + common_prefix(&a[at + BLOCK..], &b[probe + BLOCK..]);
            left = at + same;
            right = probe + same;
            probe = right;
        }
    }
    gap(old, new, left..a.len(), right..b.len(), &mut add);
    result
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
    if !a.is_empty() && !b.is_empty() && a.len().max(b.len()) <= 1024 {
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
