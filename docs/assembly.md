# Multi-ISA Assembly Search & Patching (`--asm`)

> **Docs:** [README](../README.md) · [CLI Reference](cli.md) · **Assembly Guide** · [Pattern Language](language.md) · [Patching & Safety](patching-and-safety.md) · [Verification](verification.md)

`bsed` includes built-in, zero-dependency, template-only instruction codecs for **8 mainstream processor families** (`x86`/`x86_16`/`x86_64`, `arm32`/`thumb`, `arm64`/`arm64e`, `riscv`, `wasm`, `mips`, `powerpc`, `ebpf`), with **17 additional processor families** available from source via `cargo install --git https://github.com/barewordlabs/bsed bsed-all-isas` (installs `bsed-all`). You can assemble (`bsed asm`), disassemble (`bsed disasm`), search compiled machine code by instruction sequence (with inline `--disasm` and `--section`), capture registers and immediates, enforce operand equality across adjacent instructions, and rewrite matched sequences — without external assemblers, disassemblers, or Python glue scripts.

---

## Quick syntax reference

Separate adjacent instructions with `;` or newlines. Single-quote arguments in your shell so `$` captures and `#` immediates pass straight to Bsed. Use `//` for line comments.

| Construct | Meaning | Example |
| --- | --- | --- |
| Concrete instruction | Matches exact encoded forms of the instruction | `add x1, x1, #1` |
| Wildcard operand (`_`) | Matches any legal operand in that slot | `mov rax, _` |
| Named capture (`$name`) | Captures the operand; repeating `$name` requires the same operand | `add $r, 1; add $r, 2` |
| Typed capture (`$name:class`) | Restricts capture to an architecture operand class | `add $r:gpr32, 1` |
| Braced capture (`${name:class}`) | Disambiguates adjacent punctuation/identifiers | `${dst:register} = add(${src}, #1)` |
| Multi-instruction sequence | Matches adjacent instructions in stream order | `push rbp; mov rbp, rsp` |
| Inline rewrite (`=>`) | Rewrites matched sequence, reusing captured operands (omit `:class` on the right-hand side) | `add $r:gpr32, 1 => add $r, 2` |

### Examples

```sh
# 1. Find two adjacent x86-64 instructions anywhere in a binary or raw blob
bsed --asm 'add ecx, 1; add edx, 1' app.bin --offsets

# 2. Capture any 32-bit GPR and require the SAME register in the next instruction
bsed --asm --arch x86_64 'add $r:gpr32, 1; add $r, 2' app.bin --captures

# 3. Preview a rewrite that preserves whichever register matched $r
bsed patch app.bin --asm --arch x86_64 \
  --find 'add ecx, 1; add $r:gpr32, 1' \
  --replace 'add ecx, 2; add $r, 2'

# 4. Assemble and patch an exact offset with byte verification
bsed patch firmware.bin --asm --arch arm64 \
  --at 0x1040 --expect-bytes 21040091 \
  --replace 'add x1, x1, #2' -o patched.bin

# 5. Pipeable ARM64 rewrite (prints 21080091)
printf '21040091' | bsed undump -p | \
  bsed run --asm -e 'add x1, x1, #1 => add x1, x1, #2' -o - | \
  bsed dump -p

# 6. Standalone assemble & disassemble (with --section and --base / --at)
bsed asm --arch x86_64 --at 0x1000 'jmp 0x1010'
bsed disasm --section .text -n 16 app
bsed --asm --section .text 'ret' app --disasm
```

---

## Architecture inference & header tie-breaking

When `--arch` is omitted:

1. Bsed compiles your full instruction sequence (including both sides of a rewrite) against its registered ISA codecs.
2. If only one dialect family accepts the syntax (for example `add x1, x1, #1` is uniquely AArch64, `i32.const 42` is uniquely WebAssembly), Bsed selects it automatically — even on raw `stdin` with no file header.
3. If multiple dialects accept the same mnemonic (for example `nop`), Bsed inspects each input's container header once per file:
   - **ELF** (32/64-bit, big & little endian — including `e_machine` and endianness for MIPS, PowerPC, SPARC, LoongArch, ARC, Hexagon, TriCore, V850, SystemZ, eBPF, Xtensa, AVR, MSP430)
   - **Mach-O** (including universal / fat binaries, resolved per slice offset)
   - **PE / COFF & UEFI TE** (`x86`, `x86_64`, `arm32`, `thumb`, `arm64`, `ebc`, `riscv32/64`, `loongarch32/64`)
   - **WebAssembly** (`wasm32` / `wasm64` module headers)
4. If the input has no recognizable header and the syntax is still ambiguous, Bsed prints the candidate architectures and asks you to pass `--arch ARCH`.

Use `--arch ARCH` to force a specific dialect on raw firmware blobs or cross-architecture slices. Use `--syntax-only` to disable header probing and require syntax alone to be unambiguous.

---

## Complete 25-family processor reference

The **8 mainstream families** (`x86`, `arm32`/`thumb`, `arm64`, `riscv`, `wasm`, `mips`, `powerpc`, `ebpf`) are enabled by default in release binaries and on crates.io. The remaining **17 families** are preserved in source via the `bsed-all-isas` workspace crate (`cargo install --git https://github.com/barewordlabs/bsed bsed-all-isas`, providing the `bsed-all` binary).

### Desktop, server & mobile

| Family | Canonical `--arch` targets | Common aliases | Align | Example `--asm` |
| --- | --- | --- | --- | --- |
| **x86 / x86-16 / x86-64** | `x86`, `x86_16`, `x86_64` | `i386`, `i686`, `x86-32`, `x86-16`, `i8086`, `real`, `amd64`, `x64`, `x86-64` | 1 | `add $r:gpr32, 1` |
| **ARM32 / Thumb-2 (A32 / T16 / T32)** | `arm32`, `arm32eb`, `thumb`, `thumbeb` | `arm`, `a32`, `aarch32`, `armv7`, `armv7a`, `armeb`, `thumb2`, `t32`, `t16`, `thumb2eb` | 4 / 2 | `add $dst, $src, #4`, `push {r4, lr}`, `bl .+16`, `add.w r0, r1, #0x100` |
| **ARM64 (A64)** | `arm64`, `arm64e` | `aarch64` | 4 | `add x1, x1, #1` |
| **RISC-V** | `riscv32`, `riscv64` (RVV `gcv` default), `riscv32gc/i/ic/im/imac/imc/g`, `riscv64gc/i/ic/im/imac/imc/g` | `rv32`, `rv64`, `rv32gcv`, `rv64gcv`, `riscv-32`, `riscv-64` | 2 / 4 | `addi a0, a0, 1`, `vadd.vv v1, v2, v3` |
| **PowerPC** | `powerpc32`, `powerpc32le`, `powerpc32-e500`, `powerpc32-booke`, `powerpc64`, `powerpc64le` | `ppc`, `ppc32`, `ppc64`, `ppc64le`, `powerpc` | 4 | `addi r3, r3, 1`, `ld r3, 8(r1)`, `lxvd2x 0, 3, 4` |
| **SPARC** | `sparc32`, `sparc32le`, `sparcv8`, `sparc32-v9`, `sparc64`, `sparc64le`, `sparc64-v9` | `sparc`, `sparcv9`, `sparc32-all`, `sparc64-all` | 4 | `nop` |
| **LoongArch** | `loongarch32`, `loongarch64`, `loongarch32-base`, `loongarch64-base` | `la32`, `la64`, `loongarch` | 4 | `fadd.s $f0, $f1, $f2` |
| **IBM SystemZ** | `systemz` | `s390x`, `s390`, `zarch` | 2 | `nopr %r0` |

### MIPS

All MIPS32/MIPS64 profiles enable MIPS32r2/MIPS64r2 instructions and accept standard ABI register aliases (`$zero`, `$at`, `$v0`–`$v1`, `$a0`–`$a3`, `$t0`–`$t9`, `$s0`–`$s7`, `$k0`–`$k1`, `$gp`, `$sp`, `$fp`, `$ra`) alongside numeric `$0`–`$31`.

| Family | Canonical `--arch` targets | Common aliases | Align | Endianness |
| --- | --- | --- | --- | --- |
| **MIPS32 / MIPS64** | `mips32`, `mips32el`, `mips64`, `mips64el` | `mips`, `mipsbe`, `mipsel`, `mips64be` | 4 | BE / LE (`el`) |
| **MIPS R6** | `mips32r6`, `mips32r6el`, `mips64r6`, `mips64r6el` | — | 4 | BE / LE (`el`) |
| **microMIPS** | `micromips32`, `micromips32el`, `micromips64`, `micromips64el` | `micromips`, `micromipsel` | 2 | BE / LE (`el`) |
| **MIPS16** | `mips16`, `mips16el`, `mips16-64`, `mips16-64el` | `mips16_64`, `mips16_64el` | 2 | BE / LE (`el`) |

### Embedded, automotive & DSP

| Family | Canonical `--arch` targets | Common aliases | Align | Syntax notes / example |
| --- | --- | --- | --- | --- |
| **Hexagon DSP** | `hexagon` | `hexagon32`, `q6` | 4 | Packet braces: `{ nop }`, `{ r0 = #17 }` |
| **Xtensa** | `xtensa`, `esp32`, `esp32s2`, `esp32s3`, `esp8266`, `xtensa-generic`, `xtensaeb`, `xtensaeb-generic` | `xtensael`, `xtensa32`, `xtensa-all`, `xtensabe`, `dc233l`, `de233_fpu`, `dsp3400` | 1 | `nop.n`, `add a2, a3, a4`, `addi a2, a3, 1` |
| **TriCore** | `tricore`, `tricore-pcp` | `tricore32`, `tricore_pcp`, `pcp` | 2 | `nop` |
| **Renesas V850** | `v850` | `v850e`, `v850e1`, `v850e2`, `v850e2v3`, `v850e3v5`, `rh850` | 2 | `nop` |
| **Synopsys ARC** | `arc32`, `arc32be` | `arc`, `arcv2`, `archs`, `arcompact`, `arcbe`, `arceb` | 2 | `nop_s`; supports both `b.d.eq` and `b.eq.d` |
| **AVR** | `avr` | `avr8` | 2 | `nop` |
| **TI MSP430** | `msp430`, `msp430x` | — | 2 | `nop` |
| **Intel 8051 (MCS-51)** | `mcs51`, `mcs80390` | `8051`, `i8051`, `mcs-51`, `80390`, `ds390` | 1 | `nop` |
| **Microchip PIC / dsPIC** | `pic12`, `pic16c5x`, `pic14`, `pic14-enhanced`, `pic17`, `pic18`, `pic24`, `pic24f`, `pic24h`, `dspic`, `dspic30f`, `dspic33e`, `dspic33f` | `pic`, `pic16`, `pic16f`, `pic24e`, `dspic33c` | 2 / 4 | `nop` |

### Retro 8/16-bit

| Family | Canonical `--arch` targets | Common aliases | Align | Example |
| --- | --- | --- | --- | --- |
| **MOS 6502** | `mos6502`, `6502x`, `65sc02`, `65c02`, `w65c02` | `6502` | 1 | `lda #$ff`, `lda $1234`, `nop` |
| **WDC 65C816** | `w65c816`, `w65c816-emulation`, `w65c816-m16x16`, `w65c816-m16x8`, `w65c816-m8x16` | `65816`, `65c816`, `w65816`, `w65c816-m8x8` | 1 | `lda #$ff`, `nop` (64 KiB bank-aware) |
| **Z80 / Game Boy** | `z80`, `z180`, `ez80`, `ez80-adl`, `z80n`, `r800`, `gbz80` | `ez80_adl`, `ez80adl`, `lr35902`, `sm83`, `gameboy` | 1 | `nop`; Z80/Z180 support arbitrary `dd`/`fd` prefix trains |

### Bytecode, kernel & GPU

| Family | Canonical `--arch` targets | Common aliases | Align | Example |
| --- | --- | --- | --- | --- |
| **WebAssembly** | `wasm32`, `wasm64` | `wasm`, `webassembly`, `webassembly32`, `webassembly64` | 1 | `i32.const 42` |
| **eBPF** | `bpfel`, `bpfeb` | `ebpf`, `bpf`, `ebpfbe`, `bpfbe` | 8 | `exit` |
| **EFI Byte Code** | `ebc` | `efi-byte-code`, `efi-bytecode` | 2 | `ret`, `break 0`, `not64 r1, r2` |
| **AMDGPU** | `amdgpu`, plus specific `gfx*` profiles (`gfx900`, `gfx1030`, `gfx1100`, `gfx1200`, …) | `amdgcn`, `gcn`, `rdna` | 4 | `s_nop 0` |

---

## Mixing assembly with byte & structural patterns

Inside a full Bsed pattern or `.bsed` script (without `--asm`), wrap instruction templates in backticks:

```bsed
// Match an ARM64 prologue followed by 4 arbitrary bytes and an explicit constant
`stp x29, x30, [sp, #-16]!` ??#4 <ef be ad de>
```

See [Pattern & Rewrite Language](language.md) for combining backtick assembly atoms with typed integers, `where` predicates, guarded rewrite arms, and pattern libraries, and [Codec Provenance & Verification](verification.md) for upstream specification sources and local LLVM oracle cross-checking.
