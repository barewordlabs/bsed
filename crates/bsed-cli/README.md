# `bsed`

**`ripgrep` + `sed` + `xxd` + `bsdiff` — with built-in multi-ISA assembly search and checked binary patching.**

Install:

```sh
brew install barewordlabs/tap/bsed
# or
cargo binstall bsed-cli
# or
cargo install --locked bsed-cli
```

Examples:

```sh
bsed cheatsheet
bsed '50 4b 03 04' downloads/ -g '*.zip'
bsed asm --arch arm64 'add x1, x1, #1; ret'
bsed disasm --section .text -n 16 app
bsed --asm 'add ecx, 1; add edx, 1' app.bin --disasm
bsed --asm --arch x86_64 'add $r:gpr32, 1; add $r, 2' app.bin --captures
bsed patch app.bin --asm --find 'add x1, x1, #1' --replace 'add x1, x1, #2' -o updated.bin
bsed extract '"RC":ascii n=u8 payload=??#{n.value}' records.bin --select payload -o payloads.bin
bsed diff original.bin updated.bin --patch | bsed apply original.bin -o copy.bin
bsed completions zsh
```

Built-in assembly covers **8 mainstream processor families** by default (`x86`/`x86_16`/`x86_64`, `arm32`/`arm32eb`/`thumb`/`thumbeb`, `arm64`/`arm64e`, `riscv32`/`riscv64`, `wasm32`/`wasm64`, `mips`, `powerpc`, `ebpf`), with **17 additional families** available from source via `cargo install --git https://github.com/barewordlabs/bsed bsed-all-isas` (which installs the `bsed-all` binary covering `sparc`, `loongarch`, `systemz`, `hexagon`, `xtensa`/`esp32`/`esp8266`, `tricore`, `v850`/`rh850`, `arc`, `ebc`, `avr`, `msp430`, `mcs51`, `pic`/`dspic`, `mos6502`, `w65c816`, `z80`/`gbz80`, `amdgpu`), powered by zero-dependency template-only instruction codecs.

Full documentation: <https://github.com/barewordlabs/bsed/blob/main/docs/cli.md>.
