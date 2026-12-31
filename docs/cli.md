# `bsed` on the command line

> **Docs:** [README](../README.md) · **CLI Reference** · [Assembly Guide](assembly.md) · [Pattern Language](language.md) · [Patching & Safety](patching-and-safety.md) · [Verification](verification.md)

`bsed` searches, inspects, and patches binary files using byte offsets, hex
masks, strings, byte regexes, typed structural patterns, and multi-ISA assembly
templates. Install it via `brew install barewordlabs/tap/bsed`, Scoop
(`scoop bucket add barewordlabs https://github.com/barewordlabs/scoop-bucket && scoop install bsed`),
Winget (`winget install BarewordLabs.bsed`), Linux `.deb`/`.rpm`/static `musl`
archives from [GitHub Releases](https://github.com/barewordlabs/bsed/releases),
or via Cargo (`cargo binstall bsed-cli` or `cargo install --locked bsed-cli`).
Run `bsed cheatsheet` (or topic-specific `bsed cheatsheet asm` / `bsed cheatsheet tips`)
for a quick-reference guide, `bsed --help` for commands,
and `bsed search --help` for search options.

The standalone `bsed` release binary includes built-in open-source assembly
support for **8 mainstream processor families** (x86/x86-16/x86-64, ARM32/Thumb,
ARM64/ARM64e, RISC-V, WebAssembly, MIPS, PowerPC, and eBPF) via focused
template-only instruction codecs. **17 additional families** (SPARC,
LoongArch, SystemZ, Hexagon, Xtensa, TriCore, V850, ARC, EBC, AVR, MSP430,
MCS-51, PIC/dsPIC, MOS 6502, WDC 65C816, Z80/GBZ80, and AMDGPU) are available
when building from source via `cargo install --git https://github.com/barewordlabs/bsed bsed-all-isas`
(which installs the `bsed-all` binary).

## Terminal colors

Human-readable output (`search`, `dump`, `diff`, `patch`/`run`/`apply` previews,
and `stderr` diagnostics) uses ANSI 16-color styling automatically when writing
to an interactive terminal (`--color auto`). Pass `--no-colors` (or alias
`--no-color`) or `--color never` anywhere on the command line to disable ANSI
escape codes, or `--color always` to force them through pipes. In `auto` mode,
`NO_COLOR` and `TERM=dumb` disable color and `CLICOLOR_FORCE` enables it.
Machine-readable and binary modes (`--json`, `--patch`, `--raw`, `--hex`,
`--offsets`, `--plain`, `-l`, `-L`, `-0`, `undump`, `fmt`, `completions`) and
named `-o FILE` outputs never emit ANSI escape codes.

## Search

```sh
bsed '50 4b 03 04' downloads/ -g '*.zip'
bsed 'ab ?? c? ?4' data.bin -C 8
bsed -Fi 'version' assets/ -l0
bsed -E '(?P<tag>REC)[\x00-\x7f]{2}' data.bin --json
bsed 'tag=<52 45 43> size=u16le where { size.value >= minimum }' \
    --bind minimum:Int=16 --json records.bin
bsed -D 'pattern header = <43 56>' --bsed 'header' assets/
bsed -e '89 50 4e 47' -e 'ff d8 ff' assets/ --json
bsed --literal 'VERSION' --byte-regex 'build-[0-9]+' --structural 'tag=<52 43> size=u16le' data.bin
```

Search is the default command. Supply a positional pattern or repeat `-e EXPR`
and `-f FILE` for a set of patterns. Each file holds one pattern.
Results are ordered by file, then by the start of the whole match. Ties use
command-line order. Multiple patterns matching at the same offset each count.
JSON identifies them with a one-based `pattern` number. Compact and spaced hex accept
`??` for one byte and `A?` or `?F` for one nibble. Other expressions use the
Bsed grammar. Use `--bsed` to disambiguate a name such as `face`. Pattern
files (`-f FILE`) use the selected syntax: Bsed grammar by default, literal UTF-8 under `-F`, byte regex under `-E`, and plain assembly under `--asm`. `-F` searches literal UTF-8. `-E` searches
byte regexes, including NUL and non-UTF-8 bytes. `-i` folds ASCII case.
Use `--literal TEXT`, `--byte-regex REGEX`, and `--structural PATTERN` to mix
syntaxes in one invocation. Each accepts a complete inline expression and
can be repeated or interleaved with `-e` and `-f`. Case folding applies to
the literal text and regex expressions in the set.

Files and directories can be mixed. Directory searches traverse in parallel by
default (`-j N` / `--threads N`; `-j 1` runs sequentially), emit results in
deterministic sorted path order, and honor ignore files. `--hidden`, `--no-ignore`, `-L` (follow
symlinks), and repeatable `-g GLOB` control traversal. As in ripgrep, an
explicit matching glob takes precedence over ignore and hidden-file filters.
With no path, Bsed
reads piped stdin or searches the current directory at a terminal. Use `-` to
select stdin explicitly. Explicitly named FIFOs and shell process substitutions also accept byte ranges. If stdin supplies a pattern, the default search root
is the current directory.

Offsets are absolute file bytes. `-s OFFSET` and `--length N` restrict the
search range, or pass `--section NAME` (ELF, Mach-O, PE, or WebAssembly `code`/`data`/`custom:...`) or `--symbol NAME` to target a named section or function read-only. Pass `--vma` to display resolved virtual memory addresses (and include `"vma"` in `--json`). Numbers accept decimal and `0x` hex. `-C N` shows context on
either side inside that range. `-c` counts per file, `-l` lists matching paths,
`-l0` produces NUL-delimited paths, `-q` stops at the first match, and `-m N`
limits the combined results per file. `-B N` and `-A N` override the before
and after sides of `-C`. `--align N` keeps matches starting at a multiple of
N in the file. `--no-overlap` keeps the first eligible whole match at
overlapping positions. Literal and structural searches include overlaps by default.
Byte regexes use successive nonoverlapping matches.

`--disasm` disassembles matched bytes inline (and adds `"arch"` and `"disasm"`
fields in `--json`), using `--arch`, the matched assembly pattern, or the
binary's ELF/Mach-O/PE header. `--json` emits one object per line with the path, offset, length, matched hex,
and named captures. Match offsets, capture offsets, and reported assembly branch
targets are absolute file offsets, including when searching a byte range.
Typed capture integers use decimal strings so large values
retain precision. `--captures` includes the capture details in text output.
Search exits **0** for a match, **1** for a clean miss, and **2** for an error.
`--files-without-match` lists files containing zero qualifying matches and
exits **0** when it lists a file. Both file-list modes support `-0`.
Completed dumps, checks, and rewrites exit **0**. An unsuccessful command
reports its diagnostic on stderr and exits **2**.

## Assembly sequences

`--asm` accepts instructions directly. Separate adjacent instructions with
semicolons or newlines. A single-quoted shell argument preserves semicolons,
`$` operand names, and ARM `#` immediates. Use `//` for line comments.

~~~sh
# Find two adjacent x86 instructions anywhere in a file, including a raw blob.
bsed --asm 'add ecx, 1; add edx, 1' data.bin --offsets

# Capture a register, then require that same register in the second instruction.
bsed --asm --arch x86_64 'add $r:gpr32, 1; add $r, 2' data.bin --captures

# Choose the x86 interpretation of an ambiguous mnemonic, even inside an ARM image.
bsed --asm --arch x86_64 'nop' image.bin

# Preview a sequence rewrite that reuses the captured register.
bsed patch data.bin --asm --find 'add ecx, 1; add $r:gpr32, 1' \
    --replace 'add ecx, 2; add $r, 2'

# Assemble concrete instructions at a checked file offset and write a new file.
bsed patch data.bin --asm --at 0x20 --expect-bytes 21040091 \
    --replace 'add x1, x1, #2' -o updated.bin

# Run a rule entirely in a pipe. This prints 21080091.
printf '21040091' | bsed undump -p | \
    bsed run --asm -e 'add x1, x1, #1 => add x1, x1, #2' -o - | bsed dump -p

# Assemble instructions directly to hex or raw bytes (with optional --base / --at PC).
bsed asm 'add x1, x1, #1; ret'
bsed asm --arch x86_64 --at 0x1000 'jmp 0x1010'
bsed asm --list                                  # List all active targets by family (or --json)
bsed asm --classes --arch arm64                  # List operand classes & examples for $name:class
bsed asm --classes --arch arm64 'add $r:gpr64, $r, #1'  # Inspect template holes & numeric domains

# Inspect container sections, symbols, imports, exports, and extract strings.
bsed info app --all                              # ELF, Mach-O (incl. universal), PE, and Wasm
bsed strings firmware.bin --encoding both --vma  # Streaming ASCII + UTF-16LE extractor

# Disassemble a section, symbol, VMA, or raw byte range (with symbol labels & LC_DATA_IN_CODE).
bsed disasm --section .text -n 16 app
bsed disasm --symbol main app
bsed disasm --vma 0x100000700 -n 20 /bin/ls
bsed disasm --section code module.wasm
bsed asm --arch x86_64 --raw 'nop; ret' | bsed disasm --arch x86_64
~~~

`bsed asm` assembles concrete instructions to compact hex (default), `--spaced`
hex, `--json`, or `--raw` bytes, using `--base` / `--at` for PC-relative
encodings, lists every registered target profile grouped by family with
`bsed asm --list`, and explores operand classes or compiled template hole domains
with `bsed asm --classes --arch ARCH [TEMPLATE]`. `bsed disasm` decodes instructions
from a file, `--section NAME`, `--symbol NAME`, `--vma ADDRESS`, or `-s`/`-l`
byte range — automatically rendering `<symbol>:` labels and `; <target>` call/branch
annotations (disable with `--no-symbols`), honoring Mach-O `LC_DATA_IN_CODE` jump
tables, supporting WebAssembly `--section code`, streaming in bounded memory, and
emitting `.byte 0x..` to resynchronize across embedded data. `bsed dump` likewise
supports `--section`, `--vma`, and `--symbol`. When `--section NAME` is combined with `-s`/`--offset` or `--length` (`-l` on
`dump`, `disasm`, `patch`, and `run`; long-only `--length` on `search` and
`extract`, where `-l` is `--files-with-matches`), `-s` is section-relative and
`--length` is clamped to the section bounds.

Architecture belongs to the instruction sequence. An explicit `--arch ARCH`
selects its instruction set for every input. Otherwise Bsed compiles the whole
sequence against its instruction-template backends. For rewrites, the search
and replacement must compile together. Distinctive operands such as `ecx` or
`x1, x1, #1` can resolve the dialect even on raw stdin or inside a file for a
different CPU. `arm64` and `arm64e` use the same A64 instruction templates.
An operand written as `_` matches any operand in that position. A named
operand such as `$r:gpr32` keeps its register class and can be reused in the
rest of the sequence or in the replacement.

When several instruction sets accept the syntax, Bsed uses each input's
architecture metadata to break the tie. It recognizes ELF, PE/COFF, TE, Mach-O
(including universal binaries), and WebAssembly. It probes the original header
once per input, even when the selected bytes are far from that header. An unresolved choice lists the candidate
architectures and asks for `--arch`. For example, raw `nop` could mean an x86,
ARM, or WebAssembly instruction. Add `--syntax-only` to require resolution
from the query alone on every input. WebAssembly templates whose immediate codecs
are independent of address width can use either width. Bsed chooses wasm32 for
that shared syntax. A width-dependent memory argument or a boundary decoder
requested with `--code-start` uses the module's import, table, and memory
declarations. For raw Wasm with instruction boundaries, use `--arch wasm32`
or `--arch wasm64` when the query leaves the width ambiguous. For a universal Mach-O, the architecture
directory identifies the slice containing the entire search range. A range
spanning distinct candidate dialects needs an explicit choice. ELF processor subtypes can select a
compatible instruction-template family.

Searches cover the selected file bytes, including embedded code and data outside
executable sections. Instruction matches follow the ISA's alignment in file
coordinates. To match only whole instructions, use `--code-start OFFSET` with
a known instruction start, such as a function's file offset. Bsed decodes
forward from there through the end of the selected range and checks instruction
boundaries before counting matches. A truncated final instruction is excluded.
Use `-s` and `--length` to select the code of interest. This also works
with `extract`, `patch` and `run`.

~~~sh
bsed patch example.o --asm --code-start 0x40 -s 0x40 --length 32 \
    --find 'add ecx, 1' --emit '<83 c1 02>'
~~~

Hexagon packet instructions keep their internal line breaks. A semicolon inside
packet braces selects the ISA's duplex syntax.

Each repeated `-e` or `-f` supplies a separate sequence and can infer its own
architecture. `extract --asm` accepts the same queries as search. In
`patch --asm`, `--replace` accepts assembly and `--emit` accepts native
Bsed emissions, including captured bytes, computed scalars and guarded arms.
Existing bare assembly emissions with `--emit` also work. With `--at`, Bsed uses the shortest canonical encoding of
each concrete instruction and takes `--expect-bytes` in hex. When a Mach-O slice
supplies the dialect for an offset edit, the entire removal must fit in that
slice, including when its width comes from the assembled replacement. The usual match counts, width checks, previews, and
output options apply. `run --asm` accepts the same `FIND => REPLACEMENT`
stages inline, from a file, or on stdin. `check --asm` validates the syntax
without input bytes. Add `--syntax-only` when checking for a unique dialect.

## Extract bytes and named captures

`extract` uses all the search syntax and defaults to concatenating the selected
bytes on stdout. `search --raw` does the same. Use `--hex` for one hex line per
result or `--offsets` for absolute offsets. `--select NAME` projects a native
capture, a dotted field from a named Bsed pattern, or a numbered or named
regex group. An absent field skips that match. `--select 0` selects the whole
match. Alignment, ordering and overlap use whole-match positions. Context and
output offsets use the selected field. With a selector, JSON also includes
`match_offset` and `match_length` for the enclosing match.

~~~sh
# Extract the payload of each length-prefixed record into one file.
bsed extract '<52 43> n=u8 payload=??#{n.value}' records.bin \
    --select payload -o payloads.bin

# Print only the payload's offset, including when the input comes from a pipe.
bsed extract -D 'pattern record = <52 43> n=u8 payload=??#{n.value}' \
    'item=record' --select item.payload --offsets records.bin
~~~

`-m` counts accepted projections. `-o FILE` publishes a new file after a
successful traversal. A search error or an extraction with no matches leaves
the destination available for another attempt. A count report includes files
with zero matches and can be saved with `-c -o FILE`. Fixed and masked patterns share
one streaming pass even with several expressions or piped input.

## Hex dumps and reconstruction

```sh
bsed dump -s 0x20 -l 64 -c 16 -g 1 data.bin
bsed dump data.bin | bsed undump -o restored.bin
printf '52 45 43 01 00' | bsed undump -p | bsed dump
bsed dump -ab data.bin | bsed undump -b -o restored.bin
bsed dump --raw -s 0x120 -l 48 data.bin -o header.bin
```

`dump` prints addresses, grouped hex, and printable ASCII. Set `-c` for
columns, `-g` for group size (`0` groups the entire row), or `-p` for plain
hex. `undump` and `dump -r` read the addressed layout. Forward gaps, including
an initial nonzero address, are filled with zero bytes. Backward addresses
and malformed hex are errors. Use `-p` on both ends to reconstruct just the
selected bytes without retaining their original address.
`-b` displays eight binary digits per byte and defaults to six bytes per row.
`-a` collapses repeated full zero rows into `*`. The reverse reader uses
the next address to restore the omitted zeros. For a named output it seeks
across gaps, preserving holes on sparse-file systems. Pipes receive the zero
bytes. `-u` prints uppercase hex,
and `--raw` copies the specified range directly.

## Compare, replay, and reverse

~~~sh
bsed diff original.bin revised.bin
bsed diff original.bin revised.bin --patch -o changes.json
bsed apply original.bin -f changes.json -o rebuilt.bin
bsed apply rebuilt.bin -f changes.json --reverse -o restored.bin

# Copy checked changes directly between compatible inputs.
bsed diff original.bin revised.bin --patch | bsed apply another.bin -i

# Replace a byte, insert bytes, and delete a byte in original file coordinates.
bsed apply record.bin -e '0x4:01:02' -e '0x10::cafe' -e '0x20:ff:' -o changed.bin
~~~

`diff` reports old and new offsets, byte counts, and a sample of each changed
span. `--stat` prints totals. `--merge-gap N` groups changes separated by up to
N equal bytes. Comparison and patch generation return **0** on success.
`--exit-code` returns **1** for differences. `-q` compares in bounded blocks
and stops at the first difference with the same exit convention.

`--patch` (also `--json`) writes a complete JSON edit step with input/output
sizes, `input_sha256` and `output_sha256` whole-file digests, original offsets,
and before/after bytes. `apply` reads these steps
from stdin, `-f FILE`, or `--patch-json JSON`. It also accepts the JSON lines
from `patch --json` and `run --json`, including older previews that omit
file sizes or digests. Every supplied size, SHA-256 digest, and expected byte is checked. Bytes outside
the edits are carried forward from the actual input. `--reverse` verifies
the new bytes and `output_sha256`, adjusts offsets for all preceding size changes, and undoes the
steps in reverse order. Rule previews from `run --json` and `patch --json`
include their rule, bindings, selected architecture, range, match count and
imported library sources. Applying one re-evaluates the rule and checks the
result against the recorded edits. This includes stages that matched and made
no change. When reversing, Bsed checks the rule against the reconstructed
original. Offset previews retain the expected original bytes as well.
`apply --checked` requires a rule, offset, or SHA-256 precondition in every step. For transferring
the byte edits alone, use `apply --edits-only`. Older previews without digests
or preconditions retain their byte-delta behavior. All steps must succeed before publication.
`apply` previews by default and accepts the usual `-i`, `-o FILE`, or `-o -`.

## Patch by pattern or offset

```sh
bsed patch record.bin --find '52 45 43 01' --replace '52 45 43 02'
bsed patch record.bin --at 0x03 --expect-bytes 01 --replace 02 -i
bsed patch record.bin -F --find OLD --replace NEW --all -o updated.bin
bsed patch record.bin --find 'tag=<52 45 43> n=u8' --emit 'tag {n.value + 1}:u8' -o -
```

A rewrite previews the offsets and original/replacement bytes by default.
Use `--json` for one preview record per step, including the zero-based arm
index of each guarded edit.
Pass `-o NEWFILE` to write a new file, `-o -` to send only the result bytes to
stdout, or `-i` to replace the input. Named outputs require an unused path.
In-place edits lock the input, stage replacement bytes in the same directory,
recheck file identity and change times, preserve file metadata and rename the
completed file. An edit through a symlink addresses its target. Other names
hard-linked to the old inode continue to refer to the old contents.

Pattern edits require one match by default. Use `--expect 2`, `--expect 2..5`,
or `--all` (one or more) to change the requirement. Overlapping edit ranges
fail. `--resize` enables width changes, including an empty replacement for
deletion. When a replacement reuses a captured branch target, Bsed computes
the displacement from the instruction's final output offset. This includes
bytes added or removed by earlier matches in the same rule.

Offset edits replace the length of `--expect-bytes`, or the
replacement length by default. `--remove N` specifies the original length
explicitly. For example, `--at 0 --remove 0 --replace cafe --resize` inserts
two bytes at the beginning. Direct offset writes copy the unchanged prefix
and suffix in bounded blocks, including when a resize moves the suffix.
On macOS and Linux, Bsed skips holes reported by the filesystem via `SEEK_DATA`/`SEEK_HOLE`. An identical
in-place edit leaves the original file and its hard links intact. On Unix,
in-place publication refuses to silently drop differing file ownership or
setuid/setgid bits, copies ordinary extended attributes (tolerating kernel-protected
attributes like `security.*` and `com.apple.provenance`), and streams macOS
resource forks. On Windows, in-place publication preserves basic file attributes
and timestamps (alternate data streams and custom ACLs are not copied). New
`-o FILE` outputs on Unix receive standard `0o666 & !umask` permissions unless
copied from an input file.

## Inline rules and scripts

A rule contains a match pattern, an optional `where` predicate, `=>`, and an
emission. The same source can be passed as a shell argument, read from a
`.bsed` file, or piped on stdin. Single quotes keep the shell from expanding
Bsed's backticks, dollar signs, and other punctuation.

```sh
# Re-encode a captured scalar; the new copy has the same byte width.
bsed run -e 'tag=<52 45 43> n=u16le => tag {n.value + delta}:u16le' \
    --bind delta:Int=1 records.bin --all -o updated.bin

# Guarded emission and two sequential steps, entirely inline.
printf '01' | bsed undump -p | \
    bsed run -e 'v=u8 => { case when { v.value == 1 } => <02> case else => v }' \
              -e '<02> => <03>' -o - | bsed dump -p

# Validate or run the very same rule from a file.
bsed check update.bsed
bsed run update.bsed records.bin -o updated.bin
bsed run -f first.bsed -e '<01> => <02>' -f last.bsed records.bin -i
```

Repeat `-e RULE` and `-f FILE` in execution order. In `run SCRIPT INPUT`, the
positional script also executes at its position among those options. One argument or script file
can also contain several stages. Put `---` on its own line to start a stage.
A header may contain `expect=N`, `expect=MIN..MAX` or `expect=MIN..`, and
`resize` or `preserve` for that stage's width policy. Each stage inherits
unspecified options from the command line. For example, this inline script
expands every matching record tag and then changes exactly one version field.

~~~sh
bsed run records.bin -o updated.bin -e '
--- expect=1.. resize
<52 43> => <52 45 43>
--- expect=1 preserve
@0 <01> => <02>'
~~~

Each rule matches the preceding stage's bytes. Its replacements become searchable
in the next stage. Captured branch targets keep the numeric address decoded from
that stage's input. Bsed encodes each replacement branch at its new output
position, including size changes from earlier matches in that stage. Ambiguous
assembly uses the original binary's architecture header even if a rule rewrites it.

All stages must succeed before Bsed publishes a file, writes binary stdout, or
prints a preview. An in-place script whose final bytes equal the original keeps
the original inode and its hard links. A script may begin with `#!/usr/bin/env -S bsed run`.
`bsed check -e SOURCE` compiles every stage and validates supplied typed
bindings, including enum values and assembly operands. Choose `--kind pattern` or
`--kind library` to check those source forms. `bsed fmt` preserves a leading
interpreter line. Use `bsed fmt --asm` for bare assembly rules or
`bsed fmt --asm --kind pattern` for searches. The formatter accepts the same
architecture and binding options as `check` and writes one instruction per
line, preserving packet boundaries and script stages.

Use `-D 'pattern name = ...'` for inline declarations or imports. Repeat `-D`
to compose a library, or use `--library FILE`. Use `--stdlib DIR` to resolve
`std/NAME` imports under that directory. Bind external values separately
with `-b 'name:Type=value'`. Patterns accept `Int`, `Bool`, `Bytes`, and architecture-typed operand
bindings such as `--arch arm64 -b reg:asm.gpr64=3`. Rules
also accept `String`, `Path`, `Format`, `Arch`, `Endian`, and enums declared
with `--enum Flavor=old,new`. An omitted binding type defaults to `Int`.
Bytes use hex. Structural patterns and rules support the language's captures,
alternatives, assertions, anchors, ranges, repetition, string encodings, and
assembly atoms. Supply `--arch ARCH` when mixing backtick assembly atoms with
other Bsed syntax. Use `--asm` for a plain instruction sequence with inference.

For relocation emissions, `run --base ADDRESS` sets the address of file offset
zero (default zero). Local labels resolve within the emission. Existing defined
symbols in ELF, Mach-O, and PE inputs are resolved read-only as a fallback; supply
or override external coordinates explicitly with repeatable `--symbol NAMESPACE:NAME=ADDRESS`.
Container-level object relocation emission and executable-format repair are left
to higher-level host tools.

```sh
bsed run --arch x86_64 --symbol absolute:table=0x2000 \
    -e '<00 00 00 00> => relocate x86_64 { relocate data_abs32le target `u32le $target` symbol("absolute", "table", 4); }' \
    record.bin -o updated.bin
```

Rules that read target properties or locators can receive an explicit typed
target through `--target JSON`. The engine validates the schema and fact graph
together. For example, this command supplies an integer property entirely
from the shell.

```sh
bsed run -e '@0 u8 => {.version}:u8' record.bin \
  --target '{"schema":{"root":"Record","structural":[{"name":"Record","members":[{"Property":{"name":"version","result":"Int"}}]}]},"facts":{"root":"one","nodes":[{"id":"one","kind":"Record","properties":[{"member":"version","result":{"Value":{"Int":7}}}]}]}}'
```

Hex shorthand (including wildcard nibbles), literal text, and dumps stream in
bounded blocks. On piped stdin a finite byte range leaves subsequent bytes for
the next reader. Bounded-width structural and assembly searches on large regular
files (> 16 MiB without `--code-start`) also stream in bounded overlapping
windows. Regex searches, unbounded structural patterns, and `--code-start`
searches keep the selected byte range in memory. An earlier `--code-start` extends that window back to the
instruction boundary used for decoding. Omitting `--length` extends it to EOF.

For an ambiguous `--asm` query, regular files seek directly to the required
architecture headers and the search window. A pipe reads forward to reach
those same bytes, retaining any part of the window it passes. A bounded search
can finish while the producer is still open. A later PE signature or a
width-dependent WebAssembly declaration can be needed even when the search
window comes first. Explicit `--arch` and syntax-resolved queries skip probing.
Search returns structural matches in bounded pages. A direct `patch --at` preview
on a regular file reads the edit range, any required architecture headers, and
bytes from an optional instruction anchor. On a pipe it counts the stream to EOF
and retains only the needed window. Actual `patch --at` writes check the
original bytes and stream any instruction-boundary checks with bounded memory.
A pipe is spooled to a temporary file through EOF. When a regular file is
patched to stdout, Bsed stages and checks the result before emitting bytes.
Actual `patch --find` writes scan the original input and stage the output in
bounded blocks, including `--all`, assembly and size changes. Captures refer to
original byte ranges. Branches use their captured target and the final output
position after all earlier replacements. The full match count, overlap, width
and source-change checks must succeed before a named file or stdout receives
the result. A pipe is spooled through EOF. Complex match alternatives and an
explicit `--code-start` instruction index can use temporary disk space.
Both script files and inline `run -e` rules use bounded working memory for
writes, text previews, and JSON previews. Changed intermediate stages, piped
input, and pending preview records use temporary disk space. A completed stage
can be released as soon as its successor has consumed it. Long scripts spool
validated rule source and compile one overflow stage at a time. The compiler
still needs memory for an individual rule and its bindings. Preview size on
disk and stdout grows with the edits and the bytes they display.

`patch --find` writes and previews, `run` writes and previews, and `patch --at`
writes all operate in bounded working memory via file-backed stages. Detailed
`diff` and `apply` replay use in-memory snapshots. Diff alignment uses Patience/LIS
monotonic unique-anchor selection with multi-scale resynchronization and bounded
Myers comparisons so moved or shifted blocks stay aligned. The [language guide](language.md) describes capture
properties, selection order, expression types, and emission semantics.
