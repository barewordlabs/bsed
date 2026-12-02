# Contributing to Bsed

Thank you for your interest in contributing to Bsed.

## Development setup

Bsed is a standard Cargo workspace (MSRV 1.94, `#![forbid(unsafe_code)]`):

```sh
cargo test -p bsed-lang --lib --test all
cargo test -p bsed-isa --lib
cargo test -p bsed-cli --test all
cargo fmt -p bsed-lang -p bsed-isa -p bsed-cli -- --check
cargo clippy -p bsed-lang -p bsed-isa -p bsed-cli --all-targets -- -D warnings
```

## Generated instruction codecs

The `crates/bsed-isa-*` crates are generated from permissive upstream ISA
specifications using [mkasm](https://github.com/bryanmatteson/mkasm) with
`--surface template` and regenerated via `tools/regenerate-codecs.sh`. Please
do not hand-edit generated codec files; submit generator fixes upstream to
`mkasm` and regenerate the affected family.

## Licensing

Contributions to `bsed-lang`, `bsed-isa`, and `bsed-cli` are licensed under
the [Apache License, Version 2.0](LICENSE). Please do not introduce GPL/LGPL
dependencies or copyleft codec corpora into this repository.
