//! Bounded streaming for fixed-width argv searches. A masked needle uses its
//! longest exact run as a prefilter and Bsed's byte atoms for the remaining bits.
use anyhow::{Result, ensure};
use bsed_lang::syntax::ByteAtom;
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
        fn byte_penalty(b: u8) -> u32 {
            match b {
                0x00 => 64,
                0xff => 16,
                _ => 0,
            }
        }
        fn run_score(atoms: &[ByteAtom], range: &std::ops::Range<usize>) -> (u8, usize, u32) {
            let len = range.len();
            let slice = &atoms[range.clone()];
            let all_zero = slice.iter().all(|a| a.value == 0x00);
            let all_ff = slice.iter().all(|a| a.value == 0xff);
            // Tier 2: contains at least one rare byte (not 0x00 and not 0xFF).
            // Tier 1: all 0xFF (common in erased flash / negative immediates).
            // Tier 0: all 0x00 (ubiquitous in zero-padded binaries / .bss).
            let tier = if all_zero {
                0
            } else if all_ff {
                1
            } else {
                2
            };
            let penalty: u32 = slice.iter().map(|a| byte_penalty(a.value)).sum();
            (tier, len, u32::MAX - penalty)
        }
        let mut best = 0..0;
        let mut best_score = (0u8, 0usize, 0u32);
        let mut run = 0;
        for (i, atom) in atoms.iter().enumerate() {
            if atom.mask == 0xff {
                let candidate = run..i + 1;
                let score = run_score(atoms, &candidate);
                if best.is_empty() || score > best_score {
                    best = candidate;
                    best_score = score;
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

#[cfg(test)]
mod tests {
    use super::*;

    fn atom(value: u8, mask: u8) -> ByteAtom {
        ByteAtom { value, mask }
    }

    #[test]
    fn masked_prefers_rare_byte_over_zero_or_ff_runs() {
        // `00 ?? AA ??` should anchor on `0xAA` at offset 2, not `0x00` at offset 0.
        let m = Fixed::masked(&[
            atom(0x00, 0xff),
            atom(0x00, 0x00),
            atom(0xaa, 0xff),
            atom(0x00, 0x00),
        ]);
        assert_eq!(m.anchor_offset, 2);
        assert_eq!(m.anchor.needle(), &[0xaa]);
        assert_eq!(m.find(&[0x00, 0x11, 0xaa, 0x22]), Some(0));
        assert_eq!(m.find(&[0x01, 0x11, 0xaa, 0x22]), None);

        // `FF ?? AA ??` should anchor on `0xAA` at offset 2.
        let m_ff = Fixed::masked(&[
            atom(0xff, 0xff),
            atom(0x00, 0x00),
            atom(0xaa, 0xff),
            atom(0x00, 0x00),
        ]);
        assert_eq!(m_ff.anchor_offset, 2);
        assert_eq!(m_ff.anchor.needle(), &[0xaa]);

        // `00 00 ?? AA` should anchor on `0xAA` rather than all-zero `00 00`.
        let m_zz = Fixed::masked(&[
            atom(0x00, 0xff),
            atom(0x00, 0xff),
            atom(0x00, 0x00),
            atom(0xaa, 0xff),
        ]);
        assert_eq!(m_zz.anchor_offset, 3);
        assert_eq!(m_zz.anchor.needle(), &[0xaa]);
        assert_eq!(m_zz.find(&[0x00, 0x00, 0x99, 0xaa]), Some(0));

        // `00 00 00 ?? AA` and `FF FF ?? AA` prefer `0xAA` over arbitrary-length
        // all-zero / all-0xFF runs.
        let m_zzz = Fixed::masked(&[
            atom(0x00, 0xff),
            atom(0x00, 0xff),
            atom(0x00, 0xff),
            atom(0x00, 0x00),
            atom(0xaa, 0xff),
        ]);
        assert_eq!(m_zzz.anchor_offset, 4);
        assert_eq!(m_zzz.anchor.needle(), &[0xaa]);

        let m_ffff = Fixed::masked(&[
            atom(0xff, 0xff),
            atom(0xff, 0xff),
            atom(0x00, 0x00),
            atom(0xaa, 0xff),
        ]);
        assert_eq!(m_ffff.anchor_offset, 3);
        assert_eq!(m_ffff.anchor.needle(), &[0xaa]);

        // `00 AA ?? BB` keeps 2-byte `00 AA` because it contains a rare byte.
        let m_mixed = Fixed::masked(&[
            atom(0x00, 0xff),
            atom(0xaa, 0xff),
            atom(0x00, 0x00),
            atom(0xbb, 0xff),
        ]);
        assert_eq!(m_mixed.anchor_offset, 0);
        assert_eq!(m_mixed.anchor.needle(), &[0x00, 0xaa]);
    }
}
