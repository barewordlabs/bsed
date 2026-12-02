use super::cli::carve;
use carve_cli::platform::{
    fsid,
    io::{read_exact_at, write_all_at},
};
use std::{
    fs::{self, File},
    io::{Seek, SeekFrom, Write},
    process::{Command, Stdio},
};
use tempfile::tempdir;

#[test]
fn dense_cross_block_matches_are_original_and_resize_each_suffix_once() {
    let dir = tempdir().unwrap();
    let d = dir.path();
    let positions = [0, 131070, 262143, 400000];
    let mut src = vec![0x47; 400004];
    for &p in &positions {
        src[p..p + 4].copy_from_slice(b"ABCD");
    }
    for replacement in ["ABCD!", "B", "", "0000"] {
        let mut want = src.clone();
        for &p in positions.iter().rev() {
            want.splice(p..p + 4, replacement.bytes());
        }
        for dest in [&["-i"][..], &["-o", "out"][..], &["-o", "-"][..]] {
            fs::write(d.join("source"), &src).unwrap();
            #[cfg(unix)]
            let original = fsid::id(&File::open(d.join("source")).unwrap()).unwrap();
            let args = [
                &[
                    "patch",
                    "source",
                    "-F",
                    "--find",
                    "ABCD",
                    "--replace",
                    replacement,
                    "--all",
                    "--resize",
                ][..],
                dest,
            ]
            .concat();
            let result = carve(d, &args, b"", 0);
            if dest == ["-i"] {
                assert_eq!(fs::read(d.join("source")).unwrap(), want);
                #[cfg(unix)]
                assert_ne!(
                    fsid::id(&File::open(d.join("source")).unwrap()).unwrap(),
                    original
                );
            } else {
                assert_eq!(fs::read(d.join("source")).unwrap(), src);
                if dest == ["-o", "out"] {
                    assert_eq!(fs::read(d.join("out")).unwrap(), want);
                    fs::remove_file(d.join("out")).unwrap();
                } else {
                    assert_eq!(result.stdout, want);
                }
            }
        }
    }
}

#[test]
fn failed_final_count_overlaps_emissions_and_noop_preserve_destinations() {
    let dir = tempdir().unwrap();
    let d = dir.path();
    let mut input = vec![0xab; 150_000];
    input[..3].copy_from_slice(b"AAA");
    input[149999] = b'X';
    fs::write(d.join("source"), &input).unwrap();
    fs::hard_link(d.join("source"), d.join("alias")).unwrap();
    let stamp = fsid::stamp_path(&d.join("source")).unwrap();
    for options in [
        vec!["--find", "41", "--replace", "42", "--expect", "2"],
        vec!["--find", "4141", "--replace", "4242", "--all"],
        vec!["--find", "efef", "--replace", "abcd"],
        vec![
            "--find",
            "v=[41 58]",
            "--emit",
            "{ case when { v.bytes == <41> } => <42> case else => <42 42> }",
            "--all",
        ],
    ] {
        for dest in [&["-i"][..], &["-o", "out"][..], &["-o", "-"][..]] {
            let args = [&["patch", "source"][..], &options, dest].concat();
            let result = carve(d, &args, b"", 2);
            assert!(result.stdout.is_empty());
            assert!(!d.join("out").exists());
            assert_eq!(fsid::stamp_path(&d.join("source")).unwrap(), stamp);
            assert_eq!(fs::read(d.join("source")).unwrap(), input);
            assert_eq!(fs::read_dir(d).unwrap().count(), 2);
        }
    }
    carve(
        d,
        &[
            "patch",
            "source",
            "--find",
            "41",
            "--replace",
            "41",
            "--all",
            "-i",
        ],
        b"",
        0,
    );
    carve(
        d,
        &[
            "patch",
            "source",
            "--find",
            "ff",
            "--replace",
            "42",
            "--expect",
            "0",
            "-i",
        ],
        b"",
        0,
    );
    carve(
        d,
        &[
            "patch",
            "source",
            "--find",
            "58",
            "--replace",
            "59",
            "-o",
            "alias",
        ],
        b"",
        2,
    );
    assert_eq!(fsid::stamp_path(&d.join("source")).unwrap(), stamp);
    fs::write(d.join("source"), b"AB").unwrap();
    let stamp = fsid::stamp_path(&d.join("source")).unwrap();
    carve(
        d,
        &[
            "patch",
            "source",
            "--find",
            "v=u8",
            "--emit",
            "{ case when { v.value == 65 } => <41 42> case else => <> }",
            "--all",
            "--resize",
            "-i",
        ],
        b"",
        0,
    );
    assert_eq!(fsid::stamp_path(&d.join("source")).unwrap(), stamp);
}

#[cfg(unix)]
#[test]
fn identical_output_needs_no_writable_staging_directory() {
    use std::os::unix::fs::PermissionsExt;
    let t = tempdir().unwrap();
    let dir = t.path();
    fs::write(dir.join("source"), b"AB").unwrap();
    let original = fsid::stamp_path(&dir.join("source")).unwrap();
    let permissions = fs::metadata(dir).unwrap().permissions();
    fs::set_permissions(dir, fs::Permissions::from_mode(0o555)).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_carve"))
        .current_dir(dir)
        .args([
            "patch",
            "source",
            "--find",
            "v=u8",
            "--emit",
            "{ case when { v.value == 65 } => <41 42> case else => <> }",
            "--all",
            "--resize",
            "-i",
        ])
        .output()
        .unwrap();
    fs::set_permissions(dir, permissions).unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(fsid::stamp_path(&dir.join("source")).unwrap(), original);
}

#[cfg(unix)]
#[test]
fn a_concurrent_source_change_discards_the_staged_pattern_patch() {
    use std::{
        thread,
        time::{Duration, Instant},
    };
    let t = tempdir().unwrap();
    let dir = t.path();
    let size = 32 << 20;
    let src = dir.join("source");
    let data = vec![0x41; 128 * 1024];
    let mut file = File::create(&src).unwrap();
    for _ in 0..size / data.len() {
        file.write_all(&data).unwrap();
    }
    let original = fsid::id(&file).unwrap();
    for dest in [&["-i"][..], &["-o", "out"][..]] {
        write_all_at(&file, size as u64 - 1, b"A").unwrap();
        let mut child = Command::new(env!("CARGO_BIN_EXE_carve"))
            .current_dir(dir)
            .args([
                "patch",
                "source",
                "--find",
                "41",
                "--replace",
                "42",
                "--all",
            ])
            .args(dest)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(30);
        while !fs::read_dir(dir).unwrap().any(|e| {
            e.unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with(".carve-")
        }) {
            assert!(
                child.try_wait().unwrap().is_none(),
                "child ended before staging"
            );
            assert!(Instant::now() < deadline, "timed out waiting for stage");
            thread::sleep(Duration::from_millis(1));
        }
        write_all_at(&file, size as u64 - 1, b"X").unwrap();
        let result = child.wait_with_output().unwrap();
        assert_eq!(result.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&result.stderr).contains("changed since"));
        assert!(result.stdout.is_empty());
        let current = File::open(&src).unwrap();
        assert_eq!(fsid::id(&current).unwrap(), original);
        let mut byte = [0];
        read_exact_at(&current, 0, &mut byte).unwrap();
        assert_eq!(byte, *b"A");
        read_exact_at(&current, size as u64 - 1, &mut byte).unwrap();
        assert_eq!(byte, *b"X");
        assert_eq!(fs::read_dir(dir).unwrap().count(), 1);
    }
}

#[test]
fn pipes_wait_for_late_failure_and_redirected_files_keep_their_origin() {
    let dir = tempdir().unwrap();
    let d = dir.path();
    for dest in ["-", "named"] {
        let (r, mut w) = std::io::pipe().unwrap();
        let mut child = Command::new(env!("CARGO_BIN_EXE_carve"))
            .current_dir(d)
            .args([
                "patch",
                "-",
                "-F",
                "--find",
                "MARK",
                "--replace",
                "new",
                "--resize",
                "-o",
                dest,
            ])
            .stdin(Stdio::from(r))
            .stdout(File::create(d.join("stdout")).unwrap())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        w.write_all(b"MARK").unwrap();
        w.write_all(&vec![0; 262144]).unwrap();
        assert!(child.try_wait().unwrap().is_none());
        assert!(!d.join("named").exists());
        assert_eq!(fs::metadata(d.join("stdout")).unwrap().len(), 0);
        w.write_all(b"MARK").unwrap();
        drop(w);
        let result = child.wait_with_output().unwrap();
        assert_eq!(result.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&result.stderr).contains("candidate count 2"));
        assert!(!d.join("named").exists());
        assert_eq!(fs::metadata(d.join("stdout")).unwrap().len(), 0);
    }
    let base = 7;
    let raw = b"prefix!HEADaaa";
    fs::write(d.join("in"), raw).unwrap();
    let mut f = File::open(d.join("in")).unwrap();
    f.seek(SeekFrom::Start(base)).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_carve"))
        .args([
            "patch",
            "-",
            "--find",
            "@0 h=<48 45 41 44>",
            "--emit",
            "{h.pos}:u8 h",
            "--resize",
            "-o",
            "-",
        ])
        .stdin(f.try_clone().unwrap())
        .output()
        .unwrap();
    assert!(out.status.success(), "{:?}", out.stderr);
    assert_eq!(out.stdout, b"\0HEADaaa");
    assert_eq!(f.stream_position().unwrap(), raw.len() as u64);
}

#[test]
fn large_captures_cross_windows_and_file_backed_alternatives_keep_priority() {
    let t = tempdir().unwrap();
    let d = t.path();
    let input = vec![0x31; 360_000];
    fs::write(d.join("src"), &input).unwrap();
    let out = carve(
        d,
        &[
            "patch",
            "src",
            "--find",
            "@0 a=??#180000 b=??#180000 @$ where { a.bytes == b.bytes }",
            "--emit",
            "{b.pos}:u32le b a",
            "--resize",
            "-o",
            "-",
        ],
        b"",
        0,
    )
    .stdout;
    assert_eq!(&out[..4], &180000u32.to_le_bytes());
    assert_eq!(&out[4..], &input);
    let data = vec![b'A'; 330];
    let result = carve(
        d,
        &[
            "patch",
            "-",
            "--find",
            "@0 a=(<41>)#1..329 b=<41> @$",
            "--emit",
            "{a.count}:u16le b",
            "--resize",
            "-o",
            "-",
        ],
        &data,
        0,
    );
    assert_eq!(result.stdout, [0x49, 1, 0x41]);
    let result = carve(
        d,
        &[
            "patch",
            "-",
            "--offset",
            "10",
            "--length",
            "319",
            "--find",
            "@0 data=??#319 @$",
            "--emit",
            "{data.end}:u16le",
            "--resize",
            "-o",
            "-",
        ],
        &data,
        0,
    );
    let mut want = data[..10].to_vec();
    want.extend(319u16.to_le_bytes());
    want.push(b'A');
    assert_eq!(result.stdout, want);
}

#[test]
fn sparse_matches_straddling_holes_and_zero_runs_have_exact_counts() {
    let t = tempdir().unwrap();
    let d = t.path();
    const SIZE: u64 = (1 << 32) + 33;
    let f = File::create(d.join("source")).unwrap();
    f.set_len(SIZE).unwrap();
    write_all_at(&f, 1 << 32, &[0xcd]).unwrap();
    drop(f);
    // Search only the tail on platforms without extent queries.
    let at = (1u64 << 32) - 2;
    let s = at.to_string();
    let o = carve(
        d,
        &[
            "patch",
            "source",
            "--offset",
            &s,
            "--find",
            "00cd",
            "--replace",
            "aa",
            "--resize",
            "-o",
            "new",
        ],
        b"",
        0,
    );
    assert!(o.stdout.is_empty());
    let f = File::open(d.join("new")).unwrap();
    assert_eq!(f.metadata().unwrap().len(), SIZE - 1);
    let mut buf = [0; 3];
    read_exact_at(&f, at, &mut buf).unwrap();
    assert_eq!(buf, [0, 0xaa, 0]);
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    {
        // Deleting more than four billion matches writes just the one surviving byte.
        carve(
            d,
            &[
                "patch",
                "source",
                "--find",
                "00",
                "--replace",
                "",
                "--resize",
                "--expect",
                &(SIZE - 1).to_string(),
                "-o",
                "small",
            ],
            b"",
            0,
        );
        assert_eq!(fs::read(d.join("small")).unwrap(), [0xcd]);
    }
}

#[cfg(target_os = "macos")]
#[test]
fn peak_rss_does_not_follow_file_size_match_count_or_capture_length() {
    let t = tempdir().unwrap();
    let d = t.path();
    for dest in [&["-i"][..], &["-o", "out"][..]] {
        for captured in [false, true] {
            let run = |size: u64| {
                let p = d.join("source");
                let f = File::create(&p).unwrap();
                f.set_len(size).unwrap();
                drop(f);
                let width = (size - 1).to_string();
                let find = format!("@0 <00> payload=??#{width} @$");
                let options = if captured {
                    vec!["--find", &find, "--emit", "payload <aa>", "--resize"]
                } else {
                    vec!["--find", "00", "--replace", "", "--resize", "--all"]
                };
                let args = [&["patch", "source"][..], &options, dest].concat();
                let o = Command::new("/usr/bin/time")
                    .current_dir(d)
                    .args(["-l", env!("CARGO_BIN_EXE_carve")])
                    .args(args)
                    .output()
                    .unwrap();
                assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
                let report = String::from_utf8(o.stderr).unwrap();
                let n = report
                    .lines()
                    .find(|s| s.contains("maximum resident set size"))
                    .unwrap()
                    .split_whitespace()
                    .next()
                    .unwrap()
                    .parse::<u64>()
                    .unwrap();
                let output = d.join(if dest == ["-i"] { "source" } else { "out" });
                let f = File::open(&output).unwrap();
                assert_eq!(f.metadata().unwrap().len(), if captured { size } else { 0 });
                if captured {
                    let mut b = [0];
                    read_exact_at(&f, size - 1, &mut b).unwrap();
                    assert_eq!(b, [0xaa]);
                }
                drop(f);
                fs::remove_file(output).unwrap();
                n
            };
            let small = run(4 << 20);
            let large = run(96 << 20);
            assert!(
                large < small + (32 << 20),
                "{dest:?} captured={captured} {small} -> {large}"
            );
        }
    }
}

#[test]
fn byte_argument_slices_keep_file_coordinates() {
    let d = tempdir().unwrap();
    let data = b"Axyzxyz";
    let o = carve(
        d.path(),
        &[
            "patch",
            "-",
            "-D",
            "pattern same(wanted: Bytes) = s=??#3 where { s.bytes == wanted }",
            "--find",
            "@0 <41> a=??#3 same(wanted: a.bytes) @$",
            "--emit",
            "a",
            "--resize",
            "-o",
            "-",
        ],
        data,
        0,
    );
    assert_eq!(o.stdout, b"xyz");
    let target = serde_json::json!({
        "schema": {"root": "Record", "structural": [
            {"name": "Record", "members": [{"Locator": {"name": "lookup",
                "arguments": [{"name": "key", "kind": "Bytes"}], "result": {"Structural": "Hit"}}}]},
            {"name": "Hit", "members": [{"Property": {"name": "answer", "result": "Int"}}]}
        ]},
        "facts": {"root": "one", "nodes": [
            {"id": "one", "kind": "Record", "locators": [{"member": "lookup",
                "arguments": [{"Bytes": [121, 122]}], "result": {"Value": {"Structural": "two"}}}]},
            {"id": "two", "kind": "Hit", "properties": [{"member": "answer", "result": {"Value": {"Int": 7}}}]}
        ]}
    }).to_string();
    let o = carve(
        d.path(),
        &[
            "patch",
            "-",
            "--target",
            &target,
            "--find",
            "@0 a=??#3 @$",
            "--emit",
            "{.lookup(key: a.bytes[1..<3]).answer}:u8",
            "--resize",
            "-o",
            "-",
        ],
        b"xyz",
        0,
    );
    assert_eq!(o.stdout, [7]);
}
