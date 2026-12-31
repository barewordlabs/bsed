//! Packed x86 text mnemonics table loaded lazily from pure read-only bytes
//! in `__TEXT.__const` (zero dyld rebase fixups at startup).

use std::sync::LazyLock;

use super::TABLES_STR as STR;
const TBL: &[u8] = include_bytes!("../text_mnemonics.tbl");

pub(super) static DATA: LazyLock<Box<[&'static str]>> = LazyLock::new(|| {
    TBL.chunks_exact(6)
        .map(|c| {
            let off = u32::from_le_bytes([c[0], c[1], c[2], c[3]]) as usize;
            let len = u16::from_le_bytes([c[4], c[5]]) as usize;
            &STR[off..off + len]
        })
        .collect::<Vec<_>>()
        .into_boxed_slice()
});
