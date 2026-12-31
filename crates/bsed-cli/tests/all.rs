//! Command-line tests execute the standalone binary with real files and pipes.
#[cfg(feature = "builtin-isa")]
#[path = "builtin_isa.rs"]
mod builtin_isa;
#[path = "checked_workflows.rs"]
mod checked_workflows;
#[path = "cli.rs"]
mod cli;
#[path = "color.rs"]
mod color;
#[path = "diagnostics.rs"]
mod diagnostics;
#[path = "header_search.rs"]
mod header_search;
#[path = "offset_writes.rs"]
mod offset_writes;
#[path = "pattern_writes.rs"]
mod pattern_writes;
#[path = "regressions.rs"]
mod regressions;
#[path = "run_bounded.rs"]
mod run_bounded;
#[cfg(feature = "builtin-isa")]
#[path = "workbench.rs"]
mod workbench;
#[path = "workflows.rs"]
mod workflows;
