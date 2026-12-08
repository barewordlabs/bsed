use std::fs;

use tempfile::tempdir;

use crate::cli::bsed;

#[test]
fn cheatsheet_and_help_syntax_examples_compile_cleanly() {
    let tmp = tempdir().unwrap();

    // Every structural pattern example shown in `bsed cheatsheet patterns` and `--help`.
    let patterns = [
        "<50 4b 03 04>",
        "<ab ?? 0b1100_???? 0b????_0100>",
        "\"hello\":ascii",
        "\"hello\":asciiz",
        "\"hello\":utf8",
        "\"hello\":utf8z",
        "\"hello\":utf16le",
        "\"hello\":utf16be",
        "n=u16le x=i32be",
        "n=u8 body=??#{n.value}",
        "n=u16le where { n.value >= 16 }",
        "@0 <7f 45 4c 46>",
        "@align(4) <7f 45 4c 46>",
        "(<aa> | <bb>) <90>#2..4",
        "<89 50 4e 47> ??#12",
        "tag=\"RC\":ascii size=u16le payload=??#{size.value} where { size.value > 0 }",
    ];
    for pat in patterns {
        bsed(
            tmp.path(),
            &["check", "--kind", "pattern", "-e", pat],
            b"",
            0,
        );
    }

    // Every rule example shown in `bsed cheatsheet patch` and `docs/language.md`.
    let rules = [
        "tag=\"RC\":ascii n=u8 => tag {n.value + 1}:u8",
        "tag=<52 43> n=u8 => tag {n.value + 1}:u8",
        "<52 45 43> ver=u8 n=u16le where { ver.value == 1 } => <52 45 43> ver {n.value + 1}:u16le",
    ];
    for rule in rules {
        bsed(tmp.path(), &["check", "-e", rule], b"", 0);
    }
}

#[test]
fn lis_diff_handles_moved_blocks_and_sha256_checked_apply() {
    let tmp = tempdir().unwrap();
    let mut block_a = Vec::with_capacity(4096);
    let mut block_b = Vec::with_capacity(4096);
    let mut block_c = Vec::with_capacity(4096);
    for i in 0u32..1024 {
        block_a.extend_from_slice(&i.wrapping_mul(0x9e37_79b9).to_le_bytes());
        block_b.extend_from_slice(&(i + 5000).wrapping_mul(0x85eb_ca6b).to_le_bytes());
        block_c.extend_from_slice(&(i + 9000).wrapping_mul(0xc2b2_ae35).to_le_bytes());
    }

    // Old: [A][B][C], New: [C][A][B] (block C moved to front).
    // Greedy alignment used to jump to C and lose all of A+B as one huge hunk;
    // LIS keeps [A][B] aligned and only records deleting C at end + inserting C at start.
    let mut old_bytes = Vec::new();
    old_bytes.extend_from_slice(&block_a);
    old_bytes.extend_from_slice(&block_b);
    old_bytes.extend_from_slice(&block_c);

    let mut new_bytes = Vec::new();
    new_bytes.extend_from_slice(&block_c);
    new_bytes.extend_from_slice(&block_a);
    new_bytes.extend_from_slice(&block_b);

    let old_path = tmp.path().join("old.bin");
    let new_path = tmp.path().join("new.bin");
    let patch_path = tmp.path().join("changes.json");
    let applied_path = tmp.path().join("applied.bin");
    let restored_path = tmp.path().join("restored.bin");
    fs::write(&old_path, &old_bytes).unwrap();
    fs::write(&new_path, &new_bytes).unwrap();

    bsed(
        tmp.path(),
        &[
            "diff",
            old_path.to_str().unwrap(),
            new_path.to_str().unwrap(),
            "--patch",
            "-o",
            patch_path.to_str().unwrap(),
        ],
        b"",
        0,
    );
    let patch_json: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&patch_path).unwrap()).unwrap();
    assert!(patch_json["input_sha256"].is_string());
    assert!(patch_json["output_sha256"].is_string());
    let edits = patch_json["edits"].as_array().unwrap();
    // LIS aligns A+B (8192 bytes unchanged!), so total changed bytes <= 8192 (4096 ins + 4096 del),
    // never replacing the entire 12288-byte file.
    let total_old_replaced: usize = edits
        .iter()
        .map(|e| e["before"].as_str().unwrap().len() / 2)
        .sum();
    assert!(
        total_old_replaced <= 4096,
        "expected LIS to keep 8 KiB A+B aligned, replaced {total_old_replaced} bytes"
    );

    // Apply forward with --checked (SHA-256 precondition satisfies --checked!).
    bsed(
        tmp.path(),
        &[
            "apply",
            old_path.to_str().unwrap(),
            "-f",
            patch_path.to_str().unwrap(),
            "--checked",
            "-o",
            applied_path.to_str().unwrap(),
        ],
        b"",
        0,
    );
    assert_eq!(fs::read(&applied_path).unwrap(), new_bytes);

    // Reverse with --checked.
    bsed(
        tmp.path(),
        &[
            "apply",
            applied_path.to_str().unwrap(),
            "-f",
            patch_path.to_str().unwrap(),
            "--checked",
            "-R",
            "-o",
            restored_path.to_str().unwrap(),
        ],
        b"",
        0,
    );
    assert_eq!(fs::read(&restored_path).unwrap(), old_bytes);

    // Flipping 1 unedited byte in the middle of block_a fails SHA-256 check!
    let mut tampered = old_bytes.clone();
    tampered[2048] ^= 0xff;
    let tampered_path = tmp.path().join("tampered.bin");
    fs::write(&tampered_path, &tampered).unwrap();
    let fail = bsed(
        tmp.path(),
        &[
            "apply",
            tampered_path.to_str().unwrap(),
            "-f",
            patch_path.to_str().unwrap(),
            "--checked",
        ],
        b"",
        2,
    );
    assert!(
        String::from_utf8_lossy(&fail.stderr).contains("SHA-256"),
        "expected SHA-256 mismatch error, got: {}",
        String::from_utf8_lossy(&fail.stderr)
    );
}

#[test]
fn parallel_directory_search_is_deterministic_and_anchors_globs() {
    let tmp = tempdir().unwrap();
    let root = tmp.path().join("tree");
    fs::create_dir_all(root.join("sub/deep")).unwrap();
    for (rel, body) in [
        ("a.bin", b"xxCAFEyy".as_slice()),
        ("b.txt", b"xxCAFEyy".as_slice()),
        ("sub/c.bin", b"zzCAFEww".as_slice()),
        ("sub/deep/d.bin", b"CAFE".as_slice()),
    ] {
        fs::write(root.join(rel), body).unwrap();
    }

    // Run from a sibling working directory so glob anchoring is tested against `root`, not `.`.
    let other_cwd = tmp.path().join("other");
    fs::create_dir_all(&other_cwd).unwrap();

    let par = bsed(
        &other_cwd,
        &["-F", "CAFE", root.to_str().unwrap(), "-g", "*.bin"],
        b"",
        0,
    );
    let seq = bsed(
        &other_cwd,
        &[
            "-F",
            "CAFE",
            root.to_str().unwrap(),
            "-g",
            "*.bin",
            "-j",
            "1",
        ],
        b"",
        0,
    );
    assert_eq!(par.stdout, seq.stdout);
    let text = String::from_utf8_lossy(&par.stdout);
    assert!(text.contains("a.bin"));
    assert!(text.contains("c.bin"));
    assert!(text.contains("d.bin"));
    assert!(!text.contains("b.txt"));
}

#[test]
fn pattern_files_respect_fixed_strings_and_regex_flags() {
    let tmp = tempdir().unwrap();
    let target = tmp.path().join("data.bin");
    fs::write(&target, b"\x00hello.world\x00helloXworld\x00").unwrap();

    let lit_file = tmp.path().join("lit.txt");
    fs::write(&lit_file, "hello.world\n").unwrap();
    let lit_out = bsed(
        tmp.path(),
        &[
            "-F",
            "-f",
            lit_file.to_str().unwrap(),
            target.to_str().unwrap(),
            "--offsets",
        ],
        b"",
        0,
    );
    assert_eq!(String::from_utf8_lossy(&lit_out.stdout).trim(), "0x1");

    let re_file = tmp.path().join("pat.re");
    fs::write(&re_file, "hello.world\n").unwrap();
    let re_out = bsed(
        tmp.path(),
        &[
            "-E",
            "-f",
            re_file.to_str().unwrap(),
            target.to_str().unwrap(),
            "--offsets",
        ],
        b"",
        0,
    );
    let lines: Vec<&str> = std::str::from_utf8(&re_out.stdout)
        .unwrap()
        .lines()
        .collect();
    assert_eq!(lines, vec!["0x1", "0xd"]);
}

#[test]
fn bindings_support_i64_min_plus_and_uppercase_hex() {
    let tmp = tempdir().unwrap();
    bsed(
        tmp.path(),
        &[
            "check",
            "-b",
            "lo:Int=-9223372036854775808",
            "-b",
            "hi:Int=+0X10",
            "-e",
            "a=u8 where { a.value > lo && a.value == hi } => a",
        ],
        b"",
        0,
    );
    // Double-sign bindings are rejected cleanly.
    bsed(
        tmp.path(),
        &["check", "-b", "bad:Int=--1", "-e", "a=u8 => a"],
        b"",
        2,
    );
}

#[cfg(unix)]
#[test]
fn named_output_applies_umask_instead_of_0600() {
    use std::os::unix::fs::PermissionsExt;

    let tmp = tempdir().unwrap();
    let out = tmp.path().join("dump.txt");
    bsed(
        tmp.path(),
        &["dump", "-p", "-o", out.to_str().unwrap()],
        b"\xde\xad\xbe\xef",
        0,
    );
    let mode = fs::metadata(&out).unwrap().permissions().mode() & 0o777;
    // Compare against a freshly created standard file under the test process's own umask.
    let probe = tmp.path().join("probe.txt");
    fs::write(&probe, b"x").unwrap();
    let expected = fs::metadata(&probe).unwrap().permissions().mode() & 0o777;
    assert_eq!(
        mode, expected,
        "expected umask mode {expected:o}, got {mode:o}"
    );
}

#[test]
fn embedder_run_argv_omits_ansi_under_auto_color() {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = bsed_cli::run_argv(
        vec!["bsed".into(), "cheatsheet".into(), "search".into()],
        &mut out,
        &mut err,
    );
    assert_eq!(code, 0);
    assert!(
        !out.contains(&0x1b),
        "embedder run_argv should not emit ANSI escape codes under --color auto"
    );
}

#[cfg(feature = "builtin-isa")]
#[test]
fn asm_disasm_section_and_cross_cpu_heuristics_work() {
    let tmp = tempdir().unwrap();

    // 1. Standalone `bsed asm` + PC-relative `--at` + `--json`.
    let asm_out = bsed(
        tmp.path(),
        &["asm", "--arch", "x86_64", "--at", "0x1000", "jmp 0x1010"],
        b"",
        0,
    );
    assert_eq!(String::from_utf8_lossy(&asm_out.stdout).trim(), "eb0e");

    let asm_json = bsed(
        tmp.path(),
        &["asm", "--arch", "arm64", "--json", "add x1, x1, #1; ret"],
        b"",
        0,
    );
    let parsed: serde_json::Value = serde_json::from_slice(&asm_json.stdout).unwrap();
    assert_eq!(parsed["arch"], "arm64");
    assert_eq!(parsed["hex"], "21040091c0035fd6");
    assert_eq!(parsed["instructions"].as_array().unwrap().len(), 2);

    // 2. `bsed disasm` with invalid byte resynchronization (.byte) and `--json`.
    let raw_arm64 = [
        0x21, 0x04, 0x00, 0x91, // add x1, x1, #1
        0x00, 0x00, 0x00, 0x00, // udf #0 / invalid
        0xc0, 0x03, 0x5f, 0xd6, // ret
    ];
    let dis_out = bsed(
        tmp.path(),
        &["disasm", "--arch", "arm64", "--base", "0x4000", "--json"],
        &raw_arm64,
        0,
    );
    let rows: Vec<serde_json::Value> = std::str::from_utf8(&dis_out.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0]["address"], 0x4000);
    assert_eq!(rows[2]["address"], 0x4008);
    assert!(
        rows[2]["text"]
            .as_str()
            .unwrap()
            .eq_ignore_ascii_case("ret")
    );

    // 3. Build a minimal valid 64-bit little-endian ARM64 ELF with `.text` at file offset 0x100,
    // VMA 0x401000, containing ARM64 code + embedded x86 `add ecx, 1` (`83 c1 01`).
    let mut elf = vec![0u8; 0x200];
    // ELF64 header
    elf[0..4].copy_from_slice(b"\x7fELF");
    elf[4] = 2; // ELFCLASS64
    elf[5] = 1; // ELFDATA2LSB
    elf[6] = 1; // EV_CURRENT
    elf[16..18].copy_from_slice(&2u16.to_le_bytes()); // ET_EXEC
    elf[18..20].copy_from_slice(&183u16.to_le_bytes()); // EM_AARCH64
    elf[20..24].copy_from_slice(&1u32.to_le_bytes()); // EV_CURRENT
    elf[40..48].copy_from_slice(&0x120u64.to_le_bytes()); // e_shoff = 0x120
    elf[52..54].copy_from_slice(&64u16.to_le_bytes()); // e_ehsize
    elf[58..60].copy_from_slice(&64u16.to_le_bytes()); // e_shentsize
    elf[60..62].copy_from_slice(&3u16.to_le_bytes()); // e_shnum (null, .text, .shstrtab)
    elf[62..64].copy_from_slice(&2u16.to_le_bytes()); // e_shstrndx = 2

    // .text at 0x100 (size 12): `add x1, x1, #1; ret; <83 c1 01 00>`
    elf[0x100..0x104].copy_from_slice(&[0x21, 0x04, 0x00, 0x91]);
    elf[0x104..0x108].copy_from_slice(&[0xc0, 0x03, 0x5f, 0xd6]);
    elf[0x108..0x10c].copy_from_slice(&[0x83, 0xc1, 0x01, 0x00]);

    // .shstrtab at 0x110: "\0.text\0.shstrtab\0"
    let shstrtab = b"\0.text\0.shstrtab\0";
    elf[0x110..0x110 + shstrtab.len()].copy_from_slice(shstrtab);

    // Section headers at 0x120 (3 * 64 = 0xc0 -> ends at 0x1e0 <= 0x200)
    // Section 1: .text
    let s1 = 0x120 + 64;
    elf[s1..s1 + 4].copy_from_slice(&1u32.to_le_bytes()); // sh_name = 1 (".text")
    elf[s1 + 4..s1 + 8].copy_from_slice(&1u32.to_le_bytes()); // SHT_PROGBITS
    elf[s1 + 8..s1 + 16].copy_from_slice(&6u64.to_le_bytes()); // SHF_ALLOC | SHF_EXECINSTR
    elf[s1 + 16..s1 + 24].copy_from_slice(&0x0040_1000u64.to_le_bytes()); // sh_addr
    elf[s1 + 24..s1 + 32].copy_from_slice(&0x100u64.to_le_bytes()); // sh_offset
    elf[s1 + 32..s1 + 40].copy_from_slice(&12u64.to_le_bytes()); // sh_size
    elf[s1 + 48..s1 + 56].copy_from_slice(&4u64.to_le_bytes()); // sh_addralign

    // Section 2: .shstrtab
    let s2 = 0x120 + 128;
    elf[s2..s2 + 4].copy_from_slice(&7u32.to_le_bytes()); // sh_name = 7 (".shstrtab")
    elf[s2 + 4..s2 + 8].copy_from_slice(&3u32.to_le_bytes()); // SHT_STRTAB
    elf[s2 + 24..s2 + 32].copy_from_slice(&0x110u64.to_le_bytes()); // sh_offset
    elf[s2 + 32..s2 + 40].copy_from_slice(&(shstrtab.len() as u64).to_le_bytes()); // sh_size

    let elf_path = tmp.path().join("arm64.elf");
    fs::write(&elf_path, &elf).unwrap();

    // `disasm --section .text` auto-detects arm64 + VMA 0x401000!
    let sec_dis = bsed(
        tmp.path(),
        &[
            "disasm",
            "--section",
            ".text",
            "-n",
            "2",
            elf_path.to_str().unwrap(),
        ],
        b"",
        0,
    );
    let sec_text = String::from_utf8_lossy(&sec_dis.stdout);
    assert!(sec_text.contains("00401000:"), "got: {sec_text}");
    assert!(sec_text.contains("00401004:"), "got: {sec_text}");

    // `search --asm --section .text --disasm --json` finds `ret` inside .text and disassembles it!
    let sec_search = bsed(
        tmp.path(),
        &[
            "--asm",
            "--section",
            ".text",
            "ret",
            elf_path.to_str().unwrap(),
            "--disasm",
            "--json",
        ],
        b"",
        0,
    );
    let hit: serde_json::Value = serde_json::from_slice(&sec_search.stdout).unwrap();
    assert_eq!(hit["offset"], 0x104);
    assert_eq!(hit["arch"], "arm64");
    assert_eq!(hit["disasm"].as_array().unwrap().len(), 1);

    // Cross-CPU: searching x86 `add ecx, 1` inside an ARM64 ELF without --arch resolves cleanly to x86_64!
    let cross = bsed(
        tmp.path(),
        &[
            "--asm",
            "add ecx, 1",
            elf_path.to_str().unwrap(),
            "--offsets",
        ],
        b"",
        0,
    );
    assert_eq!(String::from_utf8_lossy(&cross.stdout).trim(), "0x108");

    // 4. ASCII text starting with `2P` (0x5032 = RISCV32 COFF magic) must NOT trigger a COFF hint!
    let text_blob = tmp.path().join("notes.txt");
    let mut payload = b"2P hello world plain ascii text ".to_vec();
    payload.extend_from_slice(&[0x83, 0xc1, 0x01]);
    fs::write(&text_blob, &payload).unwrap();
    let coff_nonfp = bsed(
        tmp.path(),
        &[
            "--asm",
            "add ecx, 1",
            text_blob.to_str().unwrap(),
            "--offsets",
        ],
        b"",
        0,
    );
    assert_eq!(String::from_utf8_lossy(&coff_nonfp.stdout).trim(), "0x20");

    // 5. `patch --at 0x1000 --asm` uses PC `0x1000` for PC-relative `jmp 0x1010` (`eb 0e`).
    let jmp_file = tmp.path().join("code.bin");
    let mut code = vec![0x90u8; 0x1020];
    fs::write(&jmp_file, &code).unwrap();
    let patched_jmp = tmp.path().join("code_patched.bin");
    bsed(
        tmp.path(),
        &[
            "patch",
            jmp_file.to_str().unwrap(),
            "--asm",
            "--arch",
            "x86_64",
            "--at",
            "0x1000",
            "--replace",
            "jmp 0x1010",
            "-o",
            patched_jmp.to_str().unwrap(),
        ],
        b"",
        0,
    );
    code[0x1000..0x1002].copy_from_slice(&[0xeb, 0x0e]);
    assert_eq!(fs::read(&patched_jmp).unwrap(), code);
}

#[cfg(feature = "builtin-isa")]
#[test]
fn arm32_and_thumb_cli_asm_disasm_search_and_headers() {
    let tmp = tempdir().unwrap();

    // 1. `bsed asm --arch arm32` and `--arch thumb`
    let arm_hex = bsed(
        tmp.path(),
        &["asm", "--arch", "arm32", "add r0, r1, #4; bx lr"],
        b"",
        0,
    );
    assert_eq!(
        String::from_utf8_lossy(&arm_hex.stdout).trim(),
        "040081e21eff2fe1"
    );

    let thumb_hex = bsed(
        tmp.path(),
        &[
            "asm",
            "--arch",
            "thumb",
            "push {r4, lr}; movs r0, #1; pop {r4, pc}",
        ],
        b"",
        0,
    );
    assert_eq!(
        String::from_utf8_lossy(&thumb_hex.stdout).trim(),
        "10b5012010bd"
    );

    // 2. `bsed disasm --arch arm32` and `--arch thumb`
    let arm_dis = bsed(
        tmp.path(),
        &["disasm", "--arch", "arm32", "--base", "0x1000", "-"],
        &[0x04, 0x00, 0x81, 0xe2, 0x1e, 0xff, 0x2f, 0xe1],
        0,
    );
    let arm_dis_text = String::from_utf8_lossy(&arm_dis.stdout);
    assert!(arm_dis_text.contains("add r0, r1, #4"), "{arm_dis_text}");
    assert!(arm_dis_text.contains("bx lr"), "{arm_dis_text}");

    let thumb_dis = bsed(
        tmp.path(),
        &["disasm", "--arch", "thumb", "-"],
        &[0x10, 0xb5, 0x01, 0x20, 0x10, 0xbd],
        0,
    );
    let thumb_dis_text = String::from_utf8_lossy(&thumb_dis.stdout);
    assert!(thumb_dis_text.contains("push {r4, lr}"), "{thumb_dis_text}");
    assert!(thumb_dis_text.contains("pop {r4, pc}"), "{thumb_dis_text}");

    // 3. Synthetic ELF32 EM_ARM (little-endian) auto-resolves `nop` without `--arch`!
    let mut elf_arm = vec![0u8; 0x80];
    elf_arm[0..4].copy_from_slice(b"\x7fELF");
    elf_arm[4] = 1; // ELFCLASS32
    elf_arm[5] = 1; // ELFDATA2LSB
    elf_arm[6] = 1;
    elf_arm[16..18].copy_from_slice(&2u16.to_le_bytes()); // ET_EXEC
    elf_arm[18..20].copy_from_slice(&40u16.to_le_bytes()); // EM_ARM
    elf_arm[0x40..0x44].copy_from_slice(&[0x00, 0xf0, 0x20, 0xe3]); // ARM32 LE nop
    let elf_path = tmp.path().join("prog_arm.elf");
    fs::write(&elf_path, &elf_arm).unwrap();

    let found_arm = bsed(
        tmp.path(),
        &[
            "--asm",
            "nop",
            elf_path.to_str().unwrap(),
            "--disasm",
            "--json",
        ],
        b"",
        0,
    );
    let hit: serde_json::Value =
        serde_json::from_str(std::str::from_utf8(&found_arm.stdout).unwrap().trim()).unwrap();
    assert_eq!(hit["offset"], 0x40);
    assert_eq!(hit["arch"], "arm32");

    // 4. Synthetic PE IMAGE_FILE_MACHINE_ARMNT (0x01c4) auto-resolves Thumb `nop` (00 bf)!
    let mut pe_thumb = vec![0u8; 0x100];
    pe_thumb[0..2].copy_from_slice(b"MZ");
    pe_thumb[60..64].copy_from_slice(&64u32.to_le_bytes());
    pe_thumb[64..68].copy_from_slice(b"PE\0\0");
    pe_thumb[68..70].copy_from_slice(&0x01c4u16.to_le_bytes()); // IMAGE_FILE_MACHINE_ARMNT
    pe_thumb[0x90..0x92].copy_from_slice(&[0x00, 0xbf]); // Thumb nop
    let pe_path = tmp.path().join("prog_thumb.exe");
    fs::write(&pe_path, &pe_thumb).unwrap();

    let found_pe = bsed(
        tmp.path(),
        &["--asm", "nop", pe_path.to_str().unwrap(), "--offsets"],
        b"",
        0,
    );
    assert_eq!(String::from_utf8_lossy(&found_pe.stdout).trim(), "0x90");
}
