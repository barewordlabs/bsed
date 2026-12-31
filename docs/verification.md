# Codec Provenance & Oracle Verification

> **Docs:** [README](../README.md) · [CLI Reference](cli.md) · [Assembly Guide](assembly.md) · [Pattern Language](language.md) · [Patching & Safety](patching-and-safety.md) · **Verification**

A binary search and patching tool is only as trustworthy as its instruction codecs. A single wrong opcode bit, misaligned immediate, or truncated instruction length can miss a match or silently corrupt a patched binary.

`bsed` does not ship hand-written ad-hoc decoders. Every `bsed-isa-*` crate is generated directly from authoritative upstream architecture specifications, validated upstream against independent reference assemblers and disassemblers (LLVM, GNU binutils, `wasm-tools`), and backed by offline golden oracle tests plus a zero-dependency local verifier you can run against your own binaries in seconds.

---

## 1. Upstream Specification Sources

All 25 processor families (8 built-in by default + 17 opt-in via `bsed-all-isas`) are generated from pinned, permissively licensed upstream machine-readable definitions — never scraped from prose manuals and never containing GPL code:

| Built-in family | Upstream specification source | Independent reference oracle |
| --- | --- | --- |
| **x86 / x86-16 / x86-64** | [opcodesDB](https://github.com/MahdiSafsafi/opcodesDB) v3 JSON (Intel XED metadata; 3,509 encoding records, 7,289 syntax forms) | LLVM MC 22.1.8 & Apple Clang 21.0.0 |
| **ARM64 (A64)** | Arm Exploration Tools XML (`ISA_A64_xml_A_profile-2026-06`) | LLVM MC 22.1.8 (4,618 / 4,618 LLVM-recognized encodings byte-identical; 4,573 / 4,573 disasm spellings) |
| **ARM32 / Thumb-2** | Arm Exploration Tools XML (`ISA_AArch32_xml_A_profile-2026-06`, A32 + T16 + T32) | LLVM MC 22.1.8 |
| **RISC-V (RV32/64 + C + V)** | `riscv-opcodes` canonical opcode tables | LLVM MC 22.1.8 |
| **WebAssembly (`wasm32`/`wasm64`)** | Bytecode Alliance `wasm-tools` `0.262.0` opcode grammar (`626` opcodes including SIMD, Threads, GC, multi-memory) | `wasm-tools` (`wat` / `wasmparser`) |
| **MIPS (32/64, R2, R6, microMIPS, MIPS16)** | LLVM 22.1.8 resolved TableGen records | LLVM MC 22.1.8 |
| **PowerPC (32/64, FPU, AltiVec, VSX)** | LLVM 22.1.8 resolved TableGen records | LLVM MC 22.1.8 |
| **eBPF (`bpfel` / `bpfeb`)** | LLVM 22.1.8 resolved TableGen records | LLVM MC 22.1.8 |

The 17 opt-in source families in `bsed-all-isas` follow the same discipline: LLVM 22.1.8 TableGen (`amdgpu`, `avr`, `hexagon`, `loongarch`, `msp430`, `sparc`, `systemz`, `xtensa`), Ghidra SLEIGH / Sony ARCv2_Ghidra (`arc32`, `mcs51`, `pic`, `tricore`, `v850`), Tensilica core overlays (`xtensa`), EDK2 (`ebc`), and MAME / cc65 (`mos6502`, `w65c816`, `z80`). See [NOTICE](../NOTICE) for full attributions and licenses.

---

## 2. Offline CI Oracle Suite

Every PR and release runs the offline golden oracle integration suite in [`crates/bsed-isa/tests/oracle_corpus.rs`](../crates/bsed-isa/tests/oracle_corpus.rs) with zero external tools required:

```sh
cargo test --locked -p bsed-isa --test oracle_corpus
```

Across all 8 built-in ISA families (`x86_64`, `x86`, `x86_16`, `arm64`, `arm32`, `arm32eb`, `thumb`, `thumbeb`, `riscv64`, `riscv32`, `mips32`, `mips32el`, `mips64`, `mips32r6`, `powerpc64`, `powerpc64le`, `powerpc32`, `wasm32`, `wasm64`, `bpfel`, `bpfeb`), the suite verifies:

1. **Exact byte assembly** (`parse_template_at` + `encode`) including PC-relative branches/calls/loads at non-zero VMAs (`call`, `bl`, `adrp`, `jal`, `beq`, `b.eq`, RIP-relative loads), x86 32-bit native `rel32` without `0x66` operand-size overrides, ARM32/Thumb-2 mixed 16/32-bit and big-endian forms, RISC-V compressed (`C`) and vector (`V`) forms, WebAssembly WAT `memarg`/multi-memory/`v128.const`/`i8x16.shuffle`, and eBPF 32-bit vs 64-bit register encodings.
2. **Exact instruction-length decoding & VMA-resolved disassembly** (`template_instruction_len` and `describe_instruction_at`).
3. **Zero false negatives in SIMD prefilters** (`could_match`, `first_bytes`, and `start_byte_filter`) so fast scanning can never skip a matching encoding.
4. **Parameterized `$hole` capture, round-trip re-encoding, and negative lookalike rejection** across every family (e.g., `$r:gpr64` excluding `sp` on ARM64 SP slots, `w0 = w1` preserving `GPR32` class on eBPF, width mismatches on x86-64).

---

## 3. Verify `bsed` Locally Against Your Own Binaries

You do not need to take CI's word for it. [`scripts/verify-oracle.py`](../scripts/verify-oracle.py) (Python 3 standard library only) cross-checks `bsed disasm --json` instruction-by-instruction against your machine's installed `llvm-objdump` on any real compiled binary (ELF, Mach-O, universal/fat Mach-O, or PE):

```sh
# Verify bsed against system llvm-objdump on /bin/ls (macOS or Linux)
python3 scripts/verify-oracle.py --binary /bin/ls

# Verify both slices of a universal macOS binary
python3 scripts/verify-oracle.py --binary /bin/ls --arch arm64e
python3 scripts/verify-oracle.py --binary /bin/ls --arch x86_64

# Verify bsed on its own release binary (~100k+ real instructions)
python3 scripts/verify-oracle.py --bsed target/release/bsed --binary target/release/bsed

# If `llvm-mc` is installed, also run bidirectional multi-ISA assembly byte checks
python3 scripts/verify-oracle.py --llvm-mc
```

The verifier reports exact counts and percentages for:
- **Instruction boundary / length sync**: every instruction starts at the exact same VMA and consumes the exact same byte length as `llvm-objdump` (catching any stream desynchronization).
- **Raw byte sync**: `bsed` and `llvm-objdump` resolve the exact same section offsets and slice bytes.
- **Valid decode agreement**: every instruction `llvm-objdump` decodes as valid is also decoded cleanly by `bsed`.

Exit code is `0` only on 100% agreement, and `1` if any mismatch is found.

---

## 4. Honest Boundaries & Non-Goals

Knowing what a tool intentionally does *not* do is part of trusting it:

- **Template-only codecs, not a full toolchain assembler**: `bsed` encodes and matches single instructions and instruction sequences with typed `$name:class` captures, wildcards, and VMA-aware PC-relative addresses. It does not implement linker relocations, assembler directives (`.globl`, `.data`, `.align`), macro expansion, or DWARF symbol resolution.
- **Canonical disassembly syntax**: `bsed disasm` renders instructions in each codec's canonical spelling (Intel syntax on x86, lowercase mnemonics on ARM64, standard WAT on WebAssembly). Spelling details like hex vs decimal immediates or alias selection can legitimately differ from `llvm-objdump`'s default AT&T or platform-specific formatting while representing identical machine-code bytes — which is why `scripts/verify-oracle.py` checks byte-level boundaries, raw bytes, and decode validity rather than brittle string equality.
- **Zero `unsafe` code**: Every crate in the workspace (`bsed-lang`, `bsed-isa`, `bsed-all-isas`, `bsed-cli`, and every `bsed-isa-*` codec crate) enforces `#![forbid(unsafe_code)]`, eliminating memory-safety bugs when decoding untrusted or malformed binary streams.
