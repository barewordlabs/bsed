use super::cli::carve;
use carve_cli::platform::fsid;
use std::{
    fs::{self, File},
    process::Command,
};
use tempfile::tempdir;

#[test]
fn shifted_dense_suffixes_and_empty_ranges_match_the_reference_bytes() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    let original: Vec<_> = (0..400_017).map(|i| (i % 251) as u8).collect();
    for (start, remove, replacement) in [
        (131_071, 2, &b"XY"[..]),
        (131_069, 3, b"unaligned"),
        (131_071, 197_123, b"!"),
        (0, 0, b"prefix"),
        (original.len(), 0, b"tail"),
        (0, original.len(), b""),
    ] {
        let mut wanted = original.clone();
        wanted.splice(start..start + remove, replacement.iter().copied());
        let start = start.to_string();
        let remove = remove.to_string();
        let value = hex::encode(replacement);
        let options = [
            "--at",
            &start,
            "--remove",
            &remove,
            "--replace",
            &value,
            "--resize",
        ];
        for (input, dest) in [
            ("source", &["-o", "copy"][..]),
            ("source", &["-i"][..]),
            ("-", &["-o", "-"][..]),
        ] {
            fs::write(dir.join("source"), &original).unwrap();
            let output = carve(
                dir,
                &[&["patch", input], &options[..], dest].concat(),
                &original,
                0,
            );
            if input == "-" {
                assert_eq!(output.stdout, wanted);
            } else if dest == ["-i"] {
                assert_eq!(fs::read(dir.join("source")).unwrap(), wanted);
            } else {
                assert_eq!(fs::read(dir.join("source")).unwrap(), original);
                assert_eq!(fs::read(dir.join("copy")).unwrap(), wanted);
                fs::remove_file(dir.join("copy")).unwrap();
            }
        }
    }
}

#[test]
fn failed_checks_publish_nothing_and_equal_bytes_keep_the_original_inode() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    let path = dir.join("input");
    fs::write(&path, b"abcdef").unwrap();
    fs::hard_link(&path, dir.join("linked")).unwrap();
    let before = fsid::stamp_path(&path).unwrap();
    for guard in [
        &["--at", "4", "--expect-bytes", "6500"][..],
        &["--at", "5", "--remove", "2"][..],
        &["--at", "1", "--remove", "18446744073709551615"][..],
    ] {
        for (input, dest) in [
            ("input", &["-i"][..]),
            ("input", &["-o", "new"][..]),
            ("input", &["-o", "-"][..]),
            ("-", &["-o", "-"][..]),
        ] {
            let result = carve(
                dir,
                &[
                    &["patch", input, "--resize", "--replace", "01"][..],
                    guard,
                    dest,
                ]
                .concat(),
                b"abcdef",
                2,
            );
            assert!(result.stdout.is_empty());
            assert!(!dir.join("new").exists());
        }
    }
    let checked = [
        "patch",
        "input",
        "-F",
        "--at",
        "2",
        "--expect-bytes",
        "cd",
        "--replace",
    ];
    carve(dir, &[&checked[..], &["cd", "-i"]].concat(), b"", 0);
    assert_eq!(fsid::stamp_path(&path).unwrap(), before);
    for destination in ["input", "linked"] {
        carve(
            dir,
            &[&checked[..], &["XY", "-o", destination]].concat(),
            b"",
            2,
        );
    }
    assert_eq!(fsid::stamp_path(&path).unwrap(), before);
    carve(
        dir,
        &[&checked[..], &["XYZ", "--resize", "-i"]].concat(),
        b"",
        0,
    );
    assert_ne!(fsid::id(&File::open(&path).unwrap()).unwrap(), before.id);
    assert_eq!(fs::read(path).unwrap(), b"abXYZef");
    assert_eq!(fs::read(dir.join("linked")).unwrap(), b"abcdef");
    assert_eq!(fs::read_dir(dir).unwrap().count(), 2);
}

#[test]
fn late_pipe_guard_keeps_named_output_and_stdout_unpublished() {
    use std::io::{self, Write};
    use std::process::Stdio;

    let tmp = tempdir().unwrap();
    for destination in ["new", "-"] {
        let captured = tmp.path().join("captured");
        let (reader, mut writer) = io::pipe().unwrap();
        let child = Command::new(env!("CARGO_BIN_EXE_carve"))
            .current_dir(tmp.path())
            .args([
                "patch",
                "-",
                "--at",
                "1048576",
                "--expect-bytes",
                "ff",
                "--replace",
                "11",
                "-o",
                destination,
            ])
            .stdin(Stdio::from(reader))
            .stdout(File::create(&captured).unwrap())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        for _ in 0..16 {
            writer.write_all(&[0; 65536]).unwrap();
        }
        assert!(!tmp.path().join("new").exists());
        assert_eq!(fs::metadata(&captured).unwrap().len(), 0);
        writer.write_all(&[0x7e]).unwrap();
        drop(writer);
        let result = child.wait_with_output().unwrap();
        assert_eq!(result.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&result.stderr).contains("expected ff, found 7e"));
        assert!(!tmp.path().join("new").exists());
        assert_eq!(fs::metadata(captured).unwrap().len(), 0);
    }
}

#[cfg(target_os = "linux")]
#[test]
fn procfs_regular_files_with_zero_reported_length_are_read_as_streams() {
    let tmp = tempdir().unwrap();
    let mut expected = fs::read("/proc/version").unwrap();
    assert_eq!(expected[0], b'L');
    expected[0] = b'X';
    let out = carve(
        tmp.path(),
        &[
            "patch",
            "/proc/version",
            "-F",
            "--at",
            "0",
            "--expect-bytes",
            "L",
            "--replace",
            "X",
            "-o",
            "-",
        ],
        b"",
        0,
    );
    assert_eq!(out.stdout, expected);
}

#[cfg(target_os = "macos")]
fn peak_rss(command: &mut Command) -> u64 {
    let output = command.output().unwrap();
    let report = String::from_utf8(output.stderr).unwrap();
    assert!(output.status.success(), "{report}");
    report
        .lines()
        .find(|l| l.contains("maximum resident set size"))
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap()
        .parse()
        .unwrap()
}

#[cfg(any(target_os = "macos", windows))]
#[test]
fn in_place_resize_preserves_large_auxiliary_streams() {
    use carve_cli::platform::io::{read_exact_at, write_all_at};
    let tmp = tempdir().unwrap();
    let path = tmp.path().join("source");
    #[cfg(windows)]
    let fork = tmp.path().join("source:carve-stream");
    #[cfg(target_os = "macos")]
    let fork = path.join("..namedfork/rsrc");
    let run = |size: u64| {
        fs::write(&path, b"ABCD").unwrap();
        let aux = File::create(&fork).unwrap();
        aux.set_len(size).unwrap();
        write_all_at(&aux, 0, b"first").unwrap();
        write_all_at(&aux, size - 4, b"last").unwrap();
        drop(aux);
        let args = [
            "patch",
            "source",
            "-F",
            "--at",
            "1",
            "--expect-bytes",
            "BC",
            "--replace",
            "x",
            "--resize",
            "-i",
        ];
        #[cfg(target_os = "macos")]
        let rss = peak_rss(
            Command::new("/usr/bin/time")
                .current_dir(tmp.path())
                .args(["-l", env!("CARGO_BIN_EXE_carve")])
                .args(args),
        );
        #[cfg(windows)]
        carve(tmp.path(), &args, b"", 0);
        assert_eq!(fs::read(&path).unwrap(), b"AxD");
        let aux = File::open(&fork).unwrap();
        assert_eq!(aux.metadata().unwrap().len(), size);
        let mut buf = [0; 5];
        for (at, expected) in [
            (0, &b"first"[..]),
            (size / 2, &[0u8; 5][..]),
            (size - 4, &b"last"[..]),
        ] {
            read_exact_at(&aux, at, &mut buf[..expected.len()]).unwrap();
            assert_eq!(&buf[..expected.len()], expected);
        }
        #[cfg(target_os = "macos")]
        return rss;
    };
    #[cfg(target_os = "macos")]
    {
        let small = run(4 << 20);
        let large = run(96 << 20);
        assert!(large <= small + (32 << 20), "{small} -> {large} bytes RSS");
    }
    #[cfg(windows)]
    run(96 << 20);
}

#[cfg(target_os = "macos")]
#[test]
fn peak_rss_of_named_and_in_place_writes_stays_flat_as_the_input_grows() {
    let tmp = tempdir().unwrap();
    for (dest, remove) in [
        (&["-i"][..], false),
        (&["-o", "copy"][..], false),
        (&["-i"][..], true),
        (&["-o", "copy"][..], true),
    ] {
        let run = |size: u64| {
            let file = File::create(tmp.path().join("source")).unwrap();
            file.set_len(size).unwrap();
            drop(file);
            let at = if remove { 1 } else { size - 2 };
            let mut command = Command::new("/usr/bin/time");
            command.current_dir(tmp.path()).args([
                "-l",
                env!("CARGO_BIN_EXE_carve"),
                "patch",
                "source",
                "--at",
                &at.to_string(),
                "--replace",
                "ff",
            ]);
            if remove {
                command.args(["--resize", "--remove", &(size - 2).to_string()]);
            }
            let rss = peak_rss(command.args(dest));
            let result = tmp
                .path()
                .join(if dest == ["-i"] { "source" } else { "copy" });
            assert_eq!(
                fs::metadata(&result).unwrap().len(),
                if remove { 3 } else { size }
            );
            let mut bytes = [0; 3];
            carve_cli::platform::io::read_exact_at(
                &File::open(&result).unwrap(),
                at - 1,
                &mut bytes,
            )
            .unwrap();
            assert_eq!(bytes, [0, 255, 0]);
            fs::remove_file(result).unwrap();
            rss
        };
        let small = run(4 << 20);
        let large = run(96 << 20);
        assert!(
            large <= small + (32 << 20),
            "{dest:?} resize={remove}: {small} -> {large} bytes RSS"
        );
        // Check successful offsets and removals above u32 after the smaller
        // comparison has ruled out a returning full-file allocation.
        let high = run((1 << 32) + 8193);
        assert!(
            high <= small + (32 << 20),
            "{dest:?} resize={remove}: {high} bytes RSS"
        );
    }
}
