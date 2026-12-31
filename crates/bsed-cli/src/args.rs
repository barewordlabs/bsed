use std::path::PathBuf;

use clap::{
    Args, Parser, Subcommand, ValueEnum,
    builder::styling::{AnsiColor, Effects, Styles},
};

use crate::{cheatsheet::CheatsheetTopic, color::ColorChoice};

pub fn help_styles() -> Styles {
    Styles::styled()
        .header(AnsiColor::Green.on_default() | Effects::BOLD)
        .usage(AnsiColor::Green.on_default() | Effects::BOLD)
        .literal(AnsiColor::Cyan.on_default() | Effects::BOLD)
        .placeholder(AnsiColor::Yellow.on_default())
        .valid(AnsiColor::Green.on_default())
        .invalid(AnsiColor::Red.on_default() | Effects::BOLD)
        .error(AnsiColor::Red.on_default() | Effects::BOLD)
}

#[derive(Parser)]
#[command(
    name = "bsed",
    version,
    styles = help_styles(),
    about = "Search, inspect, extract, diff, and safely patch binary files",
    long_about = "Search, inspect, extract, diff, and safely patch binary files using hex masks, literal strings, byte regexes, typed structural patterns, and multi-ISA assembly templates.\n\nSearch is the default command. All rewrites (`patch`, `run`, `apply`) preview safely by default until you pass `-o FILE` or `-i`.",
    after_help = "Quickstart examples:
  bsed '50 4b 03 04' archive.zip                         Find hex bytes (search is default)
  bsed 'ab ?? c? ?4' data.bin -C 8                       Wildcard bytes & nibbles with context
  bsed -Fi 'version' assets/ -l0                         Case-insensitive UTF-8 search
  bsed info app                                          Inspect ELF/Mach-O/PE/Wasm sections & symbols
  bsed strings firmware.bin                              Extract ASCII & UTF-16LE strings with offsets/VMAs
  bsed --asm 'add ecx, 1; add edx, 1' app.bin            Search assembly instructions
  bsed asm --arch arm64 'add x1, x1, #1; ret'            Assemble instructions to hex or raw bytes
  bsed disasm --section .text app.bin                    Disassemble with symbol labels & annotations
  bsed dump -s 0x20 -l 64 image.bin                      Colorized hex + ASCII dump
  bsed patch data.bin --find '00 01' --replace '00 02'   Safe dry-run patch preview
  bsed diff old.bin new.bin --section .text --disasm     Assembly-aware section diff
  bsed cheatsheet                                        Full practical quick-reference guide

Built-in --asm covers 8 mainstream processor families (x86/x86-16/x86_64, arm64/arm64e, arm32/thumb, riscv, wasm, mips, powerpc, ebpf); 17 additional ISAs are available from source via `cargo install --git https://github.com/barewordlabs/bsed bsed-all-isas` (installs `bsed-all`).
Run 'bsed <command> --help' for command options and examples, or 'bsed cheatsheet [topic]'."
)]
pub struct Cli {
    /// Control ANSI color output (auto, always, never).
    #[arg(
        long,
        value_enum,
        default_value_t = ColorChoice::Auto,
        value_name = "WHEN",
        global = true,
        help_heading = "Display"
    )]
    pub color: ColorChoice,
    /// Disable ANSI color output (overrides --color and CLICOLOR_FORCE).
    #[arg(
        long = "no-colors",
        visible_alias = "no-color",
        global = true,
        help_heading = "Display"
    )]
    pub no_colors: bool,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Find hex masks, strings, byte regexes, assembly, or structural patterns (default).
    #[command(
        visible_alias = "find",
        after_help = "Examples:
  bsed '50 4b 03 04' downloads/ -g '*.zip'
  bsed 'ab ?? c? ?4' data.bin -C 8
  bsed -Fi 'version' assets/ -l0
  bsed -E '(?P<tag>REC)[\\x00-\\x7f]{2}' data.bin --json
  bsed '\"RC\":ascii n=u8 payload=??#{n.value}' records.bin --captures
  bsed --asm --arch x86_64 'add $r:gpr32, 1; add $r, 2' app.bin --offsets"
    )]
    Search(Search),
    /// Extract matching bytes or a named capture (raw binary stdout by default).
    #[command(after_help = "Examples:
  bsed extract '\"RC\":ascii n=u8 body=??#{n.value}' records.bin --select body -o payload.bin
  bsed extract -E 'PNG.{4}' bundle.bin --hex
  bsed extract '<89 50 4e 47> ??#12' blob.bin -o header.bin")]
    Extract(Search),
    /// Assemble instructions to hex, spaced hex, JSON, or raw binary bytes.
    #[command(after_help = "Examples:
  bsed asm 'add x1, x1, #1; ret'
  bsed asm --arch x86_64 --at 0x1000 'jmp 0x1010'
  bsed asm --arch riscv64 --raw 'addi a0, a0, 1; ret' -o snippet.bin
  bsed asm --classes --arch arm64
  bsed asm --list")]
    Asm(Asm),
    /// Disassemble bytes, a section, a symbol, or a VMA using the built-in ISA codecs.
    #[command(after_help = "Examples:
  bsed disasm --section .text app
  bsed disasm --symbol main app
  bsed disasm --vma 0x100000700 -n 20 app
  bsed disasm --arch arm64 -s 0x1000 -l 64 firmware.bin
  bsed asm --arch x86_64 --raw 'nop; ret' | bsed disasm --arch x86_64")]
    Disasm(Disasm),
    /// Inspect ELF, Mach-O, PE, or WebAssembly headers, sections, symbols, imports, and exports.
    #[command(
        visible_alias = "inspect",
        after_help = "Examples:
  bsed info app
  bsed info app --symbols --filter main
  bsed info /bin/ls --arch x86_64 --imports
  bsed info module.wasm --json"
    )]
    Info(Info),
    /// Extract printable ASCII, UTF-8, and UTF-16LE/BE strings in constant memory.
    #[command(after_help = "Examples:
  bsed strings firmware.bin
  bsed strings app --section .rodata --vma
  bsed strings binaries/ -g '*.dll' --encoding both -n 6 --json
  bsed strings app --plain | grep -i version")]
    Strings(Strings),
    /// Print a colorized hex/ASCII dump, bit dump (-b), or plain hex (-p).
    #[command(after_help = "Examples:
  bsed dump -s 0x20 -l 64 image.bin       Hex + ASCII slice starting at 0x20
  bsed dump -a firmware.bin               Collapse runs of zero rows with '*'
  bsed dump -b -l 16 header.bin           Binary bit dump (8 bits/byte)
  bsed dump -p data.bin                   Plain continuous hex for piping")]
    Dump(Dump),
    /// Reconstruct raw binary bytes from an addressed dump or plain hex (-p).
    #[command(after_help = "Examples:
  printf 'deadbeef' | bsed undump -p > raw.bin
  bsed dump -l 32 a.bin | bsed undump -o copy.bin
  bsed dump -b -l 8 a.bin | bsed undump -b -o copy.bin")]
    Undump(Undump),
    /// Compare two binaries and optionally emit a checked, reversible JSON patch.
    #[command(after_help = "Examples:
  bsed diff old.bin new.bin                           Human-readable binary diff
  bsed diff old.bin new.bin --stat                    Hunk and byte summary only
  bsed diff old.bin new.bin --patch -o changes.json   Save checked JSON patch plan")]
    Diff(Diff),
    /// Validate and replay (or reverse with -R) a JSON patch or inline edits.
    #[command(after_help = "Examples:
  bsed apply old.bin -f changes.json                   Dry-run preview
  bsed apply old.bin -f changes.json -o patched.bin    Apply checked patch to new file
  bsed apply patched.bin -f changes.json -R -o orig    Reverse patch back to original
  bsed apply app.bin -e 0x10:7408:9090 -i              Apply checked inline edit in place")]
    Apply(Apply),
    /// Preview or apply a replacement by pattern, assembly, or exact file offset.
    #[command(after_help = "Examples:
  bsed patch app.bin --find '00 01' --replace '00 02'                               Dry-run preview
  bsed patch app.bin --at 0x20 --expect-bytes '74 08' --replace '90 90' -o out.bin  Checked offset patch
  bsed patch app.bin --asm --find 'add x1, x1, #1' --replace 'add x1, x1, #2' -i    In-place ARM64 patch
  bsed patch app.bin -F --find 'old' --replace 'new' --all -o out.bin               Replace all UTF-8 matches")]
    Patch(Patch),
    /// Execute inline rewrite rules (`pattern => emission`) or `.bsed` scripts in order.
    #[command(after_help = "Examples:
  bsed run -e 'tag=\"RC\":ascii n=u8 => tag {n.value + 1}:u8' data.bin
  bsed run --asm -e 'add x1, x1, #1 => add x1, x1, #2' app.bin -o patched.bin
  bsed run update.bsed data.bin -o updated.bin")]
    Run(Run),
    /// Compile and validate a rule, pattern, or library without modifying files.
    #[command(after_help = "Examples:
  bsed check update.bsed
  bsed check --kind pattern -e 'tag=\"RC\":ascii n=u16le where { n.value > 0 }'
  bsed check --asm --arch arm64 -e 'add x1, x1, #1 => add x1, x1, #2'")]
    Check(SourceCommand),
    /// Print the canonical formatting of a rule, pattern, or library.
    Fmt(SourceCommand),
    /// Print a practical quick-reference cheatsheet for common Bsed workflows.
    #[command(visible_alias = "cheat")]
    Cheatsheet(Cheatsheet),
    /// Generate shell completion scripts (bash, zsh, fish, powershell, elvish).
    Completions(Completions),
}

#[derive(Args)]
pub struct Cheatsheet {
    /// Focus on a specific workflow topic (default: all).
    #[arg(value_enum, default_value_t = CheatsheetTopic::All)]
    pub topic: CheatsheetTopic,
}

#[derive(Args)]
pub struct Completions {
    /// Target shell for completion generation.
    pub shell: clap_complete::Shell,
}

#[derive(Args, Clone, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RangeArgs {
    /// Start at this absolute byte offset (decimal or 0x-prefixed hex).
    #[arg(short = 's', long, value_parser = number, help_heading = "Byte Range")]
    pub offset: Option<u64>,
    /// Read at most this many bytes from the offset.
    #[arg(short = 'l', long, value_parser = number, help_heading = "Byte Range")]
    pub length: Option<u64>,
}

#[derive(Args, Clone, Default)]
pub struct Language {
    /// Load a Bsed pattern library, including its relative imports.
    #[arg(long, value_name = "FILE", help_heading = "Language & Assembly")]
    pub library: Option<PathBuf>,
    /// Directory containing the files imported as std/... .
    #[arg(long, value_name = "DIR", help_heading = "Language & Assembly")]
    pub stdlib: Option<PathBuf>,
    /// Inline Bsed library declarations or imports. Repeatable.
    #[arg(
        short = 'D',
        long = "define",
        value_name = "DECLARATION",
        help_heading = "Language & Assembly"
    )]
    pub definitions: Vec<String>,
    /// Set a typed parameter, e.g. limit:Int=5 or tag:Bytes=cafe. Repeatable.
    #[arg(
        short = 'b',
        long = "bind",
        value_name = "NAME[:TYPE]=VALUE",
        help_heading = "Language & Assembly"
    )]
    pub bindings: Vec<String>,
    /// Declare rule enum values, e.g. Flavor=old,new. Repeatable.
    #[arg(
        long = "enum",
        value_name = "TYPE=VALUES",
        help_heading = "Language & Assembly"
    )]
    pub enums: Vec<String>,
    /// Supply a rule's typed target schema and facts as inline JSON.
    #[arg(long, value_name = "JSON", help_heading = "Language & Assembly")]
    pub target: Option<String>,
    /// Select the instruction architecture. Overrides --asm inference, including on raw input.
    #[arg(
        long,
        value_name = "ARCH",
        help_heading = "Language & Assembly",
        long_help = "Select an installed raw processor profile for instruction templates on every input. Overrides --asm inference."
    )]
    pub arch: Option<String>,
    /// Resolve --asm from the instructions alone. Ambiguous syntax requires --arch.
    #[arg(long, requires = "asm", help_heading = "Language & Assembly")]
    pub syntax_only: bool,
}

impl Language {
    pub fn is_empty(&self) -> bool {
        self.arch.is_none()
            && !self.syntax_only
            && self.library.is_none()
            && self.stdlib.is_none()
            && self.definitions.is_empty()
            && self.bindings.is_empty()
            && self.enums.is_empty()
            && self.target.is_none()
    }
}

#[derive(Args)]
pub struct Search {
    /// Pattern followed by files or directories. With -e/-f, all operands are paths.
    #[arg(value_name = "PATTERN_OR_PATH")]
    pub operands: Vec<PathBuf>,
    /// Add a pattern in the selected default syntax. Repeatable.
    #[arg(
        short = 'e',
        long,
        allow_hyphen_values = true,
        help_heading = "Pattern Inputs"
    )]
    pub expression: Vec<String>,
    /// Read a Bsed pattern (an instruction sequence under --asm), or - for stdin. Repeatable.
    #[arg(
        short = 'f',
        long,
        value_name = "FILE",
        help_heading = "Pattern Inputs"
    )]
    pub pattern_file: Vec<PathBuf>,
    /// Add a literal UTF-8 expression to a mixed search. Repeatable.
    #[arg(
        long,
        value_name = "TEXT",
        allow_hyphen_values = true,
        help_heading = "Pattern Inputs"
    )]
    pub literal: Vec<String>,
    /// Add a byte regular expression to a mixed search. Repeatable.
    #[arg(
        long,
        value_name = "REGEX",
        allow_hyphen_values = true,
        help_heading = "Pattern Inputs"
    )]
    pub byte_regex: Vec<String>,
    /// Add an inline native Bsed pattern to a mixed search. Repeatable.
    #[arg(
        long,
        value_name = "PATTERN",
        allow_hyphen_values = true,
        help_heading = "Pattern Inputs"
    )]
    pub structural: Vec<String>,
    #[arg(skip)]
    pub ordered: Vec<SearchInput>,
    /// Search for literal UTF-8 text.
    #[arg(
        short = 'F',
        long = "text",
        visible_alias = "fixed-strings",
        group = "syntax",
        help_heading = "Pattern Syntax"
    )]
    pub fixed_strings: bool,
    /// Search with a byte regex (ASCII classes, arbitrary bytes).
    #[arg(short = 'E', long, group = "syntax", help_heading = "Pattern Syntax")]
    pub regex: bool,
    /// Interpret even bare hexadecimal names as Bsed source.
    #[arg(long, group = "syntax", help_heading = "Pattern Syntax")]
    pub bsed: bool,
    /// Search instruction sequences. Separate instructions with semicolons or newlines.
    #[arg(long, group = "syntax", help_heading = "Pattern Syntax")]
    pub asm: bool,
    /// Decode instructions from this known file offset and match only complete instructions.
    #[arg(
        long,
        requires = "asm",
        value_parser = number,
        value_name = "OFFSET",
        help_heading = "Pattern Syntax"
    )]
    pub code_start: Option<u64>,
    /// Fold ASCII case in literal text and byte regex expressions.
    #[arg(short = 'i', long, help_heading = "Pattern Syntax")]
    pub ignore_case: bool,
    /// Print the number of matches per file.
    #[arg(short = 'c', long, group = "report", help_heading = "Output Format")]
    pub count: bool,
    /// Print each matching path once.
    #[arg(short = 'l', long, group = "report", help_heading = "Output Format")]
    pub files_with_matches: bool,
    /// Print paths with no qualifying matches.
    #[arg(long, group = "report", help_heading = "Output Format")]
    pub files_without_match: bool,
    /// Suppress output and stop on the first match.
    #[arg(short = 'q', long, group = "report", help_heading = "Output Format")]
    pub quiet: bool,
    /// Print one JSON object per match, including named captures.
    #[arg(long, group = "report", help_heading = "Output Format")]
    pub json: bool,
    /// Concatenate selected bytes on stdout.
    #[arg(long, group = "report", help_heading = "Output Format")]
    pub raw: bool,
    /// Print selected bytes as one plain hexadecimal line per match.
    #[arg(long, group = "report", help_heading = "Output Format")]
    pub hex: bool,
    /// Print one absolute hexadecimal byte offset per match.
    #[arg(long, group = "report", help_heading = "Output Format")]
    pub offsets: bool,
    /// Project a capture, e.g. record.body, a named regex group, or its number.
    #[arg(long, value_name = "CAPTURE", help_heading = "Output Format")]
    pub select: Option<String>,
    /// Write results to a new file after a successful search.
    #[arg(short, long, value_name = "FILE", help_heading = "Output Format")]
    pub output: Option<PathBuf>,
    /// End filenames with NUL in either file-list mode.
    #[arg(short = '0', long, help_heading = "Output Format")]
    pub null: bool,
    /// Include named captures in human-readable output.
    #[arg(long, help_heading = "Output Format")]
    pub captures: bool,
    /// Disassemble matched bytes alongside hex output (and add `disasm` in --json).
    #[arg(long, help_heading = "Output Format")]
    pub disasm: bool,
    /// Display resolved virtual memory addresses (and include `vma` in --json).
    #[arg(long, help_heading = "Output Format")]
    pub vma: bool,
    /// Show up to N surrounding bytes on either side of each match.
    #[arg(
        short = 'C',
        long,
        default_value_t = 0,
        value_name = "N",
        help_heading = "Output Format"
    )]
    pub context: usize,
    /// Bytes before a result. Overrides the before side of -C.
    #[arg(short = 'B', long, value_name = "N", help_heading = "Output Format")]
    pub before_context: Option<usize>,
    /// Bytes after a result. Overrides the after side of -C.
    #[arg(short = 'A', long, value_name = "N", help_heading = "Output Format")]
    pub after_context: Option<usize>,
    /// Accept matches whose absolute start is a multiple of N.
    #[arg(
        long,
        value_parser = positive_number,
        default_value = "1",
        help_heading = "Filtering & Traversal"
    )]
    pub align: u64,
    /// Skip whole matches overlapping a previously selected match in this file.
    #[arg(long, help_heading = "Filtering & Traversal")]
    pub no_overlap: bool,
    /// Stop after N matches per input.
    #[arg(
        short = 'm',
        long,
        value_name = "N",
        help_heading = "Filtering & Traversal"
    )]
    pub max_count: Option<u64>,
    /// Include paths matching a glob, or exclude with !GLOB. Repeatable.
    #[arg(
        short = 'g',
        long,
        value_name = "GLOB",
        help_heading = "Filtering & Traversal"
    )]
    pub glob: Vec<String>,
    /// Include hidden files when searching directories.
    #[arg(long, help_heading = "Filtering & Traversal")]
    pub hidden: bool,
    /// Disregard ignore files such as .gitignore and .ignore.
    #[arg(long, help_heading = "Filtering & Traversal")]
    pub no_ignore: bool,
    /// Follow symbolic links during directory traversal.
    #[arg(short = 'L', long, help_heading = "Filtering & Traversal")]
    pub follow: bool,
    /// Number of parallel worker threads for directory search (0 = automatic, 1 = sequential).
    #[arg(
        short = 'j',
        long,
        default_value_t = 0,
        value_name = "N",
        help_heading = "Filtering & Traversal"
    )]
    pub threads: usize,
    /// Start searching at this byte offset (section-relative when --section is set).
    #[arg(
        short = 's',
        long,
        value_parser = number,
        default_value = "0",
        help_heading = "Byte Range"
    )]
    pub offset: u64,
    /// Search at most this many bytes (clamped to section size when --section is set).
    #[arg(long, value_parser = number, help_heading = "Byte Range")]
    pub length: Option<u64>,
    /// Limit search to an ELF, Mach-O, PE, or Wasm section (e.g. .text, __TEXT,__text, code).
    #[arg(long, value_name = "NAME", help_heading = "Byte Range")]
    pub section: Option<String>,
    /// Limit search to a named ELF, Mach-O, PE, or Wasm symbol (e.g. main).
    #[arg(
        long,
        value_name = "NAME",
        conflicts_with = "section",
        help_heading = "Byte Range"
    )]
    pub symbol: Option<String>,
    #[command(flatten)]
    pub language: Language,
}

#[derive(Args)]
pub struct Info {
    /// Input ELF, Mach-O, PE, or WebAssembly file.
    pub input: PathBuf,
    /// Select a universal Mach-O slice (e.g. arm64, x86_64).
    #[arg(short = 'a', long, value_name = "ARCH")]
    pub arch: Option<String>,
    /// Show section table.
    #[arg(long)]
    pub sections: bool,
    /// Show defined symbols.
    #[arg(long)]
    pub symbols: bool,
    /// Show imported symbols.
    #[arg(long)]
    pub imports: bool,
    /// Show exported symbols.
    #[arg(long)]
    pub exports: bool,
    /// Show summary, sections, symbols, imports, and exports.
    #[arg(long)]
    pub all: bool,
    /// Filter sections, symbols, imports, and exports by case-insensitive substring.
    #[arg(long, value_name = "TEXT")]
    pub filter: Option<String>,
    /// Emit structured JSON metadata.
    #[arg(long)]
    pub json: bool,
    /// Write output to a new file. The default is stdout.
    #[arg(short, long, value_name = "FILE")]
    pub output: Option<PathBuf>,
}

#[derive(Clone, Copy, ValueEnum, Default)]
pub enum StringEncodingMode {
    /// Printable 7-bit ASCII runs.
    Ascii,
    /// Valid printable UTF-8 runs.
    Utf8,
    /// Printable UTF-16 little-endian runs (Windows PE / UEFI).
    Utf16le,
    /// Printable UTF-16 big-endian runs.
    Utf16be,
    /// Both ASCII and UTF-16LE in a single streaming pass (default).
    #[default]
    Both,
    /// UTF-8, UTF-16LE, and UTF-16BE in a single streaming pass.
    All,
}

#[derive(Args)]
pub struct Strings {
    /// Files or directories to scan, or - for stdin.
    #[arg(value_name = "PATH")]
    pub paths: Vec<PathBuf>,
    /// Minimum string length in characters (default 4).
    #[arg(short = 'n', long = "min-len", default_value_t = 4, value_name = "N")]
    pub min_len: usize,
    /// String encodings to scan (default: both = ascii + utf16le).
    #[arg(short = 'e', long, value_enum, default_value_t = StringEncodingMode::Both)]
    pub encoding: StringEncodingMode,
    /// Limit scanning to an ELF, Mach-O, PE, or Wasm section (e.g. .rodata, __TEXT,__cstring).
    #[arg(long, value_name = "NAME", help_heading = "Byte Range")]
    pub section: Option<String>,
    /// Select a universal Mach-O slice when scanning a --section (e.g. arm64, x86_64).
    #[arg(
        long,
        value_name = "ARCH",
        requires = "section",
        help_heading = "Byte Range"
    )]
    pub arch: Option<String>,
    /// Display virtual memory addresses instead of file offsets when mapped.
    #[arg(long, help_heading = "Output Format")]
    pub vma: bool,
    /// Print only extracted string text, one per line (no offsets or tags).
    #[arg(
        long,
        visible_alias = "raw",
        conflicts_with = "json",
        help_heading = "Output Format"
    )]
    pub plain: bool,
    /// Emit one JSON object per string.
    #[arg(long, help_heading = "Output Format")]
    pub json: bool,
    /// Stop after N strings per input.
    #[arg(
        short = 'm',
        long,
        value_name = "N",
        help_heading = "Filtering & Traversal"
    )]
    pub max_count: Option<u64>,
    /// Include paths matching a glob, or exclude with !GLOB. Repeatable.
    #[arg(
        short = 'g',
        long,
        value_name = "GLOB",
        help_heading = "Filtering & Traversal"
    )]
    pub glob: Vec<String>,
    /// Include hidden files when scanning directories.
    #[arg(long, help_heading = "Filtering & Traversal")]
    pub hidden: bool,
    /// Disregard ignore files such as .gitignore and .ignore.
    #[arg(long, help_heading = "Filtering & Traversal")]
    pub no_ignore: bool,
    /// Follow symbolic links during directory traversal.
    #[arg(short = 'L', long, help_heading = "Filtering & Traversal")]
    pub follow: bool,
    /// Number of parallel worker threads for directory scan (0 = automatic, 1 = sequential).
    #[arg(
        short = 'j',
        long,
        default_value_t = 0,
        value_name = "N",
        help_heading = "Filtering & Traversal"
    )]
    pub threads: usize,
    /// Write results to a new file. The default is stdout.
    #[arg(short, long, value_name = "FILE", help_heading = "Output Format")]
    pub output: Option<PathBuf>,
    #[command(flatten)]
    pub range: RangeArgs,
}

#[derive(Args)]
pub struct Asm {
    /// Semicolon- or newline-separated instructions, or - / omit for stdin.
    #[arg(value_name = "INSTRUCTIONS")]
    pub instructions: Option<String>,
    /// Target processor architecture (optional when unambiguous from syntax).
    #[arg(short = 'a', long, value_name = "ARCH")]
    pub arch: Option<String>,
    /// List all supported target architectures grouped by processor family.
    #[arg(
        long,
        visible_alias = "list-archs",
        conflicts_with_all = ["instructions", "arch", "raw", "spaced", "classes"]
    )]
    pub list: bool,
    /// List operand classes for --arch (or inspect hole classes/domains of an assembly template).
    #[arg(long, conflicts_with_all = ["raw", "spaced"])]
    pub classes: bool,
    /// Virtual/PC base address for PC-relative branches and loads (default 0).
    #[arg(long = "base", visible_alias = "at", value_parser = number, default_value = "0", value_name = "ADDRESS")]
    pub base: u64,
    /// Emit raw binary bytes instead of hexadecimal text.
    #[arg(long, group = "asm_format")]
    pub raw: bool,
    /// Emit space-separated hexadecimal bytes (e.g. `21 04 00 91`).
    #[arg(long, group = "asm_format")]
    pub spaced: bool,
    /// Emit a JSON summary including per-instruction addresses and bytes.
    #[arg(long, group = "asm_format")]
    pub json: bool,
    /// Write output to a new file. The default is stdout.
    #[arg(short, long, value_name = "FILE")]
    pub output: Option<PathBuf>,
}

#[derive(Args)]
pub struct Disasm {
    /// Input binary file, or - for stdin.
    #[arg(default_value = "-")]
    pub input: PathBuf,
    /// Target processor architecture (auto-detected from ELF/Mach-O/PE/Wasm headers when omitted).
    #[arg(short = 'a', long, value_name = "ARCH")]
    pub arch: Option<String>,
    /// Disassemble a named ELF, Mach-O, PE, or Wasm section (e.g. .text, __TEXT,__text, code).
    #[arg(long, value_name = "NAME", help_heading = "Byte Range")]
    pub section: Option<String>,
    /// Start disassembly at this virtual memory address (ELF/Mach-O/PE).
    #[arg(
        long,
        value_parser = number,
        value_name = "ADDRESS",
        conflicts_with_all = ["section", "offset"],
        help_heading = "Byte Range"
    )]
    pub vma: Option<u64>,
    /// Disassemble a named symbol/function (e.g. main).
    #[arg(
        long,
        value_name = "NAME",
        conflicts_with_all = ["section", "vma", "offset"],
        help_heading = "Byte Range"
    )]
    pub symbol: Option<String>,
    /// Override display base address (default: section VMA for ELF/Mach-O/PE, else file offset).
    #[arg(long = "base", visible_alias = "va", value_parser = number, value_name = "ADDRESS")]
    pub base: Option<u64>,
    /// Disable inline `<symbol>:` labels and branch-target annotations.
    #[arg(long)]
    pub no_symbols: bool,
    /// Decode at most N instructions.
    #[arg(short = 'n', long, value_name = "N")]
    pub count: Option<usize>,
    /// Emit one JSON object per decoded instruction.
    #[arg(long)]
    pub json: bool,
    /// Write output to a new file. The default is stdout.
    #[arg(short, long, value_name = "FILE")]
    pub output: Option<PathBuf>,
    #[command(flatten)]
    pub range: RangeArgs,
}

#[derive(Args)]
pub struct Dump {
    /// Input file, or - for stdin.
    #[arg(default_value = "-")]
    pub input: PathBuf,
    /// Write to a new file. The default is stdout.
    #[arg(short, long, value_name = "FILE")]
    pub output: Option<PathBuf>,
    /// Emit plain hex, or read plain hex with -r.
    #[arg(short = 'p', long)]
    pub plain: bool,
    /// Copy the selected byte range directly.
    #[arg(long, conflicts_with_all = ["plain", "reverse", "bits", "upper", "autoskip", "cols", "group"])]
    pub raw: bool,
    /// Display or decode eight binary digits per byte.
    #[arg(short = 'b', long, conflicts_with = "plain")]
    pub bits: bool,
    /// Print uppercase hex bytes.
    #[arg(short = 'u', long, conflicts_with_all = ["reverse", "bits"])]
    pub upper: bool,
    /// Collapse runs of full zero rows into a star in an addressed dump.
    #[arg(short = 'a', long, conflicts_with_all = ["plain", "reverse"])]
    pub autoskip: bool,
    /// Reverse the dump (equivalent to bsed undump).
    #[arg(short = 'r', long, conflicts_with_all = ["offset", "length", "cols", "group"])]
    pub reverse: bool,
    /// Bytes per line (default 16 in hex, 6 in bits, 30 in plain mode).
    #[arg(short = 'c', long, value_name = "N", value_parser = columns)]
    pub cols: Option<usize>,
    /// Bytes per hex group (default 2, 0 for one continuous group).
    #[arg(short = 'g', long, value_name = "N")]
    pub group: Option<usize>,
    /// Dump a named ELF, Mach-O, PE, or Wasm section (e.g. .rodata, __TEXT,__cstring, code).
    #[arg(
        long,
        value_name = "NAME",
        conflicts_with = "reverse",
        help_heading = "Byte Range"
    )]
    pub section: Option<String>,
    /// Start dump at this virtual memory address (ELF/Mach-O/PE).
    #[arg(
        long,
        value_parser = number,
        value_name = "ADDRESS",
        conflicts_with_all = ["reverse", "section", "offset"],
        help_heading = "Byte Range"
    )]
    pub vma: Option<u64>,
    /// Dump the bytes of a named symbol (e.g. main).
    #[arg(
        long,
        value_name = "NAME",
        conflicts_with_all = ["reverse", "section", "vma", "offset"],
        help_heading = "Byte Range"
    )]
    pub symbol: Option<String>,
    /// Select a universal Mach-O slice when using --section, --vma, or --symbol (e.g. arm64, x86_64).
    #[arg(
        long,
        value_name = "ARCH",
        conflicts_with = "reverse",
        help_heading = "Byte Range"
    )]
    pub arch: Option<String>,
    #[command(flatten)]
    pub range: RangeArgs,
}

#[derive(Args)]
pub struct Undump {
    /// Input dump, or - for stdin.
    #[arg(default_value = "-")]
    pub input: PathBuf,
    /// Write to a new file. The default is stdout.
    #[arg(short, long, value_name = "FILE")]
    pub output: Option<PathBuf>,
    /// Decode whitespace-separated plain hex digits.
    #[arg(short = 'p', long)]
    pub plain: bool,
    /// Decode addressed binary digits produced by dump -b or xxd -b.
    #[arg(short = 'b', long, conflicts_with = "plain")]
    pub bits: bool,
}

#[derive(Args)]
pub struct Diff {
    /// Original binary, or - for stdin.
    pub before: PathBuf,
    /// Updated binary, or - for stdin.
    pub after: PathBuf,
    /// Limit diff to a named ELF, Mach-O, PE, or Wasm section (e.g. .text, __TEXT,__text).
    #[arg(long, value_name = "NAME")]
    pub section: Option<String>,
    /// Target architecture (for --disasm or universal Mach-O slice selection).
    #[arg(short = 'a', long, value_name = "ARCH")]
    pub arch: Option<String>,
    /// Disassemble before/after bytes for each diff hunk.
    #[arg(long, conflicts_with = "quiet")]
    pub disasm: bool,
    /// Emit a checked JSON edit step for bsed apply.
    #[arg(long, visible_alias = "patch", group = "format")]
    pub json: bool,
    /// Report just the hunk and changed-byte counts.
    #[arg(long, group = "format")]
    pub stat: bool,
    /// Suppress output and return 1 for different inputs.
    #[arg(short, long, group = "format", conflicts_with = "output")]
    pub quiet: bool,
    /// Return 1 for different inputs (default 0 on successful comparison).
    #[arg(long)]
    pub exit_code: bool,
    /// Include equal gaps of at most N bytes in the same hunk.
    #[arg(long, default_value_t = 0, value_name = "N")]
    pub merge_gap: usize,
    /// Write the report or JSON edit step to a new file.
    #[arg(short, long, value_name = "FILE")]
    pub output: Option<PathBuf>,
}

#[derive(Args)]
pub struct Apply {
    /// Binary to edit, or - for stdin.
    pub input: PathBuf,
    /// Read JSON edit steps from a file, or - for stdin (default).
    #[arg(short = 'f', long = "patch", group = "source", value_name = "FILE")]
    pub patch: Option<PathBuf>,
    /// Give complete JSON edit steps directly on the command line.
    #[arg(long, group = "source", value_name = "JSON")]
    pub patch_json: Option<String>,
    /// Checked offset:old_hex:new_hex edit in original coordinates. Repeatable.
    #[arg(short = 'e', long = "edit", group = "source", value_name = "EDIT")]
    pub edits: Vec<String>,
    /// Require a rule or offset precondition in every step, including when reversing.
    #[arg(long, conflicts_with = "edits_only")]
    pub checked: bool,
    /// Apply only the byte deltas, even if the preview contains rule preconditions.
    #[arg(long)]
    pub edits_only: bool,
    /// Undo the supplied steps, verifying the replacement bytes.
    #[arg(short = 'R', long)]
    pub reverse: bool,
    #[command(flatten)]
    pub destination: Destination,
}

#[derive(Args, Default)]
pub struct Destination {
    /// Print one JSON preview per step, including original and replacement bytes.
    #[arg(
        long,
        conflicts_with_all = ["in_place", "output"],
        help_heading = "Output & Dry Run"
    )]
    pub json: bool,
    /// Disassemble before/after bytes in dry-run previews (and add `before_disasm`/`after_disasm` in --json).
    #[arg(
        long,
        conflicts_with_all = ["in_place", "output"],
        help_heading = "Output & Dry Run"
    )]
    pub disasm: bool,
    /// Print the planned offsets and before/after bytes (default).
    #[arg(long, group = "destination", help_heading = "Output & Dry Run")]
    pub dry_run: bool,
    /// Atomically replace the input file.
    #[arg(
        short = 'i',
        long,
        group = "destination",
        help_heading = "Output & Dry Run"
    )]
    pub in_place: bool,
    /// Write the result to a new file, or - for binary stdout.
    #[arg(
        short,
        long,
        value_name = "FILE",
        group = "destination",
        help_heading = "Output & Dry Run"
    )]
    pub output: Option<PathBuf>,
}

#[derive(Args, Default)]
pub struct RewriteOptions {
    /// Match only complete instructions decoded from this known file offset.
    #[arg(
        long,
        requires = "asm",
        value_parser = number,
        value_name = "OFFSET",
        help_heading = "Safety & Bounds"
    )]
    pub code_start: Option<u64>,
    /// Expected match count per rule: N, MIN..MAX, or MIN.. (default 1).
    #[arg(
        long,
        value_name = "COUNT",
        conflicts_with = "all",
        help_heading = "Safety & Bounds"
    )]
    pub expect: Option<String>,
    /// Replace every match, requiring at least one (equivalent to --expect 1..).
    #[arg(long, help_heading = "Safety & Bounds")]
    pub all: bool,
    /// Allow replacements to grow or shrink the file.
    #[arg(long, help_heading = "Safety & Bounds")]
    pub resize: bool,
    /// Limit rewriting to a named ELF, Mach-O, PE, or Wasm section (e.g. .text, __TEXT,__text, code).
    #[arg(long, value_name = "NAME", help_heading = "Byte Range")]
    pub section: Option<String>,
    #[command(flatten)]
    pub range: RangeArgs,
    #[command(flatten)]
    pub destination: Destination,
}

#[derive(Args)]
#[command(group(clap::ArgGroup::new("location").required(true).args(["find", "at", "vma", "symbol"])),
    group(clap::ArgGroup::new("replacement").required(true).args(["replace", "emit", "nop"])))]
pub struct Patch {
    /// File to patch, or - for stdin.
    pub input: PathBuf,
    /// Find this hex sequence, Bsed pattern, or --asm instruction sequence.
    #[arg(long, value_name = "PATTERN")]
    pub find: Option<String>,
    /// Replace bytes at this absolute file offset.
    #[arg(long, value_parser = number, conflicts_with_all = ["offset", "length", "section", "expect", "all", "library", "definitions", "bindings", "enums", "emit", "target", "stdlib"])]
    pub at: Option<u64>,
    /// Replace bytes at this virtual memory address (ELF/Mach-O/PE).
    #[arg(long, value_parser = number, value_name = "ADDRESS", conflicts_with_all = ["offset", "length", "section", "expect", "all", "library", "definitions", "bindings", "enums", "emit", "target", "stdlib"])]
    pub vma: Option<u64>,
    /// Replace bytes starting at this named symbol (ELF, Mach-O, PE, or Wasm).
    #[arg(long, value_name = "NAME", conflicts_with_all = ["offset", "length", "section", "expect", "all", "library", "definitions", "bindings", "enums", "emit", "target", "stdlib"])]
    pub symbol: Option<String>,
    /// Replacement bytes in hex, UTF-8 with --text, or instructions with --asm. Empty deletes.
    #[arg(long, value_name = "BYTES", allow_hyphen_values = true)]
    pub replace: Option<String>,
    /// Fill the replaced span with canonical architecture NOP instructions.
    #[arg(long, conflicts_with = "text")]
    pub nop: bool,
    /// Use a Bsed emission, including captures, expressions or guarded arms.
    #[arg(
        long,
        requires = "find",
        conflicts_with = "text",
        value_name = "EMISSION"
    )]
    pub emit: Option<String>,
    /// Check these original bytes before applying an offset/VMA/symbol edit.
    #[arg(long, conflicts_with_all = ["remove", "find"], value_name = "BYTES")]
    pub expect_bytes: Option<String>,
    /// Number of original bytes to replace at --at/--vma/--symbol (0 inserts).
    #[arg(long, conflicts_with = "find", value_parser = number)]
    pub remove: Option<u64>,
    /// Interpret find, replacement, and expected bytes as literal UTF-8.
    #[arg(short = 'F', long)]
    pub text: bool,
    /// Interpret find and replacement as semicolon- or newline-separated instructions.
    #[arg(long, conflicts_with = "text")]
    pub asm: bool,
    #[command(flatten)]
    pub options: RewriteOptions,
    #[command(flatten)]
    pub language: Language,
}

#[derive(Args)]
pub struct Run {
    /// Use instruction sequences on each side of =>, with no backticks.
    #[arg(long)]
    pub asm: bool,
    /// SCRIPT [INPUT], or just [INPUT] with -e/-f. A positional script runs in argv order.
    #[arg(value_name = "FILE", num_args = 0..=2)]
    pub files: Vec<PathBuf>,
    /// Execute an inline rule or a multi-stage script. Repeat -e and -f in order.
    #[arg(
        short = 'e',
        long = "rule",
        visible_alias = "eval",
        allow_hyphen_values = true,
        value_name = "RULE"
    )]
    pub rules: Vec<String>,
    /// Execute a script file, or - for script source on stdin.
    #[arg(
        short = 'f',
        long = "script",
        visible_alias = "then",
        value_name = "SCRIPT"
    )]
    pub scripts: Vec<PathBuf>,
    /// Address of file offset zero for relocation emission.
    #[arg(long, value_parser = number, value_name = "ADDRESS")]
    pub base: Option<u64>,
    /// Bind a relocation symbol to its coordinate. Repeatable.
    #[arg(long = "symbol", value_name = "NAMESPACE:NAME=ADDRESS")]
    pub symbols: Vec<String>,
    #[arg(skip)]
    pub ordered: Vec<RuleInput>,
    #[command(flatten)]
    pub options: RewriteOptions,
    #[command(flatten)]
    pub language: Language,
}

#[derive(Clone, Debug)]
pub enum RuleInput {
    Inline(String),
    File(PathBuf),
}

#[derive(Clone, Debug)]
pub enum SearchInput {
    Default(String),
    Literal(String),
    Regex(String),
    Structural(String),
    File(PathBuf),
}

/// Clap groups values by option. Restore argv order for ties and sequential rules.
fn add_indexed<T, V>(
    inputs: &mut Vec<(usize, T)>,
    matches: &clap::ArgMatches,
    id: &str,
    values: &mut Vec<V>,
    wrap: fn(V) -> T,
) {
    inputs.extend(
        matches
            .indices_of(id)
            .into_iter()
            .flatten()
            .zip(values.drain(..).map(wrap)),
    );
}

fn in_order<T>(mut inputs: Vec<(usize, T)>) -> Vec<T> {
    inputs.sort_unstable_by_key(|(index, _)| *index);
    inputs.into_iter().map(|(_, value)| value).collect()
}

impl Search {
    pub fn order_inputs(&mut self, matches: &clap::ArgMatches) {
        let mut inputs = Vec::new();
        add_indexed(
            &mut inputs,
            matches,
            "expression",
            &mut self.expression,
            SearchInput::Default,
        );
        add_indexed(
            &mut inputs,
            matches,
            "pattern_file",
            &mut self.pattern_file,
            SearchInput::File,
        );
        add_indexed(
            &mut inputs,
            matches,
            "literal",
            &mut self.literal,
            SearchInput::Literal,
        );
        add_indexed(
            &mut inputs,
            matches,
            "byte_regex",
            &mut self.byte_regex,
            SearchInput::Regex,
        );
        add_indexed(
            &mut inputs,
            matches,
            "structural",
            &mut self.structural,
            SearchInput::Structural,
        );
        self.ordered = in_order(inputs);
    }
}

impl Run {
    pub fn order_inputs(&mut self, matches: &clap::ArgMatches) {
        let mut inputs = Vec::new();
        add_indexed(
            &mut inputs,
            matches,
            "rules",
            &mut self.rules,
            RuleInput::Inline,
        );
        add_indexed(
            &mut inputs,
            matches,
            "scripts",
            &mut self.scripts,
            RuleInput::File,
        );
        if (self.files.len() == 2 || inputs.is_empty())
            && let Some(index) = matches.indices_of("files").and_then(|mut i| i.next())
        {
            inputs.push((index, RuleInput::File(self.files.remove(0))));
        }
        self.ordered = in_order(inputs);
    }
}

#[derive(Clone, Copy, ValueEnum)]
pub enum SourceKind {
    Rule,
    Pattern,
    Library,
}

#[derive(Args)]
pub struct SourceCommand {
    /// Interpret rules or patterns as bare assembly sequences.
    #[arg(long)]
    pub asm: bool,
    #[command(flatten)]
    pub source: SourceArgs,
    #[command(flatten)]
    pub language: Language,
}

#[derive(Args)]
pub struct SourceArgs {
    /// Bsed source file, or - for stdin.
    #[arg(required_unless_present = "expression", conflicts_with = "expression")]
    pub source: Option<PathBuf>,
    /// Use inline source.
    #[arg(short = 'e', long, value_name = "SOURCE", allow_hyphen_values = true)]
    pub expression: Option<String>,
    /// Select the Bsed source form.
    #[arg(long, value_enum, default_value = "rule")]
    pub kind: SourceKind,
}

pub fn number(text: &str) -> Result<u64, String> {
    let parsed = match text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
        Some(hex) => u64::from_str_radix(hex, 16),
        None => text.parse(),
    };
    parsed
        .map_err(|_| format!("expected a nonnegative decimal or hexadecimal number, got '{text}'"))
}

fn columns(value: &str) -> Result<usize, String> {
    value
        .parse()
        .ok()
        .filter(|cols| (1..=4096).contains(cols))
        .ok_or_else(|| "columns must be between 1 and 4096".to_owned())
}

fn positive_number(value: &str) -> Result<u64, String> {
    number(value).and_then(|n| {
        if n > 0 {
            Ok(n)
        } else {
            Err("alignment must be positive".into())
        }
    })
}
