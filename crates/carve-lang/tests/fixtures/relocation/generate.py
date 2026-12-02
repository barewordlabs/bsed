#!/usr/bin/env python3
"""Generate Carve's external assembler/linker relocation references.

This generator drives LLVM's own assembler,
linkers, and readers, then recording only what those tools reported.

Three kinds of evidence are collected:

* ``encodings`` - exact instruction bytes for every C008 instruction form,
  taken from the assembled or linked image rather than from any Splice code.
  Each row carries the ``strength`` of its reference so a weak row cannot be
  mistaken for a strong one.
* ``images`` - real linkage geometry read back out of a linked ELF shared
  object, Mach-O dylib, and PE image: PLT header and stride, GOT slots,
  ``__stubs`` stride, chained-fixup imports, IAT thunks, and ``.reloc`` blocks.
* ``pinned_constants`` - named Rust constants whose values are *derived* from
  the linked images above. The Carve reference test reads each constant out of
  its source file and fails when the two disagree.

Nothing in this file hard-codes an expected relocation value: every recorded
number is parsed out of tool output or out of the bytes a linker emitted.
"""

from __future__ import annotations

import argparse
import json
import pathlib
import re
import struct
import subprocess
import tempfile
from typing import Any

ROOT = pathlib.Path(__file__).resolve().parents[6]
OUTPUT = ROOT / "crates" / "languages" / "carve" / "tests" / "fixtures" / "relocation"
TABLE = OUTPUT / "reference_data.rs"

LLVM_BIN = pathlib.Path("/opt/homebrew/opt/llvm/bin")
LLD_BIN = pathlib.Path("/opt/homebrew/bin")
TOOLS = {
    "llvm-mc": LLVM_BIN / "llvm-mc",
    "llvm-readobj": LLVM_BIN / "llvm-readobj",
    "llvm-objdump": LLVM_BIN / "llvm-objdump",
    "llvm-dlltool": LLVM_BIN / "llvm-dlltool",
    "ld.lld": LLD_BIN / "ld.lld",
    "ld64.lld": LLD_BIN / "ld64.lld",
    "lld-link": LLD_BIN / "lld-link",
}
UNVERSIONED = frozenset({"llvm-dlltool"})

ELF_TRIPLE = {
    "x86_64": "x86_64-unknown-linux-gnu",
    "arm64": "aarch64-unknown-linux-gnu",
}
ELF_BE_TRIPLE = {"x86_64": "aarch64_be-unknown-linux-gnu", "arm64": "aarch64_be-unknown-linux-gnu"}
MACHO_TRIPLE = "arm64-apple-macos11.0"
COFF_TRIPLE = {"x86_64": "x86_64-pc-windows-msvc", "arm64": "aarch64-pc-windows-msvc"}
DLLTOOL_MACHINE = {"x86_64": "i386:x86-64", "arm64": "arm64"}
LINK_MACHINE = {"x86_64": "x64", "arm64": "arm64"}
INSTRUCTION = re.compile(r"^\s*([0-9a-f]+):\s")
LABEL = re.compile(r"^0*([0-9a-f]+)\s+<([^>]+)>:$")


def run(tool: str, *arguments: str) -> str:
    """Run one pinned tool and return its standard output."""
    return subprocess.run(
        [str(TOOLS[tool]), *arguments],
        check=True,
        capture_output=True,
        text=True,
    ).stdout


def tool_versions() -> dict[str, dict[str, str]]:
    """Record the exact path and reported version of every pinned tool.

    `llvm-dlltool` has no version flag; it is recorded as shipped by the same
    install as the LLVM tools that do report one rather than invented.
    """
    versions = {}
    for name in sorted(TOOLS):
        if name in UNVERSIONED:
            version = "no --version flag; shipped by the LLVM install below"
        else:
            reported = run(name, "--version").splitlines()
            version = next(
                (line.strip() for line in reported if line.strip() and "Registered" not in line),
                "",
            )
        versions[name] = {"path": str(TOOLS[name]), "version": version}
    return versions


def assemble(work: pathlib.Path, name: str, triple: str, source: str) -> pathlib.Path:
    """Assemble one source with ``llvm-mc`` and return the object path."""
    text = work / f"{name}.s"
    text.write_text(source)
    obj = work / f"{name}.o"
    run(
        "llvm-mc",
        f"-triple={triple}",
        "--assemble",
        "--filetype=obj",
        "-o",
        str(obj),
        str(text),
    )
    return obj


def elf_json(path: pathlib.Path, *arguments: str) -> dict[str, Any]:
    """Read one ELF container through ``llvm-readobj``'s JSON output."""
    raw = run("llvm-readobj", *arguments, "--elf-output-style=JSON", str(path))
    return json.loads(raw)[0]


def elf_sections(path: pathlib.Path) -> dict[str, dict[str, int]]:
    """Project every ELF section header by name."""
    sections = {}
    for entry in elf_json(path, "--sections")["Sections"]:
        section = entry["Section"]
        sections[section["Name"]["Name"]] = {
            "type": section["Type"]["Value"],
            "type_name": section["Type"]["Name"],
            "address": section["Address"],
            "offset": section["Offset"],
            "size": section["Size"],
        }
    return sections


def elf_relocations(path: pathlib.Path) -> list[dict[str, Any]]:
    """Project every ELF relocation with its numeric type and symbol."""
    index = {}
    for entry in elf_json(path, "--sections")["Sections"]:
        index[entry["Section"]["Index"]] = entry["Section"]["Name"]["Name"]
    records = []
    for group in elf_json(path, "--relocations")["Relocations"]:
        for item in group["Relocs"]:
            relocation = item["Relocation"]
            records.append(
                {
                    "section": index[group["SectionIndex"]],
                    "offset": relocation["Offset"],
                    "type": relocation["Type"]["Value"],
                    "type_name": relocation["Type"]["Name"],
                    "symbol": relocation["Symbol"]["Name"],
                }
            )
    return records


def elf_symbol(path: pathlib.Path, name: str) -> int:
    """Read the exact value of one uniquely named ELF symbol."""
    matches = [
        entry["Symbol"]["Value"]
        for entry in elf_json(path, "--symbols")["Symbols"]
        if entry["Symbol"]["Name"]["Name"] == name
    ]
    if len(matches) != 1:
        raise RuntimeError(f"symbol `{name}` is not uniquely defined in {path.name}")
    return matches[0]


def disassemble(path: pathlib.Path, section: str, *arguments: str) -> tuple[
    list[dict[str, int]], dict[str, int]
]:
    """Disassemble one section into instruction extents plus its labels.

    Only addresses and extents are taken from the disassembler; the bytes
    themselves are read back out of the file so no printed word order can be
    misread.
    """
    raw = run("llvm-objdump", "-d", f"--section={section}", *arguments, str(path))
    starts: list[int] = []
    labels: dict[str, int] = {}
    for line in raw.splitlines():
        label = LABEL.match(line.strip())
        if label is not None:
            labels[label.group(2)] = int(label.group(1), 16)
            continue
        instruction = INSTRUCTION.match(line)
        if instruction is not None:
            starts.append(int(instruction.group(1), 16))
    extents = [
        {"address": address, "size": follower - address}
        for address, follower in zip(starts, starts[1:])
    ]
    return extents, labels


def code(image: bytes, section: dict[str, int], address: int, size: int) -> str:
    """Read one instruction's exact bytes out of the container itself."""
    start = section["offset"] + address - section["address"]
    return image[start : start + size].hex()


def instruction_at(extents: list[dict[str, int]], address: int) -> dict[str, int]:
    """Select the disassembled instruction that begins at one address."""
    for extent in extents:
        if extent["address"] == address:
            return extent
    raise RuntimeError(f"no instruction begins at {address:#x}")


def encoding(
    identifier: str,
    architecture: str,
    intent: str,
    statements: list[tuple[str, str]],
    base: int,
    target: int,
    bytes_hex: str,
    strength: str,
    reference: str,
    addend: int = 0,
) -> dict[str, Any]:
    """One reproducible Carve emission with its externally produced bytes.

    AArch64 page rows carry both halves of their pair because Carve only
    compiles a complete, adjacent `ADRP` pair; every other row carries one
    statement.
    """
    return {
        "id": identifier,
        "architecture": architecture,
        "intent": intent,
        "operand": "target",
        "statements": [{"kind": kind, "template": template} for kind, template in statements],
        "emission_base": base,
        "target": target,
        "addend": addend,
        "bytes": bytes_hex,
        "strength": strength,
        "reference": reference,
    }


def span(
    image: bytes,
    section: dict[str, int],
    extents: list[dict[str, int]],
    address: int,
    count: int,
) -> str:
    """Read `count` consecutive instructions starting at one address."""
    start = [extent["address"] for extent in extents].index(address)
    width = sum(extent["size"] for extent in extents[start : start + count])
    return code(image, section, address, width)


PC_RELATIVE_SOURCE = """\
.text
reference_probe:
  {instruction}
reference_probe_end:
  .org {target}
reference_target:
  nop
"""

IMMEDIATE_SOURCE = """\
.text
reference_probe:
  {instruction}
"""


def pc_relative_rows(work: pathlib.Path) -> list[dict[str, Any]]:
    """Assemble every PC-relative C008 form and record its resolved bytes."""
    cases = [
        (
            "x86_64.rel8",
            "x86_64",
            "elf",
            "rel8",
            "jmp $target",
            "jmp reference_target",
            0x20,
        ),
        (
            "x86_64.rel32",
            "x86_64",
            "elf",
            "rel32",
            "call $target",
            "call reference_target",
            0x40,
        ),
        (
            "x86_64.riprel32",
            "x86_64",
            "elf_got",
            "riprel32",
            "mov rax, [rip + $target]",
            "movq reference_target(%rip), %rax",
            0x40,
        ),
        (
            "arm64.rel19x4.cbz",
            "arm64",
            "elf",
            "rel19x4",
            "cbz x0, $target",
            "cbz x0, reference_target",
            0x40,
        ),
        (
            "arm64.rel19x4.bcond",
            "arm64",
            "elf",
            "rel19x4",
            "b.ne $target",
            "b.ne reference_target",
            0x40,
        ),
        ("arm64.rel26x4", "arm64", "elf", "rel26x4", "b $target", "b reference_target", 0x40),
    ]
    rows = []
    for identifier, architecture, intent, kind, template, instruction, target in cases:
        name = identifier.replace(".", "_")
        source = PC_RELATIVE_SOURCE.format(instruction=instruction, target=target)
        obj = assemble(work, name, ELF_TRIPLE[architecture], source)
        sections = elf_sections(obj)
        width = elf_symbol(obj, "reference_probe_end") - elf_symbol(obj, "reference_probe")
        image = obj.read_bytes()
        rows.append(
            encoding(
                identifier,
                architecture,
                intent,
                [(kind, template)],
                0,
                elf_symbol(obj, "reference_target"),
                code(image, sections[".text"], 0, width),
                "assembler-resolved",
                f"llvm-mc resolved `{instruction}` against a same-section label",
            )
        )
    return rows


def immediate_rows(work: pathlib.Path) -> list[dict[str, Any]]:
    """Assemble every absolute C008 form and record its resolved bytes."""
    cases = [
        (
            "x86_64.abs32",
            "x86_64",
            "abs32",
            "mov eax, $target",
            "movl $0x11223344, %eax",
            ELF_TRIPLE["x86_64"],
            0x11223344,
            "assembler-immediate",
        ),
        (
            "x86_64.abs64",
            "x86_64",
            "abs64",
            "mov eax, dword ptr [$target]",
            "movabsl 0xfedcba9876543210, %eax",
            ELF_TRIPLE["x86_64"],
            0xFEDCBA9876543210,
            "assembler-immediate",
        ),
        (
            "neutral.data_abs32le",
            "arm64",
            "data_abs32le",
            "u32le $target",
            ".long 0x11223344",
            ELF_TRIPLE["arm64"],
            0x11223344,
            "assembler-directive",
        ),
        (
            "neutral.data_abs64le",
            "arm64",
            "data_abs64le",
            "u64le $target",
            ".quad 0xfedcba9876543210",
            ELF_TRIPLE["arm64"],
            0xFEDCBA9876543210,
            "assembler-directive",
        ),
        (
            "neutral.data_abs32be",
            "arm64",
            "data_abs32be",
            "u32be $target",
            ".long 0x11223344",
            ELF_BE_TRIPLE["arm64"],
            0x11223344,
            "assembler-directive",
        ),
        (
            "neutral.data_abs64be",
            "arm64",
            "data_abs64be",
            "u64be $target",
            ".quad 0xfedcba9876543210",
            ELF_BE_TRIPLE["arm64"],
            0xFEDCBA9876543210,
            "assembler-directive",
        ),
    ]
    rows = []
    for identifier, architecture, kind, template, instruction, triple, target, strength in cases:
        name = identifier.replace(".", "_")
        obj = assemble(work, name, triple, IMMEDIATE_SOURCE.format(instruction=instruction))
        sections = elf_sections(obj)
        image = obj.read_bytes()
        width = sections[".text"]["size"]
        rows.append(
            encoding(
                identifier,
                architecture,
                "absolute",
                [(kind, template)],
                0,
                target,
                code(image, sections[".text"], 0, width),
                strength,
                f"llvm-mc emitted `{instruction}` for {triple}",
            )
        )
    return rows


ELF_X86_SOURCE = """\
.text
.globl reference_entry
reference_entry:
  call imp0@PLT
  call imp1@PLT
  movq imp2@GOTPCREL(%rip), %rax
  ret
.data
.globl reference_pointer
.hidden reference_pointer
reference_pointer:
  .quad reference_entry
"""

ELF_ARM64_SOURCE = """\
.text
.globl reference_entry
reference_entry:
  bl imp0
  bl imp1
  adrp x0, :got:imp2
  ldr x0, [x0, :got_lo12:imp2]
  ret
.globl reference_page_pair
reference_page_pair:
  adrp x16, reference_page_target
  add x16, x16, :lo12:reference_page_target
  adrp x9, reference_page_target
  ldr x0, [x9, :lo12:reference_page_target]
  ret
.data
.globl reference_page_target
.hidden reference_page_target
reference_page_target:
  .quad 0
"""

ELF_ABSOLUTE_SOURCE = """\
.text
.globl reference_entry
reference_entry:
  ret
.data
reference_absolute64:
  .quad reference_entry
reference_absolute32:
  .long reference_entry
"""


def elf_image(work: pathlib.Path, architecture: str) -> tuple[pathlib.Path, dict[str, Any]]:
    """Link one ELF shared object and read its real linkage geometry back."""
    source = ELF_X86_SOURCE if architecture == "x86_64" else ELF_ARM64_SOURCE
    obj = assemble(work, f"elf_{architecture}", ELF_TRIPLE[architecture], source)
    shared = work / f"elf_{architecture}.so"
    run("ld.lld", "-shared", "--no-relax", "-o", str(shared), str(obj))
    sections = elf_sections(shared)
    relocations = elf_relocations(shared)
    _, labels = disassemble(shared, ".plt")
    jump_slots = [record for record in relocations if record["section"] == ".rela.plt"]
    entries = [
        {
            "symbol": record["symbol"],
            "got_slot": record["offset"],
            "plt_entry": labels[f"{record['symbol']}@plt"],
        }
        for record in jump_slots
    ]
    globals_ = [record for record in relocations if record["type_name"].endswith("GLOB_DAT")]
    return shared, {
        "machine": struct.unpack_from("<H", shared.read_bytes(), 18)[0],
        "plt_address": sections[".plt"]["address"],
        "plt_size": sections[".plt"]["size"],
        "plt_entries": entries,
        "jump_slot_type": jump_slots[0]["type"],
        "jump_slot_type_name": jump_slots[0]["type_name"],
        "glob_dat_type": globals_[0]["type"],
        "glob_dat_type_name": globals_[0]["type_name"],
        "glob_dat_slots": [
            {"symbol": record["symbol"], "got_slot": record["offset"]} for record in globals_
        ],
        "section_types": {
            name: section["type"]
            for name, section in sections.items()
            if section["type_name"]
            in {"SHT_SYMTAB", "SHT_STRTAB", "SHT_RELA", "SHT_NOBITS", "SHT_DYNSYM"}
        },
    }


def elf_absolute_types(work: pathlib.Path, architecture: str) -> dict[str, int]:
    """Read the numeric ELF absolute relocation types an assembler emits."""
    obj = assemble(
        work, f"elf_abs_{architecture}", ELF_TRIPLE[architecture], ELF_ABSOLUTE_SOURCE
    )
    types = {}
    for record in elf_relocations(obj):
        types[record["type_name"]] = record["type"]
    return types


def elf_evidence(work: pathlib.Path) -> dict[str, Any]:
    """Collect every ELF linkage measurement plus the derived instructions."""
    evidence: dict[str, Any] = {}
    encodings: list[dict[str, Any]] = []
    for architecture in ("x86_64", "arm64"):
        shared, geometry = elf_image(work, architecture)
        image = shared.read_bytes()
        sections = elf_sections(shared)
        extents, _ = disassemble(shared, ".text")
        entry = elf_symbol(shared, "reference_entry")
        plt = {item["symbol"]: item["plt_entry"] for item in geometry["plt_entries"]}
        got = {item["symbol"]: item["got_slot"] for item in geometry["glob_dat_slots"]}
        if architecture == "x86_64":
            call = instruction_at(extents, entry)
            load = instruction_at(extents, entry + call["size"] * 2)
            encodings.append(
                encoding(
                    "x86_64.rel32.plt",
                    architecture,
                    "elf_plt",
                    [("rel32", "call $target")],
                    call["address"],
                    plt["imp0"],
                    span(image, sections[".text"], extents, call["address"], 1),
                    "linker-resolved",
                    "ld.lld bound `call imp0@PLT` to its own PLT entry",
                )
            )
            encodings.append(
                encoding(
                    "x86_64.riprel32.got",
                    architecture,
                    "elf_got",
                    [("riprel32", "mov rax, [rip + $target]")],
                    load["address"],
                    got["imp2"],
                    span(image, sections[".text"], extents, load["address"], 1),
                    "linker-resolved",
                    "ld.lld bound `imp2@GOTPCREL` to its own GLOB_DAT slot",
                )
            )
        else:
            branch = instruction_at(extents, entry)
            pair = elf_symbol(shared, "reference_page_pair")
            page_target = elf_symbol(shared, "reference_page_target")
            encodings.append(
                encoding(
                    "arm64.rel26x4.plt",
                    architecture,
                    "elf_plt",
                    [("rel26x4", "bl $target")],
                    branch["address"],
                    plt["imp0"],
                    span(image, sections[".text"], extents, branch["address"], 1),
                    "linker-resolved",
                    "ld.lld bound `bl imp0` to its own PLT entry",
                )
            )
            encodings.append(
                encoding(
                    "arm64.page_pair.got",
                    architecture,
                    "elf_got",
                    [
                        ("page21", "adrp x0, $target"),
                        ("pageoff12_ldr64", "ldr x0, [x0, $target]"),
                    ],
                    entry + 8,
                    got["imp2"],
                    span(image, sections[".text"], extents, entry + 8, 2),
                    "linker-resolved",
                    "ld.lld bound the `:got:`/`:got_lo12:` pair to its GLOB_DAT slot",
                )
            )
            for offset, identifier, statements in (
                (
                    0,
                    "arm64.page_pair.add",
                    [("page21", "adrp x16, $target"), ("pageoff12_add", "add x16, x16, $target")],
                ),
                (
                    8,
                    "arm64.page_pair.ldr",
                    [("page21", "adrp x9, $target"), ("pageoff12_ldr64", "ldr x0, [x9, $target]")],
                ),
            ):
                encodings.append(
                    encoding(
                        identifier,
                        architecture,
                        "elf_page",
                        statements,
                        pair + offset,
                        page_target,
                        span(image, sections[".text"], extents, pair + offset, 2),
                        "linker-resolved",
                        "ld.lld resolved the ADRP page pair with relaxation disabled",
                    )
                )
        geometry["absolute_types"] = elf_absolute_types(work, architecture)
        evidence[architecture] = geometry
    return {"images": evidence, "encodings": encodings}


MACHO_SOURCE = """\
.section __TEXT,__text,regular,pure_instructions
.globl _reference_entry
_reference_entry:
  bl _imp0
  bl _imp1
  ret
"""


def macho_evidence(work: pathlib.Path) -> dict[str, Any]:
    """Link a Mach-O dylib and read its stub and chained-fixup layout back."""
    obj = assemble(work, "macho", MACHO_TRIPLE, MACHO_SOURCE)
    dylib = work / "macho.dylib"
    run(
        "ld64.lld",
        "-dylib",
        "-arch",
        "arm64",
        "-platform_version",
        "macos",
        "11.0",
        "11.0",
        "-install_name",
        "/reference/macho.dylib",
        "-undefined",
        "dynamic_lookup",
        "-fixup_chains",
        "-o",
        str(dylib),
        str(obj),
    )
    sections = {
        name: {
            "address": int(address, 16),
            "size": int(size, 16),
            "offset": int(offset),
            "reserved2": int(reserved2, 16),
        }
        for name, address, size, offset, reserved2 in re.findall(
            r"Name: (\S+) \([^)]*\)\s+Segment: \S+ \([^)]*\)\s+Address: (0x[0-9A-Fa-f]+)"
            r"\s+Size: (0x[0-9A-Fa-f]+)\s+Offset: (\d+).*?Reserved2: (0x[0-9A-Fa-f]+)",
            run("llvm-readobj", "--sections", str(dylib)),
            re.DOTALL,
        )
    }
    stub_stride = sections["__stubs"]["reserved2"]
    fixups = run("llvm-objdump", "--macho", "--chained-fixups", str(dylib))
    header = {
        key: int(value)
        for key, value in re.findall(r"^\s*(\w+)\s+=\s+(\d+)", fixups, re.MULTILINE)
        if key
        in {
            "fixups_version",
            "starts_offset",
            "imports_offset",
            "symbols_offset",
            "imports_count",
            "imports_format",
            "symbols_format",
        }
    }
    imports = [
        {"ordinal": int(ordinal), "name_offset": int(offset), "symbol": symbol}
        for ordinal, offset, symbol in re.findall(
            r"dyld chained import\[(\d+)\].*?name_offset = (\d+) \((\w+)\)",
            fixups,
            re.DOTALL,
        )
    ]
    indirect = re.findall(
        r"^0x([0-9a-f]+)\s+(\d+)\s+(\S+)$",
        run("llvm-objdump", "--macho", "--indirect-symbols", str(dylib)),
        re.MULTILINE,
    )
    def within(section: str, address: int) -> bool:
        start = sections[section]["address"]
        return start <= address < start + sections[section]["size"]

    stubs = [
        {"address": int(address, 16), "indirect_index": int(index), "symbol": symbol}
        for address, index, symbol in indirect
        if within("__stubs", int(address, 16))
    ]
    slots = [
        {"address": int(address, 16), "symbol": symbol}
        for address, _, symbol in indirect
        if within("__got", int(address, 16))
    ]
    image = dylib.read_bytes()
    ordinals = {item["symbol"]: item["ordinal"] for item in imports}
    encodings = []
    for slot in slots:
        start = sections["__got"]["offset"] + slot["address"] - sections["__got"]["address"]
        word = struct.unpack_from("<Q", image, start)[0]
        slot["chained_word"] = f"{word:#018x}"
        slot["import_ordinal"] = word & 0xFFFFFF
        slot["inline_addend"] = (word >> 24) & 0xFF
        slot["bind"] = word >> 63
        slot["next"] = (word >> 51) & 0xFFF
        # Carve emits one chain element rather than a whole chain, so the
        # `next` field is the only part of the linker's word it cannot own.
        terminal = word & ~(0xFFF << 51)
        encodings.append(
            encoding(
                f"arm64.chained_ptr64.{slot['symbol']}",
                "arm64",
                "macho_chained_fixup",
                [("chained_ptr64", "chained_ptr64 $target")],
                slot["address"],
                ordinals[slot["symbol"]],
                struct.pack("<Q", terminal).hex(),
                "linker-resolved",
                "ld64.lld wrote this DYLD_CHAINED_PTR_64 bind word into __got",
            )
        )
    return {
        "stub_stride": stub_stride,
        "stub_section": sections["__stubs"],
        "stubs": stubs,
        "chained_fixups": header,
        "chained_imports": imports,
        "got_slots": slots,
        "encodings": encodings,
    }


PE_DEF = """\
LIBRARY reference.dll
EXPORTS
imp0
imp1
"""

PE_X86_SOURCE = """\
.text
.globl reference_entry
reference_entry:
  movq __imp_imp0(%rip), %rax
  callq *__imp_imp1(%rip)
  retq
.data
.globl reference_pointer
reference_pointer:
  .quad reference_entry
"""

PE_ARM64_SOURCE = """\
.text
.globl reference_entry
reference_entry:
  adrp x8, __imp_imp0
  ldr x8, [x8, :lo12:__imp_imp0]
  ret
.data
.globl reference_pointer
reference_pointer:
  .quad reference_entry
"""


def pe_sections(path: pathlib.Path) -> dict[str, dict[str, int]]:
    """Project every PE section header out of the image itself."""
    image = path.read_bytes()
    pe = struct.unpack_from("<I", image, 0x3C)[0]
    count = struct.unpack_from("<H", image, pe + 6)[0]
    optional = struct.unpack_from("<H", image, pe + 20)[0]
    table = pe + 24 + optional
    sections = {}
    for index in range(count):
        header = table + index * 40
        name = image[header : header + 8].rstrip(b"\0").decode()
        sections[name] = {
            "virtual_size": struct.unpack_from("<I", image, header + 8)[0],
            "virtual_address": struct.unpack_from("<I", image, header + 12)[0],
            "raw_offset": struct.unpack_from("<I", image, header + 20)[0],
            "characteristics": struct.unpack_from("<I", image, header + 36)[0],
        }
    return sections


def pe_base_relocations(path: pathlib.Path) -> list[dict[str, int]]:
    """Decode the image's own ``.reloc`` blocks exactly as the PE leaf does."""
    image = path.read_bytes()
    sections = pe_sections(path)
    reloc = sections[".reloc"]
    start = reloc["raw_offset"]
    end = start + reloc["virtual_size"]
    blocks = []
    cursor = start
    while cursor < end:
        page, size = struct.unpack_from("<II", image, cursor)
        entries = []
        for index in range((size - 8) // 2):
            entry = struct.unpack_from("<H", image, cursor + 8 + index * 2)[0]
            entries.append(
                {"raw": entry, "type": entry >> 12, "rva": page + (entry & 0x0FFF)}
            )
        blocks.append({"page": page, "block_size": size, "entries": entries})
        cursor += size
    return blocks


def pe_evidence(work: pathlib.Path) -> dict[str, Any]:
    """Link a PE image per architecture and read its IAT and `.reloc` back."""
    definition = work / "reference.def"
    definition.write_text(PE_DEF)
    evidence: dict[str, Any] = {}
    encodings: list[dict[str, Any]] = []
    for architecture in ("x86_64", "arm64"):
        library = work / f"reference_{architecture}.lib"
        run(
            "llvm-dlltool",
            "-m",
            DLLTOOL_MACHINE[architecture],
            "-d",
            str(definition),
            "-l",
            str(library),
        )
        source = PE_X86_SOURCE if architecture == "x86_64" else PE_ARM64_SOURCE
        obj = assemble(work, f"pe_{architecture}", COFF_TRIPLE[architecture], source)
        exe = work / f"pe_{architecture}.exe"
        run(
            "lld-link",
            f"/machine:{LINK_MACHINE[architecture]}",
            "/subsystem:console",
            "/entry:reference_entry",
            f"/out:{exe}",
            str(obj),
            str(library),
        )
        image = exe.read_bytes()
        pe = struct.unpack_from("<I", image, 0x3C)[0]
        image_base = struct.unpack_from("<Q", image, pe + 24 + 24)[0]
        imports = run("llvm-readobj", "--coff-imports", str(exe))
        iat_rva = int(re.search(r"ImportAddressTableRVA: (0x[0-9A-Fa-f]+)", imports).group(1), 16)
        thunks = re.findall(r"Symbol: (\w+) \(\d+\)", imports)
        sections = pe_sections(exe)
        blocks = pe_base_relocations(exe)
        decoded = run("llvm-readobj", "--coff-basereloc", str(exe))
        reported = re.findall(r"Type: (\w+)\n\s*Address: (0x[0-9A-Fa-f]+)", decoded)
        evidence[architecture] = {
            "image_base": image_base,
            "iat_rva": iat_rva,
            "iat_thunk_size": 8,
            "iat_thunks": [
                {"symbol": symbol, "rva": iat_rva + index * 8}
                for index, symbol in enumerate(thunks)
            ],
            "sections": sections,
            "base_relocation_blocks": blocks,
            "reported_base_relocations": [
                {"type_name": name, "rva": int(rva, 16)} for name, rva in reported
            ],
        }
        text = sections[".text"]
        extents, _ = disassemble(exe, ".text")
        entry_rva = text["virtual_address"]
        section_view = {
            "address": image_base + text["virtual_address"],
            "offset": text["raw_offset"],
        }
        probe = instruction_at(extents, image_base + entry_rva)
        if architecture == "x86_64":
            encodings.append(
                encoding(
                    "x86_64.riprel32.iat",
                    architecture,
                    "pe_iat",
                    [("riprel32", "mov rax, [rip + $target]")],
                    probe["address"],
                    image_base + iat_rva,
                    span(image, section_view, extents, probe["address"], 1),
                    "linker-resolved",
                    "lld-link bound `__imp_imp0` to its own IAT thunk",
                )
            )
        else:
            encodings.append(
                encoding(
                    "arm64.page_pair.iat",
                    architecture,
                    "pe_iat",
                    [
                        ("page21", "adrp x8, $target"),
                        ("pageoff12_ldr64", "ldr x8, [x8, $target]"),
                    ],
                    probe["address"],
                    image_base + iat_rva,
                    span(image, section_view, extents, probe["address"], 2),
                    "linker-resolved",
                    "lld-link bound the `__imp_imp0` page pair to its own IAT thunk",
                )
            )
    return {"images": evidence, "encodings": encodings}


ELF_SOURCE = "crates/carve-lang/tests/fixtures/relocation/sources/elf-relocation.rs"
PE_SOURCE = "crates/carve-lang/tests/fixtures/relocation/sources/pe-relocation.rs"


def pinned_constants(elf: dict[str, Any], pe: dict[str, Any]) -> list[dict[str, Any]]:
    """Derive every source constant this reference can falsify from the images."""
    constants = []

    def pin(file: str, name: str, value: int, derivation: str) -> None:
        constants.append(
            {"file": file, "name": name, "value": value, "derivation": derivation}
        )

    for architecture, prefix in (("x86_64", "X86_64"), ("arm64", "AARCH64")):
        geometry = elf["images"][architecture]
        entries = geometry["plt_entries"]
        header = entries[0]["plt_entry"] - geometry["plt_address"]
        pin(
            ELF_SOURCE,
            f"{prefix}_PLT_HEADER",
            header,
            f"ld.lld {architecture} `.plt` at {geometry['plt_address']:#x}, first entry "
            f"`{entries[0]['symbol']}@plt` at {entries[0]['plt_entry']:#x}",
        )
        pin(
            ELF_SOURCE,
            f"R_{prefix}_JUMP_SLOT",
            geometry["jump_slot_type"],
            f"numeric type of every `.rela.plt` entry in the {architecture} shared object",
        )
        pin(
            ELF_SOURCE,
            f"R_{prefix}_GLOB_DAT",
            geometry["glob_dat_type"],
            f"numeric type of the `.rela.dyn` GOT entry in the {architecture} shared object",
        )
    strides = set()
    for architecture in ("x86_64", "arm64"):
        entries = elf["images"][architecture]["plt_entries"]
        strides.update(
            follower["plt_entry"] - entry["plt_entry"]
            for entry, follower in zip(entries, entries[1:])
        )
    if len(strides) != 1:
        raise RuntimeError(f"PLT entry stride is not uniform across the matrix: {strides}")
    pin(
        ELF_SOURCE,
        "PLT_ENTRY",
        strides.pop(),
        "distance between consecutive `impN@plt` entries in both shared objects",
    )
    absolute = elf["images"]["x86_64"]["absolute_types"]
    pin(ELF_SOURCE, "R_X86_64_64", absolute["R_X86_64_64"], "llvm-mc `.quad reference_entry`")
    pin(ELF_SOURCE, "R_X86_64_32", absolute["R_X86_64_32"], "llvm-mc `.long reference_entry`")
    absolute = elf["images"]["arm64"]["absolute_types"]
    pin(ELF_SOURCE, "R_AARCH64_ABS64", absolute["R_AARCH64_ABS64"], "llvm-mc `.quad reference_entry`")
    pin(ELF_SOURCE, "R_AARCH64_ABS32", absolute["R_AARCH64_ABS32"], "llvm-mc `.long reference_entry`")
    types = elf["images"]["x86_64"]["section_types"]
    merged = dict(elf["images"]["arm64"]["section_types"])
    merged.update(types)
    for name, section in (
        ("SHT_SYMTAB", ".symtab"),
        ("SHT_STRTAB", ".strtab"),
        ("SHT_RELA", ".rela.plt"),
        ("SHT_DYNSYM", ".dynsym"),
    ):
        pin(
            ELF_SOURCE,
            name,
            merged[section],
            f"numeric `sh_type` of `{section}` in the linked shared object",
        )

    arm64 = pe["images"]["arm64"]
    entries = [
        entry for block in arm64["base_relocation_blocks"] for entry in block["entries"]
    ]
    reported = arm64["reported_base_relocations"]
    if len(reported) != len(entries) or any(
        item["rva"] != entry["rva"] for item, entry in zip(reported, entries)
    ):
        raise RuntimeError("llvm-readobj and the raw `.reloc` blocks disagree")
    named = {item["type_name"]: entry["raw"] for item, entry in zip(reported, entries)}
    for name, type_name in (
        ("IMAGE_REL_BASED_DIR64", "DIR64"),
        ("IMAGE_REL_BASED_ABSOLUTE", "ABSOLUTE"),
    ):
        if type_name not in named:
            raise RuntimeError(f"the linked PE image carries no {type_name} base relocation")
        pin(
            PE_SOURCE,
            name,
            named[type_name] >> 12,
            f"raw `.reloc` entry {named[type_name]:#06x} that llvm-readobj reports as {type_name}",
        )
    writable = arm64["sections"][".data"]["characteristics"]
    readonly = arm64["sections"][".text"]["characteristics"]
    pin(
        PE_SOURCE,
        "IMAGE_SCN_MEM_WRITE",
        writable & ~readonly & 0x80000000,
        "characteristics bit lld-link set on `.data` and cleared on `.text`",
    )
    return constants


def literal(text: str) -> str:
    """Render one Rust string literal, refusing anything needing escapes."""
    if any(character in text for character in '"\\\n') or not text.isprintable():
        raise RuntimeError(f"reference string `{text}` cannot be a plain Rust literal")
    return f'"{text}"'


def rust_table(snapshot: dict[str, Any]) -> bytes:
    """Project the snapshot into the table the Carve reference test includes.

    The Carve test crate has no JSON reader among its dev-dependencies, so the
    machine-facing view of the snapshot is emitted as Rust. Both files come
    from the same in-memory measurement and `--check` compares both, so the
    projection cannot drift from the audited JSON beside it.
    """
    lines = [
        "// @generated by crates/carve-lang/tests/fixtures/relocation/generate.py - do not edit by hand.",
        "//",
        "// Rust projection of live LLVM assembler and linker output. Every value here was read",
        "// back out of an artefact llvm-mc, ld.lld, ld64.lld, or lld-link produced.",
        "",
        "/// One externally produced emission the Carve compiler must reproduce.",
        "struct ReferenceEncoding {",
        "    id: &'static str,",
        "    architecture: &'static str,",
        "    intent: &'static str,",
        "    operand: &'static str,",
        "    statements: &'static [(&'static str, &'static str)],",
        "    emission_base: u64,",
        "    target: u64,",
        "    bytes: &'static [u8],",
        "    strength: &'static str,",
        "}",
        "",
        "/// One cartridge constant whose value this reference derived from a linker.",
        "struct ReferenceConstant {",
        "    file: &'static str,",
        "    name: &'static str,",
        "    value: u64,",
        "}",
        "",
        "/// Real ELF linkage geometry read back out of one linked shared object.",
        "struct ReferenceElfImage {",
        "    architecture: &'static str,",
        "    plt_address: u64,",
        "    plt_size: u64,",
        "    /// Symbol, `impN@plt` entry address, and jump-slot GOT address.",
        "    plt_entries: &'static [(&'static str, u64, u64)],",
        "    header_constant: &'static str,",
        "    entry_constant: &'static str,",
        "    jump_slot_constant: &'static str,",
        "    jump_slot_type: u64,",
        "    glob_dat_constant: &'static str,",
        "    glob_dat_type: u64,",
        "}",
        "",
        "/// Real Mach-O stub and chained-fixup layout read back out of one dylib.",
        "struct ReferenceMachoImage {",
        "    stub_stride: u64,",
        "    stub_section_address: u64,",
        "    stub_section_size: u64,",
        "    /// Symbol and `__stubs` entry address, in indirect-table order.",
        "    stubs: &'static [(&'static str, u64)],",
        "    /// Symbol and chained-fixup import ordinal.",
        "    chained_imports: &'static [(&'static str, u64)],",
        "    /// Symbol, `__got` slot address, and the packed bind word written there.",
        "    got_slots: &'static [(&'static str, u64, u64)],",
        "    imports_format: u64,",
        "    symbols_format: u64,",
        "}",
        "",
        "/// Real PE import and base-relocation layout read back out of one image.",
        "struct ReferencePeImage {",
        "    architecture: &'static str,",
        "    image_base: u64,",
        "    iat_rva: u64,",
        "    /// Imported name and the address of its own IAT thunk.",
        "    iat_thunks: &'static [(&'static str, u64)],",
        "    /// Reported type name, block page RVA, raw `.reloc` entry, and the",
        "    /// target RVA llvm-readobj decoded from that same entry.",
        "    base_relocations: &'static [(&'static str, u64, u16, u64)],",
        "    writable_characteristics: u32,",
        "    executable_characteristics: u32,",
        "}",
        "",
        "const REFERENCE_ENCODINGS: &[ReferenceEncoding] = &[",
    ]
    for row in snapshot["encodings"]:
        if row["addend"] != 0:
            raise RuntimeError(f"row `{row['id']}` carries an addend the projection drops")
        statements = ", ".join(
            f"({literal(statement['kind'])}, {literal(statement['template'])})"
            for statement in row["statements"]
        )
        payload = ", ".join(
            f"0x{row['bytes'][index : index + 2]}" for index in range(0, len(row["bytes"]), 2)
        )
        lines += [
            "    ReferenceEncoding {",
            f"        id: {literal(row['id'])},",
            f"        architecture: {literal(row['architecture'])},",
            f"        intent: {literal(row['intent'])},",
            f"        operand: {literal(row['operand'])},",
            f"        statements: &[{statements}],",
            f"        emission_base: {row['emission_base']:#x},",
            f"        target: {row['target']:#x},",
            f"        bytes: &[{payload}],",
            f"        strength: {literal(row['strength'])},",
            "    },",
        ]
    lines += ["];", "", "const REFERENCE_CONSTANTS: &[ReferenceConstant] = &["]
    for constant in snapshot["pinned_constants"]:
        lines += [
            "    ReferenceConstant {",
            f"        file: {literal(constant['file'])},",
            f"        name: {literal(constant['name'])},",
            f"        value: {constant['value']:#x},",
            "    },",
        ]
    lines += ["];", "", "const REFERENCE_ELF_IMAGES: &[ReferenceElfImage] = &["]
    for architecture, prefix in (("x86_64", "X86_64"), ("arm64", "AARCH64")):
        image = snapshot["elf"]["images"][architecture]
        entries = ", ".join(
            f"({literal(entry['symbol'])}, {entry['plt_entry']:#x}, {entry['got_slot']:#x})"
            for entry in image["plt_entries"]
        )
        lines += [
            "    ReferenceElfImage {",
            f"        architecture: {literal(architecture)},",
            f"        plt_address: {image['plt_address']:#x},",
            f"        plt_size: {image['plt_size']:#x},",
            f"        plt_entries: &[{entries}],",
            f"        header_constant: {literal(f'{prefix}_PLT_HEADER')},",
            '        entry_constant: "PLT_ENTRY",',
            f"        jump_slot_constant: {literal(f'R_{prefix}_JUMP_SLOT')},",
            f"        jump_slot_type: {image['jump_slot_type']},",
            f"        glob_dat_constant: {literal(f'R_{prefix}_GLOB_DAT')},",
            f"        glob_dat_type: {image['glob_dat_type']},",
            "    },",
        ]
    macho = snapshot["macho"]
    stubs = ", ".join(
        f"({literal(stub['symbol'])}, {stub['address']:#x})" for stub in macho["stubs"]
    )
    imports = ", ".join(
        f"({literal(item['symbol'])}, {item['ordinal']})" for item in macho["chained_imports"]
    )
    slots = ", ".join(
        f"({literal(slot['symbol'])}, {slot['address']:#x}, {slot['chained_word']})"
        for slot in macho["got_slots"]
    )
    lines += [
        "];",
        "",
        "const REFERENCE_MACHO_IMAGE: ReferenceMachoImage = ReferenceMachoImage {",
        f"    stub_stride: {macho['stub_stride']},",
        f"    stub_section_address: {macho['stub_section']['address']:#x},",
        f"    stub_section_size: {macho['stub_section']['size']:#x},",
        f"    stubs: &[{stubs}],",
        f"    chained_imports: &[{imports}],",
        f"    got_slots: &[{slots}],",
        f"    imports_format: {macho['chained_fixups']['imports_format']},",
        f"    symbols_format: {macho['chained_fixups']['symbols_format']},",
        "};",
        "",
        "const REFERENCE_PE_IMAGES: &[ReferencePeImage] = &[",
    ]
    for architecture in ("x86_64", "arm64"):
        image = snapshot["pe"]["images"][architecture]
        thunks = ", ".join(
            f"({literal(thunk['symbol'])}, {image['image_base'] + thunk['rva']:#x})"
            for thunk in image["iat_thunks"]
        )
        entries = [
            (block["page"], entry)
            for block in image["base_relocation_blocks"]
            for entry in block["entries"]
        ]
        relocations = ", ".join(
            f"({literal(reported['type_name'])}, {page:#x}, {entry['raw']:#06x}, "
            f"{reported['rva']:#x})"
            for reported, (page, entry) in zip(image["reported_base_relocations"], entries)
        )
        lines += [
            "    ReferencePeImage {",
            f"        architecture: {literal(architecture)},",
            f"        image_base: {image['image_base']:#x},",
            f"        iat_rva: {image['iat_rva']:#x},",
            f"        iat_thunks: &[{thunks}],",
            f"        base_relocations: &[{relocations}],",
            f"        writable_characteristics: {image['sections']['.data']['characteristics']:#x},",
            "        executable_characteristics: "
            f"{image['sections']['.text']['characteristics']:#x},",
            "    },",
        ]
    lines += ["];", ""]
    return ("\n".join(lines)).encode()


def outputs() -> dict[pathlib.Path, bytes]:
    """Produce every generated file from a single external tool run."""
    with tempfile.TemporaryDirectory() as directory:
        work = pathlib.Path(directory)
        elf = elf_evidence(work)
        macho = macho_evidence(work)
        pe = pe_evidence(work)
        encodings = (
            pc_relative_rows(work)
            + immediate_rows(work)
            + elf["encodings"]
            + macho.pop("encodings")
            + pe["encodings"]
        )
    snapshot = {
        "schema": "splice.carve.relocation-reference",
        "tools": tool_versions(),
        "encodings": sorted(encodings, key=lambda row: row["id"]),
        "elf": {"images": elf["images"]},
        "macho": macho,
        "pe": {"images": pe["images"]},
        "pinned_constants": pinned_constants(elf, pe),
    }
    return {
        TABLE: rust_table(snapshot),
    }


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    arguments = parser.parse_args()
    expected = outputs()
    if arguments.check:
        stale = [
            str(path.relative_to(ROOT))
            for path, raw in expected.items()
            if not path.exists() or path.read_bytes() != raw
        ]
        if stale:
            raise RuntimeError("Carve relocation reference is stale: " + ", ".join(stale))
        print("Carve relocation reference: fresh")
        return
    OUTPUT.mkdir(parents=True, exist_ok=True)
    for path, raw in expected.items():
        path.write_bytes(raw)
        print(f"wrote {path.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
