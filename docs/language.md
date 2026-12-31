# Bsed Pattern & Rewrite Language

> **Docs:** [README](../README.md) · [CLI Reference](cli.md) · [Assembly Guide](assembly.md) · **Pattern Language** · [Patching & Safety](patching-and-safety.md) · [Verification](verification.md)

The Bsed language lets you describe binary structures, constraints, and safe byte-level rewrites declaratively — without writing ad-hoc Python unpacking scripts. Every pattern and rule compiles to a bounded-memory streaming matcher via `bsed-lang`.

---

## 1. Byte patterns & masks

```bsed
// Exact hex bytes (space-separated inside angle brackets; bare hex also works on the CLI)
<50 4b 03 04>

// Wildcard byte (??) and binary bitmasks inside <...>
// (bare CLI shorthand `'ab ?? c? ?4'` also accepts nibble wildcards directly)
<ab ?? 0b1100_???? 0b????_0100>

// Fixed-count and bounded repetition
<00>#16               // 16 zero bytes
??#4                  // any 4 bytes
<90>#2..4             // 2 to 4 NOP bytes

// Alternation and grouping
(<89 50 4e 47> | <ff d8 ff>)
```

---

## 2. String literals (ASCII & Unicode)

Double-quoted string literals with an explicit encoding suffix (`"text":<encoding>`) work anywhere a byte sequence works — on both the match side and the `=>` replacement side:

| Syntax | Encoding | Behavior |
| --- | --- | --- |
| `"PK":ascii` | ASCII bytes | Compile-time error if the string contains non-ASCII characters |
| `"main":asciiz` | NUL-terminated ASCII | Appends `0x00`; rejects embedded `\0` |
| `"café":utf8` | UTF-8 bytes | Encodes any valid Unicode scalar sequence |
| `"café":utf8z` | NUL-terminated UTF-8 | Appends `0x00`; rejects embedded `\0` |
| `"CreateFileW":utf16le` | UTF-16 little-endian | Surrogate pairs supported (e.g. Windows PE/NT wide strings) |
| `"Hello":utf16be` | UTF-16 big-endian | Surrogate pairs supported |

Supported escapes inside `"..."`: `\"`, `\\`, `\n`, `\r`, `\t`, `\0`, and `\u{...}` (1–6 hex digits for any Unicode scalar, e.g. `"\u{1f600}":utf8`).

```bsed
// Combine string literals with typed integers and dynamic lengths
"RC":ascii n=u8 payload=??#{n.value}

// Match a UTF-16LE wide string (e.g. in a Windows binary)
"CreateFileW":utf16le

// Rewrite a NUL-terminated UTF-8 string
"v1":utf8z => "v2":utf8z
```

For quick UTF-8 one-liners on the CLI without writing Bsed syntax, use `-F` / `--text`, `--literal`, or `bsed patch --text` (see [CLI Reference](cli.md)).

---

## 3. Typed integers & named captures

Assign any term to a capture name with `name=TERM`. Typed integer fields decode directly into integers you can inspect with `--captures` / `--json`, reference in repeat counts, constrain with `where`, or compute on during rewrites.

| Type | Width | Signedness | Endianness |
| --- | --- | --- | --- |
| `u8`, `i8` | 1 byte | unsigned / signed | — |
| `u16le`, `u16be`, `i16le`, `i16be` | 2 bytes | unsigned / signed | little / big |
| `u32le`, `u32be`, `i32le`, `i32be` | 4 bytes | unsigned / signed | little / big |
| `u64le`, `u64be`, `i64le`, `i64be` | 8 bytes | unsigned / signed | little / big |

### Dynamic length-prefixed captures

Use `#{expr}` to repeat a byte term by a previously captured integer:

```bsed
// Magic "RC", 1-byte length, followed by exactly that many payload bytes
<52 43> n=u8 payload=??#{n.value}
```

Run it directly on the CLI:

```sh
bsed '<52 43> n=u8 payload=??#{n.value}' records.bin --captures
bsed extract '<52 43> n=u8 payload=??#{n.value}' records.bin --select payload -o payloads.bin
```

---

## 4. Predicates (`where`) & runtime parameters (`--bind`)

Attach boolean `where { ... }` guards to filter matches by decoded values, arithmetic, or caller-supplied parameters:

```sh
bsed 'tag=<52 45 43> size=u16le where { size.value >= minimum && size.value <= 4096 }' \
  --bind minimum:Int=16 --json records.bin
```

Supported parameter types with `--bind NAME[:TYPE]=VALUE`:
- `Int` (arbitrary-precision integer; decimal or `0x` hex)
- `Bool` (`true` / `false`)
- `Bytes` (hex string, e.g. `tag:Bytes=cafe`)
- `String`

---

## 5. Inline & scripted rewrite rules (`=>`)

A rewrite rule has the form `PATTERN => REPLACEMENT`. Replacement expressions can:
- Re-emit captured byte slices verbatim by name (`tag`, `payload`)
- Compute new typed integer fields (`{n.value + 1}:u16le`)
- Emit literal hex (`<00 01>`) or encoded strings (`"v2":asciiz`, `"café":utf8`, `"OK":utf16le`)
- Re-encode captured assembly operands (`` `add $r, 2` ``)

```sh
# Increment a u16le counter after a 3-byte magic header
bsed run -e 'tag=<52 45 43> n=u16le => tag {n.value + 1}:u16le' record.bin -o updated.bin
```

### Multi-stage `.bsed` scripts

Put reusable rules in a `.bsed` file and execute them in order with `bsed run` (pass reusable `pattern` declarations via `-D` or `--library`):

```bsed
#!/usr/bin/env -S bsed run
// bump-header.bsed — validate header version and increment payload counter
<52 45 43> ver=u8 n=u16le where { ver.value == 1 } => <52 45 43> ver {n.value + 1}:u16le
```

Validate or format any pattern, rule, or library without touching input files:

```sh
bsed check bump-header.bsed
bsed fmt bump-header.bsed
```

### Libraries & imports

Define reusable named patterns inline with `-D`, or load a library file with `--library FILE` (relative imports resolve beside the library; `std/...` imports resolve under `--stdlib DIR`):

```sh
bsed -D 'pattern png_sig = <89 50 4e 47 0d 0a 1a 0a>' --bsed 'png_sig' assets/
```

---

## 6. Embedding Bsed in Rust

Bsed is split into clean, `#![forbid(unsafe_code)]` crates you can embed directly:

| Crate | Role | Dependencies |
| --- | --- | --- |
| `bsed-lang` | Pattern compiler, streaming matcher, rewrite planner, formatter | Zero ISA deps |
| `bsed-isa` | Open-source `AssemblyBackend` covering the 8 mainstream processor families (feature-gated per family) | `bsed-lang` + selected `bsed-isa-*` |
| `bsed-all-isas` | Extended `AssemblyBackend` & `bsed-all` binary covering all 25 processor families (source-only) | `bsed-isa` + 17 opt-in `bsed-isa-*` |
| `bsed-cli` | CLI front-end (`--no-default-features` omits `bsed-isa` so custom hosts can register their own backend) | `bsed-lang` (+ optional `bsed-isa`) |

### Minimal Rust example

```rust
use bsed_isa::register;
use bsed_lang::{assemble_instructions, check_assembly_atom};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Register the built-in open-source 8-family backend once at startup.
    register();

    check_assembly_atom("x86_64", "add $r:gpr32, 1")?;
    let bytes = assemble_instructions("arm64", ["add x1, x1, #1"])?;
    assert_eq!(bytes, [0x21, 0x04, 0x00, 0x91]);
    Ok(())
}
```

To keep compile times and binary sizes small when embedding `bsed-isa`, select only the families you need:

```toml
[dependencies]
bsed-lang = "1"
bsed-isa = { version = "1", default-features = false, features = ["x86", "arm64"] }
```
