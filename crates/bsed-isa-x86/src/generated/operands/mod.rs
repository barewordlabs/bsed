//! Packed x86 operands table loaded lazily from pure read-only bytes in
//! `__TEXT.__const` (zero dyld rebase fixups at startup).

use std::sync::LazyLock;

use super::*;

use super::TABLES_STR as STR;
const STR_IDX: &[u8] = include_bytes!("../operands-str-idx.tbl");
const TBL: &[u8] = include_bytes!("../operands.tbl");

pub(super) static DATA: LazyLock<Box<[OperandSpec]>> = LazyLock::new(|| {
    let strings: Vec<&'static str> = STR_IDX
        .chunks_exact(6)
        .map(|c| {
            let off = u32::from_le_bytes([c[0], c[1], c[2], c[3]]) as usize;
            let len = u16::from_le_bytes([c[4], c[5]]) as usize;
            &STR[off..off + len]
        })
        .collect();
    TBL.chunks_exact(14)
        .map(|c| {
            let u = |o: usize| u16::from_le_bytes([c[o], c[o + 1]]) as usize;
            OperandSpec {
                kind: strings[u(0)],
                symbol: strings[u(2)],
                encoded_in: strings[u(4)],
                data_type: strings[u(6)],
                size: strings[u(8)],
                value: strings[u(10)],
                flags: c[12],
                implicit_base: c[13],
            }
        })
        .collect::<Vec<_>>()
        .into_boxed_slice()
});
