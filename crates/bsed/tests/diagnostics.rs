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

    #[cfg(not(feature = "all-isas"))]
    {
        let opt_in = run_bsed(dir.path(), &["--asm", "--arch", "arc32", "nop_s", "-"], 2);
        let stderr = String::from_utf8(opt_in.stderr).unwrap();
        assert!(stderr.contains("opt-in ISA"), "{stderr}");
        assert!(stderr.contains("--features all-isas"), "{stderr}");
    }
}
