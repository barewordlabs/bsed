# Carve Pattern & Rewrite Language

> **Docs:** [README](../README.md) · [CLI Reference](cli.md) · [Assembly Guide](assembly.md) · **Pattern Language** · [Patching & Safety](patching-and-safety.md)

The Carve language lets you describe binary structures, constraints, and safe byte-level rewrites declaratively — without writing ad-hoc Python unpacking scripts. Every pattern and rule compiles to a bounded-memory streaming matcher via `carve-lang`.

---

## 1. Byte patterns & masks

```carve
// Exact hex bytes (angle brackets in full grammar; bare hex also works on the CLI)
<50 4b 03 04>

// Wildcard byte (??) and nibble masks (A?, ?F)
<ab ?? c? ?4>

// Fixed-count repetition
<00>#16               // 16 zero bytes
??#4                  // any 4 bytes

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

```carve
// Combine string literals with typed integers and dynamic lengths
"RC":ascii n=u8 payload=??#{n.value}

// Match a UTF-16LE wide string (e.g. in a Windows binary)
"CreateFileW":utf16le

// Rewrite a NUL-terminated UTF-8 string
"v1":utf8z => "v2":utf8z
```

For quick UTF-8 one-liners on the CLI without writing Carve syntax, use `-F` / `--text`, `--literal`, or `carve patch --text` (see [CLI Reference](cli.md)).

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

```carve
// Magic "RC", 1-byte length, followed by exactly that many payload bytes
<52 43> n=u8 payload=??#{n.value}
```

Run it directly on the CLI:

```sh
carve '<52 43> n=u8 payload=??#{n.value}' records.bin --captures
carve extract '<52 43> n=u8 payload=??#{n.value}' records.bin --select payload -o payloads.bin
```

---

## 4. Predicates (`where`) & runtime parameters (`--bind`)

Attach boolean `where { ... }` guards to filter matches by decoded values, arithmetic, or caller-supplied parameters:

```sh
carve 'tag=<52 45 43> size=u16le where { size.value >= minimum && size.value <= 4096 }' \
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
carve run -e 'tag=<52 45 43> n=u16le => tag {n.value + 1}:u16le' record.bin -o updated.bin
```

### Multi-stage `.carve` scripts

Put reusable rules in a `.carve` file and execute them in order with `carve run`:

```carve
#!/usr/bin/env -S carve run
// bump-header.carve — validate header version and increment payload counter
pattern magic = <52 45 43>

magic ver=u8 n=u16le where { ver.value == 1 } => magic ver {n.value + 1}:u16le
```

Validate or format any pattern, rule, or library without touching input files:

```sh
carve check bump-header.carve
carve fmt bump-header.carve
```

### Libraries & imports

Define reusable named patterns inline with `-D`, or load a library file with `--library FILE` (relative imports resolve beside the library; `std/...` imports resolve under `--stdlib DIR`):

```sh
carve -D 'pattern png_sig = <89 50 4e 47 0d 0a 1a 0a>' --carve 'png_sig' assets/
```

---

## 6. Embedding Carve in Rust

Carve is split into clean, `#![forbid(unsafe_code)]` crates you can embed directly:

| Crate | Role | Dependencies |
| --- | --- | --- |
| `carve-lang` | Pattern compiler, streaming matcher, rewrite planner, formatter | Zero ISA deps |
| `carve-isa` | Open-source `AssemblyBackend` covering 24 processor families (feature-gated per family) | `carve-lang` + selected `carve-isa-*` |
| `carve-cli` | CLI front-end (`--no-default-features` omits `carve-isa` so custom hosts can register their own backend) | `carve-lang` (+ optional `carve-isa`) |

### Minimal Rust example

```rust
use carve_isa::register;
use carve_lang::{assemble_instructions, check_assembly_atom};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Register the built-in open-source 24-family backend once at startup.
    register();

    check_assembly_atom("x86_64", "add $r:gpr32, 1")?;
    let bytes = assemble_instructions("arm64", ["add x1, x1, #1"])?;
    assert_eq!(bytes, [0x21, 0x04, 0x00, 0x91]);
    Ok(())
}
```

To keep compile times and binary sizes small when embedding `carve-isa`, select only the families you need:

```toml
[dependencies]
carve-lang = "1"
carve-isa = { version = "1", default-features = false, features = ["x86", "arm64"] }
```
