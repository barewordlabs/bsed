<p align="center">
  <img src="docs/assets/carve-banner.svg" alt="Carve — ripgrep + sed + xxd + bsdiff for compiled binaries" width="100%" />
</p>

<p align="center">
  <a href="https://github.com/barewordlabs/carve/actions/workflows/ci.yml"><img src="https://github.com/barewordlabs/carve/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-Apache_2.0-blue.svg" alt="License: Apache-2.0" /></a>
  <img src="https://img.shields.io/badge/ISAs-24_families-f59e0b.svg" alt="24 ISA Families" />
  <img src="https://img.shields.io/badge/unsafe-forbid-10b981.svg" alt="forbid(unsafe_code)" />
  <img src="https://img.shields.io/badge/MSRV-1.94-slate.svg" alt="MSRV 1.94" />
</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#60-second-quickstart">60-Second Quickstart</a> ·
  <a href="#how-it-works">How It Works</a> ·
  <a href="#24-built-in-processor-families">24 Architectures</a> ·
  <a href="#documentation">Documentation</a> ·
  <a href="#embed-in-rust">Embed in Rust</a>
</p>

---

**Stop chaining `xxd`, `grep -ab`, `objdump`, `python -c`, `dd`, and a prayer.**

**Carve** is a fast, single-binary Rust CLI and embeddable library for searching, inspecting, extracting, diffing, and safely patching binary files. It speaks **hex & nibble masks**, **literal strings**, **byte regexes**, **typed length-prefixed binary records**, and **live assembly templates across 24 processor families** — with zero runtime dependencies, constant-memory streaming, and checked atomic writes.

---

## Install

```sh
# macOS & Linux (Homebrew — prebuilt binary, zero compilation)
brew install barewordlabs/tap/carve

# Prebuilt binary via cargo-binstall
cargo binstall carve-cli

# Windows (Winget or Scoop)
winget install BarewordLabs.Carve
scoop install carve

# Build from source (crates.io)
cargo install --locked carve-cli
```

Enable shell completions (`bash`, `zsh`, `fish`, `powershell`, `elvish`):

```sh
carve completions zsh > "${fpath[1]}/_carve"
```

---

## 60-Second Quickstart

Every command below is **100% self-contained** — copy and paste straight into your terminal with no external fixtures required.

<p align="center">
  <img src="docs/assets/carve-demo.svg" alt="Verified Carve CLI quickstart session" width="100%" />
</p>

### 1. Rewrite ARM64 machine code in a Unix pipe

```sh
printf '21040091' | carve undump -p | \
  carve run --asm -e 'add x1, x1, #1 => add x1, x1, #2' -o - | \
  carve dump -p
# 21080091
```

Carve infers `arm64` from the instruction syntax alone, matches `add x1, x1, #1` (`21040091`), re-encodes `add x1, x1, #2` (`21080091`), and streams it cleanly through `stdin`/`stdout`.

### 2. Search compiled code with register captures — then patch safely

Create a tiny 8-byte x86-64 blob (`nop; add ecx, 1; add edx, 1; ret`), search for any 32-bit register following `add ecx, 1`, and preview a rewrite that **reuses whichever register matched `$r`**:

```sh
printf '9083c10183c201c3' | carve undump -p > app.bin

# Capture the register into $r
carve --asm --arch x86_64 'add ecx, 1; add $r:gpr32, 1' app.bin --captures
# app.bin:0x00000001: 83c10183c201 {"r":{"assembly_text":"edx","assembly_type":"x86_64.gpr32",...}}

# Preview the rewrite (nothing is written until you pass -o or -i)
carve patch app.bin --asm --arch x86_64 \
  --find    'add ecx, 1; add $r:gpr32, 1' \
  --replace 'add ecx, 2; add $r, 2'
# <command-line>: 1 match, 1 edit
# 0x00000001: 83c10183c201 -> 83c10283c202

# Apply to a new file
carve patch app.bin --asm --arch x86_64 \
  --find    'add ecx, 1; add $r:gpr32, 1' \
  --replace 'add ecx, 2; add $r, 2' \
  -o patched.bin
```

### 3. Parse & extract length-prefixed binary records inline

```sh
printf '\x00\x00RC\x05hello\xffRC\x05world' > records.bin

# Match ASCII magic "RC", decode 1-byte length `n`, capture exactly `n` bytes
carve '"RC":ascii n=u8 payload=??#{n.value}' records.bin --captures

# Extract only the payload bytes
carve extract '"RC":ascii n=u8 payload=??#{n.value}' records.bin --select payload
# helloworld
```

### 4. Diff binaries into checked, reversible JSON patch plans

```sh
# Emit a self-verifying JSON patch (records before/after hex + file sizes)
carve diff app.bin patched.bin --patch -o changes.json

# Replay forward — fails cleanly if the target doesn't match `before` bytes
carve apply app.bin -f changes.json -o copy.bin

# Undo back to the exact original bytes
carve apply copy.bin -f changes.json --reverse -o restored.bin
cmp app.bin restored.bin && echo "exact match"
```

### 5. Search trees by hex masks, ASCII/Unicode literals, or byte regexes

```sh
# Recursive directory search (honors .gitignore like ripgrep)
carve '50 4b 03 04' downloads/ -g '*.zip'
carve 'ab ?? c? ?4' firmware/ -C 8
carve '"CreateFileW":utf16le' binaries/ -g '*.exe'
carve --literal VERSION --byte-regex 'build-[0-9]+' assets/ --json
```

---

## How It Works

<p align="center">
  <img src="docs/assets/carve-pipeline.svg" alt="Carve streaming architecture pipeline" width="100%" />
</p>

### What Carve replaces

| Old one-liner soup | With `carve` |
| --- | --- |
| `grep -abo` / `xxd \| grep` across trees | `carve 'ab ?? c? ?4' firmware/ -C 8` (gitignore-aware, nibble masks, NUL-safe) |
| `objdump \| grep` + Keystone Python script | `carve patch app.bin --asm --find 'add $r:gpr32, 1' --replace 'add $r, 2'` |
| `python3 -c 'struct.unpack(...)'` throwaways | `carve extract '<52 43> n=u8 payload=??#{n.value}' records.bin --select payload` |
| `xxd` + `xxd -r` | `carve dump -s 0x20 -l 64 img.bin` / `carve undump` (hex + addressed bits) |
| `dd conv=notrunc` (hope you got the offset right) | `carve patch img.bin --at 0x20 --expect-bytes 21040091 --replace 'add x1, x1, #2' -o out.bin` |
| `bsdiff` / ad-hoc binary patchers | `carve diff old.bin new.bin --patch \| carve apply old.bin -o copy.bin` (reversible with `--reverse`) |

Every write command **previews by default**, validates `--expect-bytes` and match counts before touching disk, streams in bounded memory on multi-GB images, and publishes atomically while preserving file permissions.

---

## 24 Built-In Processor Families

Carve ships zero-dependency, template-only instruction codecs generated by [mkasm](https://github.com/bryanmatteson/mkasm) (`--surface template`) — pure decode/encode/template tables with zero GPL code and zero external runtime libraries.

| Category | Built-in `--arch` targets |
| --- | --- |
| **Desktop & Server** | `x86`, `x86_64`, `arm64`, `arm64e`, `riscv32`/`riscv64` (+ `i`/`ic`/`imc`/`g` profiles), `powerpc32`/`powerpc64` (BE/LE), `sparc32`/`sparc64` (BE/LE), `loongarch32`/`loongarch64`, `systemz` (`s390x`) |
| **MIPS** | `mips32`/`mips64`, `mips32r6`/`mips64r6`, `micromips32`/`micromips64`, `mips16`/`mips16-64` (all BE & LE) |
| **Embedded, Automotive & DSP** | `hexagon`, `xtensa`/`xtensaeb`, `tricore`/`tricore-pcp`, `v850`, `arc32`/`arc32be`, `avr`, `msp430`/`msp430x`, `mcs51`/`mcs80390`, `pic12`/`pic14`/`pic17`/`pic18`/`pic24`/`dspic` |
| **Retro 8/16-bit** | `mos6502` (`6502x`/`65sc02`/`65c02`/`w65c02`), `w65c816` (all M/X width modes), `z80`/`z180`/`ez80`/`ez80-adl`/`z80n`/`r800`/`gbz80` |
| **Bytecode, Kernel & GPU** | `wasm32`/`wasm64`, `bpfel`/`bpfeb` (eBPF), `ebc` (UEFI Byte Code), `amdgpu` (`gfx*` profiles) |

When an instruction sequence is valid in more than one ISA (e.g., `nop`), Carve automatically inspects **ELF, Mach-O (including universal/fat binaries), PE/COFF, UEFI TE, and WebAssembly** headers to break the tie.

See the complete target, alias, alignment, and syntax table in [**docs/assembly.md**](docs/assembly.md).

---

## Documentation

| Guide | What it covers |
| --- | --- |
| [**CLI Reference**](docs/cli.md) | Every subcommand (`search`, `extract`, `dump`, `undump`, `diff`, `apply`, `patch`, `run`, `check`, `fmt`, `completions`), traversal flags, JSON schemas, and exit codes |
| [**Multi-ISA Assembly Guide**](docs/assembly.md) | `--asm` templates, `$name:class` captures, wildcards, header tie-breaking, and all 24 processor families |
| [**Pattern & Rewrite Language**](docs/language.md) | Hex/nibble masks, typed integers (`u8`..`u64le/be`), dynamic repeats (`??#{n.value}`), `where` guards, `.carve` scripts, libraries, and Rust embedding |
| [**Patching, Diffs & Safety**](docs/patching-and-safety.md) | Preview-by-default, `--expect-bytes`, match-count guards, atomic staging, reversible JSON diffs, and bounded-memory streaming |

---

## Embed in Rust

Carve's engine is cleanly split into `#![forbid(unsafe_code)]` crates. Pick only the processor families you need via Cargo features:

```toml
[dependencies]
carve-lang = "1"
carve-isa  = { version = "1", default-features = false, features = ["x86", "arm64"] }
```

```rust
use carve_isa::register;
use carve_lang::{assemble_instructions, check_assembly_atom};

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
| `carve-cli` | Standalone `carve` binary (`builtin-isa` on by default; disable for custom hosts) | Apache-2.0 |
| `carve-lang` | Embeddable byte-pattern compiler, streaming matcher, and checked rewriter (zero ISA deps) | Apache-2.0 |
| `carve-isa` | Open-source `AssemblyBackend` registering all 24 processor families (per-family feature flags) | Apache-2.0 |
| `carve-isa-*` | Focused template-only `mkasm` codec crates (each packaged < 8 MiB for crates.io) | Permissive (MIT / Apache-2.0 / BSD) |

See [NOTICE](NOTICE) for full upstream attributions across all 24 codec families.

---

## Need more than raw bytes and instructions?

Carve is the open-source binary pattern engine built by [Bareword Labs](https://barewordlabs.com) for [**Splice**](https://barewordlabs.com/get/).

When your investigation moves past raw offsets — e.g. you need a **durable Program Database**, **format-aware Mach-O/ELF/PE structural patching & Apple code signing**, **decompilation & MBA simplification**, **emulation**, or **live instrumentation** — install **Splice** (Community edition is free, no account required):

```sh
brew install --cask barewordlabs/tap/splice
splice ui ./program
```

---

## License

Carve (`carve-lang`, `carve-isa`, `carve-cli`) is licensed under the [Apache License, Version 2.0](LICENSE). Vendored `carve-isa-*` codec crates carry their own permissive licenses (MIT / Apache-2.0 / BSD); see [NOTICE](NOTICE) and each crate's `LICENSE` file.
