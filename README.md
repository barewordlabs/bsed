<p align="center">
  <img src="docs/assets/bsed-banner.svg" alt="bsed — ripgrep + sed + xxd + bsdiff for compiled binaries" width="100%" />
</p>

<p align="center">
  <a href="https://github.com/barewordlabs/bsed/actions/workflows/ci.yml"><img src="https://github.com/barewordlabs/bsed/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-Apache_2.0-blue.svg" alt="License: Apache-2.0" /></a>
  <img src="https://img.shields.io/badge/ISAs-8_built--in_+_17_opt--in-f59e0b.svg" alt="8 Built-in + 17 Opt-in ISA Families" />
  <img src="https://img.shields.io/badge/unsafe-forbid-10b981.svg" alt="forbid(unsafe_code)" />
  <img src="https://img.shields.io/badge/MSRV-1.94-slate.svg" alt="MSRV 1.94" />
</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#60-second-quickstart">60-Second Quickstart</a> ·
  <a href="#how-it-works">How It Works</a> ·
  <a href="#built-in--opt-in-processor-families">Architectures</a> ·
  <a href="#documentation">Documentation</a> ·
  <a href="#embed-in-rust">Embed in Rust</a>
</p>

---

**Stop chaining `xxd`, `grep -ab`, `objdump`, `python -c`, `dd`, and a prayer.**

**`bsed`** is a fast, single-binary Rust CLI and embeddable library for searching, inspecting, extracting, diffing, and safely patching binary files. It speaks **hex & nibble masks**, **literal strings**, **byte regexes**, **typed length-prefixed binary records**, and **live assembly templates** (8 mainstream processor families built in, plus 17 more opt-in from source) — with ANSI color output, rustc-style syntax diagnostics, zero runtime dependencies, constant-memory streaming, and checked atomic writes.

---

## Install

```sh
# macOS & Linux (Homebrew — prebuilt static binary, zero compilation)
brew install barewordlabs/tap/bsed

# Windows (Scoop)
scoop bucket add barewordlabs https://github.com/barewordlabs/scoop-bucket
scoop install bsed

# Windows (Winget)
winget install BarewordLabs.bsed

# Linux (.deb, .rpm, and static musl .tar.gz for x86_64 & arm64)
# Download from https://github.com/barewordlabs/bsed/releases

# Prebuilt binary via cargo-binstall
cargo binstall bsed-cli

# Build from source via crates.io
cargo install --locked bsed-cli

# Or install all 25 processor families from GitHub source (installs `bsed-all`)
cargo install --git https://github.com/barewordlabs/bsed bsed-all-isas
```

Get started immediately in your terminal with the built-in cheatsheet or enable shell completions (`bash`, `zsh`, `fish`, `powershell`, `elvish`):

```sh
bsed cheatsheet
bsed completions zsh > "${fpath[1]}/_bsed"
```

---

## 60-Second Quickstart

Every command below is **100% self-contained** — copy and paste straight into your terminal with no external fixtures required.

<p align="center">
  <img src="docs/assets/bsed-demo.svg" alt="Verified Bsed CLI quickstart session" width="100%" />
</p>

### 1. Rewrite ARM64 machine code in a Unix pipe

```sh
printf '21040091' | bsed undump -p | \
  bsed run --asm -e 'add x1, x1, #1 => add x1, x1, #2' -o - | \
  bsed dump -p
# 21080091
```

Bsed infers `arm64` from the instruction syntax alone, matches `add x1, x1, #1` (`21040091`), re-encodes `add x1, x1, #2` (`21080091`), and streams it cleanly through `stdin`/`stdout`.

### 2. Search compiled code with register captures — then patch safely

Create a tiny 8-byte x86-64 blob (`nop; add ecx, 1; add edx, 1; ret`), search for any 32-bit register following `add ecx, 1`, and preview a rewrite that **reuses whichever register matched `$r`**:

```sh
printf '9083c10183c201c3' | bsed undump -p > app.bin

# Capture the register into $r
bsed --asm --arch x86_64 'add ecx, 1; add $r:gpr32, 1' app.bin --captures
# app.bin:0x00000001: 83c10183c201 {"r":{"assembly_text":"edx","assembly_type":"x86_64.gpr32",...}}

# Preview the rewrite (nothing is written until you pass -o or -i)
bsed patch app.bin --asm --arch x86_64 \
  --find    'add ecx, 1; add $r:gpr32, 1' \
  --replace 'add ecx, 2; add $r, 2'
# <command-line>: 1 match, 1 edit
# 0x00000001: 83c10183c201 -> 83c10283c202

# Apply to a new file
bsed patch app.bin --asm --arch x86_64 \
  --find    'add ecx, 1; add $r:gpr32, 1' \
  --replace 'add ecx, 2; add $r, 2' \
  -o patched.bin
```

### 3. Parse & extract length-prefixed binary records inline

```sh
printf '\x00\x00RC\x05hello\xffRC\x05world' > records.bin

# Match ASCII magic "RC", decode 1-byte length `n`, capture exactly `n` bytes
bsed '"RC":ascii n=u8 payload=??#{n.value}' records.bin --captures

# Extract only the payload bytes
bsed extract '"RC":ascii n=u8 payload=??#{n.value}' records.bin --select payload
# helloworld
```

### 4. Diff binaries into checked, reversible JSON patch plans

```sh
# Emit a self-verifying JSON patch (records before/after hex + file sizes)
bsed diff app.bin patched.bin --patch -o changes.json

# Replay forward — fails cleanly if the target doesn't match `before` bytes
bsed apply app.bin -f changes.json -o copy.bin

# Undo back to the exact original bytes
bsed apply copy.bin -f changes.json --reverse -o restored.bin
cmp app.bin restored.bin && echo "exact match"
```

### 5. Search trees by hex masks, ASCII/Unicode literals, or byte regexes

```sh
# Recursive directory search (honors .gitignore like ripgrep)
bsed '50 4b 03 04' downloads/ -g '*.zip'
bsed 'ab ?? c? ?4' firmware/ -C 8
bsed '"CreateFileW":utf16le' binaries/ -g '*.exe'
bsed --literal VERSION --byte-regex 'build-[0-9]+' assets/ --json
```

---

## How It Works

<p align="center">
  <img src="docs/assets/bsed-pipeline.svg" alt="Bsed streaming architecture pipeline" width="100%" />
</p>

### What Bsed replaces

| Old one-liner soup | With `bsed` |
| --- | --- |
| `grep -abo` / `xxd \| grep` across trees | `bsed 'ab ?? c? ?4' firmware/ -C 8` (parallel, gitignore-aware, nibble masks, NUL-safe) |
| `readelf -S` / `otool -l` / `nm` / `strings` | `bsed info app --symbols` / `bsed strings firmware.bin --vma` (ASCII + UTF-16LE in one pass) |
| `objdump -d` / Keystone Python script | `bsed disasm --symbol main app` / `bsed asm --classes --arch arm64` |
| `objdump \| grep` + binary patch script | `bsed patch app.bin --asm --find 'add $r:gpr32, 1' --replace 'add $r, 2' --disasm` |
| `python3 -c 'struct.unpack(...)'` throwaways | `bsed extract '<52 43> n=u8 payload=??#{n.value}' records.bin --select payload` |
| `xxd` + `xxd -r` | `bsed dump --vma 0x402000 -l 64 img.bin` / `bsed undump` (hex + addressed bits) |
| `dd conv=notrunc` (hope you got the offset right) | `bsed patch img.bin --asm --at 0x20 --expect-bytes 21040091 --nop -o out.bin` |
| `objdump \| diff -u` / `bsdiff` | `bsed diff old.bin new.bin --section .text --disasm` / `--patch` (SHA-256 checked, reversible with `--reverse`) |

Every write command **previews by default**, validates `--expect-bytes` and match counts before touching disk, streams in bounded memory on multi-GB images, and publishes atomically while preserving file permissions.

---

## Built-In & Opt-In Processor Families

`bsed` ships zero-dependency, template-only instruction codecs — pure decode/encode/template tables with zero GPL code and zero external runtime libraries.

Prebuilt releases and crates.io include the **8 mainstream processor families** by default for fast downloads and small binaries; **17 additional families** stay in source via `bsed-all-isas` (`cargo install --git https://github.com/barewordlabs/bsed bsed-all-isas`):

| Tier | `--arch` families |
| --- | --- |
| **Built-in default (8 families)** | `x86` / `x86_16` / `x86_64`, `arm32` / `arm32eb` / `thumb` / `thumbeb` (A32 + Thumb-16/Thumb-2), `arm64` / `arm64e`, `riscv32` / `riscv64` (+ RVV `gcv`, `gc`/`i`/`ic`/`im`/`imac`/`imc`/`g`), `wasm32` / `wasm64`, `mips32` / `mips64` (+ `r2`/`r6`/`micromips`/`mips16`, ABI registers, BE & LE), `powerpc32` / `powerpc64` (FPU/AltiVec/VSX, BE & LE), `bpfel` / `bpfeb` (eBPF) |
| **Opt-in from source (+17 families via `bsed-all-isas` / `bsed-all`)** | `sparc32`/`sparc64` (`v9-all`/`v8`), `loongarch32`/`loongarch64` (F/D/LSX/LASX), `systemz` (`s390x`), `hexagon`, `xtensa` (`esp32`/`esp32s2`/`esp32s3`/`esp8266`), `tricore`, `v850`/`rh850`, `arc32`/`arc32be`, `avr`, `msp430`, `mcs51` (`8051`), `pic`/`dspic`, `mos6502`, `w65c816`, `z80`/`gbz80`, `ebc`, `amdgpu` |

When an instruction sequence is valid in more than one ISA (e.g., `nop`), `bsed` automatically inspects **ELF, Mach-O (including universal/fat binaries), PE/COFF, UEFI TE, and WebAssembly** headers to break the tie.

See the complete target, alias, alignment, and syntax table in [**docs/assembly.md**](docs/assembly.md), codec provenance and local LLVM oracle verification in [**docs/verification.md**](docs/verification.md), or run `bsed asm --list` and `bsed cheatsheet asm` / `bsed cheatsheet tips` in your terminal.

---

## Documentation

| Guide | What it covers |
| --- | --- |
| [**CLI Reference**](docs/cli.md) | Every subcommand (`search`, `extract`, `info`, `strings`, `asm`, `disasm`, `dump`, `undump`, `diff`, `apply`, `patch`, `run`, `check`, `fmt`, `cheatsheet`, `completions`), `--section`, `--vma`, `--symbol`, `--disasm`, `--nop`, ANSI colors, traversal flags, JSON schemas, and exit codes |
| [**Multi-ISA Assembly Guide**](docs/assembly.md) | `--asm` templates, `$name:class` captures, wildcards, header tie-breaking, and all 8 built-in + 17 opt-in processor families |
| [**Pattern & Rewrite Language**](docs/language.md) | Hex/nibble masks, typed integers (`u8`..`u64le/be`), dynamic repeats (`??#{n.value}`), `where` guards, `.bsed` scripts, libraries, and Rust embedding |
| [**Patching, Diffs & Safety**](docs/patching-and-safety.md) | Preview-by-default, `--expect-bytes`, match-count guards, atomic staging, reversible JSON diffs, and bounded-memory streaming |
| [**Codec Provenance & Verification**](docs/verification.md) | Upstream spec sources (Arm XML, opcodesDB/XED, LLVM TableGen, `wasm-tools`), offline oracle suite, and local `llvm-objdump` / `llvm-mc` cross-checking (`scripts/verify-oracle.py`) |

---

## Embed in Rust

`bsed`'s engine is cleanly split into `#![forbid(unsafe_code)]` crates. Pick only the processor families you need via Cargo features:

```toml
[dependencies]
bsed-lang = "1.2"
bsed-isa  = { version = "1.2", default-features = false, features = ["x86", "arm64"] }
```

```rust
use bsed_isa::register;
use bsed_lang::{assemble_instructions, check_assembly_atom};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    register();
    check_assembly_atom("x86_64", "add $r:gpr32, 1")?;
    let bytes = assemble_instructions("arm64", ["add x1, x1, #1"])?;
    assert_eq!(bytes, [0x21, 0x04, 0x00, 0x91]);
    Ok(())
}
```

### Workspace crates

| Crate | Purpose | License |
| --- | --- | --- |
| `bsed-cli` | Standalone `bsed` binary (`builtin-isa` on by default; disable for custom hosts) | Apache-2.0 |
| `bsed-lang` | Embeddable byte-pattern compiler, streaming matcher, and checked rewriter (zero ISA deps) | Apache-2.0 |
| `bsed-isa` | Open-source `AssemblyBackend` registering the 8 mainstream processor families (per-family feature flags) | Apache-2.0 |
| `bsed-all-isas` | Extended backend and `bsed-all` binary registering all 25 processor families (source-only) | Apache-2.0 |
| `bsed-isa-*` | Focused template-only instruction codec crates (each packaged < 8 MiB for crates.io) | Permissive (MIT / Apache-2.0 / BSD) |

See [NOTICE](NOTICE) for full upstream attributions across all 25 codec families.

---

## License

Bsed (`bsed-lang`, `bsed-isa`, `bsed-cli`) is licensed under the [Apache License, Version 2.0](LICENSE). Vendored `bsed-isa-*` codec crates carry their own permissive licenses (MIT / Apache-2.0 / BSD); see [NOTICE](NOTICE) and each crate's `LICENSE` file.
