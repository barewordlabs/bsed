#!/usr/bin/env python3
"""Regenerate Bsed's vendored template-only instruction codecs via `mkasm --surface template`.

Usage:
    MKASM_REPOSITORY=../go-mkasm python3 tools/regenerate-codecs.py [all | <family> ...] [--allow-dirty] [--input PATH]
"""

from __future__ import annotations

import argparse
from dataclasses import dataclass
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib

import pack_tables


@dataclass(frozen=True)
class TargetSpec:
    module: str
    mkasm_arch: str
    default_input: str  # relative to MKASM_REPOSITORY


@dataclass(frozen=True)
class FamilySpec:
    name: str
    crate: str
    description: str
    keywords: tuple[str, ...]
    targets: tuple[TargetSpec, ...]
    edition: str = "2021"
    reexport_single: bool = True


FAMILIES: dict[str, FamilySpec] = {
    "riscv": FamilySpec(
        name="riscv",
        crate="bsed-isa-riscv",
        description="Template-only RISC-V (RV32/RV64) instruction codec for Bsed",
        keywords=("riscv", "assembler", "disassembler", "bsed"),
        targets=(
            TargetSpec("rv32", "riscv32", "pkg/riscv/data/riscv-opcodes.tar.gz"),
            TargetSpec("rv64", "riscv64", "pkg/riscv/data/riscv-opcodes.tar.gz"),
        ),
        reexport_single=False,
    ),
    "wasm": FamilySpec(
        name="wasm",
        crate="bsed-isa-wasm",
        description="Template-only WebAssembly (wasm32/wasm64) instruction codec for Bsed",
        keywords=("wasm", "webassembly", "assembler", "disassembler", "bsed"),
        targets=(
            TargetSpec("wasm32", "wasm32", "pkg/wasm/testdata/wasm-opcodes.json"),
            TargetSpec("wasm64", "wasm64", "pkg/wasm/testdata/wasm-opcodes.json"),
        ),
        reexport_single=False,
    ),
    "loongarch": FamilySpec(
        name="loongarch",
        crate="bsed-isa-loongarch",
        description="Template-only LoongArch (LA32/LA64) instruction codec for Bsed",
        keywords=("loongarch", "assembler", "disassembler", "bsed"),
        targets=(
            TargetSpec("loongarch32", "loongarch32", "pkg/loongarch/testdata/llvm-22.1.8-loongarch.json.gz"),
            TargetSpec("loongarch64", "loongarch64", "pkg/loongarch/testdata/llvm-22.1.8-loongarch.json.gz"),
        ),
        reexport_single=False,
    ),
    "powerpc": FamilySpec(
        name="powerpc",
        crate="bsed-isa-powerpc",
        description="Template-only PowerPC (32/64-bit) instruction codec for Bsed",
        keywords=("powerpc", "ppc", "assembler", "disassembler", "bsed"),
        targets=(
            TargetSpec("powerpc32", "powerpc32", "pkg/powerpc/testdata/llvm-22.1.8-powerpc.json.gz"),
            TargetSpec("powerpc64", "powerpc64", "pkg/powerpc/testdata/llvm-22.1.8-powerpc.json.gz"),
        ),
        reexport_single=False,
    ),
    "sparc": FamilySpec(
        name="sparc",
        crate="bsed-isa-sparc",
        description="Template-only SPARC (32/64-bit) instruction codec for Bsed",
        keywords=("sparc", "assembler", "disassembler", "bsed"),
        targets=(
            TargetSpec("sparc32", "sparc32", "pkg/sparc/testdata/llvm-22.1.8-sparc.json.gz"),
            TargetSpec("sparc64", "sparc64", "pkg/sparc/testdata/llvm-22.1.8-sparc.json.gz"),
        ),
        reexport_single=False,
    ),
    "systemz": FamilySpec(
        name="systemz",
        crate="bsed-isa-systemz",
        description="Template-only IBM SystemZ (s390x) instruction codec for Bsed",
        keywords=("systemz", "s390x", "assembler", "disassembler", "bsed"),
        targets=(
            TargetSpec("codec", "systemz", "pkg/systemz/testdata/llvm-22.1.8-systemz.json.gz"),
        ),
    ),
    "avr": FamilySpec(
        name="avr",
        crate="bsed-isa-avr",
        description="Template-only AVR 8-bit instruction codec for Bsed",
        keywords=("avr", "assembler", "disassembler", "bsed"),
        targets=(
            TargetSpec("codec", "avr", "pkg/avr/testdata/llvm-22.1.8-avr.json.gz"),
        ),
    ),
    "ebpf": FamilySpec(
        name="ebpf",
        crate="bsed-isa-ebpf",
        description="Template-only eBPF instruction codec for Bsed",
        keywords=("ebpf", "bpf", "assembler", "disassembler", "bsed"),
        targets=(
            TargetSpec("codec", "bpfel", "pkg/ebpf/testdata/llvm-22.1.8-bpf.json.gz"),
        ),
    ),
    "ebc": FamilySpec(
        name="ebc",
        crate="bsed-isa-ebc",
        description="Template-only EFI Byte Code (EBC) instruction codec for Bsed",
        keywords=("ebc", "uefi", "assembler", "disassembler", "bsed"),
        targets=(
            TargetSpec("codec", "ebc", "pkg/ebc/testdata/Ebc.h"),
        ),
    ),
    "mos6502": FamilySpec(
        name="mos6502",
        crate="bsed-isa-mos6502",
        description="Template-only MOS 6502 / 65C02 instruction codec for Bsed",
        keywords=("6502", "mos6502", "assembler", "disassembler", "bsed"),
        targets=(
            TargetSpec("codec", "mos6502", "pkg/mos6502/testdata/opcodes.c"),
        ),
    ),
    "w65c816": FamilySpec(
        name="w65c816",
        crate="bsed-isa-w65c816",
        description="Template-only WDC 65C816 instruction codec for Bsed",
        keywords=("65816", "w65c816", "assembler", "disassembler", "bsed"),
        targets=(
            TargetSpec("codec", "w65c816", "pkg/w65c816/testdata/opc65816.c"),
        ),
    ),
    "msp430": FamilySpec(
        name="msp430",
        crate="bsed-isa-msp430",
        description="Template-only TI MSP430 / MSP430X instruction codec for Bsed",
        keywords=("msp430", "assembler", "disassembler", "bsed"),
        targets=(
            TargetSpec("msp430", "msp430", "pkg/msp430/data/llvm22-msp430.json"),
            TargetSpec("msp430x", "msp430x", "pkg/msp430/data/llvm22-msp430.json"),
        ),
        reexport_single=False,
    ),
    "mcs51": FamilySpec(
        name="mcs51",
        crate="bsed-isa-mcs51",
        description="Template-only Intel 8051 (MCS-51 / DS80C390) instruction codec for Bsed",
        keywords=("8051", "mcs51", "assembler", "disassembler", "bsed"),
        targets=(
            TargetSpec("mcs51", "mcs51", "pkg/mcs51/data/8051_main.sinc"),
            TargetSpec("mcs80390", "mcs80390", "pkg/mcs51/data/8051_main.sinc"),
        ),
        reexport_single=False,
    ),
    "pic": FamilySpec(
        name="pic",
        crate="bsed-isa-pic",
        description="Template-only Microchip PIC (PIC12-PIC24 / dsPIC) instruction codec for Bsed",
        keywords=("pic", "dspic", "assembler", "disassembler", "bsed"),
        targets=(
            TargetSpec("pic12", "pic12", "pkg/pic/data/constructors.json"),
            TargetSpec("pic14", "pic14", "pkg/pic/data/constructors.json"),
            TargetSpec("pic17", "pic17", "pkg/pic/data/constructors.json"),
            TargetSpec("pic18", "pic18", "pkg/pic/data/constructors.json"),
            TargetSpec("pic24", "pic24", "pkg/pic/data/constructors.json"),
            TargetSpec("dspic", "dspic", "pkg/pic/data/constructors.json"),
        ),
        reexport_single=False,
    ),
    "tricore": FamilySpec(
        name="tricore",
        crate="bsed-isa-tricore",
        description="Template-only Infineon TriCore / PCP instruction codec for Bsed",
        keywords=("tricore", "assembler", "disassembler", "bsed"),
        targets=(
            TargetSpec("tricore", "tricore", "pkg/tricore/data/tricore.sinc"),
            TargetSpec("tricore_pcp", "tricore-pcp", "pkg/tricore/data/tricore.sinc"),
        ),
        reexport_single=False,
    ),
    "v850": FamilySpec(
        name="v850",
        crate="bsed-isa-v850",
        description="Template-only Renesas V850 instruction codec for Bsed",
        keywords=("v850", "assembler", "disassembler", "bsed"),
        targets=(
            TargetSpec("codec", "v850-sleigh", "pkg/ghidra/data/languages/v850.json.gz"),
        ),
    ),
    "arc": FamilySpec(
        name="arc",
        crate="bsed-isa-arc",
        description="Template-only Synopsys ARC32 instruction codec for Bsed",
        keywords=("arc", "arc32", "assembler", "disassembler", "bsed"),
        targets=(
            TargetSpec("arc32", "arc32-sleigh", "pkg/ghidra/data/languages/arc.json.gz"),
            TargetSpec("arc32be", "arc32be-sleigh", "pkg/ghidra/data/languages/arc.json.gz"),
        ),
        reexport_single=False,
    ),
    "z80": FamilySpec(
        name="z80",
        crate="bsed-isa-z80",
        description="Template-only Z80 / Z180 / eZ80 / R800 / Z80N / Game Boy instruction codec for Bsed",
        keywords=("z80", "gbz80", "assembler", "disassembler", "bsed"),
        targets=(
            TargetSpec("z80", "z80", "pkg/z80/data/z80.lst"),
            TargetSpec("z180", "z180", "pkg/z80/data/z80.lst"),
            TargetSpec("ez80", "ez80", "pkg/z80/data/z80.lst"),
            TargetSpec("ez80_adl", "ez80-adl", "pkg/z80/data/z80.lst"),
            TargetSpec("z80n", "z80n", "pkg/z80/data/z80.lst"),
            TargetSpec("r800", "r800", "pkg/z80/data/z80.lst"),
            TargetSpec("gbz80", "gbz80", "pkg/z80/data/z80.lst"),
        ),
        reexport_single=False,
    ),
    "xtensa": FamilySpec(
        name="xtensa",
        crate="bsed-isa-xtensa",
        description="Template-only Tensilica Xtensa instruction codec for Bsed",
        keywords=("xtensa", "esp32", "assembler", "disassembler", "bsed"),
        targets=(
            TargetSpec("xtensa", "xtensa", "pkg/xtensa/testdata/llvm.json"),
            TargetSpec("xtensaeb", "xtensaeb", "pkg/xtensa/testdata/llvm.json"),
        ),
        reexport_single=False,
    ),
    "hexagon": FamilySpec(
        name="hexagon",
        crate="bsed-isa-hexagon",
        description="Template-only Qualcomm Hexagon DSP packet codec for Bsed",
        keywords=("hexagon", "dsp", "assembler", "disassembler", "bsed"),
        targets=(
            TargetSpec("codec", "hexagon", "pkg/hexagon/testdata/hexagon.json"),
        ),
    ),
    "amdgpu": FamilySpec(
        name="amdgpu",
        crate="bsed-isa-amdgpu",
        description="Template-only AMDGPU (GCN/RDNA/CDNA) instruction codec for Bsed",
        keywords=("amdgpu", "rdna", "assembler", "disassembler", "bsed"),
        targets=(
            TargetSpec("codec", "amdgpu", "pkg/amdgpu/testdata/llvm22.json.gz"),
        ),
    ),
    "mips": FamilySpec(
        name="mips",
        crate="bsed-isa-mips",
        description="Template-only MIPS (MIPS32/64, microMIPS, MIPS16) instruction codec for Bsed",
        keywords=("mips", "assembler", "disassembler", "bsed"),
        targets=(
            TargetSpec("mips32", "mips32", ""),
            TargetSpec("mips64", "mips64", ""),
            TargetSpec("micromips32", "micromips32", ""),
            TargetSpec("micromips64", "micromips64", ""),
            TargetSpec("mips16", "mips16", ""),
            TargetSpec("mips16_64", "mips16-64", ""),
        ),
        reexport_single=False,
    ),
}


def license_conjuncts(expression: str) -> list[str]:
    depth = 0
    start = 0
    terms = []
    for match in re.finditer(r"\(|\)|(?<=\s)(?:AND|OR)(?=\s)", expression):
        token = match.group()
        if token == "(":
            depth += 1
        elif token == ")":
            depth -= 1
        elif token == "OR" and depth == 0:
            return [f"({expression})"]
        elif token == "AND" and depth == 0:
            terms.append(expression[start:match.start()].strip())
            start = match.end()
    terms.append(expression[start:].strip())
    return terms


def combine_licenses(licenses: list[str]) -> str:
    unique = list(dict.fromkeys(licenses))
    if len(unique) == 1:
        terms = license_conjuncts(unique[0])
    else:
        terms = list(dict.fromkeys(term for expr in unique for term in license_conjuncts(expr)))
    if len(terms) > 1:
        terms = [
            f"({t})" if " WITH " in t and not (t.startswith("(") and t.endswith(")")) else t
            for t in terms
        ]
    return " AND ".join(terms)


def copy_generated_src(gen_src: Path, dest_dir: Path, module: str) -> None:
    entries = list(gen_src.iterdir())
    if len(entries) == 1 and entries[0].name == "lib.rs":
        shutil.copyfile(entries[0], dest_dir / f"{module}.rs")
        return
    mod_dir = dest_dir / module
    mod_dir.mkdir(parents=True, exist_ok=True)
    for entry in entries:
        target_name = "mod.rs" if entry.name == "lib.rs" else entry.name
        if entry.is_dir():
            shutil.copytree(entry, mod_dir / target_name, dirs_exist_ok=True)
        else:
            shutil.copyfile(entry, mod_dir / target_name)


def write_crate_manifest(crate_dir: Path, spec: FamilySpec, license_expr: str) -> None:
    keywords = ", ".join(f'"{kw}"' for kw in spec.keywords)
    lib_name = spec.crate.replace("-", "_")
    manifest = f"""[package]
name = "{spec.crate}"
version.workspace = true
edition = "{spec.edition}"
rust-version.workspace = true
license = "{license_expr}"
repository.workspace = true
homepage.workspace = true
publish = ["crates-io"]
description = "{spec.description}"
keywords = [{keywords}]
categories = ["encoding", "parser-implementations"]

[lib]
name = "{lib_name}"
path = "src/lib.rs"

[lints]
"""
    (crate_dir / "Cargo.toml").write_text(manifest)


def write_lib_rs(crate_dir: Path, spec: FamilySpec) -> None:
    lines = [
        f"//! Vendored template-only {spec.name} instruction codec.",
        "#![forbid(unsafe_code)]",
        "#![allow(dead_code, unused_imports, clippy::all, clippy::pedantic)]",
        "",
    ]
    if spec.reexport_single and len(spec.targets) == 1:
        mod = spec.targets[0].module
        lines.append("#[rustfmt::skip]")
        lines.append(f"mod {mod};")
        lines.append(f"pub use {mod}::*;")
    else:
        for target in spec.targets:
            lines.append("#[rustfmt::skip]")
            lines.append(f"pub mod {target.module};")
    (crate_dir / "src" / "lib.rs").write_text("\n".join(lines) + "\n")


def regenerate_family(
    repo: Path,
    mkasm_repo: Path,
    spec: FamilySpec,
    allow_dirty: bool,
    override_input: str | None,
) -> None:
    crate_dir = repo / "crates" / spec.crate
    with tempfile.TemporaryDirectory(prefix=f"bsed-{spec.name}-") as tmp_str:
        tmp = Path(tmp_str)
        licenses: list[str] = []
        upstream_texts: list[str] = []
        extra_licenses: dict[str, bytes] = {}
        pins: dict[str, bytes] = {}
        primary_license: bytes | None = None

        stage_src = tmp / "src"
        stage_src.mkdir()

        for target in spec.targets:
            inp = override_input or target.default_input
            if not inp:
                raise SystemExit(f"family '{spec.name}' requires --input /path/to/corpus")
            out_dir = tmp / target.module
            cmd = [
                "go",
                "run",
                "./cmd/mkasm",
                "--arch",
                target.mkasm_arch,
                "--codegen",
                "rust",
                "--surface",
                "template",
                "--output",
                str(out_dir),
            ]
            if allow_dirty:
                cmd.append("--allow-dirty")
            cmd.append(inp)
            print(f"  [mkasm] {spec.crate}::{target.module} ({target.mkasm_arch})", flush=True)
            subprocess.run(cmd, cwd=mkasm_repo, check=True)

            cargo_data = tomllib.loads((out_dir / "Cargo.toml").read_text())
            lic = cargo_data["package"].get("license", "MIT")
            licenses.append(lic)

            if primary_license is None and (out_dir / "LICENSE").exists():
                primary_license = (out_dir / "LICENSE").read_bytes()
            if primary_license is not None and b"MIT License" in primary_license and not any(
                "MIT" in expr for expr in licenses
            ):
                licenses.insert(0, "MIT")
            if (out_dir / "UPSTREAM-LICENSE").exists():
                text = (out_dir / "UPSTREAM-LICENSE").read_text()
                if text not in upstream_texts:
                    upstream_texts.append(text)
            for item in out_dir.iterdir():
                if item.is_file() and (
                    item.name.startswith("LICENSE.") or item.name.startswith("LICENSE-")
                ):
                    extra_licenses[item.name] = item.read_bytes()
            if "LICENSE.LLVM" in extra_licenses and not any(
                "LLVM-exception" in expr for expr in licenses
            ):
                licenses.append("(Apache-2.0 WITH LLVM-exception)")

            copy_generated_src(out_dir / "src", stage_src, target.module)

        if crate_dir.exists():
            shutil.rmtree(crate_dir)
        (crate_dir / "src").mkdir(parents=True)
        shutil.copytree(stage_src, crate_dir / "src", dirs_exist_ok=True)
        write_crate_manifest(crate_dir, spec, combine_licenses(licenses))
        write_lib_rs(crate_dir, spec)
        if primary_license is not None:
            (crate_dir / "LICENSE").write_bytes(primary_license)
        if upstream_texts:
            (crate_dir / "UPSTREAM-LICENSE").write_text("\n".join(upstream_texts))
        for name, data in extra_licenses.items():
            (crate_dir / name).write_bytes(data)


def split_arc_crates(repo: Path) -> None:
    """Split generated bsed-isa-arc into 4 sub-10MB crates + facade for crates.io."""
    import struct

    crates = repo / "crates"
    arc_dir = crates / "bsed-isa-arc"
    license_bytes = (arc_dir / "LICENSE").read_bytes()
    upstream_bytes = (arc_dir / "UPSTREAM-LICENSE").read_bytes()

    specs = [
        ("arc32", "bsed-isa-arc32", "bsed-isa-arc32-tables", "little-endian ARC32"),
        ("arc32be", "bsed-isa-arc32be", "bsed-isa-arc32be-tables", "big-endian ARC32"),
    ]
    for sub, codec_crate, tables_crate, label in specs:
        src_sub = arc_dir / "src" / sub
        mod_rs = src_sub / "mod.rs"
        gen_text = mod_rs.read_text()

        tables_dir = crates / tables_crate
        codec_dir = crates / codec_crate
        for d in (tables_dir, codec_dir):
            if d.exists():
                shutil.rmtree(d)
            (d / "src").mkdir(parents=True)

        for fname in ("encodings.tbl", "encoding-text.utf8", "encoding-bytes.tbl"):
            shutil.copyfile(src_sub / fname, tables_dir / "src" / fname)
        for item in src_sub.iterdir():
            if item.is_file() and item.suffix in (".tbl", ".utf8") and item.name not in (
                "encodings.tbl",
                "encoding-text.utf8",
                "encoding-bytes.tbl",
            ):
                shutil.copyfile(item, codec_dir / "src" / item.name)

        # Extract ENCODING_IDS into compact binary blobs inside tables_crate.
        m_ids = re.search(r"static ENCODING_IDS: &\[\(&str,usize\)\] = &\[\n(.*?)\n\];\n", gen_text, re.S)
        if not m_ids:
            raise ValueError(f"missing ENCODING_IDS table in {mod_rs}")
        id_pool = bytearray()
        rows_buf = bytearray()
        id_re = re.compile(r'^\("((?:[^"\\]|\\.)*)",(\d+)\),$')
        for line in m_ids.group(1).splitlines():
            im = id_re.match(line.strip())
            if not im:
                raise ValueError(f"unexpected ENCODING_IDS line: {line[:120]!r}")
            name_b = _unescape_rust_str(im.group(1)).encode("utf-8")
            off = len(id_pool)
            id_pool += name_b
            rows_buf += struct.pack("<III", off, len(name_b), int(im.group(2)))
        (tables_dir / "src" / "encoding-ids.utf8").write_bytes(id_pool)
        (tables_dir / "src" / "encoding-ids.tbl").write_bytes(rows_buf)

        tables_lib = tables_crate.replace("-", "_")
        (tables_dir / "src" / "lib.rs").write_text(f"""//! Vendored template-only {label} encoding tables.
#![forbid(unsafe_code)]
#![allow(dead_code, unused_imports, clippy::all, clippy::pedantic)]

pub const ROWS: &[u8] = include_bytes!("encodings.tbl");
pub static ENCODING_TEXT: &str = include_str!("encoding-text.utf8");
pub static WIRE_BYTES: &[u8] = include_bytes!("encoding-bytes.tbl");
pub static ENCODING_IDS: std::sync::LazyLock<Vec<(&'static str, usize)>> =
    std::sync::LazyLock::new(|| {{
        static NAMES: &str = include_str!("encoding-ids.utf8");
        const ROWS: &[u8] = include_bytes!("encoding-ids.tbl");
        ROWS.chunks_exact(12)
            .map(|r| {{
                let off = u32::from_le_bytes([r[0], r[1], r[2], r[3]]) as usize;
                let len = u32::from_le_bytes([r[4], r[5], r[6], r[7]]) as usize;
                let idx = u32::from_le_bytes([r[8], r[9], r[10], r[11]]) as usize;
                (&NAMES[off..off + len], idx)
            }})
            .collect()
    }});
""")
        (tables_dir / "Cargo.toml").write_text(f"""[package]
name = "{tables_crate}"
version.workspace = true
edition = "2021"
rust-version.workspace = true
license = "MIT AND Apache-2.0"
repository.workspace = true
homepage.workspace = true
publish = ["crates-io"]
description = "Template-only {label} encoding tables for Bsed"
keywords = ["arc", "arc32", "assembler", "disassembler", "bsed"]
categories = ["encoding", "parser-implementations"]

[lib]
name = "{tables_lib}"
path = "src/lib.rs"

[lints]
""")
        (tables_dir / "LICENSE").write_bytes(license_bytes)
        (tables_dir / "UPSTREAM-LICENSE").write_bytes(upstream_bytes)

        gen_text = gen_text[: m_ids.start()] + f"use {tables_lib}::ENCODING_IDS;\n" + gen_text[m_ids.end() :]
        gen_text = re.sub(
            r'const ROWS: &\[u8\] = include_bytes!\("encodings\.tbl"\);.*?static WIRE_BYTES:.*?;\n',
            f"const ROWS: &[u8] = {tables_lib}::ROWS;\nconst RECORD_BYTES: usize = 81;\n"
            f"static ENCODING_TEXT: &str = {tables_lib}::ENCODING_TEXT;\n"
            f"static WIRE_BYTES: &[u8] = {tables_lib}::WIRE_BYTES;\n",
            gen_text,
            count=1,
            flags=re.S,
        )
        (codec_dir / "src" / "generated.rs").write_text(gen_text)
        codec_lib = codec_crate.replace("-", "_")
        (codec_dir / "src" / "lib.rs").write_text(f"""//! Vendored template-only {label} instruction codec.
#![forbid(unsafe_code)]
#![allow(dead_code, unused_imports, clippy::all, clippy::pedantic)]

#[rustfmt::skip]
mod generated;
pub use generated::*;
""")
        (codec_dir / "Cargo.toml").write_text(f"""[package]
name = "{codec_crate}"
version.workspace = true
edition = "2021"
rust-version.workspace = true
license = "MIT AND Apache-2.0"
repository.workspace = true
homepage.workspace = true
publish = ["crates-io"]
description = "Template-only {label} instruction codec for Bsed"
keywords = ["arc", "arc32", "assembler", "disassembler", "bsed"]
categories = ["encoding", "parser-implementations"]

[lib]
name = "{codec_lib}"
path = "src/lib.rs"

[dependencies]
{tables_crate}.workspace = true

[lints]
""")
        (codec_dir / "LICENSE").write_bytes(license_bytes)
        (codec_dir / "UPSTREAM-LICENSE").write_bytes(upstream_bytes)

    shutil.rmtree(arc_dir / "src")
    (arc_dir / "src").mkdir()
    (arc_dir / "src" / "lib.rs").write_text("""//! Facade crate re-exporting Bsed's template-only ARC32 (LE/BE) codecs.
#![forbid(unsafe_code)]

pub use bsed_isa_arc32 as arc32;
pub use bsed_isa_arc32be as arc32be;
""")
    (arc_dir / "Cargo.toml").write_text("""[package]
name = "bsed-isa-arc"
version.workspace = true
edition = "2021"
rust-version.workspace = true
license = "MIT AND Apache-2.0"
repository.workspace = true
homepage.workspace = true
publish = ["crates-io"]
description = "Template-only Synopsys ARC32 (LE/BE) instruction codecs for Bsed"
keywords = ["arc", "arc32", "assembler", "disassembler", "bsed"]
categories = ["encoding", "parser-implementations"]

[lib]
name = "bsed_isa_arc"
path = "src/lib.rs"

[dependencies]
bsed-isa-arc32.workspace = true
bsed-isa-arc32be.workspace = true

[lints]
""")
    for pin in ("SOURCE-PIN-arc32", "SOURCE-PIN-arc32be"):
        p = arc_dir / pin
        if p.exists():
            p.unlink()

    for codec_crate in ("bsed-isa-arc32", "bsed-isa-arc32be"):
        src = crates / codec_crate / "src"
        pack_large_tables(src / "generated.rs", src)
        pack_tables.pack_codec_extra_tables(src / "generated.rs", src)


def _unescape_rust_bytes(raw: str) -> bytes:
    """Decode the inside of a Rust b\"...\" literal to raw bytes."""
    out = bytearray()
    i = 0
    n = len(raw)
    while i < n:
        ch = raw[i]
        if ch != "\\":
            out.append(ord(ch))
            i += 1
            continue
        i += 1
        esc = raw[i]
        if esc == "n":
            out.append(0x0A)
            i += 1
        elif esc == "r":
            out.append(0x0D)
            i += 1
        elif esc == "t":
            out.append(0x09)
            i += 1
        elif esc == "0":
            out.append(0x00)
            i += 1
        elif esc == "\\":
            out.append(0x5C)
            i += 1
        elif esc == '"':
            out.append(0x22)
            i += 1
        elif esc == "'":
            out.append(0x27)
            i += 1
        elif esc == "x":
            out.append(int(raw[i + 1 : i + 3], 16))
            i += 3
        else:
            raise ValueError(f"unsupported byte escape \\{esc} in {raw!r}")
    return bytes(out)


def _unescape_rust_str(raw: str) -> str:
    """Decode the inside of a Rust \"...\" literal to a Python str."""
    out: list[str] = []
    i = 0
    n = len(raw)
    while i < n:
        ch = raw[i]
        if ch != "\\":
            out.append(ch)
            i += 1
            continue
        i += 1
        esc = raw[i]
        if esc == "n":
            out.append("\n")
            i += 1
        elif esc == "r":
            out.append("\r")
            i += 1
        elif esc == "t":
            out.append("\t")
            i += 1
        elif esc == "0":
            out.append("\0")
            i += 1
        elif esc == "\\":
            out.append("\\")
            i += 1
        elif esc == '"':
            out.append('"')
            i += 1
        elif esc == "'":
            out.append("'")
            i += 1
        elif esc == "x":
            out.append(chr(int(raw[i + 1 : i + 3], 16)))
            i += 3
        elif esc == "u":
            assert raw[i + 1] == "{"
            end = raw.index("}", i + 2)
            out.append(chr(int(raw[i + 2 : end], 16)))
            i = end + 1
        else:
            raise ValueError(f"unsupported str escape \\{esc} in {raw!r}")
    return "".join(out)


def _parse_u32_expr(tok: str) -> int:
    tok = tok.strip()
    if tok == "u32::MAX":
        return 0xFFFF_FFFF
    if tok == "u32::MAX-1":
        return 0xFFFF_FFFE
    return int(tok)


def pack_large_tables(
    rs_path: Path, tbl_dir: Path, decode_rs_path: Path | None = None
) -> None:
    """Move huge integer/syntax/id static arrays out of Rust source into packed .tbl blobs.

    This reduces rustc memory usage from >16 GiB (OOM on standard CI runners) to <500 MiB
    and keeps every source file well under GitHub's 50 MiB advisory limit.
    """
    import struct

    text = rs_path.read_text()

    # 1. DECODE_TREE: &[(u32,u32,u32)]
    m = re.search(r"static DECODE_TREE:&\[\(u32,u32,u32\)\]=&\[\n(.*?)\n\];\n", text, re.S)
    if m:
        buf = bytearray()
        for a, b, c in re.findall(r"\((\d+),(\d+),(\d+)\)", m.group(1)):
            buf += struct.pack("<III", int(a), int(b), int(c))
        (tbl_dir / "decode-tree.tbl").write_bytes(buf)
        repl = (
            "static DECODE_TREE: std::sync::LazyLock<Vec<(u32, u32, u32)>> = std::sync::LazyLock::new(|| {\n"
            '    const BYTES: &[u8] = include_bytes!("decode-tree.tbl");\n'
            "    BYTES.chunks_exact(12).map(|c| (\n"
            "        u32::from_le_bytes([c[0], c[1], c[2], c[3]]),\n"
            "        u32::from_le_bytes([c[4], c[5], c[6], c[7]]),\n"
            "        u32::from_le_bytes([c[8], c[9], c[10], c[11]]),\n"
            "    )).collect()\n"
            "});\n"
        )
        text = text[: m.start()] + repl + text[m.end() :]

    # 2. DECODE_CANDIDATES: &[u32]
    m = re.search(r"static DECODE_CANDIDATES:&\[u32\]=&\[(.*?)\];\n", text, re.S)
    if m:
        nums = [int(x) for x in m.group(1).split(",") if x.strip()]
        buf = struct.pack(f"<{len(nums)}I", *nums)
        (tbl_dir / "decode-candidates.tbl").write_bytes(buf)
        repl = (
            "static DECODE_CANDIDATES: std::sync::LazyLock<Vec<u32>> = std::sync::LazyLock::new(|| {\n"
            '    const BYTES: &[u8] = include_bytes!("decode-candidates.tbl");\n'
            "    BYTES.chunks_exact(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect()\n"
            "});\n"
        )
        text = text[: m.start()] + repl + text[m.end() :]

    # 3. DECODE_ORDER: &[u32]
    m = re.search(r"static DECODE_ORDER:&\[u32\]=&\[(.*?)\];\n", text, re.S)
    if m:
        nums = [int(x) for x in m.group(1).split(",") if x.strip()]
        buf = struct.pack(f"<{len(nums)}I", *nums)
        (tbl_dir / "decode-order.tbl").write_bytes(buf)
        repl = (
            "static DECODE_ORDER: std::sync::LazyLock<Vec<u32>> = std::sync::LazyLock::new(|| {\n"
            '    const BYTES: &[u8] = include_bytes!("decode-order.tbl");\n'
            "    BYTES.chunks_exact(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect()\n"
            "});\n"
        )
        text = text[: m.start()] + repl + text[m.end() :]

    # 4. ASSEMBLY_LITERALS: &[u64]
    m = re.search(r"static ASSEMBLY_LITERALS:&\[u64\]=&\[(.*?)\];\n", text, re.S)
    if m:
        nums = [int(x) for x in m.group(1).split(",") if x.strip()]
        buf = struct.pack(f"<{len(nums)}Q", *nums)
        (tbl_dir / "assembly-literals.tbl").write_bytes(buf)
        repl = (
            "static ASSEMBLY_LITERALS: std::sync::LazyLock<Vec<u64>> = std::sync::LazyLock::new(|| {\n"
            '    const BYTES: &[u8] = include_bytes!("assembly-literals.tbl");\n'
            "    BYTES.chunks_exact(8).map(|c| u64::from_le_bytes([c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]])).collect()\n"
            "});\n"
        )
        text = text[: m.start()] + repl + text[m.end() :]

    # 5. SYNTAX_INDEX: &[u32]
    m = re.search(r"static SYNTAX_INDEX:&\[u32\]=&\[(.*?)\];\n", text, re.S)
    if m:
        nums = [int(x) for x in m.group(1).split(",") if x.strip()]
        buf = struct.pack(f"<{len(nums)}I", *nums)
        (tbl_dir / "syntax-index.tbl").write_bytes(buf)
        repl = (
            "static SYNTAX_INDEX: std::sync::LazyLock<Vec<u32>> = std::sync::LazyLock::new(|| {\n"
            '    const BYTES: &[u8] = include_bytes!("syntax-index.tbl");\n'
            "    BYTES.chunks_exact(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect()\n"
            "});\n"
        )
        text = text[: m.start()] + repl + text[m.end() :]

    # 6. SYNTAXES: &[Syntax]
    m = re.search(r"static SYNTAXES:&\[Syntax\]=&\[\n(.*?)\n\];\n", text, re.S)
    if m:
        pat_pool = bytearray()
        pat_idx: dict[bytes, tuple[int, int]] = {}
        disp_pool = bytearray()
        disp_idx: dict[bytes, tuple[int, int]] = {}
        parts_buf = bytearray()
        parts_count = 0
        rows_buf = bytearray()

        line_re = re.compile(
            r'^Syntax\{pattern:b"((?:[^"\\]|\\.)*)",display:"((?:[^"\\]|\\.)*)",parts:&\[(.*)\]\},$'
        )
        for line in m.group(1).splitlines():
            lm = line_re.match(line)
            if not lm:
                raise ValueError(f"unexpected Syntax line: {line[:120]!r}")
            pat = _unescape_rust_bytes(lm.group(1))
            disp = _unescape_rust_str(lm.group(2)).encode("utf-8")
            if pat not in pat_idx:
                pat_idx[pat] = (len(pat_pool), len(pat))
                pat_pool += pat
            po, pl = pat_idx[pat]
            if disp not in disp_idx:
                disp_idx[disp] = (len(disp_pool), len(disp))
                disp_pool += disp
            doff, dlen = disp_idx[disp]

            parts_start = parts_count
            parts_str = lm.group(3)
            if parts_str:
                for a, b in re.findall(r"\(([^,]+),([^)]+)\)", parts_str):
                    parts_buf += struct.pack("<II", _parse_u32_expr(a), _parse_u32_expr(b))
                    parts_count += 1
            parts_len = parts_count - parts_start
            rows_buf += struct.pack("<IIIIII", po, pl, doff, dlen, parts_start, parts_len)

        (tbl_dir / "syntax-patterns.tbl").write_bytes(pat_pool)
        (tbl_dir / "syntax-displays.utf8").write_bytes(disp_pool)
        (tbl_dir / "syntax-parts.tbl").write_bytes(parts_buf)
        (tbl_dir / "syntaxes.tbl").write_bytes(rows_buf)
        repl = (
            "static SYNTAX_PARTS: std::sync::LazyLock<Vec<(u32, u32)>> = std::sync::LazyLock::new(|| {\n"
            '    const BYTES: &[u8] = include_bytes!("syntax-parts.tbl");\n'
            "    BYTES.chunks_exact(8).map(|c| (\n"
            "        u32::from_le_bytes([c[0], c[1], c[2], c[3]]),\n"
            "        u32::from_le_bytes([c[4], c[5], c[6], c[7]]),\n"
            "    )).collect()\n"
            "});\n"
            "static SYNTAXES: std::sync::LazyLock<Vec<Syntax>> = std::sync::LazyLock::new(|| {\n"
            '    static PATTERNS: &[u8] = include_bytes!("syntax-patterns.tbl");\n'
            '    static DISPLAYS: &str = include_str!("syntax-displays.utf8");\n'
            '    const ROWS: &[u8] = include_bytes!("syntaxes.tbl");\n'
            "    let parts: &'static [(u32, u32)] = &SYNTAX_PARTS;\n"
            "    ROWS.chunks_exact(24).map(|r| {\n"
            "        let u = |o: usize| u32::from_le_bytes([r[o], r[o + 1], r[o + 2], r[o + 3]]) as usize;\n"
            "        let (po, pl, doff, dlen, rto, rtl) = (u(0), u(4), u(8), u(12), u(16), u(20));\n"
            "        Syntax {\n"
            "            pattern: &PATTERNS[po..po + pl],\n"
            "            display: &DISPLAYS[doff..doff + dlen],\n"
            "            parts: &parts[rto..rto + rtl],\n"
            "        }\n"
            "    }).collect()\n"
            "});\n"
        )
        text = text[: m.start()] + repl + text[m.end() :]

    # 7. ENCODING_IDS: &[(&str,usize)] (when inline, e.g. amdgpu)
    m = re.search(r"static ENCODING_IDS: &\[\(&str,usize\)\] = &\[\n(.*?)\n\];\n", text, re.S)
    if m:
        id_pool = bytearray()
        rows_buf = bytearray()
        id_re = re.compile(r'^\("((?:[^"\\]|\\.)*)",(\d+)\),$')
        for line in m.group(1).splitlines():
            im = id_re.match(line.strip())
            if not im:
                raise ValueError(f"unexpected ENCODING_IDS line: {line[:120]!r}")
            name_b = _unescape_rust_str(im.group(1)).encode("utf-8")
            off = len(id_pool)
            id_pool += name_b
            rows_buf += struct.pack("<III", off, len(name_b), int(im.group(2)))
        (tbl_dir / "encoding-ids.utf8").write_bytes(id_pool)
        (tbl_dir / "encoding-ids.tbl").write_bytes(rows_buf)
        repl = (
            "static ENCODING_IDS: std::sync::LazyLock<Vec<(&'static str, usize)>> = std::sync::LazyLock::new(|| {\n"
            '    static NAMES: &str = include_str!("encoding-ids.utf8");\n'
            '    const ROWS: &[u8] = include_bytes!("encoding-ids.tbl");\n'
            "    ROWS.chunks_exact(12).map(|r| {\n"
            "        let off = u32::from_le_bytes([r[0], r[1], r[2], r[3]]) as usize;\n"
            "        let len = u32::from_le_bytes([r[4], r[5], r[6], r[7]]) as usize;\n"
            "        let idx = u32::from_le_bytes([r[8], r[9], r[10], r[11]]) as usize;\n"
            "        (&NAMES[off..off + len], idx)\n"
            "    }).collect()\n"
            "});\n"
        )
        text = text[: m.start()] + repl + text[m.end() :]

    text = text.replace("else{break DECODE_ORDER;};", "else{break &DECODE_ORDER[..];};")
    rs_path.write_text(text)

    if decode_rs_path is not None and decode_rs_path.exists():
        dtext = decode_rs_path.read_text()
        dtext = dtext.replace("else{break DECODE_ORDER;};", "else{break &DECODE_ORDER[..];};")
        decode_rs_path.write_text(dtext)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "families",
        nargs="+",
        help="One or more family names, or 'all' (excluding mips unless --input is given)",
    )
    parser.add_argument(
        "--mkasm-repo",
        type=Path,
        default=None,
        help="Path to go-mkasm checkout (defaults to MKASM_REPOSITORY or ../go-mkasm)",
    )
    parser.add_argument(
        "--allow-dirty",
        action="store_true",
        help="Pass --allow-dirty to mkasm during local development",
    )
    parser.add_argument(
        "--input",
        default=None,
        help="Override input corpus path/URL (for single-family regeneration)",
    )
    args = parser.parse_args()

    repo = Path(__file__).resolve().parent.parent
    import os

    mkasm_repo = (
        args.mkasm_repo
        or Path(os.environ.get("MKASM_REPOSITORY", str(repo.parent / "go-mkasm")))
    ).resolve()

    selected: list[str] = []
    for item in args.families:
        if item == "all":
            selected.extend(name for name, spec in FAMILIES.items() if spec.targets[0].default_input)
        else:
            if item not in FAMILIES:
                parser.error(f"unknown family '{item}'; choices: {', '.join(sorted(FAMILIES))}")
            selected.append(item)

    if args.input and len(selected) != 1:
        parser.error("--input can only be used when regenerating a single family")

    for name in selected:
        regenerate_family(repo, mkasm_repo, FAMILIES[name], args.allow_dirty, args.input)
        if name == "arc":
            split_arc_crates(repo)
        elif name == "amdgpu":
            amd_dir = repo / "crates" / "bsed-isa-amdgpu" / "src" / "codec"
            pack_large_tables(amd_dir / "mod.rs", amd_dir)
            pack_tables.pack_codec_extra_tables(amd_dir / "mod.rs", amd_dir)
    return 0


if __name__ == "__main__":
    sys.exit(main())
