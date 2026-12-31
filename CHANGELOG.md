# Changelog

All notable changes to Bsed are documented in this file.

## [1.3.1] - 2026-12-30

### Fixed
- **Windows positional I/O cursor preservation**: saved and restored the synchronous file handle offset around Windows `seek_read`/`seek_write` in `bsed-cli` and `bsed-lang` so container header / VMA probing via cloned handles never shifts subsequent `search` or redirected-stdin `strings --vma` reads on Windows.
- **Cross-platform CI tests**: gated macOS universal `/bin/ls` slice checks in `bsed-cli` integration tests to `cfg!(target_os = "macos")`.
- **Dependency hygiene**: updated `serde` in `Cargo.lock` off yanked `1.0.229`.

## [1.3.0] - 2026-12-30

### Added
- **Binary workbench subcommands**:
  - `bsed info`: inspect ELF, Mach-O (including universal/fat archives), PE/COFF, and WebAssembly headers, segments/sections, entry points, imports, exports, and symbols with human and `--json` output.
  - `bsed strings`: stream-extract ASCII, UTF-8, and UTF-16LE/BE strings with file offsets, container VMA mapping (`--vma`), `--section` scoping, `--json` output, and parallel directory walking.
- **VMA & symbol addressing across commands**: `--vma` and `--symbol` resolution across `bsed dump`, `bsed disasm`, `bsed search`, `bsed patch`, and `bsed run`, plus assembly-aware section diffing (`bsed diff --section ... --disasm`) with instruction-boundary snapping and checked forward/reverse patching.
- **Offline oracle corpus & local verifier**: added `bsed-isa`'s `oracle_corpus` integration suite covering all 8 mainstream ISA families, [`docs/verification.md`](docs/verification.md), and [`scripts/verify-oracle.py`](scripts/verify-oracle.py) for local `llvm-objdump` / `llvm-mc` cross-checking.

### Fixed
- **Container & binary hardening**: fail closed on malformed Mach-O `sizeofcmds`, truncated WebAssembly sections, universal Mach-O missing slices, and single-arch container mismatches; resolve Mach-O `LC_MAIN` entry points and `LC_DATA_IN_CODE` jump tables cleanly during disassembly; eliminate duplicated path prefixes in `ENOENT`/`EACCES` diagnostics.
- **Release pipeline integrity**: hardened `.github/workflows/release.yml` to fail closed if package-manager publication tokens are missing (unless `ALLOW_INCOMPLETE_RELEASE=true`), and gated `bsed-lang`'s `test-instrumentation` behind an opt-in feature rather than default builds.

### Performance
- **Zero-allocation streaming hot paths**: introduced inline small-buffer `CaptureMap`, streaming `visit_matches` / `visit_match_spans`, reusable scratch buffers, and zero-allocation encoders across `bsed-lang`, `bsed-isa`, and `bsed-cli`, achieving `+0` streaming heap allocations across `dump`, `strings`, `disasm`, `search`, `patch`, and `run`.
- **Hardware-floor startup, RSS, and throughput**:
  - Packed static pointer tables in `bsed-isa-x86`, `bsed-isa-riscv`, `bsed-isa-powerpc`, `bsed-isa-mips`, `bsed-isa-arm64`, and `bsed-isa-arm` into pure `__TEXT.__const` binary `.tbl`/`.utf8` blobs, cutting Mach-O dyld rebase fixups by **94.4%** (`512,683 → 28,870`), `__DATA_CONST` by **95.6%** (`13.06 MiB → 0.58 MiB`), startup instructions by **3.9×** (`92.6M → 23.7M`), and startup RSS by **5.7×** (`16.5 MiB → 2.9 MiB`), with a ~**21 MiB** release binary.
  - Made the `bsed-isa-x86` assembler catalog lazy per opcode group (>2× lower first-query latency and footprint) and added direct `decode_len` / `decode_first_into` paths (`3.2×` faster x86-64 disassembly).
  - Added 8-byte SWAR scanning and direct 64 KiB chunked formatters in `bsed dump` (**10.3×** fewer instructions) and `bsed strings` (**7.9×** fewer instructions for ASCII, **3.8×** for default ASCII+UTF-16LE).
  - Added precompiled `FastCand` constant-time ARM64 bitfield match/encode, stack-slice matching, and direct asm-to-asm rewrite emission in `FileRewrite`, delivering **11.4×** faster ARM64 assembly search (`-c`) and **4.6×** faster ARM64 assembly rewriting (`run --all`).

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
- **Packed binary ISA tables & deduplicated operand slices**: moved generated decoders and encoders in `bsed-isa-arm64` and `bsed-isa-arm` to zero-copy `include_bytes!`/`include_str!` views and packed large nested syntax tables (`FORMS`, `OPERANDS_POOL`, `MNEMONICS`) in `bsed-isa-arm64`, `bsed-isa-arm`, `bsed-isa-arc32*`, and `bsed-isa-amdgpu` into deduplicated binary `.tbl` pools, shrinking the release binary by ~6.9 MiB (`33.8 MiB → 26.9 MiB`) and cutting ARM64 cold-start memory delta by ~86% (`+24.4 MiB → +3.3 MiB`) and latency by ~65% (`32.4 ms → 11.3 ms`).

## [1.1.0] - 2026-12-02

### Added
- Built-in **ARM32 / Thumb / Thumb-2** support (`arm32`, `arm32eb`, `thumb`, `thumbeb`) in default `bsed` builds, bringing built-in mainstream ISA coverage to 8 processor families.
- `bsed asm` and `bsed disasm` subcommands, `--section` container section resolution (ELF, Mach-O, PE), and inline `--disasm` search output.

## [1.0.0] - 2026-12-02

### Added
- Initial public release of `bsed`, `bsed-lang`, `bsed-isa`, and `bsed-all-isas`: fast hex/nibble/text/regex/structural binary search, extraction, hex/bit dump & undump, checked preview-by-default patching, reversible SHA-256 binary diffs, and multi-ISA assembly templates.
