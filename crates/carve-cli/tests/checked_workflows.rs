use super::cli::carve;
#[cfg(unix)]
use std::io::Write;
use std::{fs, process::Command};
use tempfile::tempdir;

#[cfg(any(unix, windows))]
#[test]
fn checked_previews_round_trip_native_and_utf8_standard_library_paths() {
    use std::ffi::OsString;
    #[cfg(unix)]
    let native = {
        use std::os::unix::ffi::OsStringExt;
        OsString::from_vec(b"root-\xff".to_vec())
    };
    #[cfg(windows)]
    let native = {
        use std::os::windows::ffi::OsStringExt;
        OsString::from_wide(&[0x72, 0xd800])
    };
    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    fs::write(dir.join("original"), b"A").unwrap();
    fs::write(dir.join("changed"), b"B").unwrap();
    for path in [native, OsString::from("std-root")] {
        let out = Command::new(env!("CARGO_BIN_EXE_carve"))
            .current_dir(dir)
            .args([
                "run",
                "original",
                "-e",
                "<41> => <42>",
                "--json",
                "--stdlib",
            ])
            .arg(&path)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let plan: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        let stored = &plan["precondition"]["stdlib"];
        if let Some(text) = path.to_str() {
            assert_eq!(stored, text);
        } else {
            let decoded: OsString = serde_json::from_value(stored.clone()).unwrap();
            assert_eq!(decoded, path);
        }
        assert_eq!(
            carve(
                dir,
                &["apply", "original", "--checked", "-o", "-"],
                &out.stdout,
                0
            )
            .stdout,
            b"B"
        );
        assert_eq!(
            carve(
                dir,
                &["apply", "changed", "--checked", "--reverse", "-o", "-"],
                &out.stdout,
                0
            )
            .stdout,
            b"A"
        );
    }
}

#[test]
fn rule_previews_recheck_guards_counts_and_reverse_without_the_source_files() {
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    fs::write(root.join("header.carve"), "pattern header = <41>\n").unwrap();
    fs::write(
        root.join("lib.carve"),
        "import \"header.carve\" as h\npattern magic = h.header\n",
    )
    .unwrap();
    fs::write(root.join("original"), b"A1x").unwrap();
    let plan = carve(
        root,
        &[
            "run",
            "original",
            "--library",
            "lib.carve",
            "-b",
            "v:Int=50",
            "-e",
            "@0 magic => <41>",
            "-e",
            "<31> => {v}:u8",
            "--json",
        ],
        b"",
        0,
    )
    .stdout;
    fs::remove_file(root.join("lib.carve")).unwrap();
    fs::remove_file(root.join("header.carve")).unwrap();
    for (input, status, output) in [("B1x", 2, ""), ("A11", 2, ""), ("A1y", 0, "A2y")] {
        fs::write(root.join("other"), input).unwrap();
        assert_eq!(
            carve(
                root,
                &["apply", "other", "--checked", "-o", "-"],
                &plan,
                status
            )
            .stdout,
            output.as_bytes()
        );
    }
    fs::write(root.join("other"), b"B1x").unwrap();
    carve(root, &["apply", "other", "-i"], &plan, 2);
    assert_eq!(fs::read(root.join("other")).unwrap(), b"B1x");
    assert_eq!(
        carve(
            root,
            &["apply", "other", "--edits-only", "-o", "-"],
            &plan,
            0
        )
        .stdout,
        b"B2x"
    );
    fs::write(root.join("other"), b"A2y").unwrap();
    let reverse = carve(root, &["apply", "other", "--reverse", "--json"], &plan, 0).stdout;
    assert_eq!(
        carve(
            root,
            &["apply", "other", "--checked", "-o", "-"],
            &reverse,
            0
        )
        .stdout,
        b"A1y"
    );
    fs::write(root.join("other"), b"B2x").unwrap();
    carve(root, &["apply", "other", "--reverse", "-o", "-"], &plan, 2);
    let noop = carve(
        root,
        &[
            "patch",
            "original",
            "--at",
            "0",
            "--expect-bytes",
            "41",
            "--replace",
            "41",
            "--json",
        ],
        b"",
        0,
    )
    .stdout;
    carve(root, &["apply", "other", "-o", "-"], &noop, 2);
    let legacy = br#"{"step":1,"source":"old","matches":1,"edits":[{"offset":1,"before":"32","after":"31"}]}"#;
    assert_eq!(
        carve(root, &["apply", "other", "-o", "-"], legacy, 0).stdout,
        b"B1x"
    );
    carve(root, &["apply", "other", "--checked", "-o", "-"], legacy, 2);
}

#[test]
fn empty_regex_distinguishes_exact_eof_and_past_eof_for_a_pipe_and_a_file() {
    let tmp = tempdir().unwrap();
    fs::write(tmp.path().join("one"), b"X").unwrap();
    for path in ["-", "one"] {
        for source in [
            vec!["-E", "^$"],
            vec!["--byte-regex", "^$", "--structural", "<58>"],
        ] {
            for (offset, code) in [("1", 0), ("8", 1)] {
                let mut args = source.clone();
                args.extend(["-s", offset, "--offsets", path]);
                assert_eq!(
                    carve(tmp.path(), &args, b"X", code).stdout,
                    if code == 0 { b"0x1\n".as_slice() } else { b"" }
                );
            }
        }
    }
}

#[cfg(unix)]
#[test]
fn search_honors_explicit_fifo_and_process_substitution_paths() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    assert_eq!(
        carve(dir, &["-F", "ABC", "/dev/fd/0", "--hex"], b"ABC", 0).stdout,
        b"414243\n"
    );
    assert!(
        Command::new("mkfifo")
            .arg(dir.join("stream"))
            .status()
            .unwrap()
            .success()
    );
    let mut keeper = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(dir.join("stream"))
        .unwrap();
    keeper.write_all(b"xABC").unwrap();
    assert_eq!(
        carve(
            dir,
            &[
                "-F",
                "ABC",
                "stream",
                "-s",
                "1",
                "--length",
                "3",
                "--offsets"
            ],
            b"",
            0
        )
        .stdout,
        b"0x1\n"
    );
}
