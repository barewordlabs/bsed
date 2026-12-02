//! Vendored mkasm template-only v850 instruction codec.
#![forbid(unsafe_code)]
#![allow(dead_code, unused_imports, clippy::all, clippy::pedantic)]

#[rustfmt::skip]
mod codec;
pub use codec::*;
