//! Bounded streaming for fixed-width argv searches. A masked needle uses its
//! longest exact run as a prefilter and Carve's byte atoms for the remaining bits.
use anyhow::{Result, ensure};
use carve_lang::syntax::ByteAtom;
use memchr::memmem::Finder;

pub(super) struct Fixed {
    pub width: usize,
    pub fold: bool,
    anchor: Finder<'static>,
    anchor_offset: usize,
    checks: Vec<(usize, ByteAtom)>,
}

impl Fixed {
    pub fn literal(mut bytes: Vec<u8>, fold: bool) -> Result<Self> {
        ensure!(!bytes.is_empty(), "literal search needs at least one byte");
        if fold {
            bytes.make_ascii_lowercase();
        }
        Ok(Self {
            width: bytes.len(),
            fold,
            anchor: Finder::new(&bytes).into_owned(),
            anchor_offset: 0,
            checks: Vec::new(),
        })
    }

    pub fn masked(atoms: &[ByteAtom]) -> Self {
        let mut best = 0..0;
        let mut run = 0;
        for (i, atom) in atoms.iter().enumerate() {
            if atom.mask == 0xff {
                if i + 1 - run > best.len() {
                    best = run..i + 1;
                }
            } else {
                run = i + 1;
            }
        }
        let bytes: Vec<_> = atoms[best.clone()].iter().map(|atom| atom.value).collect();
        let checks = atoms
            .iter()
            .copied()
            .enumerate()
            .filter(|(i, atom)| atom.mask != 0 && !best.contains(i))
            .collect();
        Self {
            width: atoms.len(),
            fold: false,
            anchor: Finder::new(&bytes).into_owned(),
            anchor_offset: best.start,
            checks,
        }
    }

    pub fn find(&self, haystack: &[u8]) -> Option<usize> {
        let last = haystack.len().checked_sub(self.width)?;
        let matches = |start: usize| {
            self.checks
                .iter()
                .all(|(i, atom)| atom.matches(haystack[start + i]))
        };
        if self.anchor.needle().is_empty() {
            return (0..=last).find(|start| matches(*start));
        }
        let candidates =
            &haystack[self.anchor_offset..self.anchor_offset + last + self.anchor.needle().len()];
        let mut cursor = 0;
        while let Some(index) = self.anchor.find(&candidates[cursor..]) {
            let start = cursor + index;
            if matches(start) {
                return Some(start);
            }
            cursor = start + 1;
        }
        None
    }
}
