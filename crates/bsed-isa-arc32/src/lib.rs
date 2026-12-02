//! Vendored mkasm template-only little-endian ARC32 instruction codec.
#![forbid(unsafe_code)]
#![allow(dead_code, unused_imports, clippy::all, clippy::pedantic)]

#[rustfmt::skip]
mod generated;
pub use generated::*;
