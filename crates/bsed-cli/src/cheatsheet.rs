//! Practical, ANSI-styled terminal cheatsheet for getting started with `bsed`.
use std::io::{self, Write};

use clap::ValueEnum;

use crate::color::{ColorConfig, Palette};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, ValueEnum)]
pub enum CheatsheetTopic {
    /// Complete quick-reference across all bsed workflows.
    #[default]
    All,
    /// Searching files, directories, hex masks, strings, and byte regexes.
    Search,
    /// Structural bsed pattern syntax (hex, strings, scalars, captures, guards).
    Patterns,
    /// Multi-ISA assembly search, register captures, and instruction rewrites.
    Asm,
    /// Hexdump, bit dump, raw slicing, and undump pipelines.
    Dump,
    /// Safe dry-run previews, offset patches, pattern rewrites, and scripts.
    Patch,
    /// Binary diffing, checked JSON patch plans, and reversible apply.
    Diff,
}

pub fn run(topic: CheatsheetTopic, color: ColorConfig, out: &mut dyn Write) -> io::Result<()> {
    let p = color.stdout();
    let title = match topic {
        CheatsheetTopic::All => "bsed Quick-Reference Cheatsheet",
        CheatsheetTopic::Search => "bsed Cheatsheet — Search & Extract",
        CheatsheetTopic::Patterns => "bsed Cheatsheet — Structural Pattern Language",
        CheatsheetTopic::Asm => "bsed Cheatsheet — Multi-ISA Assembly",
        CheatsheetTopic::Dump => "bsed Cheatsheet — Dump & Undump",
        CheatsheetTopic::Patch => "bsed Cheatsheet — Patch & Rewrite Rules",
        CheatsheetTopic::Diff => "bsed Cheatsheet — Diff & Reversible Apply",
    };

    writeln!(out, "{}{title}{}", p.bold_green(), p.reset())?;
    writeln!(
        out,
        "{}Search is the default command. Rewrites preview by default until you pass -o or -i.{}",
        p.dim(),
        p.reset()
    )?;

    let all = topic == CheatsheetTopic::All;

    if all || topic == CheatsheetTopic::Search {
        section(out, p, "1. Search & Extract (default command)")?;
        example(
            out,
            p,
            "bsed '50 4b 03 04' downloads/ -g '*.zip'",
            "Find hex signature across directory (respects .gitignore)",
        )?;
        example(
            out,
            p,
            "bsed 'ab ?? c? ?4' data.bin -C 8",
            "Wildcard bytes (??) and nibbles (c? ?4) with 8-byte context",
        )?;
        example(
            out,
            p,
            "bsed -Fi 'version' assets/ -l0",
            "Case-insensitive literal UTF-8 search, NUL-delimited paths",
        )?;
        example(
            out,
            p,
            "bsed -E '(?P<tag>REC)[\\x00-\\x7f]{2}' data.bin --json",
            "Byte regex (matches arbitrary binary & NUL bytes) as JSON",
        )?;
        example(
            out,
            p,
            "bsed extract '\"RC\":ascii n=u8 body=??#{n.value}' rec.bin --select body -o out.bin",
            "Extract only a named capture as raw bytes",
        )?;
    }

    if all || topic == CheatsheetTopic::Patterns {
        section(out, p, "2. Structural Pattern Syntax")?;
        syntax_row(
            out,
            p,
            "<50 4b 03 04>",
            "Hex bytes (spaces optional; ?? / A? / ?F wildcards)",
        )?;
        syntax_row(
            out,
            p,
            "\"hello\":ascii",
            "String literal (:ascii, :utf8, :utf16le, :utf16be, :cstr)",
        )?;
        syntax_row(
            out,
            p,
            "n=u16le / x=i32be",
            "Typed scalar captures (u8..u64, i8..i64, le/be)",
        )?;
        syntax_row(
            out,
            p,
            "body=??#{n.value}",
            "Length-prefixed slice driven by an earlier capture",
        )?;
        syntax_row(
            out,
            p,
            "where { n.value >= 16 }",
            "Guard predicate over captured fields & --bind params",
        )?;
        syntax_row(
            out,
            p,
            "@0x40 <7f 45 4c 46>",
            "Anchor a match at an exact file offset",
        )?;
        syntax_row(
            out,
            p,
            "(<a> | <b>) c{2,4}",
            "Alternation and bounded repetition",
        )?;
        writeln!(out)?;
        example(
            out,
            p,
            "bsed 'tag=\"RC\":ascii len=u16le payload=??#{len.value} where { len.value > 0 }' data.bin --captures",
            "Parse & display length-prefixed binary records inline",
        )?;
    }

    if all || topic == CheatsheetTopic::Asm {
        section(out, p, "3. Multi-ISA Assembly (--asm)")?;
        let built_in = bsed_lang::assembly_architectures();
        writeln!(
            out,
            "  {}Active targets ({}):{} {}",
            p.yellow(),
            built_in.len(),
            p.reset(),
            summarize_targets(built_in)
        )?;
        writeln!(
            out,
            "  {}Tip:{} ELF/Mach-O/PE/Wasm headers auto-select the arch; pass {}--arch ARCH{} for raw blobs.",
            p.dim(),
            p.reset(),
            p.cyan(),
            p.reset()
        )?;
        writeln!(out)?;
        example(
            out,
            p,
            "bsed --asm 'add ecx, 1; add edx, 1' app.bin --offsets",
            "Find adjacent instructions (semicolon or newline separated)",
        )?;
        example(
            out,
            p,
            "bsed --asm --arch x86_64 'add $r:gpr32, 1; add $r, 2' app.bin --captures",
            "Capture register class into $r and require the same register",
        )?;
        example(
            out,
            p,
            "bsed patch app.bin --asm --find 'add x1, x1, #1' --replace 'add x1, x1, #2'",
            "Preview an ARM64 instruction rewrite (safe dry-run)",
        )?;
        example(
            out,
            p,
            "printf '21040091' | bsed undump -p | bsed run --asm -e 'add x1, x1, #1 => add x1, x1, #2' -o - | bsed dump -p",
            "End-to-end assembly rewrite in a Unix pipe (outputs 21080091)",
        )?;
    }

    if all || topic == CheatsheetTopic::Dump {
        section(out, p, "4. Dump & Undump (xxd replacement)")?;
        example(
            out,
            p,
            "bsed dump -s 0x20 -l 64 image.bin",
            "Colorized hex + ASCII dump of 64 bytes starting at 0x20",
        )?;
        example(
            out,
            p,
            "bsed dump -a firmware.bin",
            "Collapse runs of all-zero rows into '*' (autoskip)",
        )?;
        example(
            out,
            p,
            "bsed dump -b -l 16 header.bin",
            "Binary bit-level dump (8 bits per byte)",
        )?;
        example(
            out,
            p,
            "printf 'deadbeef' | bsed undump -p > raw.bin",
            "Convert plain hex back into raw binary bytes",
        )?;
    }

    if all || topic == CheatsheetTopic::Patch {
        section(out, p, "5. Patch & Rewrite Rules (safe by default)")?;
        example(
            out,
            p,
            "bsed patch app.bin --find '00 01' --replace '00 02'",
            "Dry-run preview (nothing written until -o FILE or -i)",
        )?;
        example(
            out,
            p,
            "bsed patch app.bin --at 0x20 --expect-bytes '74 08' --replace '90 90' -o patched.bin",
            "Checked offset patch: fails cleanly if original bytes differ",
        )?;
        example(
            out,
            p,
            "bsed patch app.bin --find 'old' --replace 'new' -F --all -i",
            "Replace every literal UTF-8 match atomically in place",
        )?;
        example(
            out,
            p,
            "bsed run -e 'tag=\"RC\":ascii n=u8 => tag {n.value + 1}:u8' data.bin -o updated.bin",
            "Compute replacement bytes from captured fields",
        )?;
        example(
            out,
            p,
            "bsed check -e 'tag=<52 43> n=u8 => tag {n.value + 1}:u8'",
            "Validate a rule or .bsed script without touching any binary",
        )?;
    }

    if all || topic == CheatsheetTopic::Diff {
        section(out, p, "6. Diff & Reversible Apply")?;
        example(
            out,
            p,
            "bsed diff old.bin new.bin",
            "Human-readable binary diff (add --stat for summary only)",
        )?;
        example(
            out,
            p,
            "bsed diff old.bin new.bin --patch -o changes.json",
            "Export a self-verifying JSON patch plan",
        )?;
        example(
            out,
            p,
            "bsed apply old.bin -f changes.json -o copy.bin",
            "Replay patch forward (verifies every before-byte & file size)",
        )?;
        example(
            out,
            p,
            "bsed apply copy.bin -f changes.json -R -o restored.bin",
            "Reverse (-R) a patch cleanly back to original bytes",
        )?;
    }

    writeln!(out)?;
    writeln!(
        out,
        "{}More help:{}  {}bsed <command> --help{}   {}bsed cheatsheet <search|patterns|asm|dump|patch|diff>{}   {}--no-colors{}",
        p.bold(),
        p.reset(),
        p.cyan(),
        p.reset(),
        p.cyan(),
        p.reset(),
        p.magenta(),
        p.reset()
    )?;
    Ok(())
}

fn section(out: &mut dyn Write, p: Palette, title: &str) -> io::Result<()> {
    writeln!(out)?;
    writeln!(out, "{}{title}{}", p.bold(), p.reset())
}

fn example(out: &mut dyn Write, p: Palette, cmd: &str, note: &str) -> io::Result<()> {
    writeln!(out, "  {}{cmd}{}", p.cyan(), p.reset())?;
    writeln!(out, "    {}# {note}{}", p.dim(), p.reset())
}

fn syntax_row(out: &mut dyn Write, p: Palette, form: &str, desc: &str) -> io::Result<()> {
    writeln!(out, "  {}{form:<26}{} {desc}", p.yellow(), p.reset())
}

fn summarize_targets(targets: &[&str]) -> String {
    if targets.is_empty() {
        return "none (built without builtin-isa)".to_owned();
    }
    if targets.len() <= 14 {
        return targets.join(", ");
    }
    format!(
        "{}, ... (+{} more)",
        targets[..12].join(", "),
        targets.len() - 12
    )
}
