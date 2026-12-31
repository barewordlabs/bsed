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
    /// Common gotchas, syntax tips, and troubleshooting fixes.
    #[value(alias = "errors", alias = "troubleshooting")]
    Tips,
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
        CheatsheetTopic::Tips => "bsed Cheatsheet — Common Gotchas & Tips",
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
            "Find hex signature across directory in parallel (respects .gitignore)",
        )?;
        example(
            out,
            p,
            "bsed info app --symbols --filter main",
            "Inspect ELF/Mach-O/PE/Wasm headers, sections, symbols, imports, and exports",
        )?;
        example(
            out,
            p,
            "bsed strings firmware.bin --vma",
            "Stream ASCII & UTF-16LE strings with file offsets or VMAs (or --encoding all)",
        )?;
        example(
            out,
            p,
            "bsed --section .rodata -F 'version' app --vma",
            "Limit search to a named section (ELF/Mach-O/PE/Wasm) and display VMAs",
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
            "Hex bytes (space-separated; ?? wildcard; 0b1010_???? bitmask)",
        )?;
        syntax_row(
            out,
            p,
            "'ab ?? c? ?4'",
            "CLI bare hex shorthand with byte & nibble wildcards",
        )?;
        syntax_row(
            out,
            p,
            "\"hello\":ascii",
            "String literal (:ascii, :asciiz, :utf8, :utf8z, :utf16le, :utf16be)",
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
            "@0 <7f 45 4c 46> / @align(4)",
            "Start (@0) / end (@$) anchor, or alignment check (@align(N))",
        )?;
        syntax_row(
            out,
            p,
            "(<aa> | <bb>) <90>#2..4",
            "Alternation and bounded repetition (#N or #MIN..MAX)",
        )?;
        writeln!(out)?;
        example(
            out,
            p,
            "bsed 'tag=\"RC\":ascii size=u16le payload=??#{size.value} where { size.value > 0 }' data.bin --captures",
            "Parse & display length-prefixed binary records inline",
        )?;
    }

    if all || topic == CheatsheetTopic::Asm {
        section(out, p, "3. Multi-ISA Assembly (--asm)")?;
        let built_in = bsed_lang::assembly_architectures();
        let groups = crate::asm_diag::grouped_architecture_summary(built_in);
        if built_in.is_empty() {
            writeln!(
                out,
                "  {}Active targets (0):{} none (built without builtin-isa)",
                p.yellow(),
                p.reset()
            )?;
        } else {
            writeln!(
                out,
                "  {}Active targets ({} profiles across {} families — run `bsed asm --list` for all):{}",
                p.yellow(),
                built_in.len(),
                groups.len(),
                p.reset(),
            )?;
            for (family, archs) in &groups {
                let extra = if *family == "x86"
                    && bsed_lang::active_backend()
                        .is_some_and(|b| b.parse_architecture("x86_16").is_some())
                    && !archs.contains(&"x86_16")
                {
                    " (+ explicit x86_16)"
                } else {
                    ""
                };
                let preview = if archs.len() > 6 {
                    format!("{}, ... (+{} more)", archs[..5].join(", "), archs.len() - 5)
                } else {
                    archs.join(", ")
                };
                writeln!(
                    out,
                    "    {}{:<15}{} {preview}{extra}",
                    p.dim(),
                    family,
                    p.reset()
                )?;
            }
        }
        writeln!(
            out,
            "  {}Tip:{} ELF/Mach-O/PE/Wasm headers auto-select the arch; pass {}--arch ARCH{} for raw blobs or universal Mach-O slices.",
            p.dim(),
            p.reset(),
            p.cyan(),
            p.reset()
        )?;
        writeln!(out)?;
        writeln!(
            out,
            "  {}Per-ISA syntax quick reference:{}",
            p.bold(),
            p.reset()
        )?;
        isa_row(
            out,
            p,
            "x86_64 / x86",
            "Intel (dst first, no %/#)",
            "mov eax, 1; add eax, ebx; ret",
        )?;
        isa_row(
            out,
            p,
            "arm64 / arm64e",
            "x0..x30, w0..w30, #imm",
            "add x0, x1, #1; sub sp, sp, #16; ret",
        )?;
        isa_row(
            out,
            p,
            "arm32 / thumb",
            "r0..r12, sp, lr, pc, #imm",
            "add r0, r1, #1; push {r4-r7, lr}; bx lr",
        )?;
        isa_row(
            out,
            p,
            "riscv64 / 32",
            "a0..a7, t0..t6, no #",
            "addi a0, a1, 4; mv a0, a1; ret",
        )?;
        isa_row(
            out,
            p,
            "mips32 / 64",
            "$v0, $a0, $t0, $ra",
            "addiu $v0, $a0, 1; jr $ra",
        )?;
        isa_row(
            out,
            p,
            "powerpc64 / 32",
            "r0..r31, return is blr",
            "addi r3, r4, 1; blr",
        )?;
        isa_row(
            out,
            p,
            "wasm32 / 64",
            "WAT stack/memarg/SIMD",
            "i32.const 1; i32.load offset=8 align=4; return",
        )?;
        isa_row(
            out,
            p,
            "bpfel / bpfeb",
            "C-like syntax (r0..r10)",
            "r0 = 1; r0 += r1; exit",
        )?;
        writeln!(out)?;
        writeln!(
            out,
            "  {}Template captures & wildcards inside assembly patterns:{}",
            p.bold(),
            p.reset()
        )?;
        syntax_row(
            out,
            p,
            "$r",
            "Capture operand into $r (class inferred automatically)",
        )?;
        syntax_row(
            out,
            p,
            "$r:gpr32 / $r:gpr64",
            "Restrict capture to a named operand/register class",
        )?;
        syntax_row(
            out,
            p,
            "add $r, 1; add $r, 2",
            "Repeat $r to require the same register across instructions",
        )?;
        syntax_row(out, p, "_", "Match any single operand without capturing")?;
        writeln!(out)?;
        example(
            out,
            p,
            "bsed asm --arch arm64 'add x1, x1, #1; ret'",
            "Assemble instructions to hex (or --raw / --spaced / --json)",
        )?;
        example(
            out,
            p,
            "bsed asm --classes --arch arm64",
            "List operand classes and examples for $name:class captures (or inspect a template)",
        )?;
        example(
            out,
            p,
            "bsed disasm --section .text --arch x86_64 -n 16 /bin/ls",
            "Disassemble a section with inline <symbol>: labels & ; <target> annotations",
        )?;
        example(
            out,
            p,
            "bsed disasm --symbol main app",
            "Disassemble a single named function (or use --vma 0x... for any virtual address)",
        )?;
        example(
            out,
            p,
            "bsed --asm 'add ecx, 1; add edx, 1' app.bin --disasm",
            "Find adjacent instructions and display decoded mnemonics inline",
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
            "bsed patch app.bin --asm --find 'add x1, x1, #1' --replace 'add x1, x1, #2' --disasm",
            "Preview an ARM64 instruction rewrite with inline before/after disassembly",
        )?;
        example(
            out,
            p,
            "bsed patch app --symbol check_auth --nop -o patched",
            "Fill a symbol or --at/--vma/--find range with canonical architecture NOPs",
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
            "bsed diff old.bin new.bin --section .text --disasm",
            "Assembly-aware section diff (snaps mid-instruction byte hunks to full instructions)",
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

    if all || topic == CheatsheetTopic::Tips {
        section(out, p, "7. Common Gotchas & Troubleshooting")?;
        tip_row(
            out,
            p,
            "x86 uses Intel syntax",
            "Write `mov eax, 1` (destination first, no `%` regs, no `#` imms, no `movl`/`movq` suffixes)",
        )?;
        tip_row(
            out,
            p,
            "Backticks vs --asm",
            "Omit backticks with `--asm` (`bsed --asm 'nop'`); use backticks only inside structural patterns",
        )?;
        tip_row(
            out,
            p,
            "Hex bytes inside `run -e`",
            "Wrap hex sequences in `<...>` inside rewrite rules: `<de ad> => <ca fe>`",
        )?;
        tip_row(
            out,
            p,
            "Explicit scalar endianness",
            "Multi-byte integers always specify `le` or `be`: `u16le`, `u32be`, `i64le` (not bare `u16`)",
        )?;
        tip_row(
            out,
            p,
            "Searching plain text",
            "Pass `-F 'hello'` for raw UTF-8, or quote with encoding in patterns (`\"hello\":ascii` / `:utf8`)",
        )?;
        tip_row(
            out,
            p,
            "Ambiguous `nop` / raw blobs",
            "Pass `--arch ARCH` when searching raw dumps (`bsed asm --list` prints every supported target)",
        )?;
        tip_row(
            out,
            p,
            "Safe dry-run by default",
            "`patch`, `run`, and `apply` only preview changes until you pass `-o FILE` or `-i` (atomic in-place)",
        )?;
    }

    writeln!(out)?;
    writeln!(
        out,
        "{}More help:{}  {}bsed <command> --help{}   {}bsed cheatsheet <search|patterns|asm|dump|patch|diff|tips>{}   {}bsed asm --list{}   {}--no-colors{}",
        p.bold(),
        p.reset(),
        p.cyan(),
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

fn isa_row(
    out: &mut dyn Write,
    p: Palette,
    isa: &str,
    notes: &str,
    sample: &str,
) -> io::Result<()> {
    writeln!(
        out,
        "    {}{isa:<15}{} {}{notes:<27}{} {}{sample}{}",
        p.yellow(),
        p.reset(),
        p.dim(),
        p.reset(),
        p.cyan(),
        p.reset()
    )
}

fn tip_row(out: &mut dyn Write, p: Palette, topic: &str, advice: &str) -> io::Result<()> {
    writeln!(out, "  {}{topic:<28}{} {advice}", p.yellow(), p.reset())
}
