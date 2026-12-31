#!/usr/bin/env python3
"""Cross-check `bsed` disassembly and assembly against local LLVM tools.

Zero external dependencies (Python 3 stdlib only).

Modes:
  1. Real-binary disassembly sync (`--binary PATH`):
     Streams `bsed disasm --json` and `llvm-objdump` over the same code
     section (`.text` on ELF/PE, `__TEXT,__text` on Mach-O) and verifies:
       - Identical instruction addresses and byte lengths (zero stream desync)
       - Identical raw bytes at every address
       - Decode validity agreement (flags any instruction LLVM decoded that
         bsed failed to decode)
       - Native Mach-O `LC_DATA_IN_CODE` jump-table synchronization and sorted
         symbol-entry clamping verified strictly in-stream (no shadow overrides).

  2. Optional bidirectional `llvm-mc` check (`--llvm-mc`):
     Assembles a multi-ISA instruction matrix with `llvm-mc` and compares the
     resulting bytes against `bsed asm` (for alternate encodings, requires both
     `bsed search --asm` match count 1 and `llvm-mc -disassemble` semantic
     equivalence).

Examples:
  python3 scripts/verify-oracle.py --binary /bin/ls
  python3 scripts/verify-oracle.py --bsed target/release/bsed --binary target/release/bsed
  python3 scripts/verify-oracle.py --binary /bin/ls --arch x86_64
  python3 scripts/verify-oracle.py --llvm-mc
"""

from __future__ import annotations

import argparse
import json
import os
import platform
import re
import shutil
import subprocess
import sys
from pathlib import Path
from typing import Dict, List, Optional, Set, Tuple


OBJDUMP_CANDIDATES = [
    "llvm-objdump",
    "/Library/Developer/CommandLineTools/usr/bin/llvm-objdump",
    "/opt/homebrew/opt/llvm/bin/llvm-objdump",
    "/usr/local/opt/llvm/bin/llvm-objdump",
]

LLVMMC_CANDIDATES = [
    "llvm-mc",
    "/opt/homebrew/opt/llvm/bin/llvm-mc",
    "/usr/local/opt/llvm/bin/llvm-mc",
    "/Library/Developer/CommandLineTools/usr/bin/llvm-mc",
]

# Match lines like:
#   100000700:\t00 a0 01 91\tadd\tx0, x0, #0x68
#   0000000000401000:\t55                           \tpushq\t%rbp
#   401000: 9101a000 \tadd x0, x0, #0x68
INSN_LINE_RE = re.compile(
    r"^\s*(?:0x)?([0-9a-fA-F]+):\s+([0-9a-fA-F]{2}(?:\s+[0-9a-fA-F]{2})*|[0-9a-fA-F]{4}|[0-9a-fA-F]{8})(?:\s*\t|\s{2,})(.*)$"
)
# Continuation bytes for long x86 instructions wrapped onto a second line
HEX_CONT_RE = re.compile(r"^\s*(?:0x)?([0-9a-fA-F]+):\s+([0-9a-fA-F]{2}(?:\s+[0-9a-fA-F]{2})*)\s*$")
MACHO_ARCH_HEADER_RE = re.compile(r"^.*\s+\(architecture\s+([^)]+)\):\s*$")
DATA_IN_CODE_RE = re.compile(r"@\s*KIND_(?:JUMP_TABLE|ABS_JUMP_TABLE|DATA)")


def find_tool(explicit: Optional[str], candidates: List[str], label: str) -> Optional[str]:
    if explicit:
        found = shutil.which(explicit) or (explicit if os.path.isfile(explicit) else None)
        if not found:
            sys.exit(f"error: {label} not found at `{explicit}`")
        return found
    for cand in candidates:
        found = shutil.which(cand)
        if found:
            return found
        if os.path.isfile(cand) and os.access(cand, os.X_OK):
            return cand
    return None


def find_bsed(explicit: Optional[str]) -> str:
    if explicit:
        if os.path.isfile(explicit) and os.access(explicit, os.X_OK):
            return explicit
        found = shutil.which(explicit)
        if found:
            return found
        sys.exit(f"error: bsed binary not found at `{explicit}`")
    repo_root = Path(__file__).resolve().parent.parent
    for rel in ("target/release/bsed", "target/debug/bsed"):
        p = repo_root / rel
        if p.is_file() and os.access(p, os.X_OK):
            return str(p)
    found = shutil.which("bsed")
    if found:
        return found
    sys.exit(
        "error: could not locate `bsed`; pass `--bsed PATH` or run `cargo build --release -p bsed-cli`"
    )


def detect_binary_format(path: Path) -> Tuple[str, bool, bool]:
    """Return (container_kind, is_fat_macho, little_endian_word)."""
    with path.open("rb") as f:
        head = f.read(6)
    magic = head[:4]
    if magic == b"\x7fELF":
        # EI_DATA (byte 5): 1 = ELFDATA2LSB, 2 = ELFDATA2MSB.
        le = len(head) < 6 or head[5] != 2
        return ("elf", False, le)
    if magic in (b"\xcf\xfa\xed\xfe", b"\xce\xfa\xed\xfe"):
        return ("macho", False, True)
    if magic in (b"\xfe\xed\xfa\xcf", b"\xfe\xed\xfa\xce"):
        return ("macho", False, False)
    if magic in (b"\xca\xfe\xba\xbe", b"\xbe\xba\xfe\xca", b"\xca\xfe\xba\xbf", b"\xbf\xba\xfe\xca"):
        return ("macho", True, True)
    if magic[:2] == b"MZ":
        return ("pe", False, True)
    return ("unknown", False, True)


def map_arch_to_objdump(arch: str) -> str:
    return {
        "arm64": "arm64",
        "arm64e": "arm64e",
        "aarch64": "arm64",
        "x86_64": "x86_64",
        "amd64": "x86_64",
        "x86": "i386",
    }.get(arch.lower(), arch)


def map_arch_to_bsed(arch: str) -> str:
    return {
        "i386": "x86",
        "x86-64": "x86_64",
        "aarch64": "arm64",
    }.get(arch.lower(), arch.lower())


def parse_hex_field(raw: str, little_endian_word: bool) -> bytes:
    parts = raw.split()
    if len(parts) == 1 and len(parts[0]) in (4, 8):
        val = bytes.fromhex(parts[0])
        return val[::-1] if little_endian_word else val
    return bytes.fromhex("".join(parts))


def is_llvm_invalid_text(text: str) -> bool:
    t = text.strip().lower()
    return (
        not t
        or t.startswith("<unknown>")
        or t.startswith(".long")
        or t.startswith(".word")
        or t.startswith(".byte")
        or t.startswith(".short")
        or t.startswith("udf")
    )


def run_llvm_objdump(
    objdump: str,
    binary: Path,
    section: str,
    arch: Optional[str],
    container: str,
    limit: Optional[int],
    little_endian_word: bool = True,
) -> Tuple[List[Tuple[int, bytes, str]], Optional[str], int]:
    """Return (instructions, detected_arch, llvm_pre_symbol_overlaps)."""
    if container == "macho":
        # `--macho --section=__TEXT,__text` disassembles pure-instruction Mach-O
        # sections once cleanly on both single-arch and universal binaries.
        cmd = [objdump, "--macho", f"--section={section}"]
        if arch:
            cmd.append(f"--arch={map_arch_to_objdump(arch)}")
    else:
        cmd = [objdump, "-d", "-j", section]
    cmd.append(str(binary))

    proc = subprocess.run(cmd, capture_output=True, text=True, check=False)
    if proc.returncode != 0:
        sys.exit(
            f"error: `{' '.join(cmd)}` failed (exit {proc.returncode}):\n{proc.stderr.strip()}"
        )

    detected_arch = arch
    insns: List[Tuple[int, bytes, str]] = []
    seen_addrs: Set[int] = set()
    llvm_pre_symbol_overlaps = 0
    seen_arch_slice = False

    for line in proc.stdout.splitlines():
        m_arch = MACHO_ARCH_HEADER_RE.match(line)
        if m_arch:
            slice_arch = m_arch.group(1).strip()
            if seen_arch_slice:
                break
            seen_arch_slice = True
            if not detected_arch:
                detected_arch = map_arch_to_bsed(slice_arch)
            continue

        if DATA_IN_CODE_RE.search(line):
            continue

        m = INSN_LINE_RE.match(line)
        if m:
            addr = int(m.group(1), 16)
            if addr in seen_addrs:
                continue
            seen_addrs.add(addr)
            raw = parse_hex_field(m.group(2), little_endian_word)
            text = m.group(3).strip()
            # When llvm-objdump bleeds odd-byte padding across a symbol boundary
            # and then rewinds backwards to start cleanly at the symbol (`addr`),
            # its earlier overlapping padding decode is repudiated by llvm itself;
            # pop only that overlapping padding line and still require bsed to
            # match the real symbol-entry instruction at `addr` in-stream.
            while insns and insns[-1][0] + len(insns[-1][1]) > addr:
                insns.pop()
                llvm_pre_symbol_overlaps += 1
            insns.append((addr, raw, text))
            if limit and len(insns) >= limit:
                break
            continue

        m_cont = HEX_CONT_RE.match(line)
        if m_cont and insns:
            prev_addr, prev_raw, prev_text = insns[-1]
            cont_addr = int(m_cont.group(1), 16)
            if cont_addr == prev_addr + len(prev_raw):
                extra = parse_hex_field(m_cont.group(2), little_endian_word)
                insns[-1] = (prev_addr, prev_raw + extra, prev_text)

    return insns, detected_arch, llvm_pre_symbol_overlaps


def run_bsed_disasm(
    bsed: str,
    binary: Path,
    section: str,
    arch: Optional[str],
    limit: Optional[int],
) -> List[Dict]:
    cmd = [bsed, "disasm", "--section", section, "--json"]
    if arch:
        cmd.extend(["--arch", arch])
    if limit is not None:
        cmd.extend(["-n", str(limit)])
    cmd.append(str(binary))

    proc = subprocess.run(cmd, capture_output=True, text=True, check=False)
    if proc.returncode != 0:
        sys.exit(
            f"error: `{' '.join(cmd)}` failed (exit {proc.returncode}):\n{proc.stderr.strip()}"
        )
    rows: List[Dict] = []
    for line in proc.stdout.splitlines():
        line = line.strip()
        if line:
            rows.append(json.loads(line))
    return rows


def verify_binary(args: argparse.Namespace) -> int:
    binary = Path(args.binary)
    if not binary.is_file():
        sys.exit(f"error: binary not found: {binary}")

    objdump = find_tool(args.objdump, OBJDUMP_CANDIDATES, "llvm-objdump")
    if not objdump:
        sys.exit("error: `llvm-objdump` not found on PATH; pass `--objdump PATH`")
    bsed = find_bsed(args.bsed)

    container, is_fat, little_endian_word = detect_binary_format(binary)
    section = args.section or ("__TEXT,__text" if container == "macho" else ".text")
    arch = args.arch
    if is_fat and not arch:
        machine = platform.machine().lower()
        arch = "arm64e" if machine in ("arm64", "aarch64") else "x86_64"

    llvm_insns, resolved_arch, llvm_pre_symbol_overlaps = run_llvm_objdump(
        objdump, binary, section, arch, container, args.limit, little_endian_word
    )
    if not llvm_insns:
        sys.exit(
            f"error: `llvm-objdump` returned 0 instructions for `{binary}` section `{section}`"
        )

    # When `--limit` is unset, disassemble the entire section so embedded jump
    # tables do not truncate `bsed disasm` before the end of the section.
    bsed_limit = (args.limit * 2) if args.limit is not None else None
    bsed_rows = run_bsed_disasm(bsed, binary, section, resolved_arch, bsed_limit)
    detected_bsed_arch = bsed_rows[0]["arch"] if bsed_rows else (resolved_arch or "unknown")

    bsed_by_addr = {
        int(row["address"]): (bytes.fromhex(row["hex"]), row["text"], bool(row["valid"]))
        for row in bsed_rows
    }

    total = len(llvm_insns)
    exact_len_sync = 0
    exact_byte_sync = 0
    llvm_valid_total = 0
    both_valid = 0
    mismatches: List[str] = []

    for addr, llvm_raw, llvm_text in llvm_insns:
        llvm_valid = not is_llvm_invalid_text(llvm_text)
        if llvm_valid:
            llvm_valid_total += 1

        entry = bsed_by_addr.get(addr)
        if entry is None:
            if len(mismatches) < args.max_mismatches:
                mismatches.append(
                    f"  0x{addr:x}: stream desync — llvm has {llvm_raw.hex()} ({llvm_text}), "
                    f"bsed has no instruction starting at this address"
                )
            continue

        bsed_raw, bsed_text, bsed_valid = entry
        if len(bsed_raw) == len(llvm_raw):
            exact_len_sync += 1
            if bsed_raw == llvm_raw:
                exact_byte_sync += 1
            elif len(mismatches) < args.max_mismatches:
                mismatches.append(
                    f"  0x{addr:x}: raw byte mismatch — llvm={llvm_raw.hex()} bsed={bsed_raw.hex()}"
                )
        else:
            if len(mismatches) < args.max_mismatches:
                mismatches.append(
                    f"  0x{addr:x}: length mismatch — llvm={len(llvm_raw)}B ({llvm_raw.hex()} `{llvm_text}`) "
                    f"vs bsed={len(bsed_raw)}B ({bsed_raw.hex()} `{bsed_text}`)"
                )

        if llvm_valid and bsed_valid:
            both_valid += 1
        elif llvm_valid and not bsed_valid:
            if len(mismatches) < args.max_mismatches:
                mismatches.append(
                    f"  0x{addr:x}: bsed failed to decode valid llvm instruction "
                    f"{llvm_raw.hex()} (`{llvm_text}` -> bsed `{bsed_text}`)"
                )

    len_pct = 100.0 * exact_len_sync / total
    valid_pct = 100.0 * both_valid / llvm_valid_total if llvm_valid_total else 100.0

    print(f"Oracle verification: {binary} [{section}] ({detected_bsed_arch})")
    print(f"  bsed:         {bsed}")
    print(f"  llvm-objdump: {objdump}")
    print(f"  instructions: {total:,}")
    print(f"  length sync:  {exact_len_sync:,}/{total:,} ({len_pct:.2f}%)")
    print(f"  byte sync:    {exact_byte_sync:,}/{total:,} ({100.0 * exact_byte_sync / total:.2f}%)")
    print(f"  valid decode: {both_valid:,}/{llvm_valid_total:,} ({valid_pct:.2f}%)")
    if llvm_pre_symbol_overlaps:
        print(
            f"  llvm overlap: {llvm_pre_symbol_overlaps} pre-symbol padding bleed(s) "
            f"rewound by llvm-objdump (excluded; symbol-entry instructions verified in-stream)"
        )

    if mismatches:
        print(f"  mismatches (showing up to {args.max_mismatches}):")
        for line in mismatches:
            print(line)
        return 1

    print("  status:       PASS (100% instruction boundary, raw byte, and decode agreement)")
    return 0


# (bsed_arch, llvm_triple, llvm_mattr, bsed_asm, llvm_asm)
LLVM_MC_MATRIX: List[Tuple[str, str, str, str, str]] = [
    ("x86_64", "x86_64-unknown-linux-gnu", "", "nop", "nop"),
    ("x86_64", "x86_64-unknown-linux-gnu", "", "push rbp", "push rbp"),
    ("x86_64", "x86_64-unknown-linux-gnu", "", "mov rbp, rsp", "mov rbp, rsp"),
    ("x86_64", "x86_64-unknown-linux-gnu", "", "add r8d, 1", "add r8d, 1"),
    ("x86_64", "x86_64-unknown-linux-gnu", "", "xor eax, eax", "xor eax, eax"),
    ("x86_64", "x86_64-unknown-linux-gnu", "", "syscall", "syscall"),
    ("x86", "i686-unknown-linux-gnu", "", "mov eax, dword ptr [esp + 4]", "mov eax, dword ptr [esp + 4]"),
    ("arm64", "aarch64-unknown-linux-gnu", "", "nop", "nop"),
    ("arm64", "aarch64-unknown-linux-gnu", "", "ret", "ret"),
    ("arm64", "aarch64-unknown-linux-gnu", "", "add x1, x1, #1", "add x1, x1, #1"),
    ("arm64", "aarch64-unknown-linux-gnu", "", "stp x29, x30, [sp, #-16]!", "stp x29, x30, [sp, #-16]!"),
    ("arm64", "aarch64-unknown-linux-gnu", "", "sub sp, sp, #32", "sub sp, sp, #32"),
    ("arm32", "armv7-unknown-linux-gnueabihf", "", "add r2, r3, #4", "add r2, r3, #4"),
    ("arm32", "armv7-unknown-linux-gnueabihf", "", "bx lr", "bx lr"),
    ("thumb", "thumbv7-unknown-linux-gnueabihf", "", "push {r4, lr}", "push {r4, lr}"),
    ("thumb", "thumbv7-unknown-linux-gnueabihf", "", "add.w r0, r1, #256", "add.w r0, r1, #256"),
    ("riscv64", "riscv64-unknown-linux-gnu", "+v", "addi a0, a0, 1", "addi a0, a0, 1"),
    ("riscv64", "riscv64-unknown-linux-gnu", "+c,+v", "c.addi a0, 1", "c.addi a0, 1"),
    ("riscv64", "riscv64-unknown-linux-gnu", "+c,+v", "vadd.vv v1, v2, v3", "vadd.vv v1, v2, v3"),
    ("mips32", "mips-unknown-linux-gnu", "+mips32r2", "addiu $sp, $sp, -16", "addiu $sp, $sp, -16"),
    ("mips32el", "mipsel-unknown-linux-gnu", "+mips32r2", "addu $v0, $a0, $a1", "addu $v0, $a0, $a1"),
    ("powerpc64", "powerpc64-unknown-linux-gnu", "", "addi r3, r3, 1", "addi 3, 3, 1"),
    ("powerpc64le", "powerpc64le-unknown-linux-gnu", "", "ld r3, 8(r1)", "ld 3, 8(1)"),
    ("bpfel", "bpfel", "", "r0 = r1", "r0 = r1"),
    ("bpfeb", "bpfeb", "", "w0 = w1", "w0 = w1"),
]

ENCODING_RE = re.compile(r"encoding:\s*\[([^\]]+)\]")


def _llvm_mc_disassemble_single(
    llvm_mc: str, triple: str, mattr: str, raw: bytes
) -> Optional[Tuple[str, str]]:
    """Disassemble `raw` with `llvm-mc -disassemble` and return `(mnemonic, operands)`.

    Returns `None` unless `llvm-mc` succeeds cleanly and decodes `raw` to
    exactly one instruction (never multiple instructions or empty output).
    """
    hex_tokens = " ".join(f"0x{b:02x}" for b in raw) + "\n"
    dis_cmd = [llvm_mc, "-disassemble", f"-triple={triple}"]
    if triple.startswith(("x86_64", "i686")):
        dis_cmd.append("-x86-asm-syntax=intel")
    if mattr:
        dis_cmd.append(f"-mattr={mattr}")
    proc = subprocess.run(
        dis_cmd, input=hex_tokens, capture_output=True, text=True, check=False
    )
    if proc.returncode != 0 or "invalid instruction" in proc.stderr.lower():
        return None
    insns: List[str] = []
    for raw_line in proc.stdout.splitlines():
        line = raw_line.split("@", 1)[0].split("//", 1)[0].strip()
        if not line or line.startswith("."):
            continue
        insns.append(line)
    if len(insns) != 1:
        return None
    parts = insns[0].split(None, 1)
    mnemonic = parts[0].lower()
    operands = re.sub(r"\s+", " ", parts[1]).strip().lower() if len(parts) > 1 else ""
    return (mnemonic, operands)


def _canonical_alt_mnemonic(bsed_arch: str, mnemonic: str) -> str:
    """Normalize architectural width-suffix aliases across valid alternate encodings."""
    if bsed_arch in ("thumb", "thumbeb"):
        if mnemonic in ("add.w", "addw"):
            return "add"
        if mnemonic in ("sub.w", "subw"):
            return "sub"
        if mnemonic.endswith(".w"):
            return mnemonic[:-2]
    return mnemonic


def verify_llvm_mc(args: argparse.Namespace) -> int:
    llvm_mc = find_tool(args.llvm_mc_bin, LLVMMC_CANDIDATES, "llvm-mc")
    if not llvm_mc:
        sys.exit(
            "error: `llvm-mc` not found on PATH (install Homebrew `llvm` or Linux `llvm` package, "
            "or pass `--llvm-mc-bin PATH`)"
        )
    bsed = find_bsed(args.bsed)

    checked = 0
    alt_verified = 0
    skipped = 0
    failed = 0

    for bsed_arch, triple, mattr, bsed_asm, llvm_asm in LLVM_MC_MATRIX:
        mc_cmd = [llvm_mc, "-assemble", f"-triple={triple}", "-show-encoding"]
        if triple.startswith(("x86_64", "i686")):
            mc_cmd.append("-x86-asm-syntax=intel")
        if mattr:
            mc_cmd.append(f"-mattr={mattr}")
        mc_proc = subprocess.run(
            mc_cmd, input=f"{llvm_asm}\n", capture_output=True, text=True, check=False
        )
        if mc_proc.returncode != 0:
            if "unable to get target" in mc_proc.stderr.lower():
                skipped += 1
                continue
            print(f"  FAIL llvm-mc [{bsed_arch}] `{llvm_asm}`: {mc_proc.stderr.strip()}")
            failed += 1
            continue

        m = ENCODING_RE.search(mc_proc.stdout)
        if not m:
            print(f"  FAIL llvm-mc [{bsed_arch}] `{llvm_asm}`: no encoding in output")
            failed += 1
            continue
        llvm_bytes = bytes(int(tok.strip(), 16) for tok in m.group(1).split(","))

        bsed_proc = subprocess.run(
            [bsed, "asm", "--arch", bsed_arch, "--raw", bsed_asm],
            capture_output=True,
            check=False,
        )
        if bsed_proc.returncode != 0:
            print(
                f"  FAIL bsed asm [{bsed_arch}] `{bsed_asm}`: "
                f"{bsed_proc.stderr.decode('utf-8', 'replace').strip()}"
            )
            failed += 1
            continue
        bsed_bytes = bsed_proc.stdout
        checked += 1
        if bsed_bytes != llvm_bytes:
            # Some ISAs (e.g. Thumb-2 T3 `add.w` vs T4 `addw`) have multiple valid
            # architectural encodings for the same mnemonic+operands. Accept ONLY if:
            #  1. `bsed search --asm` matches `llvm_bytes` with exact count 1, AND
            #  2. `llvm-mc -disassemble` decodes BOTH `llvm_bytes` and `bsed_bytes`
            #     to a single instruction with identical normalized operands and
            #     semantically equivalent canonical mnemonic.
            bsed_match = subprocess.run(
                [bsed, "search", "--asm", "--arch", bsed_arch, "-c", bsed_asm, "-"],
                input=llvm_bytes,
                capture_output=True,
                check=False,
            )
            llvm_dis = _llvm_mc_disassemble_single(llvm_mc, triple, mattr, llvm_bytes)
            bsed_dis = _llvm_mc_disassemble_single(llvm_mc, triple, mattr, bsed_bytes)
            same_semantics = (
                llvm_dis is not None
                and bsed_dis is not None
                and _canonical_alt_mnemonic(bsed_arch, llvm_dis[0])
                == _canonical_alt_mnemonic(bsed_arch, bsed_dis[0])
                and llvm_dis[1] == bsed_dis[1]
            )
            if (
                bsed_match.returncode == 0
                and bsed_match.stdout.strip().endswith(b":1")
                and same_semantics
            ):
                alt_verified += 1
            else:
                print(
                    f"  MISMATCH [{bsed_arch}] `{bsed_asm}`: "
                    f"bsed={bsed_bytes.hex()} ({bsed_dis}) vs "
                    f"llvm-mc={llvm_bytes.hex()} ({llvm_dis})"
                )
                failed += 1

    print(f"llvm-mc oracle check ({llvm_mc}):")
    print(
        f"  checked: {checked} (exact: {checked - alt_verified - failed}, "
        f"alternate valid encoding verified bidirectionally: {alt_verified}), "
        f"skipped (target not built into llvm-mc): {skipped}, failed: {failed}"
    )
    return 1 if failed or checked == 0 else 0


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Verify bsed disassembly/assembly against local llvm-objdump / llvm-mc."
    )
    parser.add_argument("--bsed", help="Path to bsed binary (default: target/release/bsed or PATH)")
    parser.add_argument("--binary", help="Compiled binary (ELF/Mach-O/PE) to cross-check against llvm-objdump")
    parser.add_argument("--section", help="Section name (default: __TEXT,__text on Mach-O, .text on ELF/PE)")
    parser.add_argument("--arch", help="Architecture / universal Mach-O slice (e.g. arm64e, x86_64)")
    parser.add_argument("--limit", type=int, help="Maximum number of instructions to verify")
    parser.add_argument("--max-mismatches", type=int, default=20, help="Max mismatches to print (default: 20)")
    parser.add_argument("--objdump", help="Explicit path to llvm-objdump")
    parser.add_argument("--llvm-mc", action="store_true", help="Also run bidirectional llvm-mc assembly checks")
    parser.add_argument("--llvm-mc-bin", help="Explicit path to llvm-mc")

    args = parser.parse_args()
    if not args.binary and not args.llvm_mc:
        parser.error("specify --binary PATH and/or --llvm-mc")

    rc = 0
    if args.binary:
        rc |= verify_binary(args)
    if args.llvm_mc:
        rc |= verify_llvm_mc(args)
    return rc


if __name__ == "__main__":
    raise SystemExit(main())
