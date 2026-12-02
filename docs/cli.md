# Carve on the command line

> **Docs:** [README](../README.md) · **CLI Reference** · [Assembly Guide](assembly.md) · [Pattern Language](language.md) · [Patching & Safety](patching-and-safety.md)

`carve` searches, inspects, and patches binary files using byte offsets, hex
masks, strings, byte regexes, typed structural patterns, and multi-ISA assembly
templates. Install it via `brew install barewordlabs/tap/carve`,
`cargo binstall carve-cli`, `winget install BarewordLabs.Carve`, or
`cargo install --locked carve-cli`. Run `carve --help` for commands and
`carve search --help` for search options.

The standalone `carve` binary includes built-in open-source assembly support
for **24 processor families** (x86/x86-64, ARM64/ARM64e, RISC-V, WebAssembly,
MIPS, PowerPC, SPARC, LoongArch, SystemZ, Hexagon, Xtensa, TriCore, V850, ARC,
eBPF, EBC, AVR, MSP430, MCS-51, PIC/dsPIC, MOS 6502, WDC 65C816, Z80/GBZ80, and
AMDGPU) via focused `mkasm --surface template` codecs. For durable Program
Databases, format-aware Mach-O/ELF/PE structural patching and signing,
decompilation, emulation, and live instrumentation, see
[Splice](https://barewordlabs.com/get/) (free Community edition).

## Search

```sh
carve '50 4b 03 04' downloads/ -g '*.zip'
carve 'ab ?? c? ?4' data.bin -C 8
carve -Fi 'version' assets/ -l0
carve -E '(?P<tag>REC)[\x00-\x7f]{2}' data.bin --json
carve 'tag=<52 45 43> size=u16le where { size.value >= minimum }' \
    --bind minimum:Int=16 --json records.bin
carve -D 'pattern header = <43 56>' --carve 'header' assets/
carve -e '89 50 4e 47' -e 'ff d8 ff' assets/ --json
carve --literal 'VERSION' --byte-regex 'build-[0-9]+' --structural 'tag=<52 43> size=u16le' data.bin
```

Search is the default command. Supply a positional pattern or repeat `-e EXPR`
and `-f FILE` for a set of patterns. Each file holds one pattern.
Results are ordered by file, then by the start of the whole match. Ties use
command-line order. Multiple patterns matching at the same offset each count.
JSON identifies them with a one-based `pattern` number. Compact and spaced hex accept
`??` for one byte and `A?` or `?F` for one nibble. Other expressions use the
Carve grammar. Use `--carve` to disambiguate a name such as `face`. Pattern
files use the Carve grammar by default and plain assembly under `--asm`. `-F` searches literal UTF-8. `-E` searches
byte regexes, including NUL and non-UTF-8 bytes. `-i` folds ASCII case.
Use `--literal TEXT`, `--byte-regex REGEX`, and `--structural PATTERN` to mix
syntaxes in one invocation. Each accepts a complete inline expression and
can be repeated or interleaved with `-e` and `-f`. Case folding applies to
the literal text and regex expressions in the set.

Files and directories can be mixed. Directory searches recurse in sorted
order and honor ignore files. `--hidden`, `--no-ignore`, `-L` (follow
symlinks), and repeatable `-g GLOB` control traversal. As in ripgrep, an
explicit matching glob takes precedence over ignore and hidden-file filters.
With no path, Carve
reads piped stdin or searches the current directory at a terminal. Use `-` to
select stdin explicitly. Explicitly named FIFOs and shell process substitutions also accept byte ranges. If stdin supplies a pattern, the default search root
is the current directory.

Offsets are absolute file bytes. `-s OFFSET` and `--length N` restrict the
search range. Numbers accept decimal and `0x` hex. `-C N` shows context on
either side inside that range. `-c` counts per file, `-l` lists matching paths,
`-l0` produces NUL-delimited paths, `-q` stops at the first match, and `-m N`
limits the combined results per file. `-B N` and `-A N` override the before
and after sides of `-C`. `--align N` keeps matches starting at a multiple of
N in the file. `--no-overlap` keeps the first eligible whole match at
overlapping positions. Literal and structural searches include overlaps by default.
Byte regexes use successive nonoverlapping matches.

`--json` emits one object per line with the path, offset, length, matched hex,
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
carve --asm 'add ecx, 1; add edx, 1' data.bin --offsets

# Capture a register, then require that same register in the second instruction.
carve --asm --arch x86_64 'add $r:gpr32, 1; add $r, 2' data.bin --captures

# Choose the x86 interpretation of an ambiguous mnemonic, even inside an ARM image.
carve --asm --arch x86_64 'nop' image.bin

# Preview a sequence rewrite that reuses the captured register.
carve patch data.bin --asm --find 'add ecx, 1; add $r:gpr32, 1' \
    --replace 'add ecx, 2; add $r, 2'

# Assemble concrete instructions at a checked file offset and write a new file.
carve patch data.bin --asm --at 0x20 --expect-bytes 21040091 \
    --replace 'add x1, x1, #2' -o updated.bin

# Run a rule entirely in a pipe. This prints 21080091.
printf '21040091' | carve undump -p | \
    carve run --asm -e 'add x1, x1, #1 => add x1, x1, #2' -o - | carve dump -p
~~~

Architecture belongs to the instruction sequence. An explicit `--arch ARCH`
selects its instruction set for every input. Otherwise Carve compiles the whole
sequence against its instruction-template backends. For rewrites, the search
and replacement must compile together. Distinctive operands such as `ecx` or
`x1, x1, #1` can resolve the dialect even on raw stdin or inside a file for a
different CPU. `arm64` and `arm64e` use the same A64 instruction templates.
An operand written as `_` matches any operand in that position. A named
operand such as `$r:gpr32` keeps its register class and can be reused in the
rest of the sequence or in the replacement.

When several instruction sets accept the syntax, Carve uses each input's
architecture metadata to break the tie. It recognizes ELF, PE/COFF, TE, Mach-O
(including universal binaries), and WebAssembly. It probes the original header
once per input, even when the selected bytes are far from that header. An unresolved choice lists the candidate
architectures and asks for `--arch`. For example, raw `nop` could mean an x86,
ARM, or WebAssembly instruction. Add `--syntax-only` to require resolution
from the query alone on every input. WebAssembly templates whose immediate codecs
are independent of address width can use either width. Carve chooses wasm32 for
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
a known instruction start, such as a function's file offset. Carve decodes
forward from there through the end of the selected range and checks instruction
boundaries before counting matches. A truncated final instruction is excluded.
Use `-s` and `--length` to select the code of interest. This also works
with `extract`, `patch` and `run`.

~~~sh
carve patch example.o --asm --code-start 0x40 -s 0x40 --length 32 \
    --find 'add ecx, 1' --emit '<83 c1 02>'
~~~

Hexagon packet instructions keep their internal line breaks. A semicolon inside
packet braces selects the ISA's duplex syntax.

Each repeated `-e` or `-f` supplies a separate sequence and can infer its own
architecture. `extract --asm` accepts the same queries as search. In
`patch --asm`, `--replace` accepts assembly and `--emit` accepts native
Carve emissions, including captured bytes, computed scalars and guarded arms.
Existing bare assembly emissions with `--emit` also work. With `--at`, Carve uses the shortest canonical encoding of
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
capture, a dotted field from a named Carve pattern, or a numbered or named
regex group. An absent field skips that match. `--select 0` selects the whole
match. Alignment, ordering and overlap use whole-match positions. Context and
output offsets use the selected field. With a selector, JSON also includes
`match_offset` and `match_length` for the enclosing match.

~~~sh
# Extract the payload of each length-prefixed record into one file.
carve extract '<52 43> n=u8 payload=??#{n.value}' records.bin \
    --select payload -o payloads.bin

# Print only the payload's offset, including when the input comes from a pipe.
carve extract -D 'pattern record = <52 43> n=u8 payload=??#{n.value}' \
    'item=record' --select item.payload --offsets records.bin
~~~

`-m` counts accepted projections. `-o FILE` publishes a new file after a
successful traversal. A search error or an extraction with no matches leaves
the destination available for another attempt. A count report includes files
with zero matches and can be saved with `-c -o FILE`. Fixed and masked patterns share
one streaming pass even with several expressions or piped input.

## Hex dumps and reconstruction

```sh
carve dump -s 0x20 -l 64 -c 16 -g 1 data.bin
carve dump data.bin | carve undump -o restored.bin
printf '52 45 43 01 00' | carve undump -p | carve dump
carve dump -ab data.bin | carve undump -b -o restored.bin
carve dump --raw -s 0x120 -l 48 data.bin -o header.bin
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
carve diff original.bin revised.bin
carve diff original.bin revised.bin --patch -o changes.json
carve apply original.bin -f changes.json -o rebuilt.bin
carve apply rebuilt.bin -f changes.json --reverse -o restored.bin

# Copy checked changes directly between compatible inputs.
carve diff original.bin revised.bin --patch | carve apply another.bin -i

# Replace a byte, insert bytes, and delete a byte in original file coordinates.
carve apply record.bin -e '0x4:01:02' -e '0x10::cafe' -e '0x20:ff:' -o changed.bin
~~~

`diff` reports old and new offsets, byte counts, and a sample of each changed
span. `--stat` prints totals. `--merge-gap N` groups changes separated by up to
N equal bytes. Comparison and patch generation return **0** on success.
`--exit-code` returns **1** for differences. `-q` compares in bounded blocks
and stops at the first difference with the same exit convention.

`--patch` (also `--json`) writes a complete JSON edit step with input/output
sizes, original offsets, and before/after bytes. `apply` reads these steps
from stdin, `-f FILE`, or `--patch-json JSON`. It also accepts the JSON lines
from `patch --json` and `run --json`, including older previews that omit
file sizes. Every supplied size and expected byte is checked. Bytes outside
the edits are carried forward from the actual input. `--reverse` verifies
the new bytes, adjusts offsets for all preceding size changes, and undoes the
steps in reverse order. Rule previews from `run --json` and `patch --json`
include their rule, bindings, selected architecture, range, match count and
imported library sources. Applying one re-evaluates the rule and checks the
result against the recorded edits. This includes stages that matched and made
no change. When reversing, Carve checks the rule against the reconstructed
original. Offset previews retain the expected original bytes as well.
`apply --checked` requires these preconditions in every step. For transferring
the byte edits alone, use `apply --edits-only`. Diff plans and older previews
retain their byte-delta behavior. All steps must succeed before publication.
`apply` previews by default and accepts the usual `-i`, `-o FILE`, or `-o -`.

## Patch by pattern or offset

```sh
carve patch record.bin --find '52 45 43 01' --replace '52 45 43 02'
carve patch record.bin --at 0x03 --expect-bytes 01 --replace 02 -i
carve patch record.bin -F --find OLD --replace NEW --all -o updated.bin
carve patch record.bin --find 'tag=<52 45 43> n=u8' --emit 'tag {n.value + 1}:u8' -o -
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
deletion. When a replacement reuses a captured branch target, Carve computes
the displacement from the instruction's final output offset. This includes
bytes added or removed by earlier matches in the same rule.

Offset edits replace the length of `--expect-bytes`, or the
replacement length by default. `--remove N` specifies the original length
explicitly. For example, `--at 0 --remove 0 --replace cafe --resize` inserts
two bytes at the beginning. Direct offset writes copy the unchanged prefix
and suffix in bounded blocks, including when a resize moves the suffix.
On macOS and Linux, Carve skips holes reported by the filesystem. An identical
in-place edit leaves the original file and its hard links intact. In-place
publication streams macOS resource forks and Windows named data streams.
Ordinary extended attributes are copied one value at a time.

## Inline rules and scripts

A rule contains a match pattern, an optional `where` predicate, `=>`, and an
emission. The same source can be passed as a shell argument, read from a
`.carve` file, or piped on stdin. Single quotes keep the shell from expanding
Carve's backticks, dollar signs, and other punctuation.

```sh
# Re-encode a captured scalar; the new copy has the same byte width.
carve run -e 'tag=<52 45 43> n=u16le => tag {n.value + delta}:u16le' \
    --bind delta:Int=1 records.bin --all -o updated.bin

# Guarded emission and two sequential steps, entirely inline.
printf '01' | carve undump -p | \
    carve run -e 'v=u8 => { case when { v.value == 1 } => <02> case else => v }' \
              -e '<02> => <03>' -o - | carve dump -p

# Validate or run the very same rule from a file.
carve check update.carve
carve run update.carve records.bin -o updated.bin
carve run -f first.carve -e '<01> => <02>' -f last.carve records.bin -i
```

Repeat `-e RULE` and `-f FILE` in execution order. In `run SCRIPT INPUT`, the
positional script also executes at its position among those options. One argument or script file
can also contain several stages. Put `---` on its own line to start a stage.
A header may contain `expect=N`, `expect=MIN..MAX` or `expect=MIN..`, and
`resize` or `preserve` for that stage's width policy. Each stage inherits
unspecified options from the command line. For example, this inline script
expands every matching record tag and then changes exactly one version field.

~~~sh
carve run records.bin -o updated.bin -e '
--- expect=1.. resize
<52 43> => <52 45 43>
--- expect=1 preserve
@0 <01> => <02>'
~~~

Each rule matches the preceding stage's bytes. Its replacements become searchable
in the next stage. Captured branch targets keep the numeric address decoded from
that stage's input. Carve encodes each replacement branch at its new output
position, including size changes from earlier matches in that stage. Ambiguous
assembly uses the original binary's architecture header even if a rule rewrites it.

All stages must succeed before Carve publishes a file, writes binary stdout, or
prints a preview. An in-place script whose final bytes equal the original keeps
the original inode and its hard links. A script may begin with `#!/usr/bin/env -S carve run`.
`carve check -e SOURCE` compiles every stage and validates supplied typed
bindings, including enum values and assembly operands. Choose `--kind pattern` or
`--kind library` to check those source forms. `carve fmt` preserves a leading
interpreter line. Use `carve fmt --asm` for bare assembly rules or
`carve fmt --asm --kind pattern` for searches. The formatter accepts the same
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
other Carve syntax. Use `--asm` for a plain instruction sequence with inference.

For relocation emissions, `run --base ADDRESS` sets the address of file offset
zero (default zero). Local labels resolve within the emission. Supply external
coordinates explicitly with repeatable `--symbol NAMESPACE:NAME=ADDRESS`.
Cartridge-owned object relocation records and automatic executable-format
repair belong to the Splice host.

```sh
carve run --arch x86_64 --symbol absolute:table=0x2000 \
    -e '<00 00 00 00> => relocate x86_64 { relocate data_abs32le target `u32le $target` symbol("absolute", "table", 4); }' \
    record.bin -o updated.bin
```

Rules that read target properties or locators can receive an explicit typed
target through `--target JSON`. The engine validates the schema and fact graph
together. For example, this command supplies an integer property entirely
from the shell.

```sh
carve run -e '@0 u8 => {.version}:u8' record.bin \
  --target '{"schema":{"root":"Record","structural":[{"name":"Record","members":[{"Property":{"name":"version","result":"Int"}}]}]},"facts":{"root":"one","nodes":[{"id":"one","kind":"Record","properties":[{"member":"version","result":{"Value":{"Int":7}}}]}]}}'
```

Hex shorthand (including wildcard nibbles), literal text, and dumps stream in
bounded blocks. On piped stdin a finite byte range leaves subsequent bytes for
the next reader. Regex, structural, and assembly searches keep the selected byte
range in memory. An earlier `--code-start` extends that window back to the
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
patched to stdout, Carve stages and checks the result before emitting bytes.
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

`patch --find` previews, detailed diffs and patch replay use in-memory snapshots. Diff
alignment uses unchanged spans and bounded byte-level comparisons. A large
ambiguous region may produce one replacement hunk. The [language guide](language.md) describes capture
properties, selection order, expression types, and emission semantics.
