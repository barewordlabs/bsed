//! Vendored template-only little-endian ARC32 encoding tables.
#![forbid(unsafe_code)]
#![allow(dead_code, unused_imports, clippy::all, clippy::pedantic)]

pub const ROWS: &[u8] = include_bytes!("encodings.tbl");
pub static ENCODING_TEXT: &str = include_str!("encoding-text.utf8");
pub static WIRE_BYTES: &[u8] = include_bytes!("encoding-bytes.tbl");
pub static ENCODING_IDS: std::sync::LazyLock<Vec<(&'static str, usize)>> =
    std::sync::LazyLock::new(|| {
        static NAMES: &str = include_str!("encoding-ids.utf8");
        const ROWS: &[u8] = include_bytes!("encoding-ids.tbl");
        ROWS.chunks_exact(12)
            .map(|r| {
                let off = u32::from_le_bytes([r[0], r[1], r[2], r[3]]) as usize;
                let len = u32::from_le_bytes([r[4], r[5], r[6], r[7]]) as usize;
                let idx = u32::from_le_bytes([r[8], r[9], r[10], r[11]]) as usize;
                (&NAMES[off..off + len], idx)
            })
            .collect()
    });
