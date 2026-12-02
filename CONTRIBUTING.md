# Contributing to Carve

Thank you for your interest in contributing to Carve.

## Development setup

Carve is a standard Cargo workspace (MSRV 1.94, `#![forbid(unsafe_code)]`):

```sh
cargo test -p carve-lang --lib --test all
cargo test -p carve-isa --lib
cargo test -p carve-cli --test all
cargo fmt -p carve-lang -p carve-isa -p carve-cli -- --check
cargo clippy -p carve-lang -p carve-isa -p carve-cli --all-targets -- -D warnings
```

## Generated instruction codecs

The `crates/carve-isa-*` crates are generated from permissive upstream ISA
specifications using [mkasm](https://github.com/bryanmatteson/mkasm) with
`--surface template` and regenerated via `tools/regenerate-codecs.sh`. Please
do not hand-edit generated codec files; submit generator fixes upstream to
`mkasm` and regenerate the affected family.

## Licensing

Contributions to `carve-lang`, `carve-isa`, and `carve-cli` are licensed under
the [Apache License, Version 2.0](LICENSE). Please do not introduce GPL/LGPL
dependencies or copyleft codec corpora into this repository.
