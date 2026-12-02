use serde_json::{Value, json};
use std::{
    fs,
    io::Write,
    path::Path,
    process::{Command, Output, Stdio},
};
use tempfile::tempdir;

pub(super) fn carve(dir: &Path, args: &[&str], input: &[u8], status: i32) -> Output {
    let executable = std::env::var_os("CARVE_TEST_EXECUTABLE")
        .unwrap_or_else(|| env!("CARGO_BIN_EXE_carve").into());
    let mut child = Command::new(executable)
        .current_dir(dir)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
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

pub(super) fn rows(out: Output) -> Vec<Value> {
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

#[test]
fn literal_search_streams_cross_block_overlaps_and_context() {
    let dir = tempdir().unwrap();
    let mut bytes = vec![0; 65534];
    bytes.extend_from_slice(b"ABABA\xff");
    let result = rows(carve(
        dir.path(),
        &["-Fi", "aba", "--json", "-C", "2", "-"],
        &bytes,
        0,
    ));
    assert_eq!(
        result
            .iter()
            .map(|r| r["offset"].clone())
            .collect::<Vec<_>>(),
        [json!(65534), json!(65536)]
    );
    assert_eq!(result[0]["before"], "0000");
    assert_eq!(result[0]["after"], "4241");
    assert_eq!(result[1]["after"], "ff");
    let out = carve(
        dir.path(),
        &["414241", "-s", "0xfffe", "--length", "4", "-c", "-"],
        &bytes,
        0,
    );
    assert_eq!(out.stdout, b"-:1\n");
}

#[test]
fn directories_ignore_files_globs_nul_and_statuses() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::create_dir(root.join("assets")).unwrap();
    for file in [
        "assets/b.bin",
        "assets/a.bin",
        "assets/skip.bin",
        "assets/.hidden.bin",
        "assets/text.txt",
    ] {
        fs::write(root.join(file), [0xfa, 0]).unwrap();
    }
    fs::write(root.join("assets/.ignore"), "skip.bin\n").unwrap();
    let out = carve(root, &["fa00", "assets", "-l0"], b"", 0);
    let paths = out
        .stdout
        .split(|b| *b == 0)
        .filter(|s| !s.is_empty())
        .map(|s| {
            Path::new(std::str::from_utf8(s).unwrap())
                .file_name()
                .unwrap()
                .to_owned()
        })
        .collect::<Vec<_>>();
    assert_eq!(paths, ["a.bin", "b.bin", "text.txt"]);
    let out = carve(root, &["fa00", "assets", "-g", "*.bin", "-l0"], b"", 0);
    assert_eq!(out.stdout.iter().filter(|b| **b == 0).count(), 4);
    let out = carve(root, &["-q", "ff", "assets"], b"", 1);
    assert!(out.stdout.is_empty());
    carve(root, &["fa", "missing.bin", "assets/a.bin"], b"", 2);
    let out = carve(
        root,
        &[
            "fa",
            "assets",
            "--hidden",
            "--no-ignore",
            "-l",
            "-g",
            "*.bin",
        ],
        b"",
        0,
    );
    assert_eq!(out.stdout.iter().filter(|b| **b == b'\n').count(), 4);
}

#[test]
fn structural_search_restores_absolute_offsets_and_pages_matches() {
    let dir = tempdir().unwrap();
    let hits = rows(carve(
        dir.path(),
        &[
            "-e",
            "id=u16le where { id.value == wanted }",
            "--bind",
            "wanted:Int=0x1234",
            "--json",
            "-s",
            "2",
            "-",
        ],
        &[0x34, 0x12, 0, 0x34, 0x12],
        0,
    ));
    assert_eq!(hits[0]["offset"], 3);
    assert_eq!(hits[0]["captures"]["id"]["offset"], 3);
    assert_eq!(hits[0]["captures"]["id"]["value"], "4660");
    assert_eq!(
        carve(dir.path(), &["x=u8", "-c", "-"], &[1; 700], 0).stdout,
        b"-:700\n"
    );
    let h = rows(carve(
        dir.path(),
        &["a? ?? ?F", "--json", "-"],
        &[0, 0xab, 0, 0xff],
        0,
    ));
    assert_eq!(h[0]["offset"], 1);
    let h = rows(carve(
        dir.path(),
        &["-E", r"(?P<tag>\xff).", "--json", "-"],
        &[0xa, 0xff, 0],
        0,
    ));
    assert_eq!(h[0]["captures"]["tag"]["hex"], "ff");
}

#[test]
fn hexdumps_round_trip_and_failures_leave_destinations_alone() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    let bytes: Vec<u8> = (0..=255).chain(*b"  dead beef  ").collect();
    for flags in [
        vec![],
        vec!["-p"],
        vec!["-c", "7", "-g", "3"],
        vec!["-g", "0"],
    ] {
        let mut args = vec!["dump"];
        args.extend(&flags);
        let dump = carve(root, &args, &bytes, 0);
        let mut reverse = vec!["dump", "-r"];
        if flags.contains(&"-p") {
            reverse.push("-p");
        }
        assert_eq!(carve(root, &reverse, &dump.stdout, 0).stdout, bytes);
    }
    let dump = carve(
        root,
        &["dump", "-s", "0x2", "-l", "2"],
        &[0, 1, 0x41, 0x42, 0xff],
        0,
    );
    assert!(dump.stdout.starts_with(b"00000002: 4142"));
    assert_eq!(
        carve(root, &["undump"], &dump.stdout, 0).stdout,
        [0, 0, 0x41, 0x42]
    );
    for malformed in [&b"00000000: aabb\n00000001: ff\n"[..], b"00000000: 123\n"] {
        carve(root, &["undump", "-o", "bad"], malformed, 2);
        assert!(!root.join("bad").exists());
    }
    carve(root, &["undump", "-p", "-o", "copy"], b"aB\n01", 0);
    carve(root, &["undump", "-p", "-o", "copy"], b"ff", 2);
    assert_eq!(fs::read(root.join("copy")).unwrap(), [0xab, 1]);
}

#[test]
fn checked_patch_preview_copy_in_place_and_range_failures() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::write(root.join("record"), b"v1-v1").unwrap();
    let edit = ["patch", "record", "--find", "v1", "--replace", "v2", "-F"];
    let run = |opts: &[&str], status| carve(root, &[&edit[..], opts].concat(), b"", status);
    run(&[], 2);
    let preview = run(&["--all"], 0);
    assert!(
        String::from_utf8(preview.stdout)
            .unwrap()
            .contains("2 edits")
    );
    run(&["--all", "-o", "copy"], 0);
    assert_eq!(fs::read(root.join("copy")).unwrap(), b"v2-v2");
    assert_eq!(fs::read(root.join("record")).unwrap(), b"v1-v1");
    run(&["-s", "3", "-i"], 0);
    assert_eq!(fs::read(root.join("record")).unwrap(), b"v1-v2");
    let at = [
        "patch",
        "record",
        "--at",
        "0",
        "--expect-bytes",
        "7632",
        "--replace",
        "7633",
        "-i",
    ];
    carve(root, &at, b"", 2);
    carve(
        root,
        &["patch", "record", "--at", "6", "--replace", "11", "-i"],
        b"",
        2,
    );
    assert_eq!(fs::read(root.join("record")).unwrap(), b"v1-v2");
    let output = carve(
        root,
        &[
            "patch",
            "record",
            "--at",
            "5",
            "--remove",
            "0",
            "--resize",
            "--replace",
            "ff",
            "-o",
            "-",
        ],
        b"",
        0,
    );
    assert_eq!(output.stdout, b"v1-v2\xff");
}

#[test]
fn inline_rule_sequence_mixes_files_guards_and_definitions_in_order() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::write(
        root.join("middle.carve"),
        "#!/usr/bin/env -S carve run\r\n<02> => <03>\r\n",
    )
    .unwrap();
    let args = [
        "run",
        "-D",
        "pattern marker = <01>",
        "--bind",
        "amount:Int=1",
        "-e",
        "marker => {amount + 1}:u8",
        "-f",
        "middle.carve",
        "-e",
        "v=u8 => { case when { v.value == 3 } => <04> case else => <00> }",
        "-o",
        "-",
    ];
    assert_eq!(carve(root, &args, &[1], 0).stdout, [4]);
    carve(root, &["run", "middle.carve", "-", "-o", "-"], &[2], 0);
    carve(root, &["check", "-e", "<01> => <02>"], b"", 0);
    carve(
        root,
        &["check", "--kind", "library", "-e", "pattern tag = <FF>"],
        b"",
        0,
    );
    carve(root, &["check", "-e", "<01> => ???"], b"", 2);
    fs::write(root.join("input"), [1]).unwrap();
    carve(
        root,
        &[
            "run",
            "-e",
            "<01> => <02>",
            "-e",
            "<FF> => <BB>",
            "input",
            "-i",
        ],
        b"",
        2,
    );
    assert_eq!(fs::read(root.join("input")).unwrap(), [1]);
    assert_eq!(
        carve(root, &["run", "-", "input", "-o", "-"], b"<01> => <03>", 0).stdout,
        [3]
    );
}

#[test]
fn expressions_patterns_library_imports_deletion_and_overlap() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::write(root.join("tags.carve"), "pattern tag = <01 02>\n").unwrap();
    fs::write(
        root.join("lib.carve"),
        "import \"tags.carve\" as tags\npattern record_tag = tags.tag\n",
    )
    .unwrap();
    let args = [
        "patch",
        "-",
        "--library",
        "lib.carve",
        "--find",
        "record_tag v=u8",
        "--emit",
        "{v.value + 1}:u8",
        "--resize",
        "-o",
        "-",
    ];
    assert_eq!(carve(root, &args, &[1, 2, 4, 9], 0).stdout, [5, 9]);
    let args = ["run", "-e", "<01 01> => <02 02>", "--all", "-o", "-"];
    assert!(carve(root, &args, &[1, 1, 1], 2).stdout.is_empty());
    assert_eq!(
        carve(
            root,
            &["run", "-e", "<ff> => <>", "--resize", "--all", "-o", "-"],
            &[0, 255, 1, 255],
            0
        )
        .stdout,
        [0, 1]
    );
    let example = "tombstone=<DE AD> payload=??#2 <BE EF> => <>";
    assert_eq!(
        carve(
            root,
            &["run", "-e", example, "--resize", "-o", "-"],
            &[1, 0xde, 0xad, 0, 1, 0xbe, 0xef, 2],
            0
        )
        .stdout,
        [1, 2]
    );
}

#[test]
fn inline_target_facts_round_trip_checked_plans() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    let target=json!({"schema":{"root":"Record","structural":[{"name":"Record","members":[{"Property":{"name":"version","result":"Int"}}]}]},
        "facts":{"root":"one","nodes":[{"id":"one","kind":"Record","properties":[{"member":"version","result":{"Value":{"Int":7}}}]}]}}).to_string();
    let args = [
        "run",
        "--target",
        &target,
        "-e",
        "@0 u8 => {.version}:u8",
        "-o",
        "-",
    ];
    assert_eq!(carve(root, &args, &[0], 0).stdout, [7]);
    let preview_args = vec![
        "run",
        "--target",
        &target,
        "-e",
        "@0 u8 => {.version}:u8",
        "--json",
    ];
    let plan = carve(root, &preview_args, &[0], 0).stdout;
    fs::write(root.join("input"), [0]).unwrap();
    assert_eq!(
        carve(root, &["apply", "input", "--checked", "-o", "-"], &plan, 0).stdout,
        vec![7]
    );
}

#[cfg(unix)]
#[test]
fn in_place_preserves_execute_permissions_and_refuses_a_locked_file() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempdir().unwrap();
    let path = dir.path().join("input");
    fs::write(&path, [1]).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o751)).unwrap();
    let args = ["patch", "input", "--at", "0", "--replace", "02", "-i"];
    let holder = fs::File::open(&path).unwrap();
    holder.lock().unwrap();
    carve(dir.path(), &args, b"", 2);
    assert_eq!(fs::read(&path).unwrap(), [1]);
    drop(holder);
    carve(dir.path(), &args, b"", 0);
    assert_eq!(
        fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o751
    );
    assert_eq!(fs::read(&path).unwrap(), [2]);
}

#[test]
fn masked_stream_matches_native_carve_across_a_read_boundary() {
    let dir = tempdir().unwrap();
    let mut input = vec![0; 65535];
    input.extend_from_slice(&[0xa1, 0x42, 0x42, 0x7f, 0xaa, 0x42, 0x42, 0xff]);
    let query = |pattern| {
        rows(carve(
            dir.path(),
            &[pattern, "--json", "-C", "2", "-"],
            &input,
            0,
        ))
    };
    assert_eq!(query("a?4242?f"), query("<0b1010_???? 42 42 0b????_1111>"));
    let hits = rows(carve(
        dir.path(),
        &["??", "--json", "-m", "2", "-"],
        &input[..3],
        0,
    ));
    assert_eq!(hits.len(), 2);
}

#[test]
fn previews_and_formatting_compose_in_pipes() {
    let dir = tempdir().unwrap();
    let formatted = carve(
        dir.path(),
        &[
            "fmt",
            "-e",
            "v=u8=>{ case when {v.value==1} => <02> case else => v }",
        ],
        b"",
        0,
    )
    .stdout;
    carve(dir.path(), &["check", "-"], &formatted, 0);
    let formatted = std::str::from_utf8(&formatted).unwrap();
    let preview = rows(carve(
        dir.path(),
        &["run", "--json", "-e", formatted],
        &[1],
        0,
    ));
    assert_eq!(preview[0]["matches"], 1);
    assert_eq!(
        preview[0]["edits"][0],
        json!({"offset":0,"before":"01","after":"02","arm":0})
    );
}

#[test]
fn malformed_cli_values_exit_with_an_error() {
    let dir = tempdir().unwrap();
    for args in [
        vec!["d e", "-"],
        vec!["--text", "", "-"],
        vec![
            "run",
            "-e",
            "u8 => <00>",
            "-b",
            "n:Int=--170141183460469231731687303715884105728",
        ],
    ] {
        carve(dir.path(), &args, b"", 2);
    }
}

#[test]
fn inline_scripts_accept_the_same_shebang_and_line_endings_as_files() {
    let dir = tempdir().unwrap();
    let script = "#!/usr/bin/env -S carve run\r\n<01> => <02>\r\n";
    assert_eq!(
        carve(dir.path(), &["run", "-e", script, "-o", "-"], &[1], 0).stdout,
        [2]
    );
}

#[test]
fn inline_libraries_resolve_local_and_standard_imports() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::create_dir(root.join("lib")).unwrap();
    fs::create_dir(root.join("std")).unwrap();
    fs::write(root.join("local.carve"), "pattern head = <11>\n").unwrap();
    fs::write(
        root.join("lib/named.carve"),
        "import \"../local.carve\" as local\npattern head = local.head\n",
    )
    .unwrap();
    fs::write(root.join("lib/end.carve"), "pattern tail = <22>\n").unwrap();
    fs::write(root.join("std/end.carve"), "pattern tail = <ff>\n").unwrap();
    let args = [
        "--stdlib",
        "lib",
        "-D",
        "import \"lib/named.carve\" as named",
        "-D",
        "import \"std/end.carve\" as stdlib",
        "-e",
        "named.head stdlib.tail",
        "--json",
        "-",
    ];
    assert_eq!(rows(carve(root, &args, &[0x11, 0x22], 0))[0]["hex"], "1122");
    carve(
        root,
        &[
            "check",
            "--kind",
            "library",
            "--stdlib",
            "lib",
            "-e",
            "import \"std/../local.carve\" as x",
        ],
        b"",
        2,
    );
}

#[cfg(not(feature = "builtin-isa"))]
#[test]
fn asm_without_registered_backend_fails_cleanly() {
    let dir = tempdir().unwrap();
    let auto_output = carve(dir.path(), &["--asm", "nop", "-"], &[0x90], 2);
    let auto_stderr = String::from_utf8_lossy(&auto_output.stderr);
    assert!(
        auto_stderr.contains("no assembly backend is registered"),
        "{auto_stderr}"
    );
    let arch_output = carve(
        dir.path(),
        &["--asm", "--arch", "x86_64", "nop", "-"],
        &[0x90],
        2,
    );
    let arch_stderr = String::from_utf8_lossy(&arch_output.stderr);
    assert!(
        arch_stderr.contains("no assembly backend is registered"),
        "{arch_stderr}"
    );
}
