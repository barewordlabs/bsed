# bsed-lang

Programmable byte-pattern compiler, matcher, and checked binary rewriter in pure Rust (Apache-2.0).

`bsed-lang` powers the [`bsed`](https://github.com/barewordlabs/bsed) CLI and the [Splice](https://barewordlabs.com) reverse-engineering platform. It has zero ISA dependencies by default; hosts that want backtick assembly atoms (`--asm` / `` `add $r:gpr32, 1` ``) register an [`AssemblyBackend`] — such as the open-source [`bsed-isa`](https://crates.io/crates/bsed-isa) crate.

## Capabilities

- Exact hex bytes, nibble masks (`ab ?? c? ?4`), wildcards, and bounded repetitions
- Typed scalar captures (`u8`, `u16le`, `u32be`, `i64le`, ...) with `where { ... }` guards and length-prefixed dynamic payloads (`n=u8 payload=??#{n.value}`)
- Composable pattern libraries, checked rewrite rules (`FIND => REPLACEMENT`), width/cardinality policies, and atomic file rewriting
- Pluggable multi-ISA instruction templates with typed register/immediate holes and relocation-aware encoding

## Documentation

Full CLI and language documentation lives at <https://github.com/barewordlabs/bsed/blob/main/docs/cli.md>.

## License

Licensed under the Apache License, Version 2.0.
