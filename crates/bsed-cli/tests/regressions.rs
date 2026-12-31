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

#[cfg(feature = "builtin-isa")]
#[test]
fn section_stdin_composition_pc_disasm_fmt_comments_and_arm64_gpr64_work() {
    let tmp = tempdir().unwrap();

    // Build a valid ARM64 ELF64 with `.text` at file offset 0x100, VMA 0x401000, size 16:
    //   0x401000: add x1, x1, #1  (21 04 00 91)
    //   0x401004: add sp, sp, #1  (ff 07 00 91)
    //   0x401008: bl 0x401018     (04 00 00 94)  (.+16)
    //   0x40100c: ret             (c0 03 5f d6)
    let mut elf = vec![0u8; 0x220];
    elf[0..4].copy_from_slice(b"\x7fELF");
    elf[4] = 2; // ELFCLASS64
    elf[5] = 1; // ELFDATA2LSB
    elf[6] = 1;
    elf[16..18].copy_from_slice(&2u16.to_le_bytes());
    elf[18..20].copy_from_slice(&183u16.to_le_bytes()); // EM_AARCH64
    elf[20..24].copy_from_slice(&1u32.to_le_bytes());
    elf[40..48].copy_from_slice(&0x140u64.to_le_bytes()); // e_shoff
    elf[52..54].copy_from_slice(&64u16.to_le_bytes());
    elf[58..60].copy_from_slice(&64u16.to_le_bytes());
    elf[60..62].copy_from_slice(&3u16.to_le_bytes());
    elf[62..64].copy_from_slice(&2u16.to_le_bytes());

    elf[0x100..0x104].copy_from_slice(&[0x21, 0x04, 0x00, 0x91]);
    elf[0x104..0x108].copy_from_slice(&[0xff, 0x07, 0x00, 0x91]);
    elf[0x108..0x10c].copy_from_slice(&[0x04, 0x00, 0x00, 0x94]);
    elf[0x10c..0x110].copy_from_slice(&[0xc0, 0x03, 0x5f, 0xd6]);

    let shstrtab = b"\0.text\0.shstrtab\0";
    elf[0x120..0x120 + shstrtab.len()].copy_from_slice(shstrtab);

    let s1 = 0x140 + 64;
    elf[s1..s1 + 4].copy_from_slice(&1u32.to_le_bytes());
    elf[s1 + 4..s1 + 8].copy_from_slice(&1u32.to_le_bytes());
    elf[s1 + 8..s1 + 16].copy_from_slice(&6u64.to_le_bytes());
    elf[s1 + 16..s1 + 24].copy_from_slice(&0x0040_1000u64.to_le_bytes());
    elf[s1 + 24..s1 + 32].copy_from_slice(&0x100u64.to_le_bytes());
    elf[s1 + 32..s1 + 40].copy_from_slice(&16u64.to_le_bytes());
    elf[s1 + 48..s1 + 56].copy_from_slice(&4u64.to_le_bytes());

    let s2 = 0x140 + 128;
    elf[s2..s2 + 4].copy_from_slice(&7u32.to_le_bytes());
    elf[s2 + 4..s2 + 8].copy_from_slice(&3u32.to_le_bytes());
    elf[s2 + 24..s2 + 32].copy_from_slice(&0x120u64.to_le_bytes());
    elf[s2 + 32..s2 + 40].copy_from_slice(&(shstrtab.len() as u64).to_le_bytes());

    let elf_path = tmp.path().join("prog.elf");
    fs::write(&elf_path, &elf).unwrap();
    let elf_str = elf_path.to_str().unwrap();

    // 1. F-01: `--section` over piped stdin matches file input across search, extract, disasm, dump, patch, run.
    let s_file = bsed(
        tmp.path(),
        &["--asm", "--section", ".text", "ret", elf_str, "--offsets"],
        b"",
        0,
    );
    let s_pipe = bsed(
        tmp.path(),
        &["--asm", "--section", ".text", "ret", "-", "--offsets"],
        &elf,
        0,
    );
    assert_eq!(s_file.stdout, b"0x10c\n");
    assert_eq!(s_pipe.stdout, s_file.stdout);

    let e_file = bsed(
        tmp.path(),
        &["extract", "--asm", "--section", ".text", "ret", elf_str],
        b"",
        0,
    );
    let e_pipe = bsed(
        tmp.path(),
        &["extract", "--asm", "--section", ".text", "ret", "-"],
        &elf,
        0,
    );
    assert_eq!(e_file.stdout, &[0xc0, 0x03, 0x5f, 0xd6]);
    assert_eq!(e_pipe.stdout, e_file.stdout);

    let d_file = bsed(
        tmp.path(),
        &["disasm", "--section", ".text", elf_str],
        b"",
        0,
    );
    let d_pipe = bsed(tmp.path(), &["disasm", "--section", ".text", "-"], &elf, 0);
    assert_eq!(d_pipe.stdout, d_file.stdout);
    let d_text = String::from_utf8_lossy(&d_pipe.stdout);
    // F-02 + F-06: lowercase arm64 mnemonics AND PC-relative branch target 0x401018 (not 0x10).
    assert!(d_text.contains("add x1, x1, #1"), "{d_text}");
    assert!(d_text.contains("bl 0x401018"), "{d_text}");
    assert!(d_text.contains("ret"), "{d_text}");

    let dump_file = bsed(
        tmp.path(),
        &["dump", "--section", ".text", "-p", elf_str],
        b"",
        0,
    );
    let dump_pipe = bsed(
        tmp.path(),
        &["dump", "--section", ".text", "-p", "-"],
        &elf,
        0,
    );
    assert_eq!(dump_pipe.stdout, dump_file.stdout);
    assert_eq!(
        String::from_utf8_lossy(&dump_pipe.stdout).trim(),
        "21040091ff07009104000094c0035fd6"
    );

    let p_pipe = bsed(
        tmp.path(),
        &[
            "patch",
            "-",
            "--asm",
            "--section",
            ".text",
            "--find",
            "add x1, x1, #1",
            "--replace",
            "add x1, x1, #2",
            "-o",
            "-",
        ],
        &elf,
        0,
    );
    assert_eq!(&p_pipe.stdout[0x100..0x104], &[0x21, 0x08, 0x00, 0x91]);

    let r_pipe = bsed(
        tmp.path(),
        &[
            "run",
            "--asm",
            "--section",
            ".text",
            "-e",
            "add x1, x1, #1 => add x1, x1, #3",
            "-",
            "-o",
            "-",
        ],
        &elf,
        0,
    );
    assert_eq!(&r_pipe.stdout[0x100..0x104], &[0x21, 0x0c, 0x00, 0x91]);

    // 2. F-11: `--section` composes cleanly with section-relative `-s`/`--offset` and `-l`/`--length`.
    let sub_dump = bsed(
        tmp.path(),
        &[
            "dump",
            "--section",
            ".text",
            "-s",
            "8",
            "-l",
            "4",
            "-p",
            elf_str,
        ],
        b"",
        0,
    );
    assert_eq!(String::from_utf8_lossy(&sub_dump.stdout).trim(), "04000094");

    let sub_dis = bsed(
        tmp.path(),
        &[
            "disasm",
            "--section",
            ".text",
            "-s",
            "8",
            "-l",
            "4",
            elf_str,
        ],
        b"",
        0,
    );
    let sub_dis_text = String::from_utf8_lossy(&sub_dis.stdout);
    assert!(
        sub_dis_text.contains("00401008:") && sub_dis_text.contains("bl 0x401018"),
        "{sub_dis_text}"
    );

    let sub_search = bsed(
        tmp.path(),
        &[
            "--asm",
            "--section",
            ".text",
            "-s",
            "12",
            "--length",
            "4",
            "ret",
            elf_str,
            "--offsets",
        ],
        b"",
        0,
    );
    assert_eq!(sub_search.stdout, b"0x10c\n");

    let oob = bsed(
        tmp.path(),
        &["dump", "--section", ".text", "-s", "0x20", elf_str],
        b"",
        2,
    );
    assert!(
        String::from_utf8_lossy(&oob.stderr).contains("exceeds section"),
        "{}",
        String::from_utf8_lossy(&oob.stderr)
    );

    // 3. F-08: `$r:gpr64` matches `add x1, x1, #1` and excludes `add sp, sp, #1`.
    let gpr64_hits = bsed(
        tmp.path(),
        &[
            "--asm",
            "--arch",
            "arm64",
            "--section",
            ".text",
            "add $r:gpr64, $r, #1",
            elf_str,
            "--offsets",
        ],
        b"",
        0,
    );
    assert_eq!(gpr64_hits.stdout, b"0x100\n");

    // 4. F-06: `--asm` errors strip synthetic backticks and never suggest register `w1` for immediate `#1`.
    let bad_cls = bsed(
        tmp.path(),
        &["--asm", "--arch", "arm64", "add $r:simdq, $r, #1", elf_str],
        b"",
        2,
    );
    let bad_err = String::from_utf8_lossy(&bad_cls.stderr);
    assert!(
        !bad_err.contains("#w1"),
        "bogus immediate register suggestion: {bad_err}"
    );
    assert!(
        bad_err.contains("--> <command-line>:1:5"),
        "wrong column: {bad_err}"
    );
    assert!(
        bad_err.contains(" 1 | add $r:simdq, $r, #1"),
        "missing clean snippet: {bad_err}"
    );
    assert!(
        !bad_err.contains(" 1 | `add"),
        "leaked synthetic backticks in snippet: {bad_err}"
    );

    // 5. F-07: `bsed fmt` and `bsed fmt --asm` preserve leading and inline comments in order.
    let fmt_asm = bsed(
        tmp.path(),
        &[
            "fmt",
            "--asm",
            "-e",
            "// header\nadd x0, x1, #1 => add x0, x1, #2 // bump\n// tail\n",
        ],
        b"",
        0,
    );
    let fmt_asm_text = String::from_utf8_lossy(&fmt_asm.stdout);
    assert!(
        fmt_asm_text
            .starts_with("// header\nadd x0, x1, #1\n=>\nadd x0, x1, #2 // bump\n// tail\n"),
        "{fmt_asm_text}"
    );

    let fmt_rule = bsed(
        tmp.path(),
        &["fmt", "-e", "// keep at top\n<01> => <02>\n"],
        b"",
        0,
    );
    assert_eq!(
        String::from_utf8_lossy(&fmt_rule.stdout),
        "// keep at top\n<01> => <02>\n"
    );

    // 6. F-02: PC-relative branch targets at `--base 0x401000` across arm32, thumb, riscv64, powerpc64, mips32.
    for (arch, asm_src, expect_target) in [
        ("arm32", "bl .+16", "#0x401010"),
        ("thumb", "bl .+16", "#0x401010"),
        ("riscv64", "jal x0, 0x401010", "0x401010"),
        ("powerpc64", "bl 0x401010", "0x401010"),
        ("mips32", "beq $4, $5, 0x401010", "0x401010"),
    ] {
        let assembled = bsed(
            tmp.path(),
            &[
                "asm", "--arch", arch, "--base", "0x401000", "--raw", asm_src,
            ],
            b"",
            0,
        );
        let dis = bsed(
            tmp.path(),
            &["disasm", "--arch", arch, "--base", "0x401000", "-"],
            &assembled.stdout,
            0,
        );
        let dis_text = String::from_utf8_lossy(&dis.stdout);
        assert!(
            dis_text.contains(expect_target),
            "{arch} disasm at 0x401000 missed `{expect_target}`: {dis_text}"
        );
    }

    // 7. F-10: `bsed dump --section .text --arch` selects slices on universal Mach-O.
    if cfg!(target_os = "macos") && std::path::Path::new("/bin/ls").exists() {
        let d_arm = bsed(
            tmp.path(),
            &[
                "dump",
                "--section",
                ".text",
                "--arch",
                "arm64",
                "-l",
                "8",
                "-p",
                "/bin/ls",
            ],
            b"",
            0,
        );
        let d_x64 = bsed(
            tmp.path(),
            &[
                "dump",
                "--section",
                ".text",
                "--arch",
                "x86_64",
                "-l",
                "8",
                "-p",
                "/bin/ls",
            ],
            b"",
            0,
        );
        assert_eq!(d_arm.stdout.trim_ascii().len(), 16);
        assert_eq!(d_x64.stdout.trim_ascii().len(), 16);
        assert_ne!(d_arm.stdout, d_x64.stdout);
    }
}

#[cfg(feature = "builtin-isa")]
#[test]
fn redirected_stdin_section_streaming_disasm_fmt_macho_aliases_and_asm_diags() {
    use std::process::{Command, Stdio};

    let tmp = tempdir().unwrap();

    // Helper: minimal 64-bit little-endian Mach-O (arm64) with trailing data past __TEXT.
    let build_macho64 = |code: &[u8]| -> Vec<u8> {
        let header_size = 32usize;
        let seg_cmd_size = 72 + 80; // LC_SEGMENT_64 + 1 section_64
        let text_off = 0x400usize;
        let total = 0x2000usize;
        let mut buf = vec![0u8; total];
        // mach_header_64: MH_MAGIC_64, CPU_TYPE_ARM64, CPU_SUBTYPE_ARM64_ALL, MH_EXECUTE, ncmds=1
        buf[0..4].copy_from_slice(&0xfeed_facfu32.to_le_bytes());
        buf[4..8].copy_from_slice(&0x0100_000cu32.to_le_bytes());
        buf[8..12].copy_from_slice(&0u32.to_le_bytes());
        buf[12..16].copy_from_slice(&2u32.to_le_bytes());
        buf[16..20].copy_from_slice(&1u32.to_le_bytes());
        buf[20..24].copy_from_slice(&(seg_cmd_size as u32).to_le_bytes());
        // LC_SEGMENT_64 (0x19)
        let mut o = header_size;
        buf[o..o + 4].copy_from_slice(&0x19u32.to_le_bytes());
        buf[o + 4..o + 8].copy_from_slice(&(seg_cmd_size as u32).to_le_bytes());
        buf[o + 8..o + 14].copy_from_slice(b"__TEXT");
        buf[o + 24..o + 32].copy_from_slice(&0x1_0000_0000u64.to_le_bytes()); // vmaddr
        buf[o + 32..o + 40].copy_from_slice(&0x1000u64.to_le_bytes()); // vmsize
        buf[o + 40..o + 48].copy_from_slice(&0u64.to_le_bytes()); // fileoff
        buf[o + 48..o + 56].copy_from_slice(&0x1000u64.to_le_bytes()); // filesize
        buf[o + 64..o + 68].copy_from_slice(&1u32.to_le_bytes()); // nsects
        o += 72;
        // section_64: __text in __TEXT
        buf[o..o + 6].copy_from_slice(b"__text");
        buf[o + 16..o + 22].copy_from_slice(b"__TEXT");
        buf[o + 32..o + 40].copy_from_slice(&(0x1_0000_0000u64 + text_off as u64).to_le_bytes());
        buf[o + 40..o + 48].copy_from_slice(&(code.len() as u64).to_le_bytes());
        buf[o + 48..o + 52].copy_from_slice(&(text_off as u32).to_le_bytes());
        buf[o + 52..o + 56].copy_from_slice(&2u32.to_le_bytes());
        buf[text_off..text_off + code.len()].copy_from_slice(code);
        buf[0x1ff0..0x1ff8].copy_from_slice(b"TRAILER!");
        buf
    };

    let code = [
        0x21, 0x04, 0x00, 0x91, // add x1, x1, #1
        0xc0, 0x03, 0x5f, 0xd6, // ret
    ];
    let macho = build_macho64(&code);
    let macho_path = tmp.path().join("prog.macho");
    fs::write(&macho_path, &macho).unwrap();

    // 1. AUD-01: `patch --section` and `run --section` must produce byte-identical output
    // across file path, piped stdin, and seekable redirected regular-file stdin (`< file`).
    let expected_patch = bsed(
        tmp.path(),
        &[
            "patch",
            "--asm",
            "--section",
            ".text",
            "--find",
            "add x1, x1, #1",
            "--replace",
            "add x1, x1, #2",
            macho_path.to_str().unwrap(),
            "-o",
            "-",
        ],
        b"",
        0,
    )
    .stdout;
    assert_eq!(expected_patch.len(), macho.len());
    assert_eq!(&expected_patch[0..4], &0xfeed_facfu32.to_le_bytes());
    assert_eq!(&expected_patch[0x400..0x404], &[0x21, 0x08, 0x00, 0x91]);

    let piped_patch = bsed(
        tmp.path(),
        &[
            "patch",
            "--asm",
            "--section",
            ".text",
            "--find",
            "add x1, x1, #1",
            "--replace",
            "add x1, x1, #2",
            "-",
            "-o",
            "-",
        ],
        &macho,
        0,
    )
    .stdout;
    assert_eq!(piped_patch, expected_patch);

    let redir_patch = Command::new(env!("CARGO_BIN_EXE_bsed"))
        .current_dir(tmp.path())
        .args([
            "patch",
            "--asm",
            "--section",
            ".text",
            "--find",
            "add x1, x1, #1",
            "--replace",
            "add x1, x1, #2",
            "-",
            "-o",
            "-",
        ])
        .stdin(Stdio::from(fs::File::open(&macho_path).unwrap()))
        .output()
        .unwrap();
    assert!(
        redir_patch.status.success(),
        "redirected stdin patch failed: {}",
        String::from_utf8_lossy(&redir_patch.stderr)
    );
    assert_eq!(redir_patch.stdout, expected_patch);

    let redir_run = Command::new(env!("CARGO_BIN_EXE_bsed"))
        .current_dir(tmp.path())
        .args([
            "run",
            "--asm",
            "--section",
            ".text",
            "-e",
            "add x1, x1, #1 => add x1, x1, #2",
            "-",
            "-o",
            "-",
        ])
        .stdin(Stdio::from(fs::File::open(&macho_path).unwrap()))
        .output()
        .unwrap();
    assert!(
        redir_run.status.success(),
        "redirected stdin run failed: {}",
        String::from_utf8_lossy(&redir_run.stderr)
    );
    assert_eq!(redir_run.stdout, expected_patch);

    // Also test `-i --section` single-fd in-place rewrite on a copy.
    let inplace_path = tmp.path().join("inplace.macho");
    fs::write(&inplace_path, &macho).unwrap();
    bsed(
        tmp.path(),
        &[
            "patch",
            "--asm",
            "--section",
            ".text",
            "--find",
            "add x1, x1, #1",
            "--replace",
            "add x1, x1, #2",
            "-i",
            inplace_path.to_str().unwrap(),
        ],
        b"",
        0,
    );
    assert_eq!(fs::read(&inplace_path).unwrap(), expected_patch);

    // 2. AUD-02: Streaming `disasm` across > 64 KiB chunk boundary on piped stdin and bounded `-n`.
    let mut big_stream = Vec::with_capacity(80 * 1024);
    for _ in 0..(80 * 1024 / 4) {
        big_stream.extend_from_slice(&[0x1f, 0x20, 0x03, 0xd5]); // nop
    }
    big_stream[70_000..70_004].copy_from_slice(&[0x21, 0x04, 0x00, 0x91]);
    let dis_stream = bsed(
        tmp.path(),
        &["disasm", "--arch", "arm64", "-s", "69996", "-n", "3", "-"],
        &big_stream,
        0,
    );
    let dis_stream_text = String::from_utf8_lossy(&dis_stream.stdout);
    assert!(
        dis_stream_text.contains("add x1, x1, #1") && dis_stream_text.lines().count() == 3,
        "{dis_stream_text}"
    );

    // 3. AUD-03: `bsed fmt` idempotence for shebangs (library, pattern, space-shebang),
    // `--asm --kind pattern` comments, and multiline `{ ... }` packets.
    for (args, input, expect_prefix) in [
        (
            vec!["fmt", "--kind", "library", "-"],
            "#!/usr/bin/env -S bsed\npattern p = <aa>\n",
            "#!/usr/bin/env -S bsed\npattern p =\n",
        ),
        (
            vec!["fmt", "--kind", "library", "-"],
            "#! /usr/bin/env bsed\npattern p = <aa>\n",
            "#! /usr/bin/env bsed\npattern p =\n",
        ),
        (
            vec!["fmt", "--kind", "pattern", "-"],
            "#! /usr/bin/env bsed\n<aa bb>\n",
            "#! /usr/bin/env bsed\n<AA BB>\n",
        ),
        (
            vec!["fmt", "--asm", "--kind", "pattern", "-"],
            "// keep me\nadd x0, x1, #1 // inline\nret\n",
            "// keep me\nadd x0, x1, #1 // inline\nret\n",
        ),
    ] {
        let pass1 = bsed(tmp.path(), &args, input.as_bytes(), 0).stdout;
        let p1_text = String::from_utf8_lossy(&pass1);
        assert!(p1_text.starts_with(expect_prefix), "pass1:\n{p1_text}");
        assert!(!p1_text.contains("/// "), "corrupted shebang:\n{p1_text}");
        assert!(
            !p1_text.contains("// /usr/bin/env"),
            "duplicated shebang:\n{p1_text}"
        );
        let pass2 = bsed(tmp.path(), &args, &pass1, 0).stdout;
        assert_eq!(pass1, pass2, "non-idempotent fmt for {args:?}:\n{p1_text}");
    }

    // Multiline ARM64 `--asm` rule with leading/inline/trailing comments formats idempotently.
    let multiline_asm =
        "// before\nadd x0, x1, #1 // first\nret\n=>\nadd x0, x1, #2 // bumped\nret\n// after\n";
    let m1 = bsed(tmp.path(), &["fmt", "--asm", "-e", multiline_asm], b"", 0).stdout;
    assert_eq!(String::from_utf8_lossy(&m1), multiline_asm);
    let m2 = bsed(
        tmp.path(),
        &["fmt", "--asm", "-e", &String::from_utf8_lossy(&m1)],
        b"",
        0,
    )
    .stdout;
    assert_eq!(m1, m2);

    // 4. AUD-05 + Security: Universal Mach-O accepts `x86-64` alias, deduplicates slice list,
    // and malformed ELF section exceeding file size fails closed.
    if cfg!(target_os = "macos") && std::path::Path::new("/bin/ls").exists() {
        let d_hyphen = bsed(
            tmp.path(),
            &[
                "dump",
                "--section",
                ".text",
                "--arch",
                "x86-64",
                "-l",
                "4",
                "-p",
                "/bin/ls",
            ],
            b"",
            0,
        );
        assert_eq!(d_hyphen.stdout.trim_ascii().len(), 8);

        let bad_slice = bsed(
            tmp.path(),
            &[
                "dump",
                "--section",
                ".text",
                "--arch",
                "riscv64",
                "-l",
                "4",
                "/bin/ls",
            ],
            b"",
            2,
        );
        let bad_slice_err = String::from_utf8_lossy(&bad_slice.stderr);
        assert!(
            !bad_slice_err.contains("arm64, arm64"),
            "duplicate slice names: {bad_slice_err}"
        );
    }

    // Malformed ELF64 with sh_size = u64::MAX must fail closed rather than silently clamping.
    let mut bad_elf = vec![0u8; 0x300];
    let shstr = b"\0.shstrtab\0.text\0";
    bad_elf[0..4].copy_from_slice(b"\x7fELF");
    bad_elf[4] = 2;
    bad_elf[5] = 1;
    bad_elf[6] = 1;
    bad_elf[16..18].copy_from_slice(&2u16.to_le_bytes());
    bad_elf[18..20].copy_from_slice(&183u16.to_le_bytes());
    bad_elf[20..24].copy_from_slice(&1u32.to_le_bytes());
    bad_elf[40..48].copy_from_slice(&0x180u64.to_le_bytes());
    bad_elf[52..54].copy_from_slice(&64u16.to_le_bytes());
    bad_elf[58..60].copy_from_slice(&64u16.to_le_bytes());
    bad_elf[60..62].copy_from_slice(&3u16.to_le_bytes());
    bad_elf[62..64].copy_from_slice(&1u16.to_le_bytes());
    bad_elf[0x140..0x140 + shstr.len()].copy_from_slice(shstr);
    // section 1: .shstrtab
    let s1 = 0x180 + 64;
    bad_elf[s1..s1 + 4].copy_from_slice(&1u32.to_le_bytes());
    bad_elf[s1 + 4..s1 + 8].copy_from_slice(&3u32.to_le_bytes());
    bad_elf[s1 + 24..s1 + 32].copy_from_slice(&0x140u64.to_le_bytes());
    bad_elf[s1 + 32..s1 + 40].copy_from_slice(&(shstr.len() as u64).to_le_bytes());
    // section 2: .text with sh_size = u64::MAX
    let s2 = 0x180 + 128;
    bad_elf[s2..s2 + 4].copy_from_slice(&11u32.to_le_bytes());
    bad_elf[s2 + 4..s2 + 8].copy_from_slice(&1u32.to_le_bytes());
    bad_elf[s2 + 24..s2 + 32].copy_from_slice(&0x100u64.to_le_bytes());
    bad_elf[s2 + 32..s2 + 40].copy_from_slice(&u64::MAX.to_le_bytes());
    let bad_elf_path = tmp.path().join("overflow.elf");
    fs::write(&bad_elf_path, &bad_elf).unwrap();
    let overflow_out = bsed(
        tmp.path(),
        &[
            "dump",
            "--section",
            ".text",
            "-l",
            "4",
            bad_elf_path.to_str().unwrap(),
        ],
        b"",
        2,
    );
    let overflow_err = String::from_utf8_lossy(&overflow_out.stderr);
    assert!(
        overflow_err.contains("exceeds container bounds"),
        "corrupt section should fail closed: {overflow_err}"
    );

    // 5. AUD-06: `--asm` rule without `--arch` having emitted `:class` error must pinpoint RHS
    // without synthetic backticks or 34-arch spam, and commented lines must not shadow line 2.
    let rhs_err = bsed(
        tmp.path(),
        &[
            "check",
            "--asm",
            "-e",
            "add x1, x1, #1 => add $r:simdq, $r, #1",
        ],
        b"",
        2,
    );
    let rhs_text = String::from_utf8_lossy(&rhs_err.stderr);
    assert!(
        !rhs_text.contains("34 architectures checked"),
        "should not dump 34 architectures: {rhs_text}"
    );
    assert!(
        !rhs_text.contains("`add x1, x1, #1`"),
        "leaked synthetic backticks: {rhs_text}"
    );
    assert!(
        !rhs_text.contains("invalid assembly atom: emitted"),
        "double-wrapped invalid assembly atom: {rhs_text}"
    );
    assert!(
        rhs_text.contains("--> <command-line>:1:19"),
        "should pinpoint RHS atom: {rhs_text}"
    );

    let comment_shadow = bsed(
        tmp.path(),
        &[
            "check",
            "--asm",
            "--arch",
            "x86_64",
            "--kind",
            "pattern",
            "-e",
            "// add $r:gpr99, 1\nadd $r:gpr99, 1",
        ],
        b"",
        2,
    );
    let comment_text = String::from_utf8_lossy(&comment_shadow.stderr);
    assert!(
        comment_text.contains("--> <command-line>:2:8"),
        "should pinpoint line 2, not line 1 comment: {comment_text}"
    );

    // 6. AUD-P2-05: Multi-instruction `patch --asm` preserves `;` separators and pinpoints RHS line 3.
    let multi_patch_err = bsed(
        tmp.path(),
        &[
            "patch",
            "--asm",
            "--arch",
            "x86_64",
            "--find",
            "add $r:gpr32, 1; add $r, 2",
            "--replace",
            "add $r:gpr32, 1; add $r, 2",
            macho_path.to_str().unwrap(),
        ],
        b"",
        2,
    );
    let multi_text = String::from_utf8_lossy(&multi_patch_err.stderr);
    assert!(
        multi_text.contains("--> <command-line>:3:1"),
        "multi-insn patch RHS error must pinpoint line 3, not line 1: {multi_text}"
    );
    assert!(
        multi_text.contains(" 3 | add $r:gpr32, 1; add $r, 2"),
        "multi-insn patch snippet must keep `;` separator: {multi_text}"
    );

    // 7. AUD-P2-04: `bsed fmt` preserves `///` comments in rules and patterns idempotently.
    for (args, input, expected) in [
        (
            vec!["fmt", "-e", "/// rule head\n<01> => <02>\n/// rule tail\n"],
            "",
            "/// rule head\n<01> => <02>\n/// rule tail\n",
        ),
        (
            vec!["fmt", "--kind", "pattern", "-e", "/// pat head\n<aa bb>\n"],
            "",
            "/// pat head\n<AA BB>\n",
        ),
    ] {
        let p1 = bsed(tmp.path(), &args, input.as_bytes(), 0).stdout;
        assert_eq!(String::from_utf8_lossy(&p1), expected);
        let check_args = if args.contains(&"pattern") {
            vec!["fmt", "--kind", "pattern", "-"]
        } else {
            vec!["fmt", "-"]
        };
        let p2 = bsed(tmp.path(), &check_args, &p1, 0).stdout;
        assert_eq!(p1, p2);
    }

    // 8. AUD-P0-01: macOS APFS transparent-compressed (`UF_COMPRESSED`) binaries like `/bin/ls`
    // must never be misclassified as sparse holes by `SEEK_DATA` -> `ENXIO`.
    #[cfg(target_vendor = "apple")]
    if std::path::Path::new("/bin/ls").exists() {
        let original = fs::read("/bin/ls").unwrap();
        let magic_spaced = format!(
            "{:02x} {:02x} {:02x} {:02x}",
            original[0], original[1], original[2], original[3]
        );
        let magic_compact = format!(
            "{:02x}{:02x}{:02x}{:02x}",
            original[0], original[1], original[2], original[3]
        );
        let copy_run = tmp.path().join("ls_run_copy");
        bsed(
            tmp.path(),
            &[
                "run",
                "-e",
                &format!("@0 <{magic_spaced}> => <{magic_spaced}>"),
                "/bin/ls",
                "-o",
                copy_run.to_str().unwrap(),
            ],
            b"",
            0,
        );
        assert_eq!(
            fs::read(&copy_run).unwrap(),
            original,
            "bsed run corrupted APFS UF_COMPRESSED file /bin/ls"
        );

        let copy_at = tmp.path().join("ls_at_copy");
        bsed(
            tmp.path(),
            &[
                "patch",
                "/bin/ls",
                "--at",
                "0",
                "--expect-bytes",
                &magic_compact,
                "--replace",
                &magic_compact,
                "-o",
                copy_at.to_str().unwrap(),
            ],
            b"",
            0,
        );
        assert_eq!(
            fs::read(&copy_at).unwrap(),
            original,
            "bsed patch --at corrupted APFS UF_COMPRESSED file /bin/ls"
        );

        let uncomp = tmp.path().join("ls_uncompressed");
        fs::write(&uncomp, &original).unwrap();
        let direct_preview = bsed(
            tmp.path(),
            &[
                "patch",
                "--asm",
                "--section",
                ".text",
                "--arch",
                "arm64",
                "--find",
                "ret",
                "--replace",
                "nop",
                "--all",
                "/bin/ls",
            ],
            b"",
            0,
        );
        let uncomp_preview = bsed(
            tmp.path(),
            &[
                "patch",
                "--asm",
                "--section",
                ".text",
                "--arch",
                "arm64",
                "--find",
                "ret",
                "--replace",
                "nop",
                "--all",
                uncomp.to_str().unwrap(),
            ],
            b"",
            0,
        );
        assert_eq!(
            String::from_utf8_lossy(&direct_preview.stdout)
                .lines()
                .count(),
            String::from_utf8_lossy(&uncomp_preview.stdout)
                .lines()
                .count(),
            "patch --section on APFS UF_COMPRESSED /bin/ls diverged from uncompressed copy"
        );
    }

    // 9. F-01: eBPF capture rewrites preserve 64-bit `GPR` vs 32-bit `GPR32` vs immediate classes.
    for arch in ["bpfel", "bpfeb"] {
        let r0_imm = bsed(
            tmp.path(),
            &["asm", "--arch", arch, "--raw", "r0 = 1"],
            b"",
            0,
        )
        .stdout;
        let patched_r0 = bsed(
            tmp.path(),
            &[
                "patch",
                "-",
                "--asm",
                "--arch",
                arch,
                "--find",
                "$d:GPR = 1",
                "--replace",
                "$d = 2",
                "-o",
                "-",
            ],
            &r0_imm,
            0,
        )
        .stdout;
        let expected_r0 = bsed(
            tmp.path(),
            &["asm", "--arch", arch, "--raw", "r0 = 2"],
            b"",
            0,
        )
        .stdout;
        assert_eq!(patched_r0, expected_r0, "{arch} GPR=imm corrupted class");

        let r0_r1 = bsed(
            tmp.path(),
            &["asm", "--arch", arch, "--raw", "r0 = r1"],
            b"",
            0,
        )
        .stdout;
        let identity = bsed(
            tmp.path(),
            &[
                "patch",
                "-",
                "--asm",
                "--arch",
                arch,
                "--find",
                "$d = $s",
                "--replace",
                "$d = $s",
                "-o",
                "-",
            ],
            &r0_r1,
            0,
        )
        .stdout;
        assert_eq!(
            identity, r0_r1,
            "{arch} identity $d=$s corrupted register to immediate"
        );

        let add_rr = bsed(
            tmp.path(),
            &["asm", "--arch", arch, "--raw", "r0 += r1"],
            b"",
            0,
        )
        .stdout;
        let sub_rr = bsed(
            tmp.path(),
            &[
                "patch",
                "-",
                "--asm",
                "--arch",
                arch,
                "--find",
                "$d:GPR += $s:GPR",
                "--replace",
                "$d -= $s",
                "-o",
                "-",
            ],
            &add_rr,
            0,
        )
        .stdout;
        let expected_sub = bsed(
            tmp.path(),
            &["asm", "--arch", arch, "--raw", "r0 -= r1"],
            b"",
            0,
        )
        .stdout;
        assert_eq!(
            sub_rr, expected_sub,
            "{arch} $d:GPR += $s:GPR => $d -= $s corrupted class"
        );
    }

    // 10. F-03: 32-bit x86 `call`/`jmp` below 0x10000 emit native 32-bit `e8`/`e9`, not 16-bit `66 e8`/`66 e9`.
    let x86_call = bsed(
        tmp.path(),
        &["asm", "--arch", "x86", "--base", "0x1000", "call 0x1020"],
        b"",
        0,
    );
    assert_eq!(
        String::from_utf8_lossy(&x86_call.stdout).trim(),
        "e81b000000"
    );
    let x86_jmp = bsed(
        tmp.path(),
        &["asm", "--arch", "x86", "--base", "0x1000", "jmp 0x1120"],
        b"",
        0,
    );
    assert_eq!(
        String::from_utf8_lossy(&x86_jmp.stdout).trim(),
        "e91b010000"
    );

    // 11. F-04: bare-hex rule hints cover digit-leading and compact hex, and `--emit` does not duplicate LHS headlines.
    for (expr, want) in [
        ("90 90 => c3 c3", "<90 90> => <c3 c3>"),
        ("deadbeef => cafebabe", "<de ad be ef> => <ca fe ba be>"),
    ] {
        let out = bsed(tmp.path(), &["check", "-e", expr], b"", 2);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains(want),
            "missing bare-hex hint `{want}`: {stderr}"
        );
    }
    let bad_emit = bsed(
        tmp.path(),
        &[
            "patch",
            "--asm",
            "--find",
            "notarealinsn r99",
            "--emit",
            "<90>",
            macho_path.to_str().unwrap(),
        ],
        b"",
        2,
    );
    let bad_emit_err = String::from_utf8_lossy(&bad_emit.stderr);
    assert!(
        !bad_emit_err.contains("--emit also failed as assembly"),
        "duplicated LHS error headline on native --emit: {bad_emit_err}"
    );

    // 12. AUD4-01: eBPF `wN = wM` captures `GPR32` (never coerces 32-bit to 64-bit `rN`) on bpfel & bpfeb.
    for arch in ["bpfel", "bpfeb"] {
        let w1_w2 = bsed(
            tmp.path(),
            &["asm", "--arch", arch, "--raw", "w1 = w2"],
            b"",
            0,
        )
        .stdout;
        let add_w = bsed(
            tmp.path(),
            &[
                "run",
                "--asm",
                "--arch",
                arch,
                "-e",
                "$d = $s => $d += $s",
                "-o",
                "-",
                "-",
            ],
            &w1_w2,
            0,
        )
        .stdout;
        let expect_add_w = bsed(
            tmp.path(),
            &["asm", "--arch", arch, "--raw", "w1 += w2"],
            b"",
            0,
        )
        .stdout;
        assert_eq!(
            add_w, expect_add_w,
            "{arch} w1=w2 => $d+=$s coerced to 64-bit"
        );

        let imm_w = bsed(
            tmp.path(),
            &[
                "run",
                "--asm",
                "--arch",
                arch,
                "-e",
                "$d = $s => $d = 2",
                "-o",
                "-",
                "-",
            ],
            &w1_w2,
            0,
        )
        .stdout;
        let expect_imm_w = bsed(
            tmp.path(),
            &["asm", "--arch", arch, "--raw", "w1 = 2"],
            b"",
            0,
        )
        .stdout;
        assert_eq!(
            imm_w, expect_imm_w,
            "{arch} w1=w2 => $d=2 coerced to 64-bit"
        );

        let w1_imm = bsed(
            tmp.path(),
            &["asm", "--arch", arch, "--raw", "w1 = 1"],
            b"",
            0,
        )
        .stdout;
        // Mixing 32-bit captured `$d` with 64-bit `r2` has no legal eBPF form and must fail closed.
        bsed(
            tmp.path(),
            &[
                "run",
                "--asm",
                "--arch",
                arch,
                "-e",
                "$d = 1 => $d += r2",
                "-",
            ],
            &w1_imm,
            2,
        );
    }

    // 13. AUD4-02: `bsed run --json` relocation preview using container `.symtab` symbols
    // replays cleanly in `bsed apply --checked` and `bsed apply --checked --reverse`.
    {
        let mut sym_elf = vec![0u8; 0x500];
        let shstr = b"\0.shstrtab\0.text\0.symtab\0.strtab\0";
        let strtab = b"\0target_fn\0";
        let text_off = 0x100usize;
        let shstr_off = 0x140usize;
        let strtab_off = 0x180usize;
        let symtab_off = 0x1c0usize;
        let shoff = 0x240usize;
        // ELF64 little-endian ARM64 header
        sym_elf[0..4].copy_from_slice(b"\x7fELF");
        sym_elf[4] = 2;
        sym_elf[5] = 1;
        sym_elf[6] = 1;
        sym_elf[16..18].copy_from_slice(&2u16.to_le_bytes());
        sym_elf[18..20].copy_from_slice(&183u16.to_le_bytes());
        sym_elf[20..24].copy_from_slice(&1u32.to_le_bytes());
        sym_elf[40..48].copy_from_slice(&(shoff as u64).to_le_bytes());
        sym_elf[52..54].copy_from_slice(&64u16.to_le_bytes());
        sym_elf[58..60].copy_from_slice(&64u16.to_le_bytes());
        sym_elf[60..62].copy_from_slice(&5u16.to_le_bytes()); // 5 sections
        sym_elf[62..64].copy_from_slice(&1u16.to_le_bytes()); // .shstrtab is index 1
        // .text: `bl .+0` (`00 00 00 94`), `ret` (`c0 03 5f d6`)
        sym_elf[text_off..text_off + 8]
            .copy_from_slice(&[0x00, 0x00, 0x00, 0x94, 0xc0, 0x03, 0x5f, 0xd6]);
        sym_elf[shstr_off..shstr_off + shstr.len()].copy_from_slice(shstr);
        sym_elf[strtab_off..strtab_off + strtab.len()].copy_from_slice(strtab);
        // .symtab: entry 0 = null (24B), entry 1 = `target_fn` at VMA 0x401004 (STB_GLOBAL|STT_FUNC = 0x12)
        let sym1 = symtab_off + 24;
        sym_elf[sym1..sym1 + 4].copy_from_slice(&1u32.to_le_bytes()); // st_name -> "target_fn"
        sym_elf[sym1 + 4] = 0x12; // st_info
        sym_elf[sym1 + 6..sym1 + 8].copy_from_slice(&2u16.to_le_bytes()); // st_shndx = .text
        sym_elf[sym1 + 8..sym1 + 16].copy_from_slice(&0x401004u64.to_le_bytes()); // st_value
        sym_elf[sym1 + 16..sym1 + 24].copy_from_slice(&4u64.to_le_bytes()); // st_size
        // Section headers (64 bytes each): 0=NULL, 1=.shstrtab, 2=.text, 3=.symtab, 4=.strtab
        let write_shdr = |buf: &mut [u8],
                          idx: usize,
                          name: u32,
                          kind: u32,
                          flags: u64,
                          addr: u64,
                          off: u64,
                          size: u64,
                          link: u32,
                          info: u32,
                          align: u64,
                          entsize: u64| {
            let s = shoff + idx * 64;
            buf[s..s + 4].copy_from_slice(&name.to_le_bytes());
            buf[s + 4..s + 8].copy_from_slice(&kind.to_le_bytes());
            buf[s + 8..s + 16].copy_from_slice(&flags.to_le_bytes());
            buf[s + 16..s + 24].copy_from_slice(&addr.to_le_bytes());
            buf[s + 24..s + 32].copy_from_slice(&off.to_le_bytes());
            buf[s + 32..s + 40].copy_from_slice(&size.to_le_bytes());
            buf[s + 40..s + 44].copy_from_slice(&link.to_le_bytes());
            buf[s + 44..s + 48].copy_from_slice(&info.to_le_bytes());
            buf[s + 48..s + 56].copy_from_slice(&align.to_le_bytes());
            buf[s + 56..s + 64].copy_from_slice(&entsize.to_le_bytes());
        };
        write_shdr(
            &mut sym_elf,
            1,
            1,
            3,
            0,
            0,
            shstr_off as u64,
            shstr.len() as u64,
            0,
            0,
            1,
            0,
        );
        write_shdr(
            &mut sym_elf,
            2,
            11,
            1,
            6,
            0x401000,
            text_off as u64,
            8,
            0,
            0,
            4,
            0,
        );
        write_shdr(
            &mut sym_elf,
            3,
            17,
            2,
            0,
            0,
            symtab_off as u64,
            48,
            4,
            1,
            8,
            24,
        );
        write_shdr(
            &mut sym_elf,
            4,
            25,
            3,
            0,
            0,
            strtab_off as u64,
            strtab.len() as u64,
            0,
            0,
            1,
            0,
        );

        let sym_path = tmp.path().join("sym_reloc.elf");
        fs::write(&sym_path, &sym_elf).unwrap();
        let preview = bsed(
            tmp.path(),
            &[
                "run",
                "--section",
                ".text",
                "--base",
                "0x400f00",
                "-e",
                "<00 00 00 94> => relocate arm64 { relocate rel26x4 dst `bl $dst` symbol(\"elf\", \"target_fn\"); }",
                "--json",
                sym_path.to_str().unwrap(),
            ],
            b"",
            0,
        )
        .stdout;
        let patch_json = tmp.path().join("sym_reloc.json");
        fs::write(&patch_json, &preview).unwrap();

        let patched_path = tmp.path().join("sym_reloc_out.elf");
        bsed(
            tmp.path(),
            &[
                "apply",
                "--checked",
                sym_path.to_str().unwrap(),
                "-f",
                patch_json.to_str().unwrap(),
                "-o",
                patched_path.to_str().unwrap(),
            ],
            b"",
            0,
        );
        let patched_bytes = fs::read(&patched_path).unwrap();
        assert_eq!(
            &patched_bytes[text_off..text_off + 4],
            &[0x01, 0x00, 0x00, 0x94]
        );

        let reversed_path = tmp.path().join("sym_reloc_rev.elf");
        bsed(
            tmp.path(),
            &[
                "apply",
                "--checked",
                "--reverse",
                patched_path.to_str().unwrap(),
                "-f",
                patch_json.to_str().unwrap(),
                "-o",
                reversed_path.to_str().unwrap(),
            ],
            b"",
            0,
        );
        assert_eq!(fs::read(&reversed_path).unwrap(), sym_elf);
        // 13b. F-04: stdin relocation fallback without `--section` (both piped & redirected),
        // redirected-stdin `disasm` VMA, and non-`--section` `search --disasm` VMA.
        let pipe_reloc = bsed(
            tmp.path(),
            &[
                "run",
                "--base",
                "0x400f00",
                "-e",
                "<00 00 00 94> => relocate arm64 { relocate rel26x4 dst `bl $dst` symbol(\"elf\", \"target_fn\"); }",
                "-o",
                "-",
                "-",
            ],
            &sym_elf,
            0,
        )
        .stdout;
        assert_eq!(
            &pipe_reloc[text_off..text_off + 4],
            &[0x01, 0x00, 0x00, 0x94],
            "piped stdin relocation without --section must resolve container symbols"
        );

        let redir_reloc = Command::new(env!("CARGO_BIN_EXE_bsed"))
            .current_dir(tmp.path())
            .args([
                "run",
                "--base",
                "0x400f00",
                "-e",
                "<00 00 00 94> => relocate arm64 { relocate rel26x4 dst `bl $dst` symbol(\"elf\", \"target_fn\"); }",
                "-o",
                "-",
                "-",
            ])
            .stdin(Stdio::from(fs::File::open(&sym_path).unwrap()))
            .output()
            .unwrap();
        assert_eq!(
            redir_reloc.status.code(),
            Some(0),
            "redirected stdin relocation failed: {}",
            String::from_utf8_lossy(&redir_reloc.stderr)
        );
        assert_eq!(
            &redir_reloc.stdout[text_off..text_off + 4],
            &[0x01, 0x00, 0x00, 0x94],
            "redirected stdin relocation without --section must resolve container symbols"
        );

        // Redirected seekable stdin `disasm` must resolve container VMA just like a path.
        let file_disasm = bsed(
            tmp.path(),
            &[
                "disasm",
                "-s",
                "0x100",
                "-n",
                "2",
                sym_path.to_str().unwrap(),
            ],
            b"",
            0,
        )
        .stdout;
        let redir_disasm = Command::new(env!("CARGO_BIN_EXE_bsed"))
            .current_dir(tmp.path())
            .args(["disasm", "-s", "0x100", "-n", "2", "-"])
            .stdin(Stdio::from(fs::File::open(&sym_path).unwrap()))
            .output()
            .unwrap();
        assert_eq!(redir_disasm.status.code(), Some(0));
        assert_eq!(
            String::from_utf8_lossy(&redir_disasm.stdout),
            String::from_utf8_lossy(&file_disasm),
            "redirected stdin disasm VMA must match file path"
        );
        assert!(
            String::from_utf8_lossy(&redir_disasm.stdout).contains("00401000:"),
            "redirected stdin disasm should display VMA 00401000: {}",
            String::from_utf8_lossy(&redir_disasm.stdout)
        );

        // `search --disasm` without `--section` must resolve VMA for PC-relative targets.
        let search_vma = bsed(
            tmp.path(),
            &[
                "search",
                "--disasm",
                "--asm",
                "bl $t",
                sym_path.to_str().unwrap(),
            ],
            b"",
            0,
        )
        .stdout;
        let search_vma_text = String::from_utf8_lossy(&search_vma);
        assert!(
            search_vma_text.contains("0x401000"),
            "non-section search --disasm should resolve VMA target: {search_vma_text}"
        );
    }

    // 13c. F-02: Universal Mach-O `relocate x86_64` without `--arch` selects the x86_64 slice's
    // symbols (never the host arm64 slice), records `"arch": "x86_64"` in checked JSON, replays
    // via `apply --checked`, and fails closed when the requested relocation slice is absent.
    {
        let build_macho64_with_sym = |cputype: u32, cpusubtype: u32, text: &[u8], sym_addr: u64| {
            // Layout: header(32) + LC_SEGMENT_64(72+80=152) + LC_SYMTAB(24) = 208 (0xd0)
            // text @ 0xd0 (16B), symtab @ 0xe0 (16B = 1 nlist_64), strtab @ 0xf0 ("\0_target\0")
            let text_off: u32 = 0xd0;
            let symoff: u32 = 0xe0;
            let stroff: u32 = 0xf0;
            let strtab = b"\0_target\0";
            let mut buf = vec![0u8; stroff as usize + strtab.len()];
            // mach_header_64
            buf[0..4].copy_from_slice(&0xfeed_facf_u32.to_le_bytes());
            buf[4..8].copy_from_slice(&cputype.to_le_bytes());
            buf[8..12].copy_from_slice(&cpusubtype.to_le_bytes());
            buf[12..16].copy_from_slice(&2u32.to_le_bytes()); // MH_EXECUTE
            buf[16..20].copy_from_slice(&2u32.to_le_bytes()); // ncmds = 2
            buf[20..24].copy_from_slice(&(152u32 + 24u32).to_le_bytes());
            // LC_SEGMENT_64 at 32
            let seg = 32usize;
            buf[seg..seg + 4].copy_from_slice(&0x19u32.to_le_bytes());
            buf[seg + 4..seg + 8].copy_from_slice(&152u32.to_le_bytes());
            buf[seg + 8..seg + 14].copy_from_slice(b"__TEXT");
            buf[seg + 24..seg + 32].copy_from_slice(&0x1_0000_0000u64.to_le_bytes()); // vmaddr
            buf[seg + 32..seg + 40].copy_from_slice(&0x1000u64.to_le_bytes()); // vmsize
            buf[seg + 40..seg + 48].copy_from_slice(&0u64.to_le_bytes()); // fileoff
            let filesize = buf.len() as u64;
            buf[seg + 48..seg + 56].copy_from_slice(&filesize.to_le_bytes()); // filesize
            buf[seg + 56..seg + 60].copy_from_slice(&5u32.to_le_bytes());
            buf[seg + 60..seg + 64].copy_from_slice(&5u32.to_le_bytes());
            buf[seg + 64..seg + 68].copy_from_slice(&1u32.to_le_bytes()); // nsects = 1
            // section_64 at 32 + 72 = 104
            let sec = seg + 72;
            buf[sec..sec + 6].copy_from_slice(b"__text");
            buf[sec + 16..sec + 22].copy_from_slice(b"__TEXT");
            buf[sec + 32..sec + 40]
                .copy_from_slice(&(0x1_0000_0000u64 + u64::from(text_off)).to_le_bytes());
            buf[sec + 40..sec + 48].copy_from_slice(&(text.len() as u64).to_le_bytes());
            buf[sec + 48..sec + 52].copy_from_slice(&text_off.to_le_bytes());
            buf[sec + 52..sec + 56].copy_from_slice(&2u32.to_le_bytes());
            buf[sec + 64..sec + 68].copy_from_slice(&0x8000_0400u32.to_le_bytes());
            // LC_SYMTAB at 32 + 152 = 184
            let st = 184usize;
            buf[st..st + 4].copy_from_slice(&0x2u32.to_le_bytes()); // LC_SYMTAB
            buf[st + 4..st + 8].copy_from_slice(&24u32.to_le_bytes());
            buf[st + 8..st + 12].copy_from_slice(&symoff.to_le_bytes());
            buf[st + 12..st + 16].copy_from_slice(&1u32.to_le_bytes()); // nsyms = 1
            buf[st + 16..st + 20].copy_from_slice(&stroff.to_le_bytes());
            buf[st + 20..st + 24].copy_from_slice(&(strtab.len() as u32).to_le_bytes());
            // .text bytes
            buf[text_off as usize..text_off as usize + text.len()].copy_from_slice(text);
            // nlist_64 at symoff: n_strx=1, n_type=0x0f (N_SECT|N_EXT), n_sect=1, n_desc=0, n_value=sym_addr
            let n = symoff as usize;
            buf[n..n + 4].copy_from_slice(&1u32.to_le_bytes());
            buf[n + 4] = 0x0f;
            buf[n + 5] = 1;
            buf[n + 8..n + 16].copy_from_slice(&sym_addr.to_le_bytes());
            // strtab
            buf[stroff as usize..stroff as usize + strtab.len()].copy_from_slice(strtab);
            buf
        };
        let build_fat = |slices: &[(u32, u32, &[u8])]| {
            let mut fat = Vec::new();
            fat.extend_from_slice(&0xcafe_babe_u32.to_be_bytes());
            fat.extend_from_slice(&(slices.len() as u32).to_be_bytes());
            let mut cur_off: u32 = 0x1000;
            let mut locs = Vec::new();
            for &(cpu, sub, data) in slices {
                fat.extend_from_slice(&cpu.to_be_bytes());
                fat.extend_from_slice(&sub.to_be_bytes());
                fat.extend_from_slice(&cur_off.to_be_bytes());
                fat.extend_from_slice(&(data.len() as u32).to_be_bytes());
                fat.extend_from_slice(&12u32.to_be_bytes());
                locs.push((cur_off as usize, data));
                cur_off += 0x1000;
            }
            for (off, data) in locs {
                fat.resize(off, 0);
                fat.extend_from_slice(data);
            }
            fat
        };

        // Marker `<cc cc cc cc cc>` inside x86_64 slice at file offset `0x10d0`.
        // x86_64 `_target` = `0x1_0000_2000`; arm64 `_target` = `0x1_0000_9000`.
        // With `--base 0x100000000`, site address = `0x1_0000_10d0`, next RIP = `0x1_0000_10d5`.
        // Expected x86_64 `call rel32` disp = `0x2000 - 0x10d5 = 0x0f2b` (`e8 2b 0f 00 00`).
        let x64_slice = build_macho64_with_sym(
            0x0100_0007,
            3,
            &[0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0x55],
            0x1_0000_2000,
        );
        let arm_slice =
            build_macho64_with_sym(0x0100_000c, 0, &[0x1f, 0x20, 0x03, 0xd5], 0x1_0000_9000);
        let fat = build_fat(&[(0x0100_0007, 3, &x64_slice), (0x0100_000c, 0, &arm_slice)]);
        let fat_path = tmp.path().join("universal_reloc.macho");
        fs::write(&fat_path, &fat).unwrap();

        let rule = "<cc cc cc cc cc> => relocate x86_64 { relocate rel32 dst `call $dst` symbol(\"macho\", \"_target\"); }";
        let preview = bsed(
            tmp.path(),
            &[
                "run",
                "--base",
                "0x100000000",
                "-e",
                rule,
                "--json",
                fat_path.to_str().unwrap(),
            ],
            b"",
            0,
        )
        .stdout;
        let preview_val: serde_json::Value = serde_json::from_slice(&preview).unwrap();
        assert_eq!(
            preview_val["precondition"]["arch"].as_str(),
            Some("x86_64"),
            "checked JSON must record relocation target arch: {preview_val}"
        );
        assert_eq!(
            preview_val["edits"][0]["after"].as_str(),
            Some("e82b0f0000"),
            "must bind x86_64 slice _target (0x100002000), not arm64 slice (0x100009000): {preview_val}"
        );
        let fat_json = tmp.path().join("universal_reloc.json");
        fs::write(&fat_json, &preview).unwrap();
        let fat_out = tmp.path().join("universal_reloc_out.macho");
        bsed(
            tmp.path(),
            &[
                "apply",
                "--checked",
                fat_path.to_str().unwrap(),
                "-f",
                fat_json.to_str().unwrap(),
                "-o",
                fat_out.to_str().unwrap(),
            ],
            b"",
            0,
        );
        let patched_fat = fs::read(&fat_out).unwrap();
        assert_eq!(
            &patched_fat[0x10d0..0x10d5],
            &[0xe8, 0x2b, 0x0f, 0x00, 0x00]
        );

        // AUD-02: `search` and `extract` accept `--section --arch` for hex, `-F`, and `-E` queries
        // on universal Mach-O binaries while still rejecting unrelated language flags without `--bsed`.
        for extra in [
            vec![
                "search",
                "--section",
                ".text",
                "--arch",
                "x86_64",
                "55",
                fat_path.to_str().unwrap(),
            ],
            vec![
                "search",
                "--section",
                ".text",
                "--arch",
                "x86_64",
                "-F",
                "U",
                fat_path.to_str().unwrap(),
            ],
            vec![
                "search",
                "--section",
                ".text",
                "--arch",
                "x86_64",
                "-E",
                "\\x55",
                fat_path.to_str().unwrap(),
            ],
            vec![
                "extract",
                "--section",
                ".text",
                "--arch",
                "x86_64",
                "--hex",
                "55",
                fat_path.to_str().unwrap(),
            ],
        ] {
            let found = bsed(tmp.path(), &extra, b"", 0);
            assert!(!found.stdout.is_empty(), "expected match for {extra:?}");
        }
        bsed(
            tmp.path(),
            &[
                "search",
                "--section",
                ".text",
                "--arch",
                "x86_64",
                "--bind",
                "k=1",
                "55",
                fat_path.to_str().unwrap(),
            ],
            b"",
            2,
        );

        // AUD-03 & AUD-04 + F-04: `search --disasm` without `--section`/`--arch` works on BOTH
        // thin AND universal Mach-O binaries (resolving per-slice arch & VMA identically across
        // regular file, redirected stdin, and piped stdin).
        let fat_disasm_arm = bsed(
            tmp.path(),
            &[
                "search",
                "--disasm",
                "--max-count",
                "1",
                "--json",
                "1f 20 03 d5",
                fat_path.to_str().unwrap(),
            ],
            b"",
            0,
        )
        .stdout;
        let fat_disasm_pipe = bsed(
            tmp.path(),
            &[
                "search",
                "--disasm",
                "--max-count",
                "1",
                "--json",
                "1f 20 03 d5",
                "-",
            ],
            &fat,
            0,
        )
        .stdout;
        let fa_json: serde_json::Value = serde_json::from_slice(&fat_disasm_arm).unwrap();
        let fp_json: serde_json::Value = serde_json::from_slice(&fat_disasm_pipe).unwrap();
        assert_eq!(
            fa_json["arch"], "arm64",
            "universal Mach-O search --disasm must resolve arm64 slice arch: {fa_json}"
        );
        assert_eq!(fa_json["disasm"], serde_json::json!(["nop"]));
        assert_eq!(
            fp_json["arch"], "arm64",
            "piped universal Mach-O arch: {fp_json}"
        );
        assert_eq!(fp_json["disasm"], serde_json::json!(["nop"]));

        // F-02: Periodic-match ReDoS on `search --bsed` must fail closed just like `run`.
        let mut periodic_buf = Vec::with_capacity(13 * 15_000);
        for _ in 0..15_000 {
            periodic_buf.extend_from_slice(&[0u8; 12]);
            periodic_buf.push(0xff);
        }
        let periodic_path = tmp.path().join("periodic_redos.bin");
        fs::write(&periodic_path, &periodic_buf).unwrap();
        let periodic_search = bsed(
            tmp.path(),
            &[
                "search",
                "--bsed",
                "-c",
                "(<00> | <00>)#1..4 <FF>",
                periodic_path.to_str().unwrap(),
            ],
            b"",
            2,
        );
        assert!(
            String::from_utf8_lossy(&periodic_search.stderr).contains("matcher_steps"),
            "periodic-match search must fail closed: {}",
            String::from_utf8_lossy(&periodic_search.stderr)
        );

        let thin_arm = build_macho64_with_sym(
            0x0100_000c,
            0,
            &[0x00, 0x00, 0x00, 0x14, 0xc0, 0x03, 0x5f, 0xd6],
            0x1_0000_00d4,
        );
        let thin_path = tmp.path().join("thin_arm_pipe.macho");
        fs::write(&thin_path, &thin_arm).unwrap();

        let file_fixed_disasm = bsed(
            tmp.path(),
            &[
                "search",
                "--disasm",
                "--max-count",
                "1",
                "--json",
                "00 00 00 14",
                thin_path.to_str().unwrap(),
            ],
            b"",
            0,
        )
        .stdout;
        let pipe_fixed_disasm = bsed(
            tmp.path(),
            &[
                "search",
                "--disasm",
                "--max-count",
                "1",
                "--json",
                "00 00 00 14",
                "-",
            ],
            &thin_arm,
            0,
        )
        .stdout;
        let redir_fixed_disasm = Command::new(env!("CARGO_BIN_EXE_bsed"))
            .current_dir(tmp.path())
            .args([
                "search",
                "--disasm",
                "--max-count",
                "1",
                "--json",
                "00 00 00 14",
                "-",
            ])
            .stdin(Stdio::from(fs::File::open(&thin_path).unwrap()))
            .output()
            .unwrap();
        assert_eq!(redir_fixed_disasm.status.code(), Some(0));
        let f_json: serde_json::Value = serde_json::from_slice(&file_fixed_disasm).unwrap();
        let p_json: serde_json::Value = serde_json::from_slice(&pipe_fixed_disasm).unwrap();
        let r_json: serde_json::Value = serde_json::from_slice(&redir_fixed_disasm.stdout).unwrap();
        assert_eq!(f_json["arch"], "arm64");
        assert_eq!(
            p_json["arch"], "arm64",
            "piped fixed search dropped arch: {p_json}"
        );
        assert_eq!(
            r_json["arch"], "arm64",
            "redir fixed search dropped arch: {r_json}"
        );
        assert_eq!(
            p_json["disasm"], f_json["disasm"],
            "piped fixed search VMA/disasm diverged: {p_json} vs {f_json}"
        );
        assert_eq!(
            r_json["disasm"], f_json["disasm"],
            "redir fixed search VMA/disasm diverged: {r_json} vs {f_json}"
        );

        let file_pipe_dis = bsed(
            tmp.path(),
            &[
                "disasm",
                "--arch",
                "arm64",
                "-s",
                "0xd0",
                "-n",
                "1",
                "--json",
                thin_path.to_str().unwrap(),
            ],
            b"",
            0,
        )
        .stdout;
        let piped_dis = bsed(
            tmp.path(),
            &[
                "disasm", "--arch", "arm64", "-s", "0xd0", "-n", "1", "--json", "-",
            ],
            &thin_arm,
            0,
        )
        .stdout;
        assert_eq!(
            piped_dis,
            file_pipe_dis,
            "piped disasm VMA diverged from file disasm: {} vs {}",
            String::from_utf8_lossy(&piped_dis),
            String::from_utf8_lossy(&file_pipe_dis)
        );

        // F-03 + AUD-06: Piped universal Mach-O where slice 0 fits inside `PIPE_HEADER_PREFIX_BYTES`
        // (256 KiB) and slice 1 starts past 256 KiB (320 KiB) must preserve slice 1's `arch`,
        // PC-relative VMA, and `disasm` parity with regular-file and redirected-stdin across
        // fixed `search --disasm`, `--bsed --disasm`, and `disasm -s`.
        let big_x64 = build_macho64_with_sym(0x0100_0007, 3, &[0x90, 0xc3], 0x1_0000_2000);
        // ARM64 slice 1 `__text` at slice+0xd0 (VMA 0x1_0000_00d0): `bl +0x10` (`04 00 00 94` -> `bl 0x1000000e0`) + `ret`
        let big_arm = build_macho64_with_sym(
            0x0100_000c,
            0,
            &[0x04, 0x00, 0x00, 0x94, 0xc0, 0x03, 0x5f, 0xd6],
            0x1_0000_9000,
        );
        let mut big_fat = Vec::new();
        big_fat.extend_from_slice(&0xcafe_babe_u32.to_be_bytes());
        big_fat.extend_from_slice(&2u32.to_be_bytes());
        for &(cpu, sub, off, data) in &[
            (0x0100_0007u32, 3u32, 0x1000u32, big_x64.as_slice()),
            (0x0100_000cu32, 0u32, 0x50000u32, big_arm.as_slice()),
        ] {
            big_fat.extend_from_slice(&cpu.to_be_bytes());
            big_fat.extend_from_slice(&sub.to_be_bytes());
            big_fat.extend_from_slice(&off.to_be_bytes());
            big_fat.extend_from_slice(&(data.len() as u32).to_be_bytes());
            big_fat.extend_from_slice(&12u32.to_be_bytes());
        }
        big_fat.resize(0x1000, 0);
        big_fat.extend_from_slice(&big_x64);
        big_fat.resize(0x50000, 0);
        big_fat.extend_from_slice(&big_arm);
        let big_fat_path = tmp.path().join("universal_over_256k.macho");
        fs::write(&big_fat_path, &big_fat).unwrap();

        let parse_ndjson = |raw: &[u8]| -> Vec<serde_json::Value> {
            String::from_utf8_lossy(raw)
                .lines()
                .filter(|l| !l.trim().is_empty())
                .map(|l| serde_json::from_str(l).unwrap())
                .collect()
        };
        let big_file_out = bsed(
            tmp.path(),
            &[
                "search",
                "--disasm",
                "--json",
                "-e",
                "90c3",
                "-e",
                "04000094",
                big_fat_path.to_str().unwrap(),
            ],
            b"",
            0,
        )
        .stdout;
        let big_pipe_out = bsed(
            tmp.path(),
            &[
                "search", "--disasm", "--json", "-e", "90c3", "-e", "04000094", "-",
            ],
            &big_fat,
            0,
        )
        .stdout;
        let big_file_hits = parse_ndjson(&big_file_out);
        let big_pipe_hits = parse_ndjson(&big_pipe_out);
        assert_eq!(big_file_hits.len(), 2, "file hits: {big_file_hits:?}");
        assert_eq!(big_pipe_hits.len(), 2, "pipe hits: {big_pipe_hits:?}");
        assert_eq!(big_pipe_hits[0]["arch"], "x86_64");
        assert_eq!(big_pipe_hits[0]["disasm"], big_file_hits[0]["disasm"]);
        assert_eq!(
            big_pipe_hits[1]["arch"], "arm64",
            "piped universal Mach-O slice 1 past 256 KiB dropped arch: {big_pipe_hits:?}"
        );
        assert_eq!(
            big_pipe_hits[1]["disasm"], big_file_hits[1]["disasm"],
            "piped universal Mach-O slice 1 past 256 KiB VMA/disasm diverged: {big_pipe_hits:?} vs {big_file_hits:?}"
        );
        assert_eq!(
            big_pipe_hits[1]["disasm"],
            serde_json::json!(["bl 0x1000000e0"]),
            "expected VMA-resolved bl target in slice 1: {big_pipe_hits:?}"
        );

        let big_bsed_file = bsed(
            tmp.path(),
            &[
                "search",
                "--bsed",
                "--disasm",
                "--json",
                "<04 00 00 94>",
                big_fat_path.to_str().unwrap(),
            ],
            b"",
            0,
        )
        .stdout;
        let big_bsed_pipe = bsed(
            tmp.path(),
            &[
                "search",
                "--bsed",
                "--disasm",
                "--json",
                "<04 00 00 94>",
                "-",
            ],
            &big_fat,
            0,
        )
        .stdout;
        let mut bsed_f: serde_json::Value = serde_json::from_slice(&big_bsed_file).unwrap();
        let mut bsed_p: serde_json::Value = serde_json::from_slice(&big_bsed_pipe).unwrap();
        bsed_f.as_object_mut().unwrap().remove("path");
        bsed_p.as_object_mut().unwrap().remove("path");
        assert_eq!(
            bsed_p, bsed_f,
            "piped search --bsed --disasm VMA diverged from file on >256 KiB universal Mach-O"
        );

        let big_dis_file = bsed(
            tmp.path(),
            &[
                "disasm",
                "--arch",
                "arm64",
                "-s",
                "0x500d0",
                "-n",
                "2",
                "--json",
                big_fat_path.to_str().unwrap(),
            ],
            b"",
            0,
        )
        .stdout;
        let big_dis_pipe = bsed(
            tmp.path(),
            &[
                "disasm", "--arch", "arm64", "-s", "0x500d0", "-n", "2", "--json", "-",
            ],
            &big_fat,
            0,
        )
        .stdout;
        assert_eq!(
            big_dis_pipe, big_dis_file,
            "piped disasm -s 0x500d0 VMA diverged from file on >256 KiB universal Mach-O"
        );

        // AUD-05 + F-02 + F-03: Wasm WAT syntax, spec-natural alignments, and multi-memory round-trips.
        let wasm_load = bsed(
            tmp.path(),
            &["asm", "--arch", "wasm32", "i32.load align=2 offset=8"],
            b"",
            0,
        )
        .stdout;
        assert_eq!(String::from_utf8_lossy(&wasm_load).trim(), "280108");
        let wasm_dis = bsed(
            tmp.path(),
            &["disasm", "--arch", "wasm32", "-"],
            &[0x28, 0x01, 0x08],
            0,
        )
        .stdout;
        assert!(
            String::from_utf8_lossy(&wasm_dis).contains("i32.load offset=8 align=2"),
            "wasm disasm should print WAT memarg: {}",
            String::from_utf8_lossy(&wasm_dis)
        );
        for (wat, want_hex) in [
            ("v128.load8x8_s", "fd010300"),
            ("v128.load8x8_u", "fd020300"),
            ("memory.atomic.notify", "fe000200"),
            ("memory.atomic.wait32", "fe010200"),
            ("memory.atomic.wait64", "fe020300"),
            ("i32.load 1", "28420100"),
            ("v128.load8_lane 1 3", "fd5440010003"),
        ] {
            let out = bsed(tmp.path(), &["asm", "--arch", "wasm32", wat], b"", 0).stdout;
            assert_eq!(
                String::from_utf8_lossy(&out).trim(),
                want_hex,
                "wasm32 `{wat}` encoded unexpectedly"
            );
        }

        // AUD-06 + F-04: No spurious string-encoding hint on relocate error, no nonexistent
        // `--features all-isas`, and no bogus `arm32` suggestion on VLIW `{ ... }` packets.
        let reloc_err = bsed(
            tmp.path(),
            &[
                "check",
                "-e",
                "<00 00 00 94> => relocate arm64 { relocate bogus dst `bl $dst` symbol(\"macho\", \"_f\"); }",
            ],
            b"",
            2,
        );
        let reloc_err_text = String::from_utf8_lossy(&reloc_err.stderr);
        assert!(
            !reloc_err_text.contains("need an encoding suffix"),
            "relocate error must not suggest string encoding suffix: {reloc_err_text}"
        );
        let pkt_err = bsed(
            tmp.path(),
            &["asm", "--arch", "arm64", "{\n  r0 = add(r1, r2)\n}"],
            b"",
            2,
        );
        let pkt_err_text = String::from_utf8_lossy(&pkt_err.stderr);
        assert!(
            !pkt_err_text.contains("did you mean")
                && !pkt_err_text.contains("try `")
                && !pkt_err_text.contains("--features all-isas")
                && pkt_err_text.contains("bsed-all-isas"),
            "multiline packet diagnostic should cite bsed-all-isas cleanly: {pkt_err_text}"
        );
        let pkt_no_arch = bsed(
            tmp.path(),
            &["check", "--asm", "-e", "{\n  r0 = add(r1, r2)\n} => nop"],
            b"",
            2,
        );
        let pkt_no_arch_text = String::from_utf8_lossy(&pkt_no_arch.stderr);
        assert!(
            !pkt_no_arch_text.contains("operands suggest target `arm32`")
                && !pkt_no_arch_text.contains("not valid for `arm32`"),
            "VLIW packet without --arch must not suggest arm32: {pkt_no_arch_text}"
        );

        // An arm64-only fat binary with the same marker must fail closed for `relocate x86_64`
        // (never silently bind arm64 `_target`).
        let arm_only_slice = build_macho64_with_sym(
            0x0100_000c,
            0,
            &[0xcc, 0xcc, 0xcc, 0xcc, 0xcc],
            0x1_0000_9000,
        );
        let arm_only_fat = build_fat(&[(0x0100_000c, 0, &arm_only_slice)]);
        let arm_only_path = tmp.path().join("arm_only_reloc.macho");
        fs::write(&arm_only_path, &arm_only_fat).unwrap();
        bsed(
            tmp.path(),
            &[
                "run",
                "--base",
                "0x100000000",
                "-e",
                rule,
                arm_only_path.to_str().unwrap(),
            ],
            b"",
            2,
        );
    }

    // 13d. F-01: Pathological nested repetition fails closed quickly with matcher_steps limit
    // on both `search --bsed` and `run`.
    {
        let zeros = vec![0u8; 4096];
        let zpath = tmp.path().join("zeros_4k.bin");
        fs::write(&zpath, &zeros).unwrap();
        let redos_search = bsed(
            tmp.path(),
            &[
                "search",
                "--bsed",
                "((<00>#1..32)#1..32)#1..32 <FF>",
                zpath.to_str().unwrap(),
            ],
            b"",
            2,
        );
        let s_err = String::from_utf8_lossy(&redos_search.stderr);
        assert!(
            s_err.contains("matcher_steps"),
            "search ReDoS should fail with matcher_steps limit: {s_err}"
        );
        let redos_run = bsed(
            tmp.path(),
            &[
                "run",
                "-e",
                "((<00>#1..32)#1..32)#1..32 <FF> => <AA>",
                zpath.to_str().unwrap(),
            ],
            b"",
            2,
        );
        let r_err = String::from_utf8_lossy(&redos_run.stderr);
        assert!(
            r_err.contains("matcher_steps"),
            "run ReDoS should fail with matcher_steps limit: {r_err}"
        );

        // F-01 + F-02: 2-chained deterministic ranges fail closed on both `search --bsed` and `run`,
        // while benign 3-arm non-repeated overlapping alternations succeed cleanly.
        let zeros64 = vec![0u8; 65_536];
        let z64_path = tmp.path().join("zeros_64k.bin");
        fs::write(&z64_path, &zeros64).unwrap();
        for chained in [
            "??#0..100 ??#0..100 <00> where { 1 == 2 }",
            "<00>#0..100 <00>#0..100 <00> where { 1 == 2 }",
            "??#0..100 <00> ??#0..100 <00> where { 1 == 2 }",
        ] {
            let s = bsed(
                tmp.path(),
                &[
                    "search",
                    "--bsed",
                    "-c",
                    chained,
                    z64_path.to_str().unwrap(),
                ],
                b"",
                2,
            );
            assert!(
                String::from_utf8_lossy(&s.stderr).contains("matcher_steps"),
                "2-chained deterministic range `{chained}` must fail closed in search: {}",
                String::from_utf8_lossy(&s.stderr)
            );
            let r = bsed(
                tmp.path(),
                &[
                    "run",
                    "-e",
                    &format!("{chained} => <AA>"),
                    z64_path.to_str().unwrap(),
                ],
                b"",
                2,
            );
            assert!(
                String::from_utf8_lossy(&r.stderr).contains("matcher_steps"),
                "2-chained deterministic range `{chained}` must fail closed in run: {}",
                String::from_utf8_lossy(&r.stderr)
            );
        }
        let benign_alt = bsed(
            tmp.path(),
            &[
                "search",
                "--bsed",
                "-c",
                "(<00> | <00 00> | <00 00 00>) <FF>",
                z64_path.to_str().unwrap(),
            ],
            b"",
            1,
        );
        assert!(
            String::from_utf8_lossy(&benign_alt.stdout)
                .trim()
                .ends_with(":0"),
            "unexpected benign alternation count: {}",
            String::from_utf8_lossy(&benign_alt.stdout)
        );
        let mut zeros64_hit = zeros64;
        zeros64_hit[65_500] = 0xff;
        let z64_hit_path = tmp.path().join("zeros_64k_hit.bin");
        fs::write(&z64_hit_path, &zeros64_hit).unwrap();
        let benign_alt_hit = bsed(
            tmp.path(),
            &[
                "search",
                "--bsed",
                "-c",
                "(<00> | <00 00> | <00 00 00>) <FF>",
                z64_hit_path.to_str().unwrap(),
            ],
            b"",
            0,
        );
        assert!(
            String::from_utf8_lossy(&benign_alt_hit.stdout)
                .trim()
                .ends_with(":3"),
            "expected 3 overlapping boundary matches at 65497..65500: {}",
            String::from_utf8_lossy(&benign_alt_hit.stdout)
        );
    }

    // 14. AUD4-03: `bsed fmt --kind library` preserves mid-line `///` comments idempotently.
    let lib_in = "/// doc\npattern p = <aa> /// mid-line triple\n";
    let lib_p1 = bsed(
        tmp.path(),
        &["fmt", "--kind", "library", "-"],
        lib_in.as_bytes(),
        0,
    )
    .stdout;
    let lib_p1_text = String::from_utf8_lossy(&lib_p1);
    assert!(
        lib_p1_text.contains("mid-line triple"),
        "library fmt dropped mid-line /// comment:\n{lib_p1_text}"
    );
    let lib_p2 = bsed(tmp.path(), &["fmt", "--kind", "library", "-"], &lib_p1, 0).stdout;
    assert_eq!(lib_p1, lib_p2, "library fmt not idempotent:\n{lib_p1_text}");

    // 15. AUD4-05 + F-05: eBPF diagnostics recognize w0..w10, pinpoint token-0 out-of-range
    // registers (`w99 = 1`, `r99 = 1`), avoid bare `Operand` errors, and don't re-suggest `--arch`.
    let ebpf_w = bsed(tmp.path(), &["asm", "--arch", "bpfel", "r3 = w4"], b"", 2);
    let ebpf_w_err = String::from_utf8_lossy(&ebpf_w.stderr);
    assert!(
        !ebpf_w_err.contains("looks like an ARM64 register"),
        "w4 should not be misdiagnosed as ARM64 on bpfel: {ebpf_w_err}"
    );
    for bad_reg_insn in ["w11 = 1", "w30 = 1", "w99 = 1", "r11 = 1", "r99 = 1"] {
        let out = bsed(
            tmp.path(),
            &["asm", "--arch", "bpfel", bad_reg_insn],
            b"",
            2,
        );
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(
            err.contains("r0..r10") && err.contains("w0..w10"),
            "token-0 eBPF register diagnostic missing range note for `{bad_reg_insn}`: {err}"
        );
        assert!(
            !err.contains("looks like an ARM64 register"),
            "`{bad_reg_insn}` should not be misdiagnosed as ARM64: {err}"
        );
    }
    let ebpf_goto = bsed(
        tmp.path(),
        &["asm", "--arch", "bpfel", "if r0 == r1 goto +1"],
        b"",
        2,
    );
    let ebpf_goto_err = String::from_utf8_lossy(&ebpf_goto.stderr);
    assert!(
        !ebpf_goto_err.contains("unsupported template: Operand")
            && !ebpf_goto_err.contains(": Operand\n"),
        "eBPF operand error must be human-readable, not bare `Operand`: {ebpf_goto_err}"
    );
    let explicit_arch_err = bsed(
        tmp.path(),
        &[
            "check",
            "--asm",
            "--arch",
            "arm64",
            "-e",
            "add $r, $r, #1 => add $r:simdq, $r, #2",
        ],
        b"",
        2,
    );
    let explicit_arch_text = String::from_utf8_lossy(&explicit_arch_err.stderr);
    assert!(
        !explicit_arch_text.contains("specify a target architecture with `--arch ARCH`"),
        "should not suggest --arch when --arch arm64 was explicitly passed: {explicit_arch_text}"
    );
}
