# Patching, Diffs & Safety Guarantees

> **Docs:** [README](../README.md) · [CLI Reference](cli.md) · [Assembly Guide](assembly.md) · [Pattern Language](language.md) · **Patching & Safety** · [Verification](verification.md)

Binary patching tools fail catastrophically when they silently patch the wrong offset, corrupt a file mid-write, or leave you with no way to undo a change. Bsed is built from the ground up so **every write is explicit, checked, atomic, and reversible**.

---

## 1. Preview by default

Running `bsed patch`, `bsed run`, or `bsed apply` without `-o OUTPUT` or `-i` **never modifies any file**. It prints a concise diff (or a machine-readable replayable JSON plan with `--json`; `bsed diff` also accepts `--patch`) and exits `0`:

```sh
bsed patch app.bin --asm --arch x86_64 \
  --find 'add ecx, 1; add $r:gpr32, 1' \
  --replace 'add ecx, 2; add $r, 2' \
  --disasm
# <command-line>: 1 match, 1 edit
# 0x00000001: 83c10183c201 -> 83c10283c202
#   - add ecx, 0x1; add edx, 0x1
#   + add ecx, 0x2; add edx, 0x2
```

Pass `--disasm` to dry-run previews (`patch`, `run`, `apply`) to inspect before/after instructions alongside hex (or add `"before_disasm"`/`"after_disasm"` to `--json` plans, which remain 100% replayable by `bsed apply`). To commit the edit, either write to a new file (`-o patched.bin`), stream to stdout (`-o -`), or edit in place (`-i`).

---

## 2. Byte, offset & match-count assertions

Before publishing any output, Bsed validates every precondition you give it:

- **`--expect-bytes HEX`**: Refuses to patch if the bytes at `--at OFFSET` don't match bit-for-bit.
- **`--expect N`** (or `MIN..MAX` / `MIN..` / `--all`): Fails if a pattern matches more or fewer sites than expected — preventing accidental multi-site corruption.
- **Concurrent source-change detection**: When rewriting in place (`-i`), Bsed stages the complete output into a private temporary file in the destination directory, checks the original file's identity/lock state, preserves execute permissions, and atomically replaces the target. If another process modified the source file mid-run, publication aborts and the destination is left untouched.
- **No-op preservation**: If an edit produces identical bytes, Bsed preserves the original inode.

```sh
# Verified offset, VMA, or symbol patch: fails cleanly (exit 2) if bytes differ
bsed patch app.bin --asm --arch arm64 \
  --at 0x20 --expect-bytes 21040091 \
  --replace 'add x1, x1, #2' -o updated.bin

# Fill a symbol, VMA, offset, or --find match with canonical architecture NOPs
bsed patch app --symbol check_auth --nop -o patched
bsed patch app --asm --vma 0x40100c --remove 8 --replace 'ret' -o patched  # auto-NOP-pads to 8B
```

---

## 3. Reversible binary diffs & JSON patch plans

`bsed diff` compares two binaries (including insertions, deletions, and shifted suffixes) and emits either a human-readable hunk summary or a checked, self-verifying JSON patch plan with `--patch`:

```sh
# Human-readable diff
bsed diff app.bin patched.bin
# app.bin -> patched.bin  (8 -> 8 bytes)
# 2 hunks, -2 +2 bytes
# - 0x00000003      1  01
# + 0x00000003      1  02
# - 0x00000006      1  01
# + 0x00000006      1  02

# Section-scoped assembly-aware diff (snaps mid-instruction byte hunks to complete instructions)
bsed diff old_app new_app --section .text --disasm

# Emit a replayable JSON patch plan (works with --section and --disasm too)
bsed diff app.bin patched.bin --patch -o changes.json

# Replay forward (verifies every `before` slice and input size!)
bsed apply app.bin -f changes.json -o copy.bin

# Reverse back to the exact original bytes (verifies every `after` slice!)
bsed apply copy.bin -f changes.json --reverse -o restored.bin
```

Because each JSON edit records both `before` and `after` hex slices plus `input_size`, `output_size`, `input_sha256`, and `output_sha256`, `bsed apply` (including `bsed apply --checked`) will refuse to apply a patch to the wrong file version — both forward and in reverse.

---

## 4. Constant-memory streaming on huge files

Bsed streams reads and staged writes through bounded windows so peak resident memory stays flat even on multi-gigabyte disk images, firmware dumps, or dense matches across large files. Late errors on pipes or redirected stdin discard staged output before anything is published.

---

## 5. Raw-byte patching scope

Bsed operates cleanly on **raw byte streams and instruction encodings** — while it can read ELF, Mach-O (including universal/fat binaries), PE, and WebAssembly headers, sections (`--section`), VMAs, and symbol tables read-only, it intentionally does not rewrite container headers, grow Mach-O segments, update PE checksums, or re-sign binaries. Use a format-aware linker or code-signing tool after patching if your edit requires structural header changes or a renewed signature.
