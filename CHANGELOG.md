# Changelog

All notable changes to Bsed are documented in this file.

## [1.2.0] - 2026-12-07

### Added
- **World-class assembly & pattern diagnostics**:
  - Pinpoint rustc-style token underlining inside multi-instruction `bsed asm`, `bsed --asm`, `bsed patch --asm`, `bsed run --asm`, and inline `` `...` `` atoms.
  - Smart `"did you mean ..."` mnemonic and operand-class ranking (e.g. `subb` → `sub`, `addii` → `addi`, `$r:gpr99` → `$r:gpr16`/`$r:gpr32`) plus ready-to-paste `try \`...\`` suggestions across all 8 mainstream ISAs.
  - AT&T-vs-Intel dialect detection on x86/x86_64 (`%eax`, `movl`/`movq`/`retq`), `#imm` misuse hints on non-ARM ISAs, cross-ISA register detection (`mov eax, ebx` under `--arch arm32` → `--arch x86_64`), out-of-range register notes (`x99`, `r99`, `a9`), and ISA-specific idioms (`ret` on ARM32 → `bx lr`, gas-style `mov` on eBPF → `r0 = 1`).
  - Automatic target inference from operands or binary headers when `--arch` is omitted and no architecture accepts the input.
  - Actionable hints for backticks under `--asm` and bare hex inside `bsed run -e`.
- **`bsed asm --list` (`--list-archs`, `--json`)**: list all registered target profiles grouped by processor family.
- **Upgraded `bsed cheatsheet`**:
  - Family-grouped active target summary and verified per-ISA syntax quick reference across all 8 mainstream families in `bsed cheatsheet asm`.
  - New `bsed cheatsheet tips` (aliases `errors`, `troubleshooting`) covering the most common syntax gotchas.
- **Universal (fat) Mach-O `--section` support**: `bsed disasm`, `bsed search`, `bsed patch`, and `bsed run` now resolve named sections and VMAs inside universal Mach-O binaries (honoring `--arch` to select a slice, or defaulting cleanly to the host/first slice).
- **Generic host-embedding API in `bsed-lang`**: added `parse_at_offset_before_declarations` on `BsedSource` and `BsedSyntaxSession` so embedders supply their own host declaration prefixes cleanly.

### Fixed
- **ARM32 / Thumb-2 assembler correctness**: resolved all 5 silent mis-encodings (`Rdn`/`Rt2` field-overlap check, `bfi`/`ubfx`/`sbfx` bitfield width transform, `ldrd`/`strd` `Rt2 = Rt + 1` even-register check, unconditional `cond = 0xe` AL encoding on `bkpt`/`hlt`/`hvc`/`crc32*`/`vjcvt`, omitted `dmb`/`dsb` barrier default `sy`), plus missing register-shifted memory (`[r1, r2, lsl #2]`), `cpsr`/`apsr` aliases, and VFP register lists (`vpush`/`vpop`/`vldm`/`vstm`).
- **Release packaging & license metadata**: included `bsed-isa-arm` in `THIRD-PARTY-LICENSES` release archives, parenthesized `MIT AND (Apache-2.0 WITH LLVM-exception)` SPDX metadata in `bsed-isa-amdgpu`, and scrubbed internal generator references from `NOTICE`, `CONTRIBUTING.md`, docs, and crate manifests.

### Performance
- **Zero-copy packed ISA tables & deduplicated operand slices**: eliminated `LazyLock`/`Box::leak` heap materialization in `bsed-isa-arm64`, `bsed-isa-arm`, `bsed-isa-arc32*`, and `bsed-isa-amdgpu`, shrinking the release binary by ~6.9 MiB (`33.8 MiB → 26.9 MiB`) and cutting ARM64 cold-start memory delta by ~86% (`+24.4 MiB → +3.3 MiB`) and latency by ~65% (`32.4 ms → 11.3 ms`).

## [1.1.0] - 2026-12-02

### Added
- Built-in **ARM32 / Thumb / Thumb-2** support (`arm32`, `arm32eb`, `thumb`, `thumbeb`) in default `bsed` builds, bringing built-in mainstream ISA coverage to 8 processor families.
- `bsed asm` and `bsed disasm` subcommands, `--section` container section resolution (ELF, Mach-O, PE), and inline `--disasm` search output.

## [1.0.0] - 2026-12-02

### Added
- Initial public release of `bsed`, `bsed-lang`, `bsed-isa`, and `bsed-all-isas`: fast hex/nibble/text/regex/structural binary search, extraction, hex/bit dump & undump, checked preview-by-default patching, reversible SHA-256 binary diffs, and multi-ISA assembly templates.
