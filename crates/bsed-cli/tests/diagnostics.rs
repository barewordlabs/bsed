use std::{
    fs,
    io::Write,
    path::Path,
    process::{Command, Output, Stdio},
};
use tempfile::tempdir;

fn run_bsed(dir: &Path, args: &[&str], status: i32) -> Output {
    let executable = std::env::var_os("BSED_TEST_EXECUTABLE")
        .unwrap_or_else(|| env!("CARGO_BIN_EXE_bsed").into());
    let mut child = Command::new(executable)
        .current_dir(dir)
        .args(args)
        .env_remove("NO_COLOR")
        .env_remove("CLICOLOR_FORCE")
        .env("TERM", "xterm-256color")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let _ = stdin.write_all(b"");
    drop(stdin);
    let output = child.wait_with_output().unwrap();
    assert_eq!(
        output.status.code(),
        Some(status),
        "{args:?}\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

#[test]
fn cheatsheet_renders_all_topics_and_respects_color_flags() {
    let dir = tempdir().unwrap();

    let plain = run_bsed(dir.path(), &["cheatsheet"], 0);
    let stdout = String::from_utf8(plain.stdout).unwrap();
    assert!(stdout.contains("bsed Quick-Reference Cheatsheet"));
    assert!(stdout.contains("1. Search & Extract"));
    assert!(stdout.contains("2. Structural Pattern Syntax"));
    assert!(stdout.contains("3. Multi-ISA Assembly"));
    assert!(stdout.contains("4. Dump & Undump"));
    assert!(stdout.contains("5. Patch & Rewrite Rules"));
    assert!(stdout.contains("6. Diff & Reversible Apply"));
    assert!(!stdout.contains("\x1b["));

    let colored = run_bsed(dir.path(), &["--color", "always", "cheatsheet", "asm"], 0);
    let colored_out = String::from_utf8(colored.stdout).unwrap();
    assert!(colored_out.contains("Multi-ISA Assembly"));
    assert!(!colored_out.contains("6. Diff & Reversible Apply"));
    assert!(colored_out.contains("\x1b["));

    let alias_no_color = run_bsed(
        dir.path(),
        &["--color", "always", "--no-colors", "cheat", "patterns"],
        0,
    );
    let alias_out = String::from_utf8(alias_no_color.stdout).unwrap();
    assert!(alias_out.contains("Structural Pattern Syntax"));
    assert!(!alias_out.contains("\x1b["));
}

#[test]
fn help_includes_sections_examples_and_respects_color() {
    let dir = tempdir().unwrap();

    let root_plain = run_bsed(dir.path(), &["--no-colors", "--help"], 0);
    let text = String::from_utf8(root_plain.stdout).unwrap();
    assert!(text.contains("Quickstart examples:"));
    assert!(text.contains("bsed cheatsheet"));
    assert!(!text.contains("\x1b["));

    let root_colored = run_bsed(dir.path(), &["--color", "always", "--help"], 0);
    assert!(
        String::from_utf8(root_colored.stdout)
            .unwrap()
            .contains("\x1b[")
    );

    let search_help = run_bsed(dir.path(), &["search", "--help"], 0);
    let search_text = String::from_utf8(search_help.stdout).unwrap();
    assert!(search_text.contains("Pattern Syntax:"));
    assert!(search_text.contains("Output Format:"));
    assert!(search_text.contains("Filtering & Traversal:"));
    assert!(search_text.contains("Examples:"));
}

#[test]
fn syntax_errors_render_source_snippets_and_actionable_hints() {
    let dir = tempdir().unwrap();
    let sample = dir.path().join("sample.bin");
    fs::write(&sample, b"hello world").unwrap();

    // Missing endianness on scalar type (`u16` instead of `u16le`/`u16be`).
    let scalar_err = run_bsed(dir.path(), &["tag=<52 43> n=u16", "sample.bin"], 2);
    let stderr = String::from_utf8(scalar_err.stderr).unwrap();
    assert!(stderr.contains("--> <command-line>:1:15"), "{stderr}");
    assert!(stderr.contains("^^^"), "{stderr}");
    assert!(
        stderr.contains("u16le") && stderr.contains("u16be"),
        "{stderr}"
    );

    // Unclosed angle bracket.
    let unclosed = run_bsed(dir.path(), &["tag=<52 43", "sample.bin"], 2);
    let stderr = String::from_utf8(unclosed.stderr).unwrap();
    assert!(stderr.contains("--> <command-line>:1:5"), "{stderr}");
    assert!(stderr.contains("unclosed `<`"), "{stderr}");
    assert!(stderr.contains("= help:"), "{stderr}");

    // Missing `=>` in a rule check.
    let missing_arrow = run_bsed(dir.path(), &["check", "-e", "<52 43>"], 2);
    let stderr = String::from_utf8(missing_arrow.stderr).unwrap();
    assert!(stderr.contains("Bsed rule is missing `=>`"), "{stderr}");
    assert!(stderr.contains("--kind pattern"), "{stderr}");

    // Bare text without `-F` or `:ascii` gives a clear literal-search hint.
    let bare_text = run_bsed(dir.path(), &["hello", "sample.bin"], 2);
    let stderr = String::from_utf8(bare_text.stderr).unwrap();
    assert!(stderr.contains("-F"), "{stderr}");
    assert!(stderr.contains(":ascii"), "{stderr}");

    // Incomplete hex byte includes helpful hint.
    let odd_hex = run_bsed(dir.path(), &["414", "sample.bin"], 2);
    let stderr = String::from_utf8(odd_hex.stderr).unwrap();
    assert!(stderr.contains("expected pairs of hex digits"), "{stderr}");
    assert!(stderr.contains("= help:"), "{stderr}");

    // Colored diagnostic emits ANSI on stderr when --color always is passed.
    let colored = run_bsed(
        dir.path(),
        &["--color", "always", "tag=<52 43", "sample.bin"],
        2,
    );
    assert!(String::from_utf8(colored.stderr).unwrap().contains("\x1b["));
}

#[cfg(feature = "builtin-isa")]
#[test]
fn arch_errors_suggest_typos_and_opt_in_isas() {
    let dir = tempdir().unwrap();

    let typo = run_bsed(dir.path(), &["--asm", "--arch", "arm65", "nop", "-"], 2);
    let stderr = String::from_utf8(typo.stderr).unwrap();
    assert!(stderr.contains("did you mean `--arch arm64`"), "{stderr}");

    let opt_in = run_bsed(dir.path(), &["--asm", "--arch", "arc32", "nop_s", "-"], 2);
    let stderr = String::from_utf8(opt_in.stderr).unwrap();
    assert!(stderr.contains("opt-in ISA"), "{stderr}");
    assert!(stderr.contains("bsed-all-isas"), "{stderr}");
}

#[cfg(feature = "builtin-isa")]
#[test]
fn mistyped_assembly_diagnostics_pinpoint_tokens_and_suggest_fixes() {
    let dir = tempdir().unwrap();
    let sample = dir.path().join("sample.bin");
    fs::write(&sample, [0u8; 32]).unwrap();

    // Multi-instruction ARM64 typo pinpoints 2nd instruction and ranks `sub` above `ssbb`.
    let subb = run_bsed(
        dir.path(),
        &["asm", "--arch", "arm64", "add x0, x1, #1; subb x0, x1, #4"],
        2,
    );
    let stderr = String::from_utf8(subb.stderr).unwrap();
    assert!(stderr.contains("--> <command-line>:1:17"), "{stderr}");
    assert!(stderr.contains("did you mean `sub`?"), "{stderr}");
    assert!(stderr.contains("try `sub x0, x1, #4`"), "{stderr}");

    // ARM64 out-of-range register.
    let x99 = run_bsed(
        dir.path(),
        &["asm", "--arch", "arm64", "sub x0, x99, #4"],
        2,
    );
    let stderr = String::from_utf8(x99.stderr).unwrap();
    assert!(stderr.contains("--> <command-line>:1:9"), "{stderr}");
    assert!(stderr.contains("x0..x30"), "{stderr}");

    // x86 AT&T syntax detection.
    let att = run_bsed(
        dir.path(),
        &["asm", "--arch", "x86_64", "movl %eax, %ebx"],
        2,
    );
    let stderr = String::from_utf8(att.stderr).unwrap();
    assert!(stderr.contains("Intel syntax"), "{stderr}");
    assert!(stderr.contains("mov eax, ebx"), "{stderr}");

    // x86 ARM-style `#imm`.
    let hash_imm = run_bsed(dir.path(), &["asm", "--arch", "x86_64", "mov eax, #1"], 2);
    let stderr = String::from_utf8(hash_imm.stderr).unwrap();
    assert!(stderr.contains("try `mov eax, 1`"), "{stderr}");

    // Cross-ISA register detection (`mov eax, ebx` under `--arch arm32`).
    let cross = run_bsed(dir.path(), &["asm", "--arch", "arm32", "mov eax, ebx"], 2);
    let stderr = String::from_utf8(cross.stderr).unwrap();
    assert!(stderr.contains("--> <command-line>:1:5"), "{stderr}");
    assert!(stderr.contains("did you mean `--arch x86_64`?"), "{stderr}");

    // ARM32 `ret` gives direct `bx lr` guidance instead of bogus fuzzy match.
    let arm_ret = run_bsed(dir.path(), &["asm", "--arch", "arm32", "ret"], 2);
    let stderr = String::from_utf8(arm_ret.stderr).unwrap();
    assert!(stderr.contains("bx lr"), "{stderr}");
    assert!(!stderr.contains("try `rev`"), "{stderr}");

    // RISC-V generic `Syntax` error still gets mnemonic fuzzy match.
    let rv = run_bsed(
        dir.path(),
        &["asm", "--arch", "riscv64", "addii a0, a1, 4"],
        2,
    );
    let stderr = String::from_utf8(rv.stderr).unwrap();
    assert!(stderr.contains("did you mean `addi`?"), "{stderr}");
    assert!(stderr.contains("try `addi a0, a1, 4`"), "{stderr}");

    // eBPF C-like syntax guidance when user writes gas-style `mov r0, 1`.
    let bpf = run_bsed(dir.path(), &["asm", "--arch", "bpfel", "mov r0, 1"], 2);
    let stderr = String::from_utf8(bpf.stderr).unwrap();
    assert!(stderr.contains("r0 = 1"), "{stderr}");

    // No `--arch`: infers `arm64` from operands and suggests `sub`.
    let no_arch = run_bsed(
        dir.path(),
        &["--asm", "add x0, x1, #1; subb x0, x1, #4", "sample.bin"],
        2,
    );
    let stderr = String::from_utf8(no_arch.stderr).unwrap();
    assert!(stderr.contains("--> <command-line>:1:17"), "{stderr}");
    assert!(
        stderr.contains("operands suggest target `arm64`"),
        "{stderr}"
    );
    assert!(stderr.contains("did you mean `sub`?"), "{stderr}");

    // Template operand class typo (`$r:gpr99`) underlines class and avoids duplicate class dump
    // without leaking synthetic backticks or off-by-one columns.
    let bad_class = run_bsed(
        dir.path(),
        &["--asm", "--arch", "x86_64", "add $r:gpr99, 1", "sample.bin"],
        2,
    );
    let stderr = String::from_utf8(bad_class.stderr).unwrap();
    assert!(stderr.contains("--> <command-line>:1:8"), "{stderr}");
    assert!(stderr.contains(" 1 | add $r:gpr99, 1"), "{stderr}");
    assert!(!stderr.contains(" 1 | `add $r:gpr99, 1`"), "{stderr}");
    assert!(stderr.contains("did you mean `gpr16`?"), "{stderr}");
    assert!(!stderr.contains("= note: expected gpr64"), "{stderr}");

    // Backticks inside `--asm` give clear usage hint.
    let backticks = run_bsed(dir.path(), &["--asm", "`nop`", "sample.bin"], 2);
    let stderr = String::from_utf8(backticks.stderr).unwrap();
    assert!(stderr.contains("omit backticks"), "{stderr}");

    // Bare hex in `bsed run -e` suggests `<...>`.
    let bare_hex = run_bsed(
        dir.path(),
        &["run", "-e", "de ad be ef => ca fe ba be", "sample.bin"],
        2,
    );
    let stderr = String::from_utf8(bare_hex.stderr).unwrap();
    assert!(
        stderr.contains("<de ad be ef> => <ca fe ba be>"),
        "{stderr}"
    );
}

#[cfg(feature = "builtin-isa")]
#[test]
fn asm_list_and_cheatsheet_examples_work() {
    let dir = tempdir().unwrap();

    let list = run_bsed(dir.path(), &["asm", "--list"], 0);
    let out = String::from_utf8(list.stdout).unwrap();
    assert!(out.contains("x86_64"), "{out}");
    assert!(out.contains("arm64"), "{out}");
    assert!(out.contains("arm32"), "{out}");
    assert!(out.contains("riscv64"), "{out}");
    assert!(out.contains("wasm32"), "{out}");
    assert!(out.contains("bpfel"), "{out}");
    assert!(out.contains("x86_16"), "{out}");

    let list_json = run_bsed(dir.path(), &["asm", "--list", "--json"], 0);
    let parsed: serde_json::Value = serde_json::from_slice(&list_json.stdout).unwrap();
    let count = parsed["count"].as_u64().unwrap() as usize;
    let grouped_total: usize = parsed["families"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["architectures"].as_array().unwrap().len())
        .sum();
    assert_eq!(
        count, grouped_total,
        "grouped families must cover every profile"
    );

    let tips = run_bsed(dir.path(), &["cheatsheet", "tips"], 0);
    let tips_out = String::from_utf8(tips.stdout).unwrap();
    assert!(tips_out.contains("7. Common Gotchas"), "{tips_out}");
    assert!(tips_out.contains("Intel syntax"), "{tips_out}");

    // Verify every per-ISA example in `bsed cheatsheet asm` actually assembles.
    let isa_examples = [
        ("x86_64", "mov eax, 1; add eax, ebx; ret"),
        ("arm64", "add x0, x1, #1; sub sp, sp, #16; ret"),
        ("arm32", "add r0, r1, #1; push {r4-r7, lr}; bx lr"),
        ("thumb", "adds r0, r1, #1; push {r4-r7, lr}; bx lr"),
        ("riscv64", "addi a0, a1, 4; mv a0, a1; ret"),
        ("mips32", "addiu $v0, $a0, 1; jr $ra"),
        ("powerpc64", "addi r3, r4, 1; blr"),
        ("wasm32", "i32.const 1; i32.add; return"),
        ("bpfel", "r0 = 1; r0 += r1; exit"),
    ];
    for (arch, code) in isa_examples {
        run_bsed(dir.path(), &["asm", "--arch", arch, code], 0);
    }
}
