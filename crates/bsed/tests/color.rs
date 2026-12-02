use std::{
    fs,
    io::Write,
    path::Path,
    process::{Command, Output, Stdio},
};
use tempfile::tempdir;

fn bsed_env(
    dir: &Path,
    args: &[&str],
    input: &[u8],
    envs: &[(&str, Option<&str>)],
    status: i32,
) -> Output {
    let executable = std::env::var_os("BSED_TEST_EXECUTABLE")
        .unwrap_or_else(|| env!("CARGO_BIN_EXE_bsed").into());
    let mut cmd = Command::new(executable);
    cmd.current_dir(dir)
        .args(args)
        .env_remove("NO_COLOR")
        .env_remove("CLICOLOR_FORCE")
        .env("TERM", "xterm-256color")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (key, value) in envs {
        match value {
            Some(val) => cmd.env(key, val),
            None => cmd.env_remove(key),
        };
    }
    let mut child = cmd.spawn().unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let output = std::thread::scope(|scope| {
        let writer = scope.spawn(move || stdin.write_all(input));
        let result = child.wait_with_output().unwrap();
        if let Err(error) = writer.join().unwrap() {
            assert_eq!(error.kind(), std::io::ErrorKind::BrokenPipe);
        }
        result
    });
    assert_eq!(
        output.status.code(),
        Some(status),
        "{args:?}\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

fn strip_ansi(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == 0x1b && i + 1 < bytes.len() && bytes[i + 1] == b'[' {
            i += 2;
            while i < bytes.len() && bytes[i] != b'm' {
                i += 1;
            }
            if i < bytes.len() {
                i += 1;
            }
        } else {
            let ch = text[i..].chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    out
}

fn has_ansi(bytes: &[u8]) -> bool {
    bytes.windows(2).any(|w| w == b"\x1b[")
}

#[test]
fn auto_mode_omits_ansi_on_pipe_and_respects_env_vars() {
    let dir = tempdir().unwrap();
    let sample = b"\x00\x01HELLO\xff";

    let auto = bsed_env(dir.path(), &["48454c4c4f", "-"], sample, &[], 0);
    assert!(!has_ansi(&auto.stdout));

    let forced_env = bsed_env(
        dir.path(),
        &["48454c4c4f", "-"],
        sample,
        &[("CLICOLOR_FORCE", Some("1"))],
        0,
    );
    assert!(has_ansi(&forced_env.stdout));

    let no_color_env = bsed_env(
        dir.path(),
        &["48454c4c4f", "-"],
        sample,
        &[("CLICOLOR_FORCE", Some("1")), ("NO_COLOR", Some("1"))],
        0,
    );
    assert!(!has_ansi(&no_color_env.stdout));

    let dumb_term = bsed_env(
        dir.path(),
        &["48454c4c4f", "-"],
        sample,
        &[("CLICOLOR_FORCE", Some("1")), ("TERM", Some("dumb"))],
        0,
    );
    assert!(!has_ansi(&dumb_term.stdout));

    let no_colors_flag = bsed_env(
        dir.path(),
        &["--no-colors", "48454c4c4f", "-"],
        sample,
        &[("CLICOLOR_FORCE", Some("1"))],
        0,
    );
    assert!(!has_ansi(&no_colors_flag.stdout));

    let no_color_alias = bsed_env(
        dir.path(),
        &["--color", "always", "--no-color", "48454c4c4f", "-"],
        sample,
        &[],
        0,
    );
    assert!(!has_ansi(&no_color_alias.stdout));
}

#[test]
fn search_ansi_matches_plain_text_when_stripped() {
    let dir = tempdir().unwrap();
    let sample = dir.path().join("sample.bin");
    fs::write(&sample, b"\x00\x01REC\x10\x00tail").unwrap();

    // Multi-pattern search with context and captures.
    let args = [
        "-e",
        "tag=<52 45 43> size=u16le",
        "-e",
        "7461696c",
        "-C",
        "2",
        "--captures",
        "sample.bin",
    ];
    let mut colored_args = vec!["--color", "always"];
    colored_args.extend(args);
    let mut plain_args = vec!["--no-colors"];
    plain_args.extend(args);

    let colored = bsed_env(dir.path(), &colored_args, b"", &[], 0);
    let plain = bsed_env(dir.path(), &plain_args, b"", &[], 0);
    assert!(has_ansi(&colored.stdout));
    assert!(!has_ansi(&plain.stdout));
    assert_eq!(
        strip_ansi(std::str::from_utf8(&colored.stdout).unwrap()),
        std::str::from_utf8(&plain.stdout).unwrap()
    );

    // Count mode (-c).
    let count_colored = bsed_env(
        dir.path(),
        &["524543", "sample.bin", "-c", "--color", "always"],
        b"",
        &[],
        0,
    );
    let count_plain = bsed_env(
        dir.path(),
        &["524543", "sample.bin", "-c", "--no-colors"],
        b"",
        &[],
        0,
    );
    assert!(has_ansi(&count_colored.stdout));
    assert_eq!(
        strip_ansi(std::str::from_utf8(&count_colored.stdout).unwrap()),
        std::str::from_utf8(&count_plain.stdout).unwrap()
    );
}

#[test]
fn dump_ansi_hex_bits_and_autoskip_match_plain_when_stripped() {
    let dir = tempdir().unwrap();
    let mut data = Vec::new();
    data.extend_from_slice(b"\x00\x01\t\nHello, World!\x7f\xfe\xff");
    data.extend_from_slice(&[0u8; 48]);
    data.extend_from_slice(b"END!");
    fs::write(dir.path().join("blob.bin"), &data).unwrap();

    for extra in [&[][..], &["-a"][..], &["-b"][..]] {
        let mut colored_args = vec!["--color=always", "dump", "blob.bin"];
        colored_args.extend_from_slice(extra);
        let mut plain_args = vec!["--no-colors", "dump", "blob.bin"];
        plain_args.extend_from_slice(extra);

        let colored = bsed_env(dir.path(), &colored_args, b"", &[], 0);
        let plain = bsed_env(dir.path(), &plain_args, b"", &[], 0);
        assert!(has_ansi(&colored.stdout), "expected ANSI for {extra:?}");
        assert!(!has_ansi(&plain.stdout), "unexpected ANSI for {extra:?}");
        assert_eq!(
            strip_ansi(std::str::from_utf8(&colored.stdout).unwrap()),
            std::str::from_utf8(&plain.stdout).unwrap()
        );
    }

    // Subcommand-trailing --no-colors works identically.
    let trailing = bsed_env(
        dir.path(),
        &["dump", "blob.bin", "--no-colors"],
        b"",
        &[("CLICOLOR_FORCE", Some("1"))],
        0,
    );
    assert!(!has_ansi(&trailing.stdout));
}

#[test]
fn diff_patch_and_run_previews_match_plain_when_stripped() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("before.bin"), b"AAABBBCCC").unwrap();
    fs::write(dir.path().join("after.bin"), b"AAAXYZCCC").unwrap();

    for diff_args in [
        &["diff", "before.bin", "after.bin"][..],
        &["diff", "--stat", "before.bin", "after.bin"][..],
    ] {
        let mut colored_args = vec!["--color", "always"];
        colored_args.extend_from_slice(diff_args);
        let mut plain_args = vec!["--no-colors"];
        plain_args.extend_from_slice(diff_args);

        let colored = bsed_env(dir.path(), &colored_args, b"", &[], 0);
        let plain = bsed_env(dir.path(), &plain_args, b"", &[], 0);
        assert!(has_ansi(&colored.stdout), "expected ANSI for {diff_args:?}");
        assert!(!has_ansi(&plain.stdout));
        assert_eq!(
            strip_ansi(std::str::from_utf8(&colored.stdout).unwrap()),
            std::str::from_utf8(&plain.stdout).unwrap()
        );
    }

    // patch preview
    let patch_colored = bsed_env(
        dir.path(),
        &[
            "patch",
            "before.bin",
            "--find",
            "424242",
            "--replace",
            "58595a",
            "--color",
            "always",
        ],
        b"",
        &[],
        0,
    );
    let patch_plain = bsed_env(
        dir.path(),
        &[
            "patch",
            "before.bin",
            "--find",
            "424242",
            "--replace",
            "58595a",
            "--no-colors",
        ],
        b"",
        &[],
        0,
    );
    assert!(has_ansi(&patch_colored.stdout));
    assert_eq!(
        strip_ansi(std::str::from_utf8(&patch_colored.stdout).unwrap()),
        std::str::from_utf8(&patch_plain.stdout).unwrap()
    );

    // run preview
    let run_colored = bsed_env(
        dir.path(),
        &[
            "run",
            "-e",
            "<42 42 42> => <58 59 5a>",
            "before.bin",
            "--color=always",
        ],
        b"",
        &[],
        0,
    );
    let run_plain = bsed_env(
        dir.path(),
        &[
            "run",
            "-e",
            "<42 42 42> => <58 59 5a>",
            "before.bin",
            "--no-colors",
        ],
        b"",
        &[],
        0,
    );
    assert!(has_ansi(&run_colored.stdout));
    assert_eq!(
        strip_ansi(std::str::from_utf8(&run_colored.stdout).unwrap()),
        std::str::from_utf8(&run_plain.stdout).unwrap()
    );
}

#[test]
fn machine_readable_and_file_outputs_never_emit_ansi() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("a.bin"), b"AABBCC").unwrap();
    fs::write(dir.path().join("b.bin"), b"AAXXCC").unwrap();

    for args in [
        &["--color", "always", "4141", "a.bin", "--json"][..],
        &["--color", "always", "4141", "a.bin", "--offsets"][..],
        &["--color", "always", "4141", "a.bin", "--hex"][..],
        &["--color", "always", "4141", "a.bin", "--raw"][..],
        &["--color", "always", "4141", "a.bin", "-l"][..],
        &["--color", "always", "dump", "-p", "a.bin"][..],
        &["--color", "always", "dump", "--raw", "a.bin"][..],
        &["--color", "always", "diff", "a.bin", "b.bin", "--json"][..],
        &["--color", "always", "diff", "a.bin", "b.bin", "--patch"][..],
        &[
            "--color",
            "always",
            "patch",
            "a.bin",
            "--find",
            "4141",
            "--replace",
            "4444",
            "--json",
        ][..],
    ] {
        let out = bsed_env(dir.path(), args, b"", &[], 0);
        assert!(
            !has_ansi(&out.stdout),
            "unexpected ANSI in machine output for {args:?}: {:?}",
            String::from_utf8_lossy(&out.stdout)
        );
    }

    // Named output file (-o) never receives ANSI even with --color always.
    let dump_file = dir.path().join("dump.txt");
    let dump_path = dump_file.to_str().unwrap();
    bsed_env(
        dir.path(),
        &["--color", "always", "dump", "a.bin", "-o", dump_path],
        b"",
        &[],
        0,
    );
    let dumped = fs::read(&dump_file).unwrap();
    assert!(!has_ansi(&dumped));
}

#[test]
fn stderr_errors_respect_color_and_no_colors() {
    let dir = tempdir().unwrap();

    let colored = bsed_env(
        dir.path(),
        &["--color", "always", "dump", "does-not-exist.bin"],
        b"",
        &[],
        2,
    );
    let plain = bsed_env(
        dir.path(),
        &["--no-colors", "dump", "does-not-exist.bin"],
        b"",
        &[],
        2,
    );
    assert!(has_ansi(&colored.stderr));
    assert!(!has_ansi(&plain.stderr));
    assert_eq!(
        strip_ansi(std::str::from_utf8(&colored.stderr).unwrap()),
        std::str::from_utf8(&plain.stderr).unwrap()
    );
}
