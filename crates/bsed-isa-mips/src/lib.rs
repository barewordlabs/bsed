//! Vendored mkasm template-only MIPS instruction codecs.
#![forbid(unsafe_code)]
#![allow(dead_code, unused_imports, clippy::all, clippy::pedantic)]

#[rustfmt::skip]
pub mod mips32;
#[rustfmt::skip]
pub mod mips64;
#[rustfmt::skip]
pub mod micromips32;
#[rustfmt::skip]
pub mod micromips64;
#[rustfmt::skip]
pub mod mips16;
#[rustfmt::skip]
pub mod mips16_64;
