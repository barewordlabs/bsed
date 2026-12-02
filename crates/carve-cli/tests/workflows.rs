use super::cli::{carve, rows};
use serde_json::{Value, json};
use std::fs;
use tempfile::tempdir;

#[test]
fn positional_scripts_interleave_with_inline_rules_and_files_in_argv_order() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    fs::write(dir.join("second"), "<42> => <43>").unwrap();
    fs::write(dir.join("third"), "<43> => <44>").unwrap();
    fs::write(dir.join("input"), b"AB").unwrap();
    for ordered in [
        vec!["-e", "<41> => <42>", "second", "-f", "third", "input"],
        vec!["-e", "<41> => <42>", "-f", "second", "third", "input"],
        vec!["-e", "<41> => <42>", "-f", "second", "-f", "third", "input"],
    ] {
        assert_eq!(
            carve(
                dir,
                &[&["run", "--all"][..], &ordered, &["-o", "-"]].concat(),
                &[],
                0
            )
            .stdout,
            b"DD"
        );
    }
    assert_eq!(
        carve(
            dir,
            &["run", "second", "input", "-e", "<41> => <42>", "-o", "-"],
            &[],
            0
        )
        .stdout,
        b"BC"
    );
}

#[test]
fn check_validates_rule_and_assembly_operand_values_without_input() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    let rule = "<41> => <42>";
    for (binding, diagnostic) in [
        ("e:Endian=banana", "Endian"),
        ("f:Format=imaginary", "Format"),
        ("a:Arch=imaginary", "Arch"),
        ("f:Flavor=melon", "enum value"),
    ] {
        for source in [
            rule,
            "<41> => { case when { true } => <42> case else => <41> }",
        ] {
            let output = carve(
                dir,
                &[
                    "check",
                    "--enum",
                    "Flavor=old,new",
                    "-b",
                    binding,
                    "-e",
                    source,
                ],
                &[],
                2,
            );
            assert!(String::from_utf8_lossy(&output.stderr).contains(diagnostic));
        }
    }
    carve(
        dir,
        &[
            "check",
            "-b",
            "e:Endian=little",
            "--enum",
            "Flavor=old,new",
            "-b",
            "f:Flavor=new",
            "-e",
            rule,
        ],
        &[],
        0,
    );
}

#[test]
fn formatted_patterns_preserve_the_interpreter_and_stay_executable() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    fs::write(dir.join("input"), b"xA").unwrap();
    let formatted = carve(
        dir,
        &["fmt", "--kind", "pattern", "-"],
        b"#!/usr/bin/env -S carve -f\r\n< 41 >\r\n",
        0,
    )
    .stdout;
    assert!(formatted.starts_with(b"#!/usr/bin/env -S carve -f\n"));
    assert_eq!(
        carve(dir, &["fmt", "--kind", "pattern", "-"], &formatted, 0).stdout,
        formatted
    );
    let path = dir.join("find-a");
    fs::write(&path, formatted).unwrap();
    let expected = carve(dir, &["-f", "find-a", "input"], &[], 0).stdout;
    assert!(String::from_utf8_lossy(&expected).contains("0x00000001"));
    #[cfg(unix)]
    {
        use std::{env, os::unix::fs::PermissionsExt, path::Path, process::Command};
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        let bin_dir = Path::new(env!("CARGO_BIN_EXE_carve")).parent().unwrap();
        let output = Command::new(path)
            .arg("input")
            .current_dir(dir)
            .env("PATH", env::join_paths([bin_dir]).unwrap())
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(output.stdout, expected);
    }
}

#[test]
fn multi_pattern_search_preserves_ties_shifts_boundaries_and_short_tail() {
    let dir = tempdir().unwrap();
    let mut bytes = vec![0; 65535];
    bytes.extend_from_slice(b"ABAB!");
    let hits = rows(carve(
        dir.path(),
        &[
            "-F", "-e", "AB", "-e", "ABAB", "-e", "B", "-e", "!", "--json", "-B", "1", "-A", "2",
            "-",
        ],
        &bytes,
        0,
    ));
    let coords: Vec<_> = hits
        .iter()
        .map(|h| {
            (
                h["offset"].as_u64().unwrap(),
                h["pattern"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        coords,
        [
            (65535, 1),
            (65535, 2),
            (65536, 3),
            (65537, 1),
            (65538, 3),
            (65539, 4)
        ]
    );
    assert_eq!(hits[0]["before"], "00");
    assert_eq!(hits[0]["after"], "4142");
    assert_eq!(hits.last().unwrap()["after"], "");
    let filtered = carve(
        dir.path(),
        &["-F", "-e", "ABA", "-e", "AB", "--no-overlap", "--hex", "-"],
        b"ABABA",
        0,
    );
    assert_eq!(filtered.stdout, b"414241\n");
    let aligned = carve(
        dir.path(),
        &[
            "-Fi",
            "-e",
            "a",
            "-e",
            "B",
            "-s",
            "1",
            "--align",
            "2",
            "--offsets",
            "-m",
            "2",
            "-",
        ],
        b"aBAba",
        0,
    );
    assert_eq!(aligned.stdout, b"0x2\n0x4\n");
}

#[test]
fn mixed_inline_and_file_sources_share_input_and_a_global_per_file_limit() {
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    fs::write(root.join("pattern"), "tag=<41> n=u8").unwrap();
    let h = rows(carve(
        root,
        &[
            "-e", "41", "-f", "pattern", "-e", "41 ??", "--json", "-m", "4", "-",
        ],
        b"A1A2",
        0,
    ));
    assert_eq!(
        h.iter()
            .map(|x| x["pattern"].as_u64().unwrap())
            .collect::<Vec<_>>(),
        [1, 2, 3, 1]
    );
    assert_eq!(h[1]["captures"]["n"]["value"], "49");
    let label = carve(
        root,
        &["-f", "pattern", "-e", "41", "--hex", "--select", "n", "-"],
        b"A1A2",
        0,
    );
    assert_eq!(label.stdout, b"31\n32\n");
    let many = rows(carve(
        root,
        &["-e", "value=u8", "-e", "00", "--json", "-"],
        &[7; 302],
        0,
    ));
    assert_eq!(many.len(), 302);
    assert_eq!(many[301]["offset"], 301);
    carve(root, &["-f", "-", "-e", "00", "-"], b"", 2);
}

#[test]
fn search_can_mix_all_four_matcher_syntaxes_in_one_inline_invocation() {
    let tmp = tempdir().unwrap();
    let hits = rows(carve(
        tmp.path(),
        &[
            "--byte-regex",
            "(?P<v>a)[0-9]",
            "--structural",
            "tag=<41> n=u8",
            "--literal",
            "a",
            "-e",
            "41 3?",
            "-i",
            "-s",
            "2",
            "--json",
            "-",
        ],
        b"__A1a2A3",
        0,
    ));
    let coords: Vec<_> = hits
        .iter()
        .map(|h| {
            (
                h["offset"].as_u64().unwrap(),
                h["pattern"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        coords,
        [
            (2, 1),
            (2, 2),
            (2, 3),
            (2, 4),
            (4, 1),
            (4, 3),
            (6, 1),
            (6, 2),
            (6, 3),
            (6, 4)
        ]
    );
    assert_eq!(hits[0]["captures"]["v"]["offset"], 2);
    assert_eq!(hits[1]["captures"]["n"]["offset"], 3);
    assert_eq!(hits[1]["captures"]["n"]["value"], "49");
}

#[test]
fn extract_projects_nested_and_optional_fields_and_publishes_clean_results() {
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    let def = "pattern record = <52> n=u8 body=??#{n.value}";
    let data = b"__R\x02hiR\x03bye";
    let args = [
        "extract",
        "-D",
        def,
        "item=record",
        "--select",
        "item.body",
        "-s",
        "2",
        "-",
    ];
    assert_eq!(carve(root, &args, data, 0).stdout, b"hibye");
    let h = rows(carve(
        root,
        &[
            "extract",
            "-D",
            def,
            "item=record",
            "--select",
            "item.body",
            "-s",
            "2",
            "--json",
            "-",
        ],
        data,
        0,
    ));
    assert_eq!(
        (h[0]["offset"].as_u64(), h[0]["match_offset"].as_u64()),
        (Some(4), Some(2))
    );
    let args = [
        "extract",
        "-E",
        r"A(?P<v>[0-9])?|B([a-z])",
        "--select",
        "2",
        "-",
    ];
    assert_eq!(carve(root, &args, b"A3-A-Bz", 0).stdout, b"z");
    let args = [
        "extract",
        "-E",
        r"A(?P<v>[0-9])?",
        "--select",
        "v",
        "-o",
        "out",
        "-",
    ];
    carve(root, &args, b"A-", 1);
    assert!(!root.join("out").exists());
    carve(root, &args, b"A2-A3", 0);
    assert_eq!(fs::read(root.join("out")).unwrap(), b"23");
    carve(root, &args, b"A4", 2);
    assert_eq!(fs::read(root.join("out")).unwrap(), b"23");
    fs::write(root.join("x.bin"), b"x").unwrap();
    fs::write(root.join("y.bin"), b"y").unwrap();
    let files = carve(
        root,
        &["-F", "x", ".", "-g", "*.bin", "--files-without-match", "-0"],
        b"",
        0,
    )
    .stdout;
    assert!(files.ends_with(b"y.bin\0"));
    assert_eq!(files.iter().filter(|&&b| b == 0).count(), 1);
    carve(root, &["--hex", "ff", "--align", "0", "-"], &[255], 2);
    carve(
        root,
        &["extract", "-F", "x", "x.bin", "missing", "-o", "partial"],
        b"",
        2,
    );
    assert!(!root.join("partial").exists());
    carve(root, &["-c", "ff", "x.bin", "-o", "counts"], b"", 1);
    assert_eq!(fs::read(root.join("counts")).unwrap(), b"x.bin:0\n");
}

#[test]
fn staged_rule_previews_are_forward_and_reverse_patches() {
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    let script = "#!/usr/bin/env -S carve run\n--- expect=2 resize\n<41> => <41 01>\n--- expect=1 preserve\n<42> => <43>\n";
    let inline = script.split_once('\n').unwrap().1;
    fs::write(root.join("edit.carve"), script).unwrap();
    fs::write(root.join("base"), b"ABA").unwrap();
    carve(root, &["check", "-e", script], b"", 0);
    carve(root, &["check", "-e", inline], b"", 0);
    assert!(
        carve(root, &["fmt", "-e", inline], b"", 0)
            .stdout
            .starts_with(b"--- expect=2 resize\n")
    );
    let formatted = carve(root, &["fmt", "edit.carve"], b"", 0).stdout;
    assert!(formatted.starts_with(b"#!/usr/bin/env -S carve run\n"));
    fs::write(root.join("formatted.carve"), &formatted).unwrap();
    assert_eq!(
        carve(root, &["fmt", "formatted.carve"], b"", 0).stdout,
        formatted
    );
    let plan = carve(root, &["run", "edit.carve", "base", "--json"], b"", 0).stdout;
    let steps: Vec<Value> = String::from_utf8(plan.clone())
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    assert_eq!(steps.len(), 2);
    assert_eq!(steps[0]["input_size"], 3);
    assert_eq!(steps[0]["output_size"], 5);
    assert_eq!(steps[1]["edits"][0]["offset"], 2);
    carve(root, &["apply", "base", "-o", "updated"], &plan, 0);
    assert_eq!(fs::read(root.join("updated")).unwrap(), b"A\x01CA\x01");
    let reversed = carve(
        root,
        &["apply", "updated", "--reverse", "-o", "-"],
        &plan,
        0,
    )
    .stdout;
    assert_eq!(reversed, b"ABA");
    assert_eq!(
        carve(root, &["run", "-e", inline, "base", "-o", "-"], b"", 0).stdout,
        b"A\x01CA\x01"
    );
    carve(
        root,
        &["run", "-f", "formatted.carve", "base", "-i"],
        b"",
        0,
    );
    assert_eq!(fs::read(root.join("base")).unwrap(), b"A\x01CA\x01");
    for text in [
        "--- bad\n<41> => <42>",
        "<41> => <42>\n---",
        "---\n---\nu8 => <ff>",
        "--- expect=2..1\nu8 => <ff>",
    ] {
        carve(root, &["check", "-e", text], b"", 2);
        assert!(carve(root, &["fmt", "-e", text], b"", 2).stdout.is_empty());
    }
    carve(
        root,
        &[
            "run",
            "-e",
            "--- expect=1 resize\n<43> => <44 45>\n--- preserve\n<44> => <>",
            "base",
            "-i",
        ],
        b"",
        2,
    );
    assert_eq!(fs::read(root.join("base")).unwrap(), b"A\x01CA\x01");
}

#[test]
fn checked_inline_hunks_and_legacy_previews_preserve_unedited_bytes() {
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    let edits = ["-e", "4:45:", "-e", "1::3132", "-e", "2:43:78"];
    let args = [&["apply", "-"][..], &edits, &["-o", "-"]].concat();
    let base = b"ABCDE";
    let new = carve(root, &args, base, 0).stdout;
    assert_eq!(new, b"A12BxD");
    let args = [&["apply", "-", "--reverse"][..], &edits, &["-o", "-"]].concat();
    assert_eq!(carve(root, &args, &new, 0).stdout, base);
    let legacy = r#"{"step":1,"source":"saved","matches":1,"edits":[{"offset":1,"before":"42","after":"78","arm":0}]}"#;
    assert_eq!(
        carve(
            root,
            &["apply", "-", "--patch-json", legacy, "-o", "-"],
            b"zBC",
            0
        )
        .stdout,
        b"zxC"
    );
    fs::write(root.join("base"), base).unwrap();
    carve(
        root,
        &["apply", "base", "-e", "0:41:ff", "-e", "4:ff:00", "-i"],
        b"",
        2,
    );
    assert_eq!(fs::read(root.join("base")).unwrap(), base);
    carve(
        root,
        &[
            "apply",
            "base",
            "-e",
            "0:4142:00",
            "-e",
            "1:42:00",
            "-o",
            "out",
        ],
        b"",
        2,
    );
    assert!(!root.join("out").exists());
    let mut invalid: Value = serde_json::from_str(legacy).unwrap();
    invalid["edits"][0]["offset"] = json!(u64::MAX);
    carve(
        root,
        &["apply", "base", "--patch-json", &invalid.to_string(), "-i"],
        b"",
        2,
    );
    carve(root, &["apply", "-"], b"", 2);
    let mut stream = legacy.to_owned();
    stream.push_str("\n{");
    carve(
        root,
        &["apply", "base", "--patch-json", &stream, "-i"],
        b"",
        2,
    );
    assert_eq!(fs::read(root.join("base")).unwrap(), base);
}

#[test]
fn diff_aligns_shifted_data_and_round_trips_diverse_binary_pairs() {
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    let mut state = 173u32;
    let random: Vec<_> = (0..80000)
        .map(|_| {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            (state >> 24) as u8
        })
        .collect();
    let mut changed = b"prefix".to_vec();
    changed.extend_from_slice(&random[..14001]);
    changed.extend_from_slice(&random[14017..53000]);
    changed.extend_from_slice(b"a new field");
    changed.extend_from_slice(&random[53000..]);
    changed.push(0xff);
    for (old, new) in [
        (&random[..], &changed[..]),
        (b"".as_slice(), b"xyz".as_slice()),
        (b"xyz", b""),
        (b"", b""),
        (b"ABABAB", b"BABABA"),
        (b"same", b"same"),
    ] {
        fs::write(root.join("old"), old).unwrap();
        fs::write(root.join("new"), new).unwrap();
        let plan = carve(root, &["diff", "old", "new", "--patch"], b"", 0).stdout;
        let document: Value = serde_json::from_slice(&plan).unwrap();
        if old.len() > 40000 {
            assert!(plan.len() < 1200, "shifted data was included in the patch");
        }
        assert_eq!(document["input_size"], old.len());
        assert_eq!(document["output_size"], new.len());
        assert_eq!(
            carve(root, &["apply", "old", "-o", "-"], &plan, 0).stdout,
            new
        );
        assert_eq!(
            carve(root, &["apply", "new", "-R", "-o", "-"], &plan, 0).stdout,
            old
        );
        assert!(
            carve(
                root,
                &["diff", "-", "new", "-q"],
                old,
                i32::from(old != new)
            )
            .stdout
            .is_empty()
        );
    }
    fs::write(root.join("old"), b"abcdef").unwrap();
    let diff = carve(
        root,
        &[
            "diff",
            "old",
            "-",
            "--merge-gap",
            "3",
            "--json",
            "--exit-code",
        ],
        b"AbcdEf",
        1,
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&diff.stdout).unwrap()["edits"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    carve(
        root,
        &["diff", "old", "-", "--patch", "-o", "edits.json"],
        b"AbcdEf",
        0,
    );
    assert_eq!(
        carve(
            root,
            &["apply", "old", "-f", "edits.json", "-o", "-"],
            b"",
            0
        )
        .stdout,
        b"AbcdEf"
    );
    carve(root, &["diff", "-", "-"], b"", 2);
}

#[test]
fn repeated_bytes_keep_insertions_and_deletions_ordered_in_both_directions() {
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    let old = b"ABBCCBACABCBACBC";
    let new = b"XXXXXCACABABBCXXXXXXXXXXXXXCXXXCXXXXXXXXXXXX";
    fs::write(root.join("old"), old).unwrap();
    fs::write(root.join("new"), new).unwrap();
    for gap in ["0", "2", "5"] {
        let plan = carve(
            root,
            &["diff", "old", "new", "--patch", "--merge-gap", gap],
            b"",
            0,
        )
        .stdout;
        assert_eq!(
            carve(root, &["apply", "old", "-o", "-"], &plan, 0).stdout,
            new
        );
        assert_eq!(
            carve(root, &["apply", "new", "--reverse", "-o", "-"], &plan, 0).stdout,
            old
        );
    }
}

#[test]
fn addressed_bits_autoskip_and_raw_slice_round_trip() {
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    let mut data = vec![0; 48];
    data.extend_from_slice(&[0xab, 0xcd, 0xff]);
    for flags in [
        vec!["-a", "-u", "-c", "4"],
        vec!["-a", "-b", "-c", "6", "-g", "3"],
    ] {
        let args = [&["dump"][..], &flags].concat();
        let dump = carve(root, &args, &data, 0).stdout;
        assert!(dump.windows(3).any(|s| s == b"\n*\n"));
        let args = if flags.contains(&"-b") {
            vec!["dump", "-rb"]
        } else {
            vec!["undump"]
        };
        assert_eq!(carve(root, &args, &dump, 0).stdout, data);
    }
    assert_eq!(
        carve(root, &["dump", "--raw", "-s", "48", "-l", "2"], &data, 0).stdout,
        [0xab, 0xcd]
    );
    assert_eq!(carve(root, &["dump", "-pu"], &[0xab], 0).stdout, b"AB\n");
    for bad in [
        "*\n",
        "00000000: 00\n*\n",
        "00000000: 00\n*\n00000001: ff\n",
    ] {
        carve(root, &["undump", "-o", "bad"], bad.as_bytes(), 2);
        assert!(!root.join("bad").exists());
    }
    carve(root, &["undump", "-b", "-o", "bad"], b"0: 00010200\n", 2);
    assert!(!root.join("bad").exists());
}

#[cfg(unix)]
#[test]
fn reversing_a_high_address_creates_a_sparse_file_and_preserves_its_offsets() {
    use std::os::unix::fs::MetadataExt;
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    carve(
        root,
        &["undump", "-o", "sparse.bin"],
        b"00000000: 00\n*\n100000003: abcd\n",
        0,
    );
    let stat = fs::metadata(root.join("sparse.bin")).unwrap();
    assert_eq!(stat.len(), 0x100000005);
    assert!(stat.blocks() * 512 < 16 * 1024 * 1024);
    assert_eq!(
        carve(
            root,
            &["dump", "--raw", "sparse.bin", "-s", "0x100000001"],
            b"",
            0
        )
        .stdout,
        [0, 0, 0xab, 0xcd]
    );
}
