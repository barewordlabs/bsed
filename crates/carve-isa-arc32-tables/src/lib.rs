//! Vendored mkasm template-only little-endian ARC32 encoding tables.
#![forbid(unsafe_code)]
#![allow(dead_code, unused_imports, clippy::all, clippy::pedantic)]

#[rustfmt::skip]
mod encoding_ids;

pub const ROWS: &[u8] = include_bytes!("encodings.tbl");
pub static ENCODING_TEXT: &str = include_str!("encoding-text.utf8");
pub static WIRE_BYTES: &[u8] = include_bytes!("encoding-bytes.tbl");
pub static ENCODING_IDS: &[(&str, usize)] = &encoding_ids::DATA;
