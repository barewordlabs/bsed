//! External assembler and linker reference cases for Carve relocations.
//!
//! Every value this test compares against was produced by LLVM's own
//! assembler and linkers and stored beside this test. Nothing
//! here restates a Splice constant back to itself: the instruction bytes come
//! out of objects `llvm-mc` assembled and images `ld.lld`, `ld64.lld`, and
//! `lld-link` linked, and the ABI geometry constants are read straight out of
//! the format-authority sources and compared against what those linkers laid
//! down.
//!
//! Regenerate the reference table with
//! `python3 crates/carve-lang/tests/fixtures/relocation/generate.py`
//! and check it with the same command plus `--check`.

#![allow(dead_code)]

use carve_lang::syntax::parse_rule;
use std::collections::BTreeSet;

include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/relocation/reference_data.rs"
));

const ELF_FILE: &str = "crates/carve-lang/tests/fixtures/relocation/sources/elf-relocation.rs";
const PE_FILE: &str = "crates/carve-lang/tests/fixtures/relocation/sources/pe-relocation.rs";
const ELF_SOURCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/relocation/sources/elf-relocation.rs"
));
const PE_SOURCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/relocation/sources/pe-relocation.rs"
));

/// Read one named `const` declaration out of a format-authority source file.
///
/// This is the binding that makes the reference falsifiable: the ABI geometry
/// lives in another crate as a private constant, so the pinned value is read
/// from its declaration and compared against what a linker actually emitted.
fn cartridge_constant(file: &str, name: &str) -> u64 {
    let source = match file {
        ELF_FILE => ELF_SOURCE,
        PE_FILE => PE_SOURCE,
        other => panic!("the reference pins `{other}`, which this test does not read"),
    };
    let prefix = format!("const {name}: ");
    let mut declarations = source
        .lines()
        .map(str::trim)
        .filter_map(|line| line.strip_prefix(prefix.as_str()));
    let declaration = declarations
        .next()
        .unwrap_or_else(|| panic!("`{file}` no longer declares `{name}`"));
    assert!(
        declarations.next().is_none(),
        "`{file}` declares `{name}` more than once"
    );
    let text = declaration
        .split_once("= ")
        .and_then(|(_, tail)| tail.strip_suffix(';'))
        .unwrap_or_else(|| panic!("`{name}` in `{file}` is not a plain constant declaration"))
        .replace('_', "");
    let parsed = match text.strip_prefix("0x") {
        Some(hexadecimal) => u64::from_str_radix(hexadecimal, 16),
        None => text.parse(),
    };
    parsed.unwrap_or_else(|_| panic!("`{name}` in `{file}` is not a plain integer literal"))
}

/// Ask Carve itself which relocation kinds its closed syntax admits.
fn declared_relocation_kinds() -> BTreeSet<String> {
    let rejected =
        parse_rule("<00> => relocate x86_64 { relocate no_such_kind target `nop` local(done); }")
            .expect_err("an unknown relocation kind must be rejected")
            .to_string();
    let (_, listed) = rejected
        .split_once("relocation kind must be ")
        .unwrap_or_else(|| panic!("Carve no longer names its closed kind set: {rejected}"));
    let kinds: BTreeSet<String> = listed
        .trim_end_matches('.')
        .replace("or ", "")
        .split(',')
        .map(|kind| kind.trim().to_owned())
        .filter(|kind| !kind.is_empty())
        .collect();
    assert!(
        kinds.len() > 1,
        "Carve's closed kind set did not parse: {rejected}"
    );
    kinds
}

#[test]
fn the_reference_covers_every_relocation_kind_carve_admits() {
    let covered: BTreeSet<String> = REFERENCE_ENCODINGS
        .iter()
        .flat_map(|row| row.statements.iter().map(|(kind, _)| (*kind).to_owned()))
        .collect();
    let declared = declared_relocation_kinds();
    let missing: Vec<&String> = declared.difference(&covered).collect();
    assert!(
        missing.is_empty(),
        "these relocation kinds have no external reference row: {missing:?}"
    );
    let unknown: Vec<&String> = covered.difference(&declared).collect();
    assert!(
        unknown.is_empty(),
        "the reference names relocation kinds Carve does not admit: {unknown:?}"
    );
}

#[test]
fn elf_plt_geometry_constants_match_the_linked_shared_objects() {
    assert!(
        !REFERENCE_ELF_IMAGES.is_empty(),
        "the vendored reference snapshot carries no linked ELF images"
    );
    for image in REFERENCE_ELF_IMAGES {
        let header = cartridge_constant(ELF_FILE, image.header_constant);
        let stride = cartridge_constant(ELF_FILE, image.entry_constant);
        let (first, entry_address, _) = image.plt_entries[0];
        assert_eq!(
            header,
            entry_address - image.plt_address,
            "{}: `{}` disagrees with ld.lld, whose first entry `{first}@plt` sits {} bytes \
             past `.plt`",
            image.architecture,
            image.header_constant,
            entry_address - image.plt_address
        );
        for (index, (symbol, address, slot)) in image.plt_entries.iter().enumerate() {
            assert_eq!(
                *address,
                image.plt_address + header + index as u64 * stride,
                "{}: the pinned geometry does not place `{symbol}@plt` where ld.lld did",
                image.architecture
            );
            assert!(
                *slot != 0,
                "{}: `{symbol}` has no jump-slot address",
                image.architecture
            );
        }
        let count = image.plt_entries.len() as u64;
        assert_eq!(
            image.plt_size,
            header + count * stride,
            "{}: the pinned geometry does not account for ld.lld's whole `.plt`",
            image.architecture
        );
        assert_eq!(
            cartridge_constant(ELF_FILE, image.jump_slot_constant),
            image.jump_slot_type,
            "{}: `{}` is not the type ld.lld wrote into `.rela.plt`",
            image.architecture,
            image.jump_slot_constant
        );
        assert_eq!(
            cartridge_constant(ELF_FILE, image.glob_dat_constant),
            image.glob_dat_type,
            "{}: `{}` is not the type ld.lld wrote into `.rela.dyn`",
            image.architecture,
            image.glob_dat_constant
        );
    }
}

#[test]
fn every_pinned_cartridge_constant_matches_its_linker_derived_value() {
    assert!(
        !REFERENCE_CONSTANTS.is_empty(),
        "the vendored reference snapshot pins no cartridge constants"
    );
    for constant in REFERENCE_CONSTANTS {
        assert_eq!(
            cartridge_constant(constant.file, constant.name),
            constant.value,
            "`{}` in `{}` disagrees with the externally derived value",
            constant.name,
            constant.file
        );
    }
}

#[test]
fn pe_import_and_base_relocation_layout_match_the_linked_images() {
    let dir64 = cartridge_constant(PE_FILE, "IMAGE_REL_BASED_DIR64");
    let absolute = cartridge_constant(PE_FILE, "IMAGE_REL_BASED_ABSOLUTE");
    let writable = cartridge_constant(PE_FILE, "IMAGE_SCN_MEM_WRITE");
    for image in REFERENCE_PE_IMAGES {
        for (index, (symbol, address)) in image.iat_thunks.iter().enumerate() {
            assert_eq!(
                *address,
                image.image_base + image.iat_rva + index as u64 * 8,
                "{}: `{symbol}` is not in lld-link's own IAT at the expected thunk stride",
                image.architecture
            );
        }
        for (type_name, page, entry, reported) in image.base_relocations {
            let expected = match *type_name {
                "DIR64" => dir64,
                "ABSOLUTE" => absolute,
                other => panic!("{}: lld-link emitted `{other}`", image.architecture),
            };
            assert_eq!(
                u64::from(entry >> 12),
                expected,
                "{}: the PE leaf's `{type_name}` code is not what lld-link wrote",
                image.architecture
            );
            assert_eq!(
                page + u64::from(entry & 0x0fff),
                *reported,
                "{}: the PE leaf's block decoding disagrees with llvm-readobj",
                image.architecture
            );
        }
        assert_ne!(
            u64::from(image.writable_characteristics) & writable,
            0,
            "{}: lld-link's `.data` is not writable under the pinned bit",
            image.architecture
        );
        assert_eq!(
            u64::from(image.executable_characteristics) & writable,
            0,
            "{}: lld-link's `.text` is writable under the pinned bit",
            image.architecture
        );
    }
}

#[test]
fn macho_stub_and_chained_import_layout_match_the_linked_dylib() {
    let image = REFERENCE_MACHO_IMAGE;
    // The Mach-O leaf admits only chain format 0 with uncompressed imports.
    // These are the formats ld64.lld actually produced, not restatements of
    // the leaf: a linker that emitted anything else would fail here.
    assert_eq!(
        image.imports_format, 1,
        "ld64.lld emitted a chained-import format the Mach-O leaf rejects"
    );
    assert_eq!(
        image.symbols_format, 0,
        "ld64.lld emitted a chained-symbol format the Mach-O leaf rejects"
    );
    assert_ne!(
        image.stub_stride, 0,
        "ld64.lld left `__stubs` without a stride"
    );
    assert_eq!(
        image.stub_section_size % image.stub_stride,
        0,
        "ld64.lld's `__stubs` is not a whole number of strides"
    );
    assert_eq!(
        image.stub_section_size / image.stub_stride,
        image.stubs.len() as u64,
        "ld64.lld's `__stubs` size does not match its indirect symbol count"
    );
    for (index, (symbol, address)) in image.stubs.iter().enumerate() {
        assert_eq!(
            *address,
            image.stub_section_address + index as u64 * image.stub_stride,
            "the stub stride rule does not place `{symbol}` where ld64.lld did"
        );
    }
    for (symbol, address, word) in image.got_slots {
        let ordinal = image
            .chained_imports
            .iter()
            .find(|(name, _)| name == symbol)
            .unwrap_or_else(|| panic!("`{symbol}` has no chained-fixup import"))
            .1;
        assert_eq!(
            word & 0xff_ffff,
            ordinal,
            "the bind word at {address:#x} does not carry `{symbol}`'s import ordinal"
        );
        assert_eq!(
            word >> 63,
            1,
            "the word at {address:#x} for `{symbol}` is not a chained bind"
        );
    }
}
