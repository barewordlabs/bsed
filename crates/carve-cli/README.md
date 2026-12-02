# carve-cli (`carve`)

**`ripgrep` + `sed` + `xxd` + `bsdiff` — with built-in multi-ISA assembly search and checked binary patching.**

Install:

```sh
brew install barewordlabs/tap/carve
# or
cargo binstall carve-cli
# or
cargo install --locked carve-cli
```

Examples:

```sh
carve '50 4b 03 04' downloads/ -g '*.zip'
carve --asm 'add ecx, 1; add edx, 1' app.bin --offsets
carve --asm --arch x86_64 'add $r:gpr32, 1; add $r, 2' app.bin --captures
carve patch app.bin --asm --find 'add x1, x1, #1' --replace 'add x1, x1, #2' -o updated.bin
carve extract '<52 43> n=u8 payload=??#{n.value}' records.bin --select payload -o payloads.bin
carve diff original.bin updated.bin --patch | carve apply original.bin -o copy.bin
carve completions zsh
```

Built-in assembly covers **24 processor families** (`x86`/`x86_64`, `arm64`/`arm64e`, `riscv32`/`riscv64`, `wasm32`/`wasm64`, `mips`, `powerpc`, `sparc`, `loongarch`, `systemz`, `hexagon`, `xtensa`, `tricore`, `v850`, `arc`, `ebpf`, `ebc`, `avr`, `msp430`, `mcs51`, `pic`/`dspic`, `mos6502`, `w65c816`, `z80`/`gbz80`, and `amdgpu`), powered by template-only `mkasm` codecs.

For a durable Program Database, format-aware Mach-O/ELF/PE patching & signing, decompilation, emulation, and live instrumentation, see [Splice](https://barewordlabs.com/get/) (free Community edition).

Full documentation: <https://github.com/barewordlabs/carve/blob/main/docs/cli.md>.
