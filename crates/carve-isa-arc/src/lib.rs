//! Facade crate re-exporting Carve's template-only ARC32 (LE/BE) codecs.
#![forbid(unsafe_code)]

pub use carve_isa_arc32 as arc32;
pub use carve_isa_arc32be as arc32be;
