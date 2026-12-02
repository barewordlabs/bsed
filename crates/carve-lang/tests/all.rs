//! One test binary for this package.
//!
//! Each file in `tests/` used to be its own crate and its own linked
//! executable. They are modules of this one binary instead, so the libraries
//! are linked once and generic code is instantiated once. Run one file's
//! tests with `cargo test -p carve-lang --test all <file>::`.
//!
//! A `#[path]` module owns its directory like a crate root, so a file's own
//! `mod support;` still finds `tests/support`.

#[path = "adversarial.rs"]
mod adversarial;
#[path = "host_values.rs"]
mod host_values;
#[path = "relocation_reference.rs"]
mod relocation_reference;

/// A test file that is not listed above is never compiled, and so never runs.
#[test]
fn every_test_file_is_a_module_of_this_binary() {
    let source = include_str!("all.rs");
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut missing = Vec::new();
    for entry in std::fs::read_dir(directory).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        let Some(module) = name.strip_suffix(".rs") else {
            continue;
        };
        if module != "all" && !source.contains(&format!("\nmod {module};")) {
            missing.push(name);
        }
    }
    assert!(
        missing.is_empty(),
        "add a module to tests/all.rs for: {missing:?}"
    );
}
