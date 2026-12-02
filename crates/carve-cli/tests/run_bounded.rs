use super::cli::{carve, rows};
use carve_cli::platform::fsid;
#[cfg(unix)]
use carve_cli::platform::io::{read_exact_at, write_all_at};
use serde_json::json;
use std::{
    fs::{self, File},
    io::{Seek, SeekFrom, Write},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};
use tempfile::tempdir;

#[test]
fn a_late_error_discards_files_binary_stdout_and_both_preview_formats() {
    let temp = tempdir().unwrap();
    let dir = temp.path();
    fs::write(dir.join("source"), b"AA!").unwrap();
    fs::hard_link(dir.join("source"), dir.join("alias")).unwrap();
    let stamp = fsid::stamp_path(&dir.join("source")).unwrap();
    for (options, bad_rule) in [
        ("expect=1", "<42> => <43>"),
        ("expect=1..", "<42 42> => <43 43>"),
        ("preserve", "<42> => <>"),
    ] {
        let last = format!("--- {options}\n{bad_rule}");
        for dest in [
            &["-i"][..],
            &["-o", "new"][..],
            &["-o", "-"][..],
            &[],
            &["--json"],
            &["--dry-run"],
        ] {
            let args = [
                &[
                    "run",
                    "source",
                    "--all",
                    "--resize",
                    "-e",
                    "<41> => <42 42>",
                    "-e",
                    &last,
                ][..],
                dest,
            ]
            .concat();
            let err = carve(dir, &args, b"", 2);
            assert!(String::from_utf8_lossy(&err.stderr).contains("step 2"));
            assert!(err.stdout.is_empty());
            assert_eq!(fsid::stamp_path(&dir.join("source")).unwrap(), stamp);
            assert_eq!(fs::read(dir.join("alias")).unwrap(), b"AA!");
            assert_eq!(fs::read_dir(dir).unwrap().count(), 2);
        }
    }
    let pair = ["-e", "<41> => <42 43>", "-e", "<42 43> => <41>"];
    carve(
        dir,
        &[&["run", "source", "--all", "--resize", "-i"][..], &pair].concat(),
        b"",
        0,
    );
    assert_eq!(fsid::stamp_path(&dir.join("source")).unwrap(), stamp);
    carve(
        dir,
        &[
            &["run", "source", "--all", "--resize", "-o", "alias"][..],
            &pair,
        ]
        .concat(),
        b"",
        2,
    );
    assert_eq!(fsid::stamp_path(&dir.join("alias")).unwrap(), stamp);
    fs::write(dir.join("last.carve"), "--- expect=1\n<42> => <43>").unwrap();
    let error = carve(
        dir,
        &[
            "run",
            "source",
            "--all",
            "-e",
            "<41> => <42>",
            "-f",
            "last.carve",
            "--json",
        ],
        b"",
        2,
    );
    let message = String::from_utf8_lossy(&error.stderr);
    assert!(
        message.contains("step 2 (source line 2)") && message.contains("last.carve"),
        "{message}"
    );
    assert!(error.stdout.is_empty());
}

#[test]
fn previews_preserve_stage_local_offsets_changed_arms_and_checked_replay() {
    let temp = tempdir().unwrap();
    let dir = temp.path();
    let script = "--- expect=4 resize\nv=u8 => { case when { v.value == 66 } => <42 43> case else => v }\n--- expect=4 preserve\n<0b0100_????> => <41>\n";
    fs::write(dir.join("plan.carve"), script).unwrap();
    fs::write(dir.join("source"), b"ABA!").unwrap();
    let args = ["run", "plan.carve", "source", "--json"];
    let output = carve(dir, &args, b"", 0);
    let plan: Vec<serde_json::Value> = serde_json::Deserializer::from_slice(&output.stdout)
        .into_iter()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(plan.len(), 2);
    assert_eq!(
        plan[0]["edits"],
        json!([{"offset":1,"before":"42","after":"4243","arm":0}])
    );
    assert_eq!(
        plan[1]["edits"],
        json!([{"offset":1,"before":"42","after":"41"},{"offset":2,"before":"43","after":"41"}])
    );
    assert_eq!(plan[0]["output_size"], 5);
    assert_eq!(plan[1]["input_size"], 5);
    let grouped = rows(carve(
        dir,
        &[
            "run",
            "--all",
            "-e",
            "v=u8 => { case when { true } => <41> case else => v }",
            "--json",
        ],
        b"ABA!",
        0,
    ));
    assert_eq!(
        grouped[0]["edits"],
        json!([{"offset":1,"before":"42","after":"41","arm":0},{"offset":3,"before":"21","after":"41","arm":0}])
    );
    assert_eq!(
        (plan[0]["matches"].as_u64(), plan[1]["matches"].as_u64()),
        (Some(4), Some(4))
    );
    let human = carve(
        dir,
        &["run", "-f", "-", "source", "--dry-run"],
        script.as_bytes(),
        0,
    );
    assert_eq!(human.stdout, b"<stdin>: 4 matches, 1 edit\n0x00000001: 42 -> 4243\n<stdin>: 4 matches, 2 edits\n0x00000001: 42 -> 41\n0x00000002: 43 -> 41\n");
    fs::write(dir.join("changed"), b"AAAA!").unwrap();
    assert_eq!(
        carve(
            dir,
            &["apply", "source", "--checked", "-o", "-"],
            &output.stdout,
            0
        )
        .stdout,
        b"AAAA!"
    );
    assert_eq!(
        carve(
            dir,
            &["apply", "changed", "--reverse", "--checked", "-o", "-"],
            &output.stdout,
            0
        )
        .stdout,
        b"ABA!"
    );
}

#[test]
fn spilled_stages_keep_source_order_range_overrides_and_validate_before_binary_stdin() {
    let temp = tempdir().unwrap();
    let dir = temp.path();
    let mut script = b"#!/usr/bin/env -S carve run\r".to_vec();
    for n in 1..=12 {
        write!(
            script,
            "--- expect=1 preserve\r\n@0 <{n:02X}> => <{:02X}>\r",
            n + 1
        )
        .unwrap();
    }
    fs::write(dir.join("steps"), &script).unwrap();
    let args = [
        "run",
        "--offset",
        "2",
        "--length",
        "2",
        "--resize",
        "-e",
        "@0 <00> => <01 77>",
        "-f",
        "steps",
        "-e",
        "@0 <0d 77> => <ff>",
        "-o",
        "-",
    ];
    assert_eq!(carve(dir, &args, b"XX\0YY", 0).stdout, b"XX\xffYY");
    fs::write(
        dir.join("bad"),
        [script.as_slice(), b"---\r<gg> => <00>"].concat(),
    )
    .unwrap();
    let (r, _held_open) = std::io::pipe().unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_carve"))
        .current_dir(dir)
        .args(["run", "-f", "bad", "-", "-o", "-"])
        .stdin(r)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(15);
    while child.try_wait().unwrap().is_none() {
        if Instant::now() >= deadline {
            child.kill().unwrap();
            panic!("waited for binary stdin before reporting the bad script");
        }
        thread::sleep(Duration::from_millis(5));
    }
    let result = child.wait_with_output().unwrap();
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains("line 27"));
}

#[test]
fn redirected_stdin_stages_count_from_the_descriptor_origin() {
    let temp = tempdir().unwrap();
    let dir = temp.path();
    fs::write(dir.join("source"), b"prefix!HEADtail").unwrap();
    let mut shared = File::open(dir.join("source")).unwrap();
    shared.seek(SeekFrom::Start(7)).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_carve"))
        .args([
            "run",
            "--resize",
            "-e",
            "@0 h=<48 45 41 44> => {h.pos}:u8 h",
            "-e",
            "@0 <00> h=<48 45 41 44> => {h.pos}:u8",
            "-o",
            "-",
        ])
        .stdin(shared.try_clone().unwrap())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.stdout, b"\x01tail");
    assert_eq!(shared.stream_position().unwrap(), 15);
}

#[cfg(unix)]
#[test]
fn concurrent_change_to_original_after_private_stage_prevents_publication() {
    let temp = tempdir().unwrap();
    let dir = temp.path();
    let size = 32 << 20;
    let src = dir.join("source");
    let mut file = File::create(&src).unwrap();
    let block = vec![b'A'; 128 << 10];
    for _ in 0..size / block.len() {
        file.write_all(&block).unwrap();
    }
    let original = fsid::id(&file).unwrap();
    for dest in [&["-i"][..], &["-o", "new"][..]] {
        write_all_at(&file, size as u64 - 1, b"A").unwrap();
        let mut child = Command::new(env!("CARGO_BIN_EXE_carve"))
            .current_dir(dir)
            .args([
                "run",
                "source",
                "--all",
                "-e",
                "<41> => <42>",
                "-e",
                "<42> => <43>",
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
                "child stopped before final stage"
            );
            assert!(
                Instant::now() < deadline,
                "timed out waiting for final stage"
            );
            thread::sleep(Duration::from_millis(1));
        }
        write_all_at(&file, size as u64 - 1, b"X").unwrap();
        let result = child.wait_with_output().unwrap();
        assert_eq!(result.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&result.stderr).contains("changed since"));
        assert!(result.stdout.is_empty());
        let current = File::open(&src).unwrap();
        assert_eq!(fsid::id(&current).unwrap(), original);
        let mut b = [0];
        read_exact_at(&current, 0, &mut b).unwrap();
        assert_eq!(&b, b"A");
        read_exact_at(&current, size as u64 - 1, &mut b).unwrap();
        assert_eq!(&b, b"X");
        assert_eq!(fs::read_dir(dir).unwrap().count(), 1);
    }
}

#[cfg(target_os = "macos")]
fn peak_rss(dir: &std::path::Path, args: &[&str], stdout: Stdio) -> u64 {
    let out = Command::new("/usr/bin/time")
        .current_dir(dir)
        .args(["-l", env!("CARGO_BIN_EXE_carve")])
        .args(args)
        .stdout(stdout)
        .stderr(Stdio::piped())
        .spawn()
        .unwrap()
        .wait_with_output()
        .unwrap();
    let report = String::from_utf8(out.stderr).unwrap();
    assert!(out.status.success(), "{report}");
    report
        .lines()
        .find(|s| s.contains("maximum resident set size"))
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap()
        .parse()
        .unwrap()
}

#[cfg(target_os = "macos")]
#[test]
fn peak_rss_stays_bounded_with_long_captures_and_billions_of_preview_matches() {
    let temp = tempdir().unwrap();
    let dir = temp.path();
    for inline in [false, true] {
        let mut peaks = Vec::new();
        for size in [4_u64 << 20, 8_u64 << 30] {
            let src = File::create(dir.join("source")).unwrap();
            src.set_len(size).unwrap();
            drop(src);
            let steps = format!(
                "--- expect={size}\n<00> => <00>\n--- expect=1\n@0 blob=??#{size} @$ => blob\n"
            );
            fs::write(dir.join("steps"), &steps).unwrap();
            let mut args = vec!["run"];
            if inline {
                args.extend(["-e", &steps]);
            } else {
                args.push("steps");
            }
            args.extend(["source", "--json"]);
            let json = dir.join("preview");
            peaks.push(peak_rss(dir, &args, File::create(&json).unwrap().into()));
            let records = fs::read_to_string(json)
                .unwrap()
                .lines()
                .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
                .collect::<Vec<_>>();
            assert_eq!(records.len(), 2);
            assert_eq!(records[0]["matches"], size);
            assert_eq!(records[1]["matches"], 1);
            assert!(
                records
                    .iter()
                    .all(|r| r["edits"] == json!([]) && r["output_size"] == size)
            );
        }
        assert!(
            peaks[1] < peaks[0] + (32 << 20),
            "inline={inline}: {peaks:?}"
        );
    }
}

#[cfg(target_os = "macos")]
#[test]
fn peak_rss_stays_bounded_for_changed_captures_in_files_and_preview_transcripts() {
    let temp = tempdir().unwrap();
    let dir = temp.path();
    for dest in [&["-i"][..], &["-o", "out"], &["--dry-run"], &["--json"]] {
        let mut peaks = Vec::new();
        for size in [1_u64 << 20, 20_u64 << 20] {
            File::create(dir.join("source"))
                .unwrap()
                .set_len(size)
                .unwrap();
            let script = format!("@0 data=??#{size} @$ => data <41>\n---\n<41> => <42>");
            fs::write(dir.join("steps"), &script).unwrap();
            let input = if dest == ["-i"] || dest == ["--dry-run"] {
                vec!["steps"]
            } else {
                vec!["-e", script.as_str()]
            };
            let args = [&["run", "--resize"][..], &input, &["source"], dest].concat();
            peaks.push(peak_rss(dir, &args, Stdio::null()));
            if dest == ["-i"] || dest == ["-o", "out"] {
                let path = dir.join(if dest == ["-i"] { "source" } else { "out" });
                let file = File::open(&path).unwrap();
                assert_eq!(file.metadata().unwrap().len(), size + 1);
                let mut b = [0; 2];
                read_exact_at(&file, size - 1, &mut b).unwrap();
                assert_eq!(&b, b"\0B");
                drop(file);
                fs::remove_file(path).unwrap();
            }
        }
        assert!(peaks[1] < peaks[0] + (24 << 20), "{dest:?}: {peaks:?}");
    }
}

#[cfg(target_os = "macos")]
#[test]
fn peak_rss_for_file_rules_does_not_grow_with_the_total_script_size() {
    let temp = tempdir().unwrap();
    let dir = temp.path();
    fs::write(dir.join("input"), b"A").unwrap();
    let comment = "x".repeat(128 << 10);
    let run = |count: usize| {
        let mut rules = std::io::BufWriter::new(File::create(dir.join("script")).unwrap());
        for _ in 0..count {
            writeln!(rules, "--- expect=1\n//{comment}\n<41> => <41>").unwrap();
        }
        rules.flush().unwrap();
        let out = dir.join("result");
        let rss = peak_rss(
            dir,
            &["run", "script", "input", "-o", "-"],
            File::create(&out).unwrap().into(),
        );
        assert_eq!(fs::read(out).unwrap(), b"A");
        rss
    };
    let small = run(4);
    let large = run(256);
    assert!(
        large < small + (24 << 20),
        "4 stages {small}, 256 stages {large}"
    );
}
