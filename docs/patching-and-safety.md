# Patching, Diffs & Safety Guarantees

> **Docs:** [README](../README.md) · [CLI Reference](cli.md) · [Assembly Guide](assembly.md) · [Pattern Language](language.md) · **Patching & Safety**

Binary patching tools fail catastrophically when they silently patch the wrong offset, corrupt a file mid-write, or leave you with no way to undo a change. Carve is built from the ground up so **every write is explicit, checked, atomic, and reversible**.

---

## 1. Preview by default

Running `carve patch`, `carve run`, or `carve apply` without `-o OUTPUT` or `-i` **never modifies any file**. It prints a concise diff (or a machine-readable replayable JSON plan with `--json` / `--patch`) and exits `0`:

```sh
carve patch app.bin --asm --arch x86_64 \
  --find 'add ecx, 1; add $r:gpr32, 1' \
  --replace 'add ecx, 2; add $r, 2'
# <command-line>: 1 match, 1 edit
# 0x00000001: 83c10183c201 -> 83c10283c202
```

To commit the edit, either write to a new file (`-o patched.bin`), stream to stdout (`-o -`), or edit in place (`-i`).

---

## 2. Byte, offset & match-count assertions

Before publishing any output, Carve validates every precondition you give it:

- **`--expect-bytes HEX`**: Refuses to patch if the bytes at `--at OFFSET` don't match bit-for-bit.
- **`--expect-matches N`** (or exact match cardinality in rules): Fails if a pattern matches more or fewer sites than expected — preventing accidental multi-site corruption.
- **Concurrent source-change detection**: When rewriting in place (`-i`), Carve stages the complete output into a private temporary file in the destination directory, checks the original file's identity/lock state, preserves execute permissions, and atomically replaces the target. If another process modified the source file mid-run, publication aborts and the destination is left untouched.
- **No-op preservation**: If an edit produces identical bytes, Carve preserves the original inode.

```sh
# Verified offset patch: fails cleanly (exit 2) if bytes at 0x20 are not 21040091
carve patch app.bin --asm --arch arm64 \
  --at 0x20 --expect-bytes 21040091 \
  --replace 'add x1, x1, #2' -o updated.bin
```

---

## 3. Reversible binary diffs & JSON patch plans

`carve diff` compares two binaries (including insertions, deletions, and shifted suffixes) and emits either a human-readable hunk summary or a checked, self-verifying JSON patch plan with `--patch`:

```sh
# Human-readable diff
carve diff app.bin patched.bin
# app.bin -> patched.bin  (8 -> 8 bytes)
# 2 hunks, -2 +2 bytes
# - 0x00000003      1  01
# + 0x00000003      1  02
# - 0x00000006      1  01
# + 0x00000006      1  02

# Emit a replayable JSON patch plan
carve diff app.bin patched.bin --patch -o changes.json

# Replay forward (verifies every `before` slice and input size!)
carve apply app.bin -f changes.json -o copy.bin

# Reverse back to the exact original bytes (verifies every `after` slice!)
carve apply copy.bin -f changes.json --reverse -o restored.bin
```

Because each JSON edit records both `before` and `after` hex slices plus `input_size` and `output_size`, `carve apply` will refuse to apply a patch to the wrong file version — both forward and in reverse.

---

## 4. Constant-memory streaming on huge files

Carve streams reads and staged writes through bounded windows so peak resident memory stays flat even on multi-gigabyte disk images, firmware dumps, or dense matches across large files. Late errors on pipes or redirected stdin discard staged output before anything is published.

---

## 5. Raw-byte patching vs. format-aware patching

Carve operates cleanly on **raw byte streams and instruction encodings** — it intentionally does not rewrite container headers, grow Mach-O segments, update PE checksums, or re-sign binaries.

When you need **format-aware structural patching**:
- Growing or injecting Mach-O/ELF/PE sections, segments, imports, or code caves
- Updating Mach-O load commands, chained fixups, and re-signing Apple binaries (`codesign` / ad-hoc / identity signing)
- Program Database persistence, decompilation, MBA simplification, emulation, or live instrumentation

Step up to [**Splice**](https://barewordlabs.com/get/) (free Community edition, no account required):

```sh
brew install --cask barewordlabs/tap/splice
splice ui ./program
```
