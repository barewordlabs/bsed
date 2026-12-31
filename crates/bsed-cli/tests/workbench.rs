//! End-to-end tests for `bsed info`, `bsed strings`, `bsed asm --classes`,
//! `bsed disasm` (--vma, --symbol, inline symbol annotations, Mach-O
//! LC_DATA_IN_CODE), `--vma`/`--symbol` on `dump`/`search`/`patch`,
//! `--nop` + auto-NOP padding on `patch`, `--section`/`--disasm` on `diff`
//! and dry-run previews, and WebAssembly `--section code`.

use std::process::{Command, Output, Stdio};

use serde_json::Value;

fn bsed(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_bsed"))
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("run bsed")
}

fn bsed_stdin(args: &[&str], stdin_bytes: &[u8]) -> Output {
    use std::io::Write as _;
    let mut child = Command::new(env!("CARGO_BIN_EXE_bsed"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn bsed");
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(stdin_bytes);
    }
    child.wait_with_output().unwrap()
}

/// Build a valid, self-contained 64-bit little-endian ELF executable with
/// `.text`, `.rodata`, `.symtab`, `.strtab`, and `.shstrtab`.
fn build_elf64(
    e_machine: u16,
    text_vma: u64,
    text: &[u8],
    rodata_vma: u64,
    rodata: &[u8],
    symbols: &[(&str, u64, u64, u16)], // (name, vma, size, shndx: 1=.text, 2=.rodata)
) -> Vec<u8> {
    let shstrtab: Vec<u8> = b"\0.text\0.rodata\0.symtab\0.strtab\0.shstrtab\0".to_vec();
    let mut strtab: Vec<u8> = vec![0];
    let mut sym_entries: Vec<u8> = vec![0u8; 24]; // STN_UNDEF
    for &(name, addr, size, shndx) in symbols {
        let name_off = strtab.len() as u32;
        strtab.extend_from_slice(name.as_bytes());
        strtab.push(0);
        // Elf64_Sym: st_name(4), st_info(1), st_other(1), st_shndx(2), st_value(8), st_size(8)
        let st_info: u8 = if shndx == 1 { 0x12 } else { 0x11 }; // STB_GLOBAL | STT_FUNC/OBJECT
        sym_entries.extend_from_slice(&name_off.to_le_bytes());
        sym_entries.push(st_info);
        sym_entries.push(0);
        sym_entries.extend_from_slice(&shndx.to_le_bytes());
        sym_entries.extend_from_slice(&addr.to_le_bytes());
        sym_entries.extend_from_slice(&size.to_le_bytes());
    }

    let ehdr_size = 64u64;
    let text_off = ehdr_size;
    let rodata_off = text_off + text.len() as u64;
    let symtab_off = (rodata_off + rodata.len() as u64).div_ceil(8) * 8;
    let strtab_off = symtab_off + sym_entries.len() as u64;
    let shstrtab_off = strtab_off + strtab.len() as u64;
    let shdr_off = (shstrtab_off + shstrtab.len() as u64).div_ceil(8) * 8;

    let mut buf = Vec::new();
    // ELF64 header
    buf.extend_from_slice(b"\x7fELF");
    buf.push(2); // ELFCLASS64
    buf.push(1); // ELFDATA2LSB
    buf.push(1); // EV_CURRENT
    buf.extend_from_slice(&[0u8; 9]);
    buf.extend_from_slice(&2u16.to_le_bytes()); // ET_EXEC
    buf.extend_from_slice(&e_machine.to_le_bytes());
    buf.extend_from_slice(&1u32.to_le_bytes()); // EV_CURRENT
    buf.extend_from_slice(&text_vma.to_le_bytes()); // e_entry
    buf.extend_from_slice(&0u64.to_le_bytes()); // e_phoff
    buf.extend_from_slice(&shdr_off.to_le_bytes()); // e_shoff
    buf.extend_from_slice(&0u32.to_le_bytes()); // e_flags
    buf.extend_from_slice(&64u16.to_le_bytes()); // e_ehsize
    buf.extend_from_slice(&0u16.to_le_bytes()); // e_phentsize
    buf.extend_from_slice(&0u16.to_le_bytes()); // e_phnum
    buf.extend_from_slice(&64u16.to_le_bytes()); // e_shentsize
    buf.extend_from_slice(&6u16.to_le_bytes()); // e_shnum
    buf.extend_from_slice(&5u16.to_le_bytes()); // e_shstrndx

    buf.extend_from_slice(text);
    buf.extend_from_slice(rodata);
    buf.resize(symtab_off as usize, 0);
    buf.extend_from_slice(&sym_entries);
    buf.extend_from_slice(&strtab);
    buf.extend_from_slice(&shstrtab);
    buf.resize(shdr_off as usize, 0);

    let push_shdr = |buf: &mut Vec<u8>,
                     sh_name: u32,
                     sh_type: u32,
                     sh_flags: u64,
                     sh_addr: u64,
                     sh_offset: u64,
                     sh_size: u64,
                     sh_link: u32,
                     sh_info: u32,
                     sh_entsize: u64| {
        buf.extend_from_slice(&sh_name.to_le_bytes());
        buf.extend_from_slice(&sh_type.to_le_bytes());
        buf.extend_from_slice(&sh_flags.to_le_bytes());
        buf.extend_from_slice(&sh_addr.to_le_bytes());
        buf.extend_from_slice(&sh_offset.to_le_bytes());
        buf.extend_from_slice(&sh_size.to_le_bytes());
        buf.extend_from_slice(&sh_link.to_le_bytes());
        buf.extend_from_slice(&sh_info.to_le_bytes());
        buf.extend_from_slice(&8u64.to_le_bytes()); // sh_addralign
        buf.extend_from_slice(&sh_entsize.to_le_bytes());
    };
    // 0: SHT_NULL
    push_shdr(&mut buf, 0, 0, 0, 0, 0, 0, 0, 0, 0);
    // 1: .text (offset 1 in shstrtab)
    push_shdr(
        &mut buf,
        1,
        1,
        6,
        text_vma,
        text_off,
        text.len() as u64,
        0,
        0,
        0,
    );
    // 2: .rodata (offset 7)
    push_shdr(
        &mut buf,
        7,
        1,
        2,
        rodata_vma,
        rodata_off,
        rodata.len() as u64,
        0,
        0,
        0,
    );
    // 3: .symtab (offset 15)
    push_shdr(
        &mut buf,
        15,
        2,
        0,
        0,
        symtab_off,
        sym_entries.len() as u64,
        4,
        1,
        24,
    );
    // 4: .strtab (offset 23)
    push_shdr(
        &mut buf,
        23,
        3,
        0,
        0,
        strtab_off,
        strtab.len() as u64,
        0,
        0,
        0,
    );
    // 5: .shstrtab (offset 31)
    push_shdr(
        &mut buf,
        31,
        3,
        0,
        0,
        shstrtab_off,
        shstrtab.len() as u64,
        0,
        0,
        0,
    );
    buf
}

/// Build a minimal 64-bit x86_64 Mach-O with a `__TEXT,__text` section AND an
/// `LC_DATA_IN_CODE` load command marking an embedded 32-bit jump table.
fn build_macho64_x86_with_data_in_code(
    text: &[u8],
    vmaddr: u64,
    dic_rel_offset_in_text: u32,
    dic_len: u16,
) -> Vec<u8> {
    let header_size: u32 = 32;
    let seg_cmd_size: u32 = 72 + 80;
    let dic_cmd_size: u32 = 16;
    let sizeofcmds: u32 = seg_cmd_size + dic_cmd_size;
    let text_fileoff: u32 = header_size + sizeofcmds;
    let text_len = text.len() as u64;
    let dic_dataoff: u32 = text_fileoff + text.len() as u32;
    let dic_datasize: u32 = 8; // 1 DataInCodeEntry

    let mut buf = Vec::new();
    // mach_header_64
    buf.extend_from_slice(&0xfeed_facf_u32.to_le_bytes());
    buf.extend_from_slice(&0x0100_0007_u32.to_le_bytes()); // CPU_TYPE_X86_64
    buf.extend_from_slice(&3u32.to_le_bytes()); // CPU_SUBTYPE_X86_64_ALL
    buf.extend_from_slice(&2u32.to_le_bytes()); // MH_EXECUTE
    buf.extend_from_slice(&2u32.to_le_bytes()); // ncmds = 2
    buf.extend_from_slice(&sizeofcmds.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());

    // LC_SEGMENT_64 (0x19)
    buf.extend_from_slice(&0x19u32.to_le_bytes());
    buf.extend_from_slice(&seg_cmd_size.to_le_bytes());
    let mut segname = [0u8; 16];
    segname[..6].copy_from_slice(b"__TEXT");
    buf.extend_from_slice(&segname);
    buf.extend_from_slice(&vmaddr.to_le_bytes());
    buf.extend_from_slice(&(u64::from(dic_dataoff + dic_datasize)).to_le_bytes());
    buf.extend_from_slice(&0u64.to_le_bytes());
    buf.extend_from_slice(&(u64::from(dic_dataoff + dic_datasize)).to_le_bytes());
    buf.extend_from_slice(&5u32.to_le_bytes());
    buf.extend_from_slice(&5u32.to_le_bytes());
    buf.extend_from_slice(&1u32.to_le_bytes()); // nsects
    buf.extend_from_slice(&0u32.to_le_bytes());

    // section_64 __TEXT,__text
    let mut sectname = [0u8; 16];
    sectname[..6].copy_from_slice(b"__text");
    buf.extend_from_slice(&sectname);
    buf.extend_from_slice(&segname);
    buf.extend_from_slice(&(vmaddr + u64::from(text_fileoff)).to_le_bytes());
    buf.extend_from_slice(&text_len.to_le_bytes());
    buf.extend_from_slice(&text_fileoff.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());
    buf.extend_from_slice(&0x8000_0400u32.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());

    // LC_DATA_IN_CODE (0x29)
    buf.extend_from_slice(&0x29u32.to_le_bytes());
    buf.extend_from_slice(&dic_cmd_size.to_le_bytes());
    buf.extend_from_slice(&dic_dataoff.to_le_bytes());
    buf.extend_from_slice(&dic_datasize.to_le_bytes());

    // __text payload
    buf.extend_from_slice(text);

    // DataInCodeEntry: offset (from mach_header), length, kind (4 = DICE_KIND_JUMP_TABLE32)
    buf.extend_from_slice(&(text_fileoff + dic_rel_offset_in_text).to_le_bytes());
    buf.extend_from_slice(&dic_len.to_le_bytes());
    buf.extend_from_slice(&4u16.to_le_bytes());
    buf
}

fn push_uleb_u32(out: &mut Vec<u8>, mut v: u32) {
    loop {
        let mut b = (v & 0x7f) as u8;
        v >>= 7;
        if v != 0 {
            b |= 0x80;
        }
        out.push(b);
        if v == 0 {
            break;
        }
    }
}

/// Build a spec-compliant WebAssembly 1.0 module with an export section,
/// `vec(code)` function bodies (`func_count`, per-body `body_size` + `vec(locals)` + `expr`),
/// and a trailing custom section.
fn build_spec_wasm_module(funcs: &[(&str, &[(u32, u8)], &[u8])]) -> Vec<u8> {
    let mut buf = Vec::new();
    buf.extend_from_slice(b"\0asm\x01\x00\x00\x00");
    // Export section (id 7)
    let mut export_body = Vec::new();
    push_uleb_u32(&mut export_body, funcs.len() as u32);
    for (idx, &(name, _, _)) in funcs.iter().enumerate() {
        push_uleb_u32(&mut export_body, name.len() as u32);
        export_body.extend_from_slice(name.as_bytes());
        export_body.push(0x00); // func export
        push_uleb_u32(&mut export_body, idx as u32);
    }
    buf.push(7);
    push_uleb_u32(&mut buf, export_body.len() as u32);
    buf.extend_from_slice(&export_body);
    // Code section (id 10): vec(code)
    let mut code_sec = Vec::new();
    push_uleb_u32(&mut code_sec, funcs.len() as u32);
    for &(_, locals, expr) in funcs {
        let mut body = Vec::new();
        push_uleb_u32(&mut body, locals.len() as u32);
        for &(cnt, valtype) in locals {
            push_uleb_u32(&mut body, cnt);
            body.push(valtype);
        }
        body.extend_from_slice(expr);
        push_uleb_u32(&mut code_sec, body.len() as u32);
        code_sec.extend_from_slice(&body);
    }
    buf.push(10);
    push_uleb_u32(&mut buf, code_sec.len() as u32);
    buf.extend_from_slice(&code_sec);
    // Custom section (id 0): name "meta", payload "v1"
    let custom_body: &[u8] = &[4, b'm', b'e', b't', b'a', b'v', b'1'];
    buf.push(0);
    buf.push(custom_body.len() as u8);
    buf.extend_from_slice(custom_body);
    buf
}

fn build_minimal_wasm_module(expr: &[u8]) -> Vec<u8> {
    build_spec_wasm_module(&[("run", &[], expr)])
}

fn utf16le_bytes(s: &str) -> Vec<u8> {
    s.encode_utf16().flat_map(u16::to_le_bytes).collect()
}

fn utf16be_bytes(s: &str) -> Vec<u8> {
    s.encode_utf16().flat_map(u16::to_be_bytes).collect()
}

#[test]
fn info_disasm_symbols_vma_dump_search_and_patch_end_to_end() {
    let dir = tempfile::tempdir().unwrap();
    // ARM64 `.text` at VMA 0x401000:
    //   0x401000 <main>:   add x1, x1, #1; bl 0x40100c (<helper>); ret   (12 bytes)
    //   0x40100c <helper>: add x0, x0, #2; ret                           (8 bytes)
    let text: Vec<u8> = [
        0x21u8, 0x04, 0x00, 0x91, // add x1, x1, #1
        0x02, 0x00, 0x00, 0x94, // bl 0x40100c
        0xc0, 0x03, 0x5f, 0xd6, // ret
        0x00, 0x08, 0x00, 0x91, // add x0, x0, #2
        0xc0, 0x03, 0x5f, 0xd6, // ret
    ]
    .to_vec();
    let mut rodata = b"BuildVersion=1.2.0\0\0".to_vec();
    rodata.extend_from_slice(&utf16le_bytes("WideSecretKey"));
    rodata.extend_from_slice(&[0, 0]);

    let elf_bytes = build_elf64(
        183, // EM_AARCH64
        0x401000,
        &text,
        0x402000,
        &rodata,
        &[
            ("main", 0x401000, 12, 1),
            ("helper", 0x40100c, 8, 1),
            ("g_ver", 0x402000, 19, 2),
        ],
    );
    let elf_path = dir.path().join("app.elf");
    std::fs::write(&elf_path, &elf_bytes).unwrap();
    let p = elf_path.to_str().unwrap();

    // 1. `bsed info` (human & JSON + --filter)
    let out = bsed(&["info", p, "--all"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let info_txt = String::from_utf8(out.stdout).unwrap();
    assert!(info_txt.contains("ELF64") && info_txt.contains("arm64"));
    assert!(info_txt.contains(".text") && info_txt.contains(".rodata"));
    assert!(info_txt.contains("main") && info_txt.contains("helper"));

    let out = bsed(&["info", p, "--json", "--filter", "help"]);
    assert!(out.status.success());
    let info_json: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(info_json["format"], "ELF64");
    assert_eq!(info_json["arch"], "arm64");
    assert_eq!(info_json["symbols"].as_array().unwrap().len(), 1);
    assert_eq!(info_json["symbols"][0]["name"], "helper");

    // 2. `bsed disasm`: symbol headers, target annotations, --no-symbols, --symbol, --vma
    let out = bsed(&["disasm", "--section", ".text", p]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let dis = String::from_utf8(out.stdout).unwrap();
    assert!(dis.contains("<main>:"), "missing <main>: header:\n{dis}");
    assert!(
        dis.contains("<helper>:"),
        "missing <helper>: header:\n{dis}"
    );
    assert!(
        dis.contains("; <helper>"),
        "missing `; <helper>` target annotation:\n{dis}"
    );

    let out = bsed(&["disasm", "--section", ".text", "--no-symbols", p]);
    assert!(out.status.success());
    let dis_nosym = String::from_utf8(out.stdout).unwrap();
    assert!(!dis_nosym.contains("<main>:") && !dis_nosym.contains("; <helper>"));

    let out = bsed(&["disasm", "--symbol", "helper", "--json", p]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let rows: Vec<Value> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(rows.len(), 2, "helper has exactly 2 instructions");
    assert_eq!(rows[0]["address"], 0x40100c);
    assert_eq!(rows[0]["symbol"], "helper");
    assert!(rows[0]["text"].as_str().unwrap().contains("add x0, x0, #2"));
    assert_eq!(rows[1]["text"], "ret");

    let out = bsed(&["disasm", "--vma", "0x40100c", "-n", "1", "--json", p]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let vma_row: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(vma_row["address"], 0x40100c);
    assert!(vma_row["text"].as_str().unwrap().contains("add x0, x0, #2"));

    // 3. `bsed dump --vma` and `bsed dump --symbol`
    let out = bsed(&["dump", "--symbol", "helper", "-p", p]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        String::from_utf8(out.stdout).unwrap().trim(),
        "00080091c0035fd6"
    );

    let out = bsed(&["dump", "--vma", "0x402000", "-l", "12", p]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let dump_vma = String::from_utf8(out.stdout).unwrap();
    assert!(dump_vma.contains("00402000:") && dump_vma.contains("BuildVersion"));

    // 4. `bsed search --vma` and `--symbol`
    let out = bsed(&["--asm", "--symbol", "helper", "--vma", "--json", "ret", p]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let search_row: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(search_row["vma"], 0x401010);

    // 5. `bsed patch --symbol ... --asm --replace 'ret'` (auto-NOP-pads 4B -> 8B!) + `--disasm` preview
    let out = bsed(&[
        "patch",
        p,
        "--asm",
        "--symbol",
        "helper",
        "--remove",
        "8",
        "--replace",
        "ret",
        "--disasm",
    ]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let preview_txt = String::from_utf8(out.stdout).unwrap();
    assert!(
        preview_txt.contains("c0035fd61f2003d5"),
        "expected ret + auto-NOP pad:\n{preview_txt}"
    );
    assert!(
        preview_txt.contains("- add x0, x0, #2; ret") && preview_txt.contains("+ ret; nop"),
        "expected before/after disasm in preview:\n{preview_txt}"
    );

    // 6. `bsed patch --symbol helper --nop` (canonical ARM64 NOP fill for all 8 bytes of helper)
    let nopped_path = dir.path().join("nopped.elf");
    let out = bsed(&[
        "patch",
        p,
        "--symbol",
        "helper",
        "--nop",
        "-o",
        nopped_path.to_str().unwrap(),
    ]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let out = bsed(&[
        "dump",
        "--symbol",
        "helper",
        "-p",
        nopped_path.to_str().unwrap(),
    ]);
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8(out.stdout).unwrap().trim(),
        "1f2003d51f2003d5"
    );

    // 7. `bsed patch --find ... --asm --nop --json --disasm` + replay via `bsed apply --disasm`
    let out = bsed(&[
        "patch",
        p,
        "--asm",
        "--find",
        "add x1, x1, #1",
        "--nop",
        "--json",
        "--disasm",
    ]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let plan_bytes = out.stdout;
    let plan_json: Value = serde_json::from_slice(&plan_bytes).unwrap();
    assert_eq!(plan_json["edits"][0]["after"], "1f2003d5");
    assert_eq!(plan_json["edits"][0]["before_disasm"][0], "add x1, x1, #1");
    assert_eq!(plan_json["edits"][0]["after_disasm"][0], "nop");

    let apply_preview = bsed_stdin(&["apply", p, "--disasm"], &plan_bytes);
    assert!(
        apply_preview.status.success(),
        "{}",
        String::from_utf8_lossy(&apply_preview.stderr)
    );
    let apply_txt = String::from_utf8(apply_preview.stdout).unwrap();
    assert!(apply_txt.contains("- add x1, x1, #1") && apply_txt.contains("+ nop"));

    // 8. `bsed diff --section .text --disasm` & `--patch` replay (ignoring `.rodata` changes!)
    let mut text_v2 = text.clone();
    text_v2[0..4].copy_from_slice(&[0x21, 0x08, 0x00, 0x91]); // add x1, x1, #2
    let rodata_v2 = b"BuildVersion=9.9.9\0\0".to_vec(); // changed .rodata must be ignored by --section .text
    let elf_v2_path = dir.path().join("app_v2.elf");
    std::fs::write(
        &elf_v2_path,
        build_elf64(
            183,
            0x401000,
            &text_v2,
            0x402000,
            &rodata_v2,
            &[("main", 0x401000, 12, 1), ("helper", 0x40100c, 8, 1)],
        ),
    )
    .unwrap();

    let out = bsed(&[
        "diff",
        p,
        elf_v2_path.to_str().unwrap(),
        "--section",
        ".text",
        "--disasm",
    ]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let diff_txt = String::from_utf8(out.stdout).unwrap();
    assert!(
        diff_txt.contains("1 hunk")
            && diff_txt.contains("add x1, x1, #1")
            && diff_txt.contains("add x1, x1, #2"),
        "unexpected section disasm diff:\n{diff_txt}"
    );

    let patch_out = bsed(&[
        "diff",
        p,
        elf_v2_path.to_str().unwrap(),
        "--section",
        ".text",
        "--patch",
        "--disasm",
    ]);
    assert!(patch_out.status.success());
    let text_patched = dir.path().join("text_only_patched.elf");
    let applied = bsed_stdin(
        &["apply", p, "-o", text_patched.to_str().unwrap()],
        &patch_out.stdout,
    );
    assert!(
        applied.status.success(),
        "{}",
        String::from_utf8_lossy(&applied.stderr)
    );
    // `.text` matches v2 while `.rodata` remains v1 ("BuildVersion=1.2.0")!
    let check_text = bsed(&[
        "disasm",
        "--section",
        ".text",
        "-n",
        "1",
        text_patched.to_str().unwrap(),
    ]);
    assert!(
        String::from_utf8(check_text.stdout)
            .unwrap()
            .contains("add x1, x1, #2")
    );
    let check_ro = bsed(&[
        "strings",
        "--section",
        ".rodata",
        text_patched.to_str().unwrap(),
    ]);
    assert!(
        String::from_utf8(check_ro.stdout)
            .unwrap()
            .contains("BuildVersion=1.2.0")
    );

    // 9. `bsed strings`: ASCII + UTF-16LE + VMA + --section + --json
    let out = bsed(&["strings", "--section", ".rodata", "--vma", "--json", p]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let str_rows: Vec<Value> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert!(
        str_rows.iter().any(|r| r["encoding"] == "ascii"
            && r["text"] == "BuildVersion=1.2.0"
            && r["vma"] == 0x402000),
        "missing ASCII string with VMA: {str_rows:?}"
    );
    assert!(
        str_rows
            .iter()
            .any(|r| r["encoding"] == "utf16le" && r["text"] == "WideSecretKey"),
        "missing UTF-16LE string: {str_rows:?}"
    );

    // AUD-COH-01: `bsed strings --vma --json` resolves identical VMAs across
    // regular file, redirected stdin, and piped stdin (no VMA drop on `-`).
    let file_str = bsed(&["strings", "--vma", "--json", p]);
    assert!(file_str.status.success());
    let elf_bytes = std::fs::read(&elf_path).unwrap();
    let pipe_str = bsed_stdin(&["strings", "--vma", "--json", "-"], &elf_bytes);
    assert!(pipe_str.status.success());
    let redir_str = Command::new(env!("CARGO_BIN_EXE_bsed"))
        .args(["strings", "--vma", "--json", "-"])
        .stdin(Stdio::from(std::fs::File::open(&elf_path).unwrap()))
        .output()
        .unwrap();
    assert!(redir_str.status.success());
    let norm_rows = |raw: &[u8]| -> Vec<Value> {
        String::from_utf8(raw.to_vec())
            .unwrap()
            .lines()
            .map(|l| {
                let mut v: Value = serde_json::from_str(l).unwrap();
                v.as_object_mut().unwrap().remove("path");
                v
            })
            .collect()
    };
    let f_rows = norm_rows(&file_str.stdout);
    let p_rows = norm_rows(&pipe_str.stdout);
    let r_rows = norm_rows(&redir_str.stdout);
    assert!(
        f_rows.iter().any(|r| r["vma"].is_u64()),
        "expected VMA-bearing strings on ELF file: {f_rows:?}"
    );
    assert_eq!(p_rows, f_rows, "piped strings --vma diverged from file");
    assert_eq!(
        r_rows, f_rows,
        "redirected-stdin strings --vma diverged from file"
    );
}

#[test]
fn strings_handles_chunk_boundaries_odd_utf16_and_all_encodings() {
    // Place a UTF-16LE string at an ODD offset, a UTF-16BE string, and a UTF-8
    // string straddling a 64 KiB streaming chunk boundary!
    let mut blob = vec![0u8; 64 * 1024 - 3];
    blob.extend_from_slice("café_boundary".as_bytes());
    blob.extend_from_slice(&[0x00, 0xff, 0x00]); // force odd offset
    if blob.len().is_multiple_of(2) {
        blob.push(0x00);
    }
    blob.extend_from_slice(&utf16le_bytes("OddAlignedLE"));
    blob.extend_from_slice(&[0x00, 0x00]);
    blob.extend_from_slice(&utf16be_bytes("BigEndian16"));
    blob.extend_from_slice(&[0x00, 0x00]);

    let out = bsed_stdin(&["strings", "--encoding", "all", "--json", "-"], &blob);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let rows: Vec<Value> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert!(
        rows.iter()
            .any(|r| r["encoding"] == "utf8" && r["text"] == "café_boundary"),
        "UTF-8 string across 64KiB chunk boundary lost: {rows:?}"
    );
    assert!(
        rows.iter()
            .any(|r| r["encoding"] == "utf16le" && r["text"] == "OddAlignedLE"),
        "odd-aligned UTF-16LE string lost: {rows:?}"
    );
    assert!(
        rows.iter()
            .any(|r| r["encoding"] == "utf16be" && r["text"] == "BigEndian16"),
        "UTF-16BE string lost: {rows:?}"
    );
}

#[test]
fn asm_classes_lists_operand_classes_and_inspects_template_holes() {
    let out = bsed(&["asm", "--classes", "--arch", "arm64", "--json"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let json: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["arch"], "arm64");
    assert!(
        json["classes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["name"] == "gpr64" && c["kind"] == "register")
    );

    let out = bsed(&[
        "asm",
        "--classes",
        "--arch",
        "arm64",
        "add $r:gpr64, $r, #1",
        "--json",
    ]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let tpl: Value = serde_json::from_slice(&out.stdout).unwrap();
    let hole = &tpl["templates"][0]["holes"][0];
    assert_eq!(hole["name"], "r");
    assert_eq!(hole["classes"][0], "gpr64");
    assert_eq!(hole["domains"][0]["min"], "0");
    assert_eq!(hole["domains"][0]["max"], "30");
}

#[test]
fn macho_data_in_code_jump_table_keeps_x86_disasm_synced() {
    let dir = tempfile::tempdir().unwrap();
    // x86_64 code: `nop` (0x90), followed by a 4-byte jump-table entry whose
    // trailing byte is `0xff` (which would otherwise consume `55 48` of the
    // following `push rbp; mov rbp, rsp`), followed by `push rbp; mov rbp, rsp; ret`!
    let text: Vec<u8> = vec![
        0x90, // nop
        0xa4, 0xff, 0xff, 0xff, // KIND_JUMP_TABLE32 entry
        0x55, // push rbp
        0x48, 0x89, 0xe5, // mov rbp, rsp
        0xc3, // ret
    ];
    let macho = build_macho64_x86_with_data_in_code(&text, 0x1_0000_0000, 1, 4);
    let path = dir.path().join("dic.macho");
    std::fs::write(&path, &macho).unwrap();

    let out = bsed(&[
        "disasm",
        "--section",
        "__TEXT,__text",
        "--json",
        path.to_str().unwrap(),
    ]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let rows: Vec<Value> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(
        rows.len(),
        5,
        "expected nop, .long jump table, push rbp, mov rbp, rsp, ret: {rows:?}"
    );
    assert_eq!(rows[0]["text"], "nop");
    assert_eq!(rows[1]["data_in_code"], true);
    assert_eq!(rows[1]["length"], 4);
    assert!(rows[1]["text"].as_str().unwrap().contains("jump table 32"));
    assert_eq!(rows[2]["text"], "push rbp");
    assert_eq!(rows[3]["text"], "mov rbp, rsp");
    assert_eq!(rows[4]["text"], "ret");
}

#[test]
fn wasm_info_and_section_code_disasm_and_search() {
    // AUD-02: Spec-compliant multi-function WebAssembly `vec(code)` framing:
    //  - Func 0 ("run"): body_size == 0x43 (67B: 1B local_count=0 + 2B `i32.const 42` + 63B `nop` + 1B `end`)
    //    Previously, raw decoding treated func_count=0x02 as `block` or body_size=0x43 as `f32.const`,
    //    swallowing `i32.const 42`!
    //  - Func 1 ("helper"): 2 x i32 locals (0x01, 0x02, 0x7f) + `local.get 0; i32.const 7; i32.add; end`
    let dir = tempfile::tempdir().unwrap();
    let mut f0_expr = vec![0x41u8, 0x2a]; // i32.const 42
    f0_expr.extend(std::iter::repeat_n(0x01u8, 63)); // 63 * nop
    f0_expr.push(0x0b); // end  -> body_size = 1 + 66 = 67 = 0x43!
    let f1_expr = &[0x20u8, 0x00, 0x41, 0x07, 0x6a, 0x0b]; // local.get 0; i32.const 7; i32.add; end
    let wasm = build_spec_wasm_module(&[("run", &[], &f0_expr), ("helper", &[(2, 0x7f)], f1_expr)]);
    let path = dir.path().join("mod.wasm");
    std::fs::write(&path, &wasm).unwrap();
    let p = path.to_str().unwrap();

    // Compute exact expected file offsets of f0_expr and f1_expr inside `wasm`.
    let f0_off = wasm
        .windows(4)
        .position(|w| w == [0x41, 0x2a, 0x01, 0x01])
        .unwrap() as u64;
    let f1_off = wasm
        .windows(f1_expr.len())
        .position(|w| w == f1_expr)
        .unwrap() as u64;

    let out = bsed(&["info", p, "--json"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let info: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(info["format"], "WebAssembly");
    assert_eq!(info["arch"], "wasm32");
    assert!(
        info["sections"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["name"] == "code" && s["size"].as_u64().unwrap() > 70)
    );
    assert!(
        info["sections"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["name"] == "custom:meta")
    );
    assert_eq!(info["exports"][0]["name"], "run");
    assert_eq!(info["exports"][1]["name"], "helper");

    // `disasm --section code --json` skips vec(code) headers & locals, decodes exact expr bytes!
    let dis_json = bsed(&["disasm", "--section", "code", "--json", p]);
    assert!(
        dis_json.status.success(),
        "{}",
        String::from_utf8_lossy(&dis_json.stderr)
    );
    let rows: Vec<Value> = String::from_utf8(dis_json.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    // Exact instruction count: func0 (1 + 63 + 1 = 65) + func1 (4) = 69 instructions (0 framing bytes!)
    assert_eq!(
        rows.len(),
        69,
        "expected 69 real expr insns: {:?}",
        &rows[..5]
    );
    assert_eq!(rows[0]["offset"], f0_off);
    assert_eq!(rows[0]["text"], "i32.const 42");
    assert_eq!(rows[0]["symbol"], "run");
    assert_eq!(rows[64]["text"], "end");
    assert_eq!(rows[65]["offset"], f1_off);
    assert_eq!(rows[65]["text"], "local.get 0");
    assert_eq!(rows[65]["symbol"], "helper");
    assert_eq!(rows[66]["text"], "i32.const 7");
    assert_eq!(rows[67]["text"], "i32.add");
    assert_eq!(rows[68]["text"], "end");
    assert!(
        !rows.iter().any(|r| {
            let t = r["text"].as_str().unwrap_or("");
            t.starts_with("f32.const") || t.starts_with("catch")
        }),
        "framing bytes leaked into disassembly"
    );

    // `--symbol helper` directly disassembles func 1!
    let sym_dis = bsed(&["disasm", "--symbol", "helper", "--json", p]);
    assert!(
        sym_dis.status.success(),
        "{}",
        String::from_utf8_lossy(&sym_dis.stderr)
    );
    let sym_rows: Vec<Value> = String::from_utf8(sym_dis.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(sym_rows.len(), 4);
    assert_eq!(sym_rows[0]["offset"], f1_off);
    assert_eq!(sym_rows[0]["text"], "local.get 0");

    let out = bsed(&["--asm", "--section", "code", "i32.const 42", p]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8(out.stdout).unwrap().contains("412a"));
}

#[test]
fn diff_disasm_snaps_variable_length_x86_immediate_edits_to_instruction_boundaries() {
    let dir = tempfile::tempdir().unwrap();
    // `nop; add rcx, 1; ret` vs `nop; add rcx, 2; ret` (1-byte immediate diff mid-instruction!)
    let v1 = dir.path().join("x1.bin");
    let v2 = dir.path().join("x2.bin");
    std::fs::write(&v1, [0x90u8, 0x48, 0x83, 0xc1, 0x01, 0xc3]).unwrap();
    std::fs::write(&v2, [0x90u8, 0x48, 0x83, 0xc1, 0x02, 0xc3]).unwrap();
    let out = bsed(&[
        "diff",
        v1.to_str().unwrap(),
        v2.to_str().unwrap(),
        "--arch",
        "x86_64",
        "--disasm",
    ]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let txt = String::from_utf8(out.stdout).unwrap();
    assert!(
        txt.contains("add rcx, 0x1") && txt.contains("add rcx, 0x2"),
        "expected full x86_64 instruction boundary snap:\n{txt}"
    );
}

#[test]
fn patch_non_asm_find_nop_works_across_file_stdin_and_checked_json() {
    let dir = tempfile::tempdir().unwrap();
    let text: Vec<u8> = [
        0x21u8, 0x04, 0x00, 0x91, // add x1, x1, #1
        0xc0, 0x03, 0x5f, 0xd6, // ret
        0x00, 0x08, 0x00, 0x91, // add x0, x0, #2
        0xc0, 0x03, 0x5f, 0xd6, // ret
    ]
    .to_vec();
    let elf_bytes = build_elf64(
        183, // EM_AARCH64
        0x401000,
        &text,
        0x402000,
        b"ver\0",
        &[("main", 0x401000, 8, 1), ("helper", 0x401008, 8, 1)],
    );
    let elf_path = dir.path().join("app.elf");
    std::fs::write(&elf_path, &elf_bytes).unwrap();
    let p = elf_path.to_str().unwrap();

    // 1. Multi-byte non-`--asm` `--find <HEX> --nop` (auto-infers arm64 & NOP-fills 8B)
    let out_file = dir.path().join("nopped.elf");
    let out = bsed(&[
        "patch",
        p,
        "--find",
        "21 04 00 91 c0 03 5f d6",
        "--nop",
        "-o",
        out_file.to_str().unwrap(),
    ]);
    assert!(
        out.status.success(),
        "non-asm --find --nop failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let dumped = bsed(&["dump", "--symbol", "main", "-p", out_file.to_str().unwrap()]);
    assert!(dumped.status.success());
    assert_eq!(
        String::from_utf8(dumped.stdout).unwrap().trim(),
        "1f2003d51f2003d5"
    );

    // 2. Wildcard Bsed pattern `--find '21 ?? 00 91' --nop --json --disasm` + `apply --checked` forward & reverse
    let plan = bsed(&[
        "patch",
        p,
        "--find",
        "21 ?? 00 91",
        "--nop",
        "--json",
        "--disasm",
    ]);
    assert!(
        plan.status.success(),
        "{}",
        String::from_utf8_lossy(&plan.stderr)
    );
    let plan_json: Value = serde_json::from_slice(&plan.stdout).unwrap();
    assert_eq!(plan_json["edits"][0]["after"], "1f2003d5");
    assert_eq!(plan_json["edits"][0]["before_disasm"][0], "add x1, x1, #1");
    assert_eq!(plan_json["edits"][0]["after_disasm"][0], "nop");

    let replayed = dir.path().join("replayed.elf");
    let apply_fwd = bsed_stdin(
        &["apply", p, "--checked", "-o", replayed.to_str().unwrap()],
        &plan.stdout,
    );
    assert!(
        apply_fwd.status.success(),
        "checked forward apply failed: {}",
        String::from_utf8_lossy(&apply_fwd.stderr)
    );
    let restored = dir.path().join("restored.elf");
    let apply_rev = bsed_stdin(
        &[
            "apply",
            replayed.to_str().unwrap(),
            "--reverse",
            "--checked",
            "-o",
            restored.to_str().unwrap(),
        ],
        &plan.stdout,
    );
    assert!(
        apply_rev.status.success(),
        "checked reverse apply failed: {}",
        String::from_utf8_lossy(&apply_rev.stderr)
    );
    assert_eq!(std::fs::read(&restored).unwrap(), elf_bytes);

    // 3. Piped stdin parity for non-`--asm` `--find --nop` (auto-infers arm64 from piped ELF)
    let file_stdout = bsed(&["patch", p, "--find", "21 04 00 91", "--nop", "-o", "-"]);
    assert!(file_stdout.status.success());
    let pipe_stdout = bsed_stdin(
        &["patch", "-", "--find", "21 04 00 91", "--nop", "-o", "-"],
        &elf_bytes,
    );
    assert!(
        pipe_stdout.status.success(),
        "piped non-asm --find --nop failed: {}",
        String::from_utf8_lossy(&pipe_stdout.stderr)
    );
    assert_eq!(pipe_stdout.stdout, file_stdout.stdout);

    // 4. Explicit `--arch` on raw binary succeeds; missing `--arch` on raw binary fails cleanly
    let raw = [0x21u8, 0x04, 0x00, 0x91, 0xc0, 0x03, 0x5f, 0xd6];
    let raw_ok = bsed_stdin(
        &[
            "patch",
            "-",
            "--find",
            "21 04 00 91",
            "--nop",
            "--arch",
            "arm64",
            "-o",
            "-",
        ],
        &raw,
    );
    assert!(raw_ok.status.success());
    assert_eq!(
        raw_ok.stdout,
        [0x1f, 0x20, 0x03, 0xd5, 0xc0, 0x03, 0x5f, 0xd6]
    );

    let raw_err = bsed_stdin(
        &["patch", "-", "--find", "21 04 00 91", "--nop", "-o", "-"],
        &raw,
    );
    assert!(!raw_err.status.success());
    assert!(
        String::from_utf8_lossy(&raw_err.stderr).contains("--nop requires an architecture"),
        "{}",
        String::from_utf8_lossy(&raw_err.stderr)
    );
}

#[test]
fn patch_vma_and_symbol_preserve_piped_stdin_and_preview_disasm() {
    let dir = tempfile::tempdir().unwrap();
    let text: Vec<u8> = [
        0x21u8, 0x04, 0x00, 0x91, // add x1, x1, #1
        0xc0, 0x03, 0x5f, 0xd6, // ret
        0x00, 0x08, 0x00, 0x91, // add x0, x0, #2
        0xc0, 0x03, 0x5f, 0xd6, // ret
    ]
    .to_vec();
    let elf_bytes = build_elf64(
        183, // EM_AARCH64
        0x401000,
        &text,
        0x402000,
        b"ver\0",
        &[("main", 0x401000, 8, 1), ("helper", 0x401008, 8, 1)],
    );
    let elf_path = dir.path().join("app.elf");
    std::fs::write(&elf_path, &elf_bytes).unwrap();
    let p = elf_path.to_str().unwrap();

    // 1. `--vma` on piped stdin matches regular file byte-for-byte
    let file_vma = bsed(&[
        "patch", p, "--vma", "0x401008", "--nop", "--remove", "8", "-o", "-",
    ]);
    assert!(file_vma.status.success());
    let pipe_vma = bsed_stdin(
        &[
            "patch", "-", "--vma", "0x401008", "--nop", "--remove", "8", "-o", "-",
        ],
        &elf_bytes,
    );
    assert!(
        pipe_vma.status.success(),
        "piped --vma patch failed: {}",
        String::from_utf8_lossy(&pipe_vma.stderr)
    );
    assert_eq!(pipe_vma.stdout, file_vma.stdout);

    // 2. `--symbol` on piped stdin matches regular file byte-for-byte
    let file_sym = bsed(&["patch", p, "--symbol", "helper", "--nop", "-o", "-"]);
    assert!(file_sym.status.success());
    let pipe_sym = bsed_stdin(
        &["patch", "-", "--symbol", "helper", "--nop", "-o", "-"],
        &elf_bytes,
    );
    assert!(
        pipe_sym.status.success(),
        "piped --symbol patch failed: {}",
        String::from_utf8_lossy(&pipe_sym.stderr)
    );
    assert_eq!(pipe_sym.stdout, file_sym.stdout);

    // 3. Preview mode with `--disasm` on piped stdin (`--vma` and `--symbol`)
    let pipe_preview = bsed_stdin(
        &[
            "patch",
            "-",
            "--vma",
            "0x401008",
            "--asm",
            "--remove",
            "8",
            "--replace",
            "ret",
            "--disasm",
        ],
        &elf_bytes,
    );
    assert!(
        pipe_preview.status.success(),
        "piped --vma --disasm preview failed: {}",
        String::from_utf8_lossy(&pipe_preview.stderr)
    );
    let preview_txt = String::from_utf8(pipe_preview.stdout).unwrap();
    assert!(
        preview_txt.contains("- add x0, x0, #2; ret") && preview_txt.contains("+ ret; nop"),
        "missing disasm in piped --vma preview:\n{preview_txt}"
    );

    // 4. `--at` + `--nop` on piped stdin auto-infers ELF arch
    let pipe_at_nop = bsed_stdin(
        &[
            "patch", "-", "--at", "0x40", "--nop", "--remove", "4", "-o", "-",
        ],
        &elf_bytes,
    );
    assert!(
        pipe_at_nop.status.success(),
        "piped --at --nop failed: {}",
        String::from_utf8_lossy(&pipe_at_nop.stderr)
    );
    assert_eq!(&pipe_at_nop.stdout[0x40..0x44], &[0x1f, 0x20, 0x03, 0xd5]);

    // 5. In-place `-i` with `--symbol` works on regular file and rejects `-` cleanly
    let inplace_copy = dir.path().join("inplace.elf");
    std::fs::write(&inplace_copy, &elf_bytes).unwrap();
    let ok_inplace = bsed(&[
        "patch",
        inplace_copy.to_str().unwrap(),
        "--symbol",
        "helper",
        "--nop",
        "-i",
    ]);
    assert!(
        ok_inplace.status.success(),
        "{}",
        String::from_utf8_lossy(&ok_inplace.stderr)
    );
    assert_eq!(std::fs::read(&inplace_copy).unwrap(), file_sym.stdout);

    let bad_inplace = bsed_stdin(
        &[
            "patch", "-", "--vma", "0x401008", "--nop", "--remove", "4", "-i",
        ],
        &elf_bytes,
    );
    assert!(!bad_inplace.status.success());
    assert!(
        String::from_utf8_lossy(&bad_inplace.stderr)
            .contains("--in-place requires a regular input file")
    );
}

#[test]
fn diff_section_shifted_disasm_and_checked_patch_forward_and_reverse() {
    let dir = tempfile::tempdir().unwrap();
    // `before.elf`: `.text` at file offset 0x40, VMA 0x401000:
    //   +0: add x1, x1, #1
    //   +4: bl 0x40100c (02 00 00 94)
    //   +8: ret
    //   +12: add x0, x0, #2
    //   +16: ret
    let text_before: Vec<u8> = [
        0x21u8, 0x04, 0x00, 0x91, 0x02, 0x00, 0x00, 0x94, 0xc0, 0x03, 0x5f, 0xd6, 0x00, 0x08, 0x00,
        0x91, 0xc0, 0x03, 0x5f, 0xd6,
    ]
    .to_vec();
    let before_bytes = build_elf64(
        183,
        0x401000,
        &text_before,
        0x402000,
        b"BEFORE_RODATA\0",
        &[("main", 0x401000, 12, 1), ("helper", 0x40100c, 8, 1)],
    );

    // `after.elf`: shift `.text` to a DIFFERENT file offset (0x100) AND a DIFFERENT VMA (0x408000),
    // and change instruction +4 from `bl +8` to `bl +12` (03 00 00 94 -> target 0x408010)!
    let text_after: Vec<u8> = [
        0x21u8, 0x04, 0x00, 0x91, 0x03, 0x00, 0x00, 0x94, // bl 0x408010 at VMA 0x408004
        0xc0, 0x03, 0x5f, 0xd6, 0x00, 0x08, 0x00, 0x91, 0xc0, 0x03, 0x5f, 0xd6,
    ]
    .to_vec();
    let mut after_bytes = build_elf64(
        183,
        0x408000,
        &text_after,
        0x409000,
        b"AFTER_RODATA_DIFF\0",
        &[("main", 0x408000, 12, 1)],
    );
    // Physically relocate `.text` inside `after_bytes` to offset 0x200 so `sec_after.offset != sec_before.offset`.
    let shdr_off = u64::from_le_bytes(after_bytes[40..48].try_into().unwrap()) as usize;
    let new_text_off = (after_bytes.len().div_ceil(16) * 16) as u64;
    after_bytes.resize(new_text_off as usize, 0);
    after_bytes.extend_from_slice(&text_after);
    // Section 1 (.text) header starts at shdr_off + 64; sh_offset is at +24..+32.
    let text_sh_off_field = shdr_off + 64 + 24;
    after_bytes[text_sh_off_field..text_sh_off_field + 8]
        .copy_from_slice(&new_text_off.to_le_bytes());
    assert_ne!(new_text_off, 0x40);

    let before_path = dir.path().join("before.elf");
    let after_path = dir.path().join("after.elf");
    std::fs::write(&before_path, &before_bytes).unwrap();
    std::fs::write(&after_path, &after_bytes).unwrap();
    let bp = before_path.to_str().unwrap();
    let ap = after_path.to_str().unwrap();

    // 1. Human `--section .text --disasm` uses `sec_before` offset/VMA for `-` and `sec_after` offset/VMA for `+`
    let diff_out = bsed(&["diff", bp, ap, "--section", ".text", "--disasm"]);
    assert!(
        diff_out.status.success(),
        "{}",
        String::from_utf8_lossy(&diff_out.stderr)
    );
    let diff_txt = String::from_utf8(diff_out.stdout).unwrap();
    let expected_minus_off = format!("- {:#010x}", 0x44u64);
    let expected_plus_off = format!("+ {:#010x}", new_text_off + 4);
    assert!(
        diff_txt.contains(&expected_minus_off),
        "expected before offset {expected_minus_off} in:\n{diff_txt}"
    );
    assert!(
        diff_txt.contains(&expected_plus_off),
        "expected shifted after offset {expected_plus_off} in:\n{diff_txt}"
    );
    assert!(
        diff_txt.contains("- bl 0x40100c") && diff_txt.contains("+ bl 0x408010"),
        "expected distinct before/after VMA branch targets in:\n{diff_txt}"
    );

    // 2. `--section .text --patch --disasm` emits BOTH input_sha256 & output_sha256 and shifted after_disasm
    let patch_out = bsed(&["diff", bp, ap, "--section", ".text", "--patch", "--disasm"]);
    assert!(
        patch_out.status.success(),
        "{}",
        String::from_utf8_lossy(&patch_out.stderr)
    );
    let patch_json: Value = serde_json::from_slice(&patch_out.stdout).unwrap();
    assert!(
        patch_json["input_sha256"].is_string() && patch_json["output_sha256"].is_string(),
        "expected both input_sha256 and output_sha256: {patch_json}"
    );
    assert_eq!(patch_json["edits"][0]["before_disasm"][0], "bl 0x40100c");
    assert_eq!(patch_json["edits"][0]["after_disasm"][0], "bl 0x408010");

    // 3. `bsed apply --checked` succeeds forward AND reverse, and rejects wrong input
    let patched_path = dir.path().join("patched.elf");
    let fwd = bsed_stdin(
        &[
            "apply",
            bp,
            "--checked",
            "-o",
            patched_path.to_str().unwrap(),
        ],
        &patch_out.stdout,
    );
    assert!(
        fwd.status.success(),
        "apply --checked forward failed: {}",
        String::from_utf8_lossy(&fwd.stderr)
    );
    let patched_bytes = std::fs::read(&patched_path).unwrap();
    assert_eq!(
        &patched_bytes[0x40..0x40 + text_after.len()],
        &text_after[..]
    );
    assert!(
        patched_bytes
            .windows(b"BEFORE_RODATA".len())
            .any(|w| w == b"BEFORE_RODATA"),
        "rodata outside .text must remain untouched"
    );

    let restored_path = dir.path().join("restored.elf");
    let rev = bsed_stdin(
        &[
            "apply",
            patched_path.to_str().unwrap(),
            "--reverse",
            "--checked",
            "-o",
            restored_path.to_str().unwrap(),
        ],
        &patch_out.stdout,
    );
    assert!(
        rev.status.success(),
        "apply --reverse --checked failed: {}",
        String::from_utf8_lossy(&rev.stderr)
    );
    assert_eq!(std::fs::read(&restored_path).unwrap(), before_bytes);

    let wrong = bsed_stdin(
        &[
            "apply",
            ap,
            "--checked",
            "-o",
            dir.path().join("bad.elf").to_str().unwrap(),
        ],
        &patch_out.stdout,
    );
    assert!(!wrong.status.success());

    // 4. Piped stdin `before` ALSO emits both SHA-256 hashes identically
    let pipe_patch = bsed_stdin(
        &["diff", "-", ap, "--section", ".text", "--patch"],
        &before_bytes,
    );
    assert!(pipe_patch.status.success());
    let pipe_json: Value = serde_json::from_slice(&pipe_patch.stdout).unwrap();
    assert_eq!(pipe_json["input_sha256"], patch_json["input_sha256"]);
    assert_eq!(pipe_json["output_sha256"], patch_json["output_sha256"]);
}

#[test]
fn wasm64_info_parses_all_import_kinds_and_u64_limits() {
    fn push_uleb64(out: &mut Vec<u8>, mut v: u64) {
        loop {
            let mut b = (v & 0x7f) as u8;
            v >>= 7;
            if v != 0 {
                b |= 0x80;
            }
            out.push(b);
            if v == 0 {
                break;
            }
        }
    }
    fn push_str(out: &mut Vec<u8>, s: &str) {
        push_uleb64(out, s.len() as u64);
        out.extend_from_slice(s.as_bytes());
    }

    let dir = tempfile::tempdir().unwrap();

    // Case 1: Import section (id 2) containing ALL 5 standard Wasm import kinds in order:
    //   0x01 table, 0x03 global, 0x04 tag, 0x02 memory64 (u64 min & max > u32::MAX), 0x00 func.
    let mut imp = Vec::new();
    push_uleb64(&mut imp, 5);
    // 1. table import (0x01): funcref (0x70), flags=0x01 (min+max), min=1, max=16
    push_str(&mut imp, "env");
    push_str(&mut imp, "tbl");
    imp.push(0x01);
    imp.push(0x70);
    imp.push(0x01);
    push_uleb64(&mut imp, 1);
    push_uleb64(&mut imp, 16);
    // 2. global import (0x03): i32 (0x7f), mut=1
    push_str(&mut imp, "env");
    push_str(&mut imp, "glob");
    imp.push(0x03);
    imp.push(0x7f);
    imp.push(0x01);
    // 3. tag import (0x04): attr=0x00, typeidx=0
    push_str(&mut imp, "env");
    push_str(&mut imp, "exc");
    imp.push(0x04);
    imp.push(0x00);
    push_uleb64(&mut imp, 0);
    // 4. memory64 import (0x02): flags=0x05 (memory64 + max), min=0x1_0000_0001 (> u32::MAX!), max=0x2_0000_0000
    push_str(&mut imp, "env");
    push_str(&mut imp, "mem64");
    imp.push(0x02);
    imp.push(0x05);
    push_uleb64(&mut imp, 0x1_0000_0001u64);
    push_uleb64(&mut imp, 0x2_0000_0000u64);
    // 5. func import (0x00): typeidx=0
    push_str(&mut imp, "env");
    push_str(&mut imp, "after_mem64");
    imp.push(0x00);
    push_uleb64(&mut imp, 0);

    let mut wasm_imp = b"\0asm\x01\x00\x00\x00".to_vec();
    wasm_imp.push(2);
    push_uleb64(&mut wasm_imp, imp.len() as u64);
    wasm_imp.extend_from_slice(&imp);

    let imp_path = dir.path().join("imports64.wasm");
    std::fs::write(&imp_path, &wasm_imp).unwrap();
    let out = bsed(&["info", imp_path.to_str().unwrap(), "--all", "--json"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let info: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(info["format"], "WebAssembly");
    assert_eq!(info["arch"], "wasm64");
    let names: Vec<&str> = info["imports"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, vec!["tbl", "glob", "exc", "mem64", "after_mem64"]);

    // Case 2: Memory section (id 5) with memory64 64-bit limits > u32::MAX followed by second memory
    let mut mem = Vec::new();
    push_uleb64(&mut mem, 2);
    mem.push(0x05); // flags: memory64 + has_max
    push_uleb64(&mut mem, 0x1_0000_0005u64);
    push_uleb64(&mut mem, 0x3_0000_0000u64);
    mem.push(0x00); // second 32-bit memory
    push_uleb64(&mut mem, 1);

    let mut wasm_mem = b"\0asm\x01\x00\x00\x00".to_vec();
    wasm_mem.push(5);
    push_uleb64(&mut wasm_mem, mem.len() as u64);
    wasm_mem.extend_from_slice(&mem);
    let mem_path = dir.path().join("mem64.wasm");
    std::fs::write(&mem_path, &wasm_mem).unwrap();
    let out = bsed(&["info", mem_path.to_str().unwrap(), "--json"]);
    assert!(out.status.success());
    let mem_info: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(mem_info["arch"], "wasm64");

    // Case 3: Table section (id 4) with table64 (`flags = 0x04`, 64-bit min > u32::MAX)
    let mut tbl = Vec::new();
    push_uleb64(&mut tbl, 1);
    tbl.push(0x70); // funcref
    tbl.push(0x04); // table64
    push_uleb64(&mut tbl, 0x1_0000_0000u64);
    let mut wasm_tbl = b"\0asm\x01\x00\x00\x00".to_vec();
    wasm_tbl.push(4);
    push_uleb64(&mut wasm_tbl, tbl.len() as u64);
    wasm_tbl.extend_from_slice(&tbl);
    let tbl_path = dir.path().join("tbl64.wasm");
    std::fs::write(&tbl_path, &wasm_tbl).unwrap();
    let out = bsed(&["info", tbl_path.to_str().unwrap(), "--json"]);
    assert!(out.status.success());
    let tbl_info: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(tbl_info["arch"], "wasm64");
}

#[test]
fn patch_at_asm_resolves_container_vma_across_file_redir_and_pipe() {
    let dir = tempfile::tempdir().unwrap();

    // 1. ARM64 ELF64: `.text` at file offset 0x40, VMA 0x401000
    let a64_text = [
        0x1fu8, 0x20, 0x03, 0xd5, // nop @ 0x401000
        0x1f, 0x20, 0x03, 0xd5, // nop @ 0x401004
        0xc0, 0x03, 0x5f, 0xd6, // ret @ 0x401008
    ];
    let a64_elf = build_elf64(183, 0x401000, &a64_text, 0x402000, b"a\0", &[]);
    let a64_path = dir.path().join("a64.elf");
    std::fs::write(&a64_path, &a64_elf).unwrap();
    let ap = a64_path.to_str().unwrap();

    let file_out = bsed(&[
        "patch",
        ap,
        "--arch",
        "arm64",
        "--at",
        "0x40",
        "--asm",
        "--replace",
        "b 0x401008",
        "-o",
        "-",
    ]);
    assert!(
        file_out.status.success(),
        "{}",
        String::from_utf8_lossy(&file_out.stderr)
    );
    assert_eq!(&file_out.stdout[0x40..0x44], &[0x02, 0x00, 0x00, 0x14]);

    let pipe_out = bsed_stdin(
        &[
            "patch",
            "-",
            "--arch",
            "arm64",
            "--at",
            "0x40",
            "--asm",
            "--replace",
            "b 0x401008",
            "-o",
            "-",
        ],
        &a64_elf,
    );
    assert!(
        pipe_out.status.success(),
        "{}",
        String::from_utf8_lossy(&pipe_out.stderr)
    );
    assert_eq!(pipe_out.stdout, file_out.stdout);

    let redir_out = Command::new(env!("CARGO_BIN_EXE_bsed"))
        .args([
            "patch",
            "-",
            "--arch",
            "arm64",
            "--at",
            "0x40",
            "--asm",
            "--replace",
            "b 0x401008",
            "-o",
            "-",
        ])
        .stdin(Stdio::from(std::fs::File::open(&a64_path).unwrap()))
        .output()
        .unwrap();
    assert!(
        redir_out.status.success(),
        "{}",
        String::from_utf8_lossy(&redir_out.stderr)
    );
    assert_eq!(redir_out.stdout, file_out.stdout);

    // 2. x86_64 ELF64: `.text` at file offset 0x40, VMA 0x401000
    let x64_text = [0x90u8; 20];
    let x64_elf = build_elf64(62, 0x401000, &x64_text, 0x402000, b"x\0", &[]);
    let x64_path = dir.path().join("x64.elf");
    std::fs::write(&x64_path, &x64_elf).unwrap();
    let xp = x64_path.to_str().unwrap();

    let x_file = bsed(&[
        "patch",
        xp,
        "--arch",
        "x86_64",
        "--at",
        "0x40",
        "--asm",
        "--replace",
        "jmp 0x401010",
        "-o",
        "-",
    ]);
    assert!(
        x_file.status.success(),
        "{}",
        String::from_utf8_lossy(&x_file.stderr)
    );
    let x_pipe = bsed_stdin(
        &[
            "patch",
            "-",
            "--arch",
            "x86_64",
            "--at",
            "0x40",
            "--asm",
            "--replace",
            "jmp 0x401010",
            "-o",
            "-",
        ],
        &x64_elf,
    );
    assert!(x_pipe.status.success());
    assert_eq!(x_pipe.stdout, x_file.stdout);

    let x_redir = Command::new(env!("CARGO_BIN_EXE_bsed"))
        .args([
            "patch",
            "-",
            "--arch",
            "x86_64",
            "--at",
            "0x40",
            "--asm",
            "--replace",
            "jmp 0x401010",
            "-o",
            "-",
        ])
        .stdin(Stdio::from(std::fs::File::open(&x64_path).unwrap()))
        .output()
        .unwrap();
    assert!(x_redir.status.success());
    assert_eq!(x_redir.stdout, x_file.stdout);
}

#[test]
fn preview_disasm_parity_across_patch_at_diff_and_apply_stdin_and_precondition_arch() {
    let dir = tempfile::tempdir().unwrap();
    let text_v1: Vec<u8> = [
        0x21u8, 0x04, 0x00, 0x91, // add x1, x1, #1 @ 0x401000
        0x02, 0x00, 0x00, 0x94, // bl 0x40100c     @ 0x401004
        0xc0, 0x03, 0x5f, 0xd6, // ret             @ 0x401008
        0x00, 0x08, 0x00, 0x91, // add x0, x0, #2  @ 0x40100c
        0xc0, 0x03, 0x5f, 0xd6, // ret             @ 0x401010
    ]
    .to_vec();
    let mut text_v2 = text_v1.clone();
    text_v2[4] = 0x03; // 1-byte hunk changing `bl 0x40100c` -> `bl 0x401010`!

    let elf_v1 = build_elf64(183, 0x401000, &text_v1, 0x402000, b"v1\0", &[]);
    let elf_v2 = build_elf64(183, 0x401000, &text_v2, 0x402000, b"v1\0", &[]);
    let p1 = dir.path().join("v1.elf");
    let p2 = dir.path().join("v2.elf");
    std::fs::write(&p1, &elf_v1).unwrap();
    std::fs::write(&p2, &elf_v2).unwrap();
    let s1 = p1.to_str().unwrap();
    let s2 = p2.to_str().unwrap();

    // 1. Non-section `diff - after.elf --disasm` resolves VMA identically to regular file
    let d_file = bsed(&["diff", s1, s2, "--disasm"]);
    let d_pipe = bsed_stdin(&["diff", "-", s2, "--disasm"], &elf_v1);
    assert!(d_file.status.success() && d_pipe.status.success());
    let d_pipe_txt = String::from_utf8(d_pipe.stdout).unwrap();
    assert!(
        d_pipe_txt.contains("- bl 0x40100c") && d_pipe_txt.contains("+ bl 0x401010"),
        "non-section piped diff --disasm lost VMA:\n{d_pipe_txt}"
    );

    // 2. `apply` with 1-byte diff hunk snaps to full instruction (`bl 0x40100c`/`bl 0x401010`), both file & stdin!
    let diff_patch = bsed(&["diff", s1, s2, "--patch"]);
    assert!(diff_patch.status.success());
    let patch_str = String::from_utf8(diff_patch.stdout).unwrap();

    let a_file = bsed(&["apply", s1, "--patch-json", &patch_str, "--disasm"]);
    let a_pipe = bsed_stdin(
        &["apply", "-", "--patch-json", &patch_str, "--disasm"],
        &elf_v1,
    );
    assert!(
        a_file.status.success() && a_pipe.status.success(),
        "file stderr={} pipe stderr={}",
        String::from_utf8_lossy(&a_file.stderr),
        String::from_utf8_lossy(&a_pipe.stderr)
    );
    for (label, out) in [("file", &a_file.stdout), ("pipe", &a_pipe.stdout)] {
        let txt = String::from_utf8(out.clone()).unwrap();
        assert!(
            txt.contains("- bl 0x40100c") && txt.contains("+ bl 0x401010"),
            "{label} apply --disasm failed to snap 1-byte hunk:\n{txt}"
        );
    }

    // 3. `apply raw.bin --patch-json ... --disasm` picks up `precondition.arch` on raw binary!
    let raw_bin = dir.path().join("raw.bin");
    std::fs::write(&raw_bin, &text_v1).unwrap();
    let raw_plan = bsed(&[
        "patch",
        raw_bin.to_str().unwrap(),
        "--at",
        "0",
        "--arch",
        "arm64",
        "--asm",
        "--replace",
        "nop",
        "--json",
    ]);
    assert!(raw_plan.status.success());
    let raw_apply = bsed_stdin(
        &["apply", raw_bin.to_str().unwrap(), "--disasm"],
        &raw_plan.stdout,
    );
    assert!(raw_apply.status.success());
    let raw_txt = String::from_utf8(raw_apply.stdout).unwrap();
    assert!(
        raw_txt.contains("- add x1, x1, #1") && raw_txt.contains("+ nop"),
        "apply --disasm on raw file ignored precondition.arch:\n{raw_txt}"
    );

    // 4. `patch - --at 0x40 --replace 1f2003d5 --disasm` (piped and redirected stdin)
    let p_pipe = bsed_stdin(
        &[
            "patch",
            "-",
            "--at",
            "0x40",
            "--replace",
            "1f2003d5",
            "--disasm",
        ],
        &elf_v1,
    );
    assert!(p_pipe.status.success());
    let p_pipe_txt = String::from_utf8(p_pipe.stdout).unwrap();
    assert!(
        p_pipe_txt.contains("- add x1, x1, #1") && p_pipe_txt.contains("+ nop"),
        "piped patch --at --disasm dropped disassembly:\n{p_pipe_txt}"
    );

    let p_redir = Command::new(env!("CARGO_BIN_EXE_bsed"))
        .args([
            "patch",
            "-",
            "--at",
            "0x40",
            "--replace",
            "1f2003d5",
            "--disasm",
        ])
        .stdin(Stdio::from(std::fs::File::open(&p1).unwrap()))
        .output()
        .unwrap();
    assert!(p_redir.status.success());
    let p_redir_txt = String::from_utf8(p_redir.stdout).unwrap();
    assert!(
        p_redir_txt.contains("- add x1, x1, #1") && p_redir_txt.contains("+ nop"),
        "redirected patch --at --disasm dropped disassembly:\n{p_redir_txt}"
    );
}

#[test]
fn strings_utf8_preserves_trailing_strings_after_incomplete_lead_byte_at_eof() {
    // 1. `\xf0AB` at EOF -> must emit "AB" at offset 1
    let out = bsed_stdin(
        &["strings", "--encoding", "utf8", "-n", "2", "--json", "-"],
        b"\xf0AB",
    );
    assert!(out.status.success());
    let row: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(row["offset"], 1);
    assert_eq!(row["text"], "AB");

    // 2. `hi\xf0AB` at EOF -> must flush "hi" at 0 and emit "AB" at 3
    let out = bsed_stdin(
        &["strings", "--encoding", "utf8", "-n", "2", "--json", "-"],
        b"hi\xf0AB",
    );
    assert!(out.status.success());
    let rows: Vec<Value> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["text"], "hi");
    assert_eq!(rows[0]["offset"], 0);
    assert_eq!(rows[1]["text"], "AB");
    assert_eq!(rows[1]["offset"], 3);

    // 3. `\xf0\xc3\xa9` at EOF -> must decode trailing valid 2-byte UTF-8 "é" at offset 1
    let out = bsed_stdin(
        &["strings", "--encoding", "utf8", "-n", "1", "--json", "-"],
        b"\xf0\xc3\xa9",
    );
    assert!(out.status.success());
    let row: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(row["offset"], 1);
    assert_eq!(row["text"], "é");

    // 4. Nested incomplete lead bytes `\xf0\xf0AB` at EOF -> must emit "AB" at offset 2
    let out = bsed_stdin(
        &["strings", "--encoding", "utf8", "-n", "2", "--json", "-"],
        b"\xf0\xf0AB",
    );
    assert!(out.status.success());
    let row: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(row["offset"], 2);
    assert_eq!(row["text"], "AB");

    // 5. 64 KiB streaming chunk boundary + incomplete lead byte at EOF
    let mut chunk_tail = vec![0u8; 65535];
    chunk_tail.extend_from_slice(b"\xf0AB");
    let out = bsed_stdin(
        &["strings", "--encoding", "utf8", "-n", "2", "--json", "-"],
        &chunk_tail,
    );
    assert!(out.status.success());
    let row: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(row["offset"], 65536);
    assert_eq!(row["text"], "AB");
}

#[test]
fn ux_inplace_stdin_error_asm_classes_samples_and_macho_arm64e_slices() {
    // 1. `-i` on stdin fails immediately with `--in-place requires a regular input file` even with `--nop`
    for args in [
        &["patch", "-", "--at", "0", "--remove", "4", "--nop", "-i"][..],
        &["patch", "-", "--find", "55", "--nop", "-i"][..],
    ] {
        let out = bsed_stdin(args, &[0x55; 8]);
        assert!(!out.status.success());
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(
            err.contains("--in-place requires a regular input file"),
            "args={args:?} wrong error: {err}"
        );
    }

    // 2. `asm --classes` examples across arm64, arm32, powerpc64 are clean & concise
    for arch in ["arm64", "arm32", "powerpc64"] {
        let out = bsed(&["asm", "--classes", "--arch", arch, "--json"]);
        assert!(out.status.success());
        let json: Value = serde_json::from_slice(&out.stdout).unwrap();
        for cls in json["classes"].as_array().unwrap() {
            let name = cls["name"].as_str().unwrap();
            let examples: Vec<&str> = cls["examples"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap())
                .collect();
            for ex in &examples {
                assert!(
                    !ex.trim().is_empty() && !ex.contains("**") && ex.len() <= 24,
                    "arch={arch} class={name} had bad example {ex:?}"
                );
            }
            if name == "fpimm" {
                assert_eq!(examples, vec!["0", "0.5", "1", "2"]);
            }
        }
    }

    // 3. Universal Mach-O distinguishes `x86_64`, `arm64`, `arm64e`, and `arm64e.x1` slices in `bsed info`
    fn minimal_macho64_slice(cputype: u32, cpusubtype: u32, text: &[u8]) -> Vec<u8> {
        let header_size: u32 = 32;
        let seg_cmd_size: u32 = 72 + 80;
        let fileoff: u32 = header_size + seg_cmd_size;
        let mut buf = Vec::new();
        buf.extend_from_slice(&0xfeed_facf_u32.to_le_bytes());
        buf.extend_from_slice(&cputype.to_le_bytes());
        buf.extend_from_slice(&cpusubtype.to_le_bytes());
        buf.extend_from_slice(&2u32.to_le_bytes());
        buf.extend_from_slice(&1u32.to_le_bytes());
        buf.extend_from_slice(&seg_cmd_size.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&0x19u32.to_le_bytes());
        buf.extend_from_slice(&seg_cmd_size.to_le_bytes());
        let mut seg = [0u8; 16];
        seg[..6].copy_from_slice(b"__TEXT");
        buf.extend_from_slice(&seg);
        buf.extend_from_slice(&0x1_0000_0000u64.to_le_bytes());
        buf.extend_from_slice(&(u64::from(fileoff) + text.len() as u64).to_le_bytes());
        buf.extend_from_slice(&0u64.to_le_bytes());
        buf.extend_from_slice(&(u64::from(fileoff) + text.len() as u64).to_le_bytes());
        buf.extend_from_slice(&5u32.to_le_bytes());
        buf.extend_from_slice(&5u32.to_le_bytes());
        buf.extend_from_slice(&1u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        let mut sec = [0u8; 16];
        sec[..6].copy_from_slice(b"__text");
        buf.extend_from_slice(&sec);
        buf.extend_from_slice(&seg);
        buf.extend_from_slice(&(0x1_0000_0000u64 + u64::from(fileoff)).to_le_bytes());
        buf.extend_from_slice(&(text.len() as u64).to_le_bytes());
        buf.extend_from_slice(&fileoff.to_le_bytes());
        buf.extend_from_slice(&2u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&0x8000_0400u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(text);
        buf
    }

    let s_x64 = minimal_macho64_slice(0x0100_0007, 3, &[0x90, 0xc3]);
    let s_a64 = minimal_macho64_slice(0x0100_000c, 0, &[0x1f, 0x20, 0x03, 0xd5]);
    let s_a64e = minimal_macho64_slice(0x0100_000c, 2 | 0x8000_0000, &[0xc0, 0x03, 0x5f, 0xd6]);
    let s_a64ex1 = minimal_macho64_slice(0x0100_000c, 12 | 0x8000_0000, &[0x1f, 0x20, 0x03, 0xd5]);
    let slices: [(u32, u32, &[u8]); 4] = [
        (0x0100_0007, 3, &s_x64),
        (0x0100_000c, 0, &s_a64),
        (0x0100_000c, 2 | 0x8000_0000, &s_a64e),
        (0x0100_000c, 12 | 0x8000_0000, &s_a64ex1),
    ];
    let mut fat = Vec::new();
    fat.extend_from_slice(&0xcafe_babe_u32.to_be_bytes());
    fat.extend_from_slice(&(slices.len() as u32).to_be_bytes());
    let mut cursor = 8 + slices.len() * 20;
    cursor = cursor.div_ceil(16) * 16;
    let mut offsets = Vec::new();
    for &(_, _, data) in &slices {
        offsets.push(cursor as u32);
        cursor = (cursor + data.len()).div_ceil(16) * 16;
    }
    for (idx, &(cputype, cpusubtype, data)) in slices.iter().enumerate() {
        fat.extend_from_slice(&cputype.to_be_bytes());
        fat.extend_from_slice(&cpusubtype.to_be_bytes());
        fat.extend_from_slice(&offsets[idx].to_be_bytes());
        fat.extend_from_slice(&(data.len() as u32).to_be_bytes());
        fat.extend_from_slice(&4u32.to_be_bytes());
    }
    for (idx, &(_, _, data)) in slices.iter().enumerate() {
        fat.resize(offsets[idx] as usize, 0);
        fat.extend_from_slice(data);
    }

    let dir = tempfile::tempdir().unwrap();
    let fat_path = dir.path().join("multi.macho");
    std::fs::write(&fat_path, &fat).unwrap();
    let out = bsed(&["info", fat_path.to_str().unwrap(), "--json"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let info: Value = serde_json::from_slice(&out.stdout).unwrap();
    let slice_arches: Vec<&str> = info["slices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["arch"].as_str().unwrap())
        .collect();
    assert_eq!(slice_arches, vec!["x86_64", "arm64", "arm64e", "arm64e.x1"]);

    // `--arch arm64` selects the `arm64` slice (`nop`), `--arch arm64e` selects `arm64e` (`ret`),
    // and `--arch arm64e.x1` selects the subtype-12 `arm64e.x1` slice (`add x1, x1, #1`) cleanly!
    let s_a64ex1_add =
        minimal_macho64_slice(0x0100_000c, 12 | 0x8000_0000, &[0x21, 0x04, 0x00, 0x91]);
    let mut fat2 = fat.clone();
    let x1_off = offsets[3] as usize;
    fat2[x1_off..x1_off + s_a64ex1_add.len()].copy_from_slice(&s_a64ex1_add);
    std::fs::write(&fat_path, &fat2).unwrap();

    let d_a64 = bsed(&[
        "disasm",
        "--section",
        "__TEXT,__text",
        "--arch",
        "arm64",
        fat_path.to_str().unwrap(),
    ]);
    let d_a64e = bsed(&[
        "disasm",
        "--section",
        "__TEXT,__text",
        "--arch",
        "arm64e",
        fat_path.to_str().unwrap(),
    ]);
    let d_a64ex1 = bsed(&[
        "disasm",
        "--section",
        "__TEXT,__text",
        "--arch",
        "arm64e.x1",
        fat_path.to_str().unwrap(),
    ]);
    let info_x1 = bsed(&[
        "info",
        "--arch",
        "arm64e.x1",
        fat_path.to_str().unwrap(),
        "--json",
    ]);
    assert!(
        d_a64.status.success()
            && d_a64e.status.success()
            && d_a64ex1.status.success()
            && info_x1.status.success(),
        "x1 disasm stderr={} info stderr={}",
        String::from_utf8_lossy(&d_a64ex1.stderr),
        String::from_utf8_lossy(&info_x1.stderr)
    );
    assert!(String::from_utf8(d_a64.stdout).unwrap().contains("nop"));
    assert!(String::from_utf8(d_a64e.stdout).unwrap().contains("ret"));
    assert!(
        String::from_utf8(d_a64ex1.stdout)
            .unwrap()
            .contains("add x1, x1, #1")
    );
    let info_x1_json: Value = serde_json::from_slice(&info_x1.stdout).unwrap();
    assert_eq!(info_x1_json["arch"], "arm64e");
    assert_eq!(info_x1_json["sections"][0]["arch"], "arm64e");
    assert_eq!(info_x1_json["sections"][0]["offset"], offsets[3] + 184);

    // AUD-COH-01: `info --arch arm64e --json` and `disasm --section __TEXT,__text --arch arm64e --json`
    // must report `"arm64e"` consistently on top-level `arch`, every `sections[*].arch`, and
    // section-scoped disassembly rows (matching `--symbol`, `--vma`, and `-s`).
    let info_a64e = bsed(&[
        "info",
        "--arch",
        "arm64e",
        fat_path.to_str().unwrap(),
        "--json",
    ]);
    assert!(info_a64e.status.success());
    let info_a64e_json: Value = serde_json::from_slice(&info_a64e.stdout).unwrap();
    assert_eq!(info_a64e_json["arch"], "arm64e");
    assert_eq!(info_a64e_json["sections"][0]["arch"], "arm64e");
    let d_a64e_json = bsed(&[
        "disasm",
        "--section",
        "__TEXT,__text",
        "--arch",
        "arm64e",
        "--json",
        fat_path.to_str().unwrap(),
    ]);
    assert!(d_a64e_json.status.success());
    let d_a64e_row: Value = serde_json::from_str(
        String::from_utf8(d_a64e_json.stdout)
            .unwrap()
            .lines()
            .next()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(d_a64e_row["arch"], "arm64e");
}

#[test]
fn elf_vma_map_excludes_non_alloc_sections_and_matches_file_and_pipe_over_256k() {
    let dir = tempfile::tempdir().unwrap();

    // Build a realistic linked ELF64 (>260 KiB so piped stdin crosses the 256 KiB header prefix)
    // with a single PT_LOAD covering `.text` (0x401000) and `.rodata` (0x445000), followed by
    // non-allocated (SHF_ALLOC == 0, sh_addr == 0) `.comment` and `.shstrtab` outside PT_LOAD.
    let text_len = 264 * 1024usize;
    let mut text = vec![0u8; text_len];
    text[..4].copy_from_slice(&[0x1f, 0x20, 0x03, 0xd5]); // nop
    let rodata = b"MappedRodataString\0";
    let comment = b"GCC: (AuditTest) 14.2.0\0";
    let shstrtab = b"\0.text\0.rodata\0.comment\0.shstrtab\0";

    let ehdr_size = 64u64;
    let phdr_off = ehdr_size;
    let phdr_size = 56u64;
    let text_off = 0x1000u64;
    let rodata_off = text_off + text_len as u64;
    let load_filesz = (rodata_off + rodata.len() as u64) - text_off;
    let comment_off = (rodata_off + rodata.len() as u64).div_ceil(16) * 16;
    let shstrtab_off = comment_off + comment.len() as u64;
    let shdr_off = (shstrtab_off + shstrtab.len() as u64).div_ceil(8) * 8;

    let text_vma = 0x401000u64;
    let rodata_vma = text_vma + (rodata_off - text_off);

    let mut buf = Vec::new();
    buf.extend_from_slice(b"\x7fELF");
    buf.push(2); // ELFCLASS64
    buf.push(1); // ELFDATA2LSB
    buf.push(1); // EV_CURRENT
    buf.extend_from_slice(&[0u8; 9]);
    buf.extend_from_slice(&2u16.to_le_bytes()); // ET_EXEC
    buf.extend_from_slice(&183u16.to_le_bytes()); // EM_AARCH64
    buf.extend_from_slice(&1u32.to_le_bytes());
    buf.extend_from_slice(&text_vma.to_le_bytes());
    buf.extend_from_slice(&phdr_off.to_le_bytes());
    buf.extend_from_slice(&shdr_off.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());
    buf.extend_from_slice(&64u16.to_le_bytes());
    buf.extend_from_slice(&(phdr_size as u16).to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes()); // e_phnum = 1
    buf.extend_from_slice(&64u16.to_le_bytes());
    buf.extend_from_slice(&5u16.to_le_bytes()); // e_shnum = 5
    buf.extend_from_slice(&4u16.to_le_bytes()); // e_shstrndx = 4

    // PT_LOAD covering text_off..text_off+load_filesz at text_vma
    buf.extend_from_slice(&1u32.to_le_bytes()); // PT_LOAD
    buf.extend_from_slice(&5u32.to_le_bytes()); // PF_R | PF_X
    buf.extend_from_slice(&text_off.to_le_bytes());
    buf.extend_from_slice(&text_vma.to_le_bytes());
    buf.extend_from_slice(&text_vma.to_le_bytes());
    buf.extend_from_slice(&load_filesz.to_le_bytes());
    buf.extend_from_slice(&load_filesz.to_le_bytes());
    buf.extend_from_slice(&0x1000u64.to_le_bytes());

    buf.resize(text_off as usize, 0);
    buf.extend_from_slice(&text);
    buf.extend_from_slice(rodata);
    buf.resize(comment_off as usize, 0);
    buf.extend_from_slice(comment);
    buf.extend_from_slice(shstrtab);
    buf.resize(shdr_off as usize, 0);

    let push_shdr = |buf: &mut Vec<u8>,
                     sh_name: u32,
                     sh_type: u32,
                     sh_flags: u64,
                     sh_addr: u64,
                     sh_offset: u64,
                     sh_size: u64| {
        buf.extend_from_slice(&sh_name.to_le_bytes());
        buf.extend_from_slice(&sh_type.to_le_bytes());
        buf.extend_from_slice(&sh_flags.to_le_bytes());
        buf.extend_from_slice(&sh_addr.to_le_bytes());
        buf.extend_from_slice(&sh_offset.to_le_bytes());
        buf.extend_from_slice(&sh_size.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&8u64.to_le_bytes());
        buf.extend_from_slice(&0u64.to_le_bytes());
    };
    push_shdr(&mut buf, 0, 0, 0, 0, 0, 0); // 0: NULL
    push_shdr(&mut buf, 1, 1, 6, text_vma, text_off, text_len as u64); // 1: .text (SHF_ALLOC|SHF_EXECINSTR)
    push_shdr(
        &mut buf,
        7,
        1,
        2,
        rodata_vma,
        rodata_off,
        rodata.len() as u64,
    ); // 2: .rodata (SHF_ALLOC)
    push_shdr(&mut buf, 15, 1, 0x30, 0, comment_off, comment.len() as u64); // 3: .comment (SHF_MERGE|SHF_STRINGS, NOT SHF_ALLOC!)
    push_shdr(&mut buf, 24, 3, 0, 0, shstrtab_off, shstrtab.len() as u64); // 4: .shstrtab (NOT SHF_ALLOC!)

    let elf_path = dir.path().join("big.elf");
    std::fs::write(&elf_path, &buf).unwrap();
    let p = elf_path.to_str().unwrap();

    // 1. VMA 0x0 must NOT resolve to `.comment` on patch, dump, or disasm
    for args in [
        &["patch", p, "--vma", "0x0", "--replace", "41"][..],
        &["dump", p, "--vma", "0x0", "-l", "8"][..],
        &["disasm", p, "--vma", "0x4", "-n", "1"][..],
    ] {
        let out = bsed(args);
        assert!(
            !out.status.success(),
            "args={args:?} unexpectedly succeeded on unmapped VMA 0x0"
        );
    }

    // 2. `strings --vma --json` annotates `.rodata` VMA, omits VMA for `.comment`/`.shstrtab`,
    //    and is identical across file, redirected stdin, and piped stdin (>256 KiB)!
    let f_out = bsed(&["strings", "--vma", "--json", p]);
    let p_out = bsed_stdin(&["strings", "--vma", "--json", "-"], &buf);
    let r_out = Command::new(env!("CARGO_BIN_EXE_bsed"))
        .args(["strings", "--vma", "--json", "-"])
        .stdin(Stdio::from(std::fs::File::open(&elf_path).unwrap()))
        .output()
        .unwrap();
    assert!(f_out.status.success() && p_out.status.success() && r_out.status.success());

    let parse = |raw: &[u8]| -> Vec<Value> {
        String::from_utf8(raw.to_vec())
            .unwrap()
            .lines()
            .map(|l| {
                let mut v: Value = serde_json::from_str(l).unwrap();
                v.as_object_mut().unwrap().remove("path");
                v
            })
            .collect()
    };
    let f_rows = parse(&f_out.stdout);
    let p_rows = parse(&p_out.stdout);
    let r_rows = parse(&r_out.stdout);
    assert_eq!(
        p_rows, f_rows,
        "piped >256KiB ELF strings --vma diverged from file"
    );
    assert_eq!(
        r_rows, f_rows,
        "redirected >256KiB ELF strings --vma diverged from file"
    );

    let ro_row = f_rows
        .iter()
        .find(|r| r["text"] == "MappedRodataString")
        .expect("missing rodata string");
    assert_eq!(ro_row["vma"], rodata_vma);
    let comment_row = f_rows
        .iter()
        .find(|r| r["text"] == "GCC: (AuditTest) 14.2.0")
        .expect("missing comment string");
    assert!(
        comment_row.get("vma").is_none(),
        "non-SHF_ALLOC .comment must not fabricate VMA: {comment_row}"
    );
}

#[test]
fn x86_whole_file_diff_and_apply_disasm_clamp_anchor_to_section_start() {
    let dir = tempfile::tempdir().unwrap();
    // Construct two x86_64 Mach-O64 binaries where `__TEXT,__text` begins at 0xf8
    // (`add ecx, 0x1; ret` vs `add ecx, 0x2; ret`), and byte 0xf7 right before `__text`
    // is `0xbb` (`mov ebx, imm32`) which would swallow `83 c1 01` if lookback crossed
    // backward out of `__text`!
    fn make_x64_macho_with_pre_text_trap(text: &[u8]) -> Vec<u8> {
        let seg_cmd_size: u32 = 72 + 80;
        let text_fileoff: u32 = 0xf8; // leaves padding bytes 0xb8..0xf8 before __text
        let mut buf = Vec::new();
        buf.extend_from_slice(&0xfeed_facf_u32.to_le_bytes());
        buf.extend_from_slice(&0x0100_0007_u32.to_le_bytes()); // X86_64
        buf.extend_from_slice(&3u32.to_le_bytes());
        buf.extend_from_slice(&2u32.to_le_bytes());
        buf.extend_from_slice(&1u32.to_le_bytes());
        buf.extend_from_slice(&seg_cmd_size.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());

        buf.extend_from_slice(&0x19u32.to_le_bytes());
        buf.extend_from_slice(&seg_cmd_size.to_le_bytes());
        let mut seg = [0u8; 16];
        seg[..6].copy_from_slice(b"__TEXT");
        buf.extend_from_slice(&seg);
        buf.extend_from_slice(&0x1_0000_0000u64.to_le_bytes());
        buf.extend_from_slice(&(u64::from(text_fileoff) + text.len() as u64).to_le_bytes());
        buf.extend_from_slice(&0u64.to_le_bytes());
        buf.extend_from_slice(&(u64::from(text_fileoff) + text.len() as u64).to_le_bytes());
        buf.extend_from_slice(&5u32.to_le_bytes());
        buf.extend_from_slice(&5u32.to_le_bytes());
        buf.extend_from_slice(&1u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());

        let mut sec = [0u8; 16];
        sec[..6].copy_from_slice(b"__text");
        buf.extend_from_slice(&sec);
        buf.extend_from_slice(&seg);
        buf.extend_from_slice(&(0x1_0000_0000u64 + u64::from(text_fileoff)).to_le_bytes());
        buf.extend_from_slice(&(text.len() as u64).to_le_bytes());
        buf.extend_from_slice(&text_fileoff.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&0x8000_0400u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());

        assert!(buf.len() < text_fileoff as usize);
        buf.resize(text_fileoff as usize, 0x00);
        buf[text_fileoff as usize - 1] = 0xbb; // trap opcode right before __text
        buf.extend_from_slice(text);
        buf
    }

    let v1 = dir.path().join("desync1.macho");
    let v2 = dir.path().join("desync2.macho");
    std::fs::write(
        &v1,
        make_x64_macho_with_pre_text_trap(&[0x83, 0xc1, 0x01, 0xc3]),
    )
    .unwrap();
    std::fs::write(
        &v2,
        make_x64_macho_with_pre_text_trap(&[0x83, 0xc1, 0x02, 0xc3]),
    )
    .unwrap();
    let p1 = v1.to_str().unwrap();
    let p2 = v2.to_str().unwrap();

    // 1. Whole-file `diff --disasm`
    let diff_out = bsed(&["diff", p1, p2, "--disasm"]);
    assert!(diff_out.status.success());
    let diff_txt = String::from_utf8(diff_out.stdout).unwrap();
    assert!(
        diff_txt.contains("- add ecx, 0x1")
            && diff_txt.contains("+ add ecx, 0x2")
            && !diff_txt.contains("mov ebx"),
        "whole-file diff --disasm desynchronized across section start:\n{diff_txt}"
    );

    // 2. `diff --patch | apply --disasm`
    let patch_out = bsed(&["diff", p1, p2, "--patch"]);
    assert!(patch_out.status.success());
    let apply_out = bsed_stdin(&["apply", p1, "--disasm"], &patch_out.stdout);
    assert!(apply_out.status.success());
    let apply_txt = String::from_utf8(apply_out.stdout).unwrap();
    assert!(
        apply_txt.contains("- add ecx, 0x1")
            && apply_txt.contains("+ add ecx, 0x2")
            && !apply_txt.contains("mov ebx"),
        "apply --disasm desynchronized across section start:\n{apply_txt}"
    );
}

#[test]
fn macho_arm64e_x1_header_probe_slice_offset_disasm_and_riscv_rs1_kind() {
    // 1. Build a 3-slice universal Mach-O matching macOS `/bin/zsh` (`x86_64`, `arm64e` subtype 2,
    //    `arm64e.x1` subtype 12) and verify `header.rs` & `asm.rs` agree on `arm64e` and `-s` slice probe.
    fn make_slice(cputype: u32, cpusubtype: u32, text: &[u8]) -> Vec<u8> {
        let header_size: u32 = 32;
        let seg_cmd_size: u32 = 72 + 80;
        let fileoff: u32 = header_size + seg_cmd_size;
        let mut buf = Vec::new();
        buf.extend_from_slice(&0xfeed_facf_u32.to_le_bytes());
        buf.extend_from_slice(&cputype.to_le_bytes());
        buf.extend_from_slice(&cpusubtype.to_le_bytes());
        buf.extend_from_slice(&2u32.to_le_bytes());
        buf.extend_from_slice(&1u32.to_le_bytes());
        buf.extend_from_slice(&seg_cmd_size.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&0x19u32.to_le_bytes());
        buf.extend_from_slice(&seg_cmd_size.to_le_bytes());
        let mut seg = [0u8; 16];
        seg[..6].copy_from_slice(b"__TEXT");
        buf.extend_from_slice(&seg);
        buf.extend_from_slice(&0x1_0000_0000u64.to_le_bytes());
        buf.extend_from_slice(&(u64::from(fileoff) + text.len() as u64).to_le_bytes());
        buf.extend_from_slice(&0u64.to_le_bytes());
        buf.extend_from_slice(&(u64::from(fileoff) + text.len() as u64).to_le_bytes());
        buf.extend_from_slice(&5u32.to_le_bytes());
        buf.extend_from_slice(&5u32.to_le_bytes());
        buf.extend_from_slice(&1u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        let mut sec = [0u8; 16];
        sec[..6].copy_from_slice(b"__text");
        buf.extend_from_slice(&sec);
        buf.extend_from_slice(&seg);
        buf.extend_from_slice(&(0x1_0000_0000u64 + u64::from(fileoff)).to_le_bytes());
        buf.extend_from_slice(&(text.len() as u64).to_le_bytes());
        buf.extend_from_slice(&fileoff.to_le_bytes());
        buf.extend_from_slice(&2u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&0x8000_0400u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(text);
        buf
    }

    let s_x64 = make_slice(0x0100_0007, 3, &[0x90, 0xc3]);
    let s_a64e = make_slice(0x0100_000c, 2 | 0x8000_0000, &[0x1f, 0x20, 0x03, 0xd5]);
    let s_a64ex1 = make_slice(0x0100_000c, 12 | 0x8000_0000, &[0xc0, 0x03, 0x5f, 0xd6]);
    let slices: [(u32, u32, &[u8]); 3] = [
        (0x0100_0007, 3, &s_x64),
        (0x0100_000c, 2 | 0x8000_0000, &s_a64e),
        (0x0100_000c, 12 | 0x8000_0000, &s_a64ex1),
    ];
    let mut fat = Vec::new();
    fat.extend_from_slice(&0xcafe_babe_u32.to_be_bytes());
    fat.extend_from_slice(&(slices.len() as u32).to_be_bytes());
    let mut cursor = (8 + slices.len() * 20).div_ceil(16) * 16;
    let mut offsets = Vec::new();
    for &(_, _, data) in &slices {
        offsets.push(cursor as u32);
        cursor = (cursor + data.len()).div_ceil(16) * 16;
    }
    for (idx, &(cputype, cpusubtype, data)) in slices.iter().enumerate() {
        fat.extend_from_slice(&cputype.to_be_bytes());
        fat.extend_from_slice(&cpusubtype.to_be_bytes());
        fat.extend_from_slice(&offsets[idx].to_be_bytes());
        fat.extend_from_slice(&(data.len() as u32).to_be_bytes());
        fat.extend_from_slice(&4u32.to_be_bytes());
    }
    for (idx, &(_, _, data)) in slices.iter().enumerate() {
        fat.resize(offsets[idx] as usize, 0);
        fat.extend_from_slice(data);
    }

    let dir = tempfile::tempdir().unwrap();
    let fat_path = dir.path().join("zsh_like.macho");
    std::fs::write(&fat_path, &fat).unwrap();
    let fp = fat_path.to_str().unwrap();

    // `disasm -s <slice_text_off> -n 1 --json` (no `-l`, no `--arch`) resolves x86_64 & arm64e cleanly!
    let x64_text_off = format!("{:#x}", offsets[0] + 184);
    let out_x64 = bsed(&["disasm", "-s", &x64_text_off, "-n", "1", "--json", fp]);
    assert!(
        out_x64.status.success(),
        "{}",
        String::from_utf8_lossy(&out_x64.stderr)
    );
    let row_x64: Value = serde_json::from_slice(&out_x64.stdout).unwrap();
    assert_eq!(row_x64["arch"], "x86_64");
    assert_eq!(row_x64["text"], "nop");

    let x1_text_off = format!("{:#x}", offsets[2] + 184);
    let out_x1 = bsed(&["disasm", "-s", &x1_text_off, "-n", "1", "--json", fp]);
    assert!(
        out_x1.status.success(),
        "{}",
        String::from_utf8_lossy(&out_x1.stderr)
    );
    let row_x1: Value = serde_json::from_slice(&out_x1.stdout).unwrap();
    assert_eq!(row_x1["arch"], "arm64e");
    assert_eq!(row_x1["text"], "ret");

    // Unqualified offset 0 lists only `(arm64e, x86_64)`, never bogus `arm64`
    let ambig = bsed(&["disasm", "-n", "1", fp]);
    assert!(!ambig.status.success());
    let err = String::from_utf8_lossy(&ambig.stderr);
    assert!(
        err.contains("(arm64e, x86_64)"),
        "unexpected multi-arch message: {err}"
    );

    // 2. RISC-V `rs1` classifies as `register` in `asm --classes`
    let rv = bsed(&["asm", "--classes", "--arch", "riscv64", "--json"]);
    assert!(rv.status.success());
    let rv_json: Value = serde_json::from_slice(&rv.stdout).unwrap();
    let rs1 = rv_json["classes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "rs1")
        .expect("missing riscv64 rs1 class");
    assert_eq!(rs1["kind"], "register");
}

#[test]
fn disasm_respects_symbol_boundaries_across_odd_zero_padding_and_dump_section_uses_vma() {
    let dir = tempfile::tempdir().unwrap();
    // Minimal x86_64 ELF64 where odd 1-byte `0x00` padding at 0x401001 precedes
    // function `target_fn` at 0x401002 (`55 48 89 e5 c3` = `push rbp; mov rbp, rsp; ret`).
    // Without symbol-boundary clamping, `00 55 48` fuses into `add byte ptr [rbp+0x48], dl`
    // and hides `<target_fn>:`.
    let text = [0xc3u8, 0x00, 0x55, 0x48, 0x89, 0xe5, 0xc3];
    let strtab = b"\0first_fn\0target_fn\0";
    let shstrtab = b"\0.text\0.symtab\0.strtab\0.shstrtab\0";

    let ehdr_sz = 64usize;
    let phdr_sz = 56usize;
    let text_off = 0x100usize;
    let sym_off = 0x120usize;
    let mut symtab = Vec::new();
    symtab.extend_from_slice(&[0u8; 24]); // STN_UNDEF
    let push_sym = |buf: &mut Vec<u8>, name_off: u32, addr: u64, size: u64| {
        buf.extend_from_slice(&name_off.to_le_bytes());
        buf.push((1 << 4) | 2); // STB_GLOBAL | STT_FUNC
        buf.push(0);
        buf.extend_from_slice(&1u16.to_le_bytes()); // shndx = .text
        buf.extend_from_slice(&addr.to_le_bytes());
        buf.extend_from_slice(&size.to_le_bytes());
    };
    push_sym(&mut symtab, 1, 0x401000, 1);
    push_sym(&mut symtab, 10, 0x401002, 5);
    let str_off = sym_off + symtab.len();
    let shstr_off = str_off + strtab.len();
    let sh_off = (shstr_off + shstrtab.len()).div_ceil(8) * 8;

    let mut elf = vec![0u8; sh_off + 5 * 64];
    elf[0..4].copy_from_slice(b"\x7fELF");
    elf[4] = 2; // ELF64
    elf[5] = 1; // LE
    elf[6] = 1;
    elf[16..18].copy_from_slice(&2u16.to_le_bytes()); // ET_EXEC
    elf[18..20].copy_from_slice(&62u16.to_le_bytes()); // EM_X86_64
    elf[20..24].copy_from_slice(&1u32.to_le_bytes());
    elf[24..32].copy_from_slice(&0x401000u64.to_le_bytes());
    elf[32..40].copy_from_slice(&(ehdr_sz as u64).to_le_bytes());
    elf[40..48].copy_from_slice(&(sh_off as u64).to_le_bytes());
    elf[52..54].copy_from_slice(&(ehdr_sz as u16).to_le_bytes());
    elf[54..56].copy_from_slice(&(phdr_sz as u16).to_le_bytes());
    elf[56..58].copy_from_slice(&1u16.to_le_bytes());
    elf[58..60].copy_from_slice(&64u16.to_le_bytes());
    elf[60..62].copy_from_slice(&5u16.to_le_bytes());
    elf[62..64].copy_from_slice(&4u16.to_le_bytes());

    // PT_LOAD covering .text
    let p = ehdr_sz;
    elf[p..p + 4].copy_from_slice(&1u32.to_le_bytes()); // PT_LOAD
    elf[p + 4..p + 8].copy_from_slice(&5u32.to_le_bytes()); // PF_R | PF_X
    elf[p + 8..p + 16].copy_from_slice(&(text_off as u64).to_le_bytes());
    elf[p + 16..p + 24].copy_from_slice(&0x401000u64.to_le_bytes());
    elf[p + 24..p + 32].copy_from_slice(&0x401000u64.to_le_bytes());
    elf[p + 32..p + 40].copy_from_slice(&(text.len() as u64).to_le_bytes());
    elf[p + 40..p + 48].copy_from_slice(&(text.len() as u64).to_le_bytes());
    elf[p + 48..p + 56].copy_from_slice(&0x1000u64.to_le_bytes());

    elf[text_off..text_off + text.len()].copy_from_slice(&text);
    elf[sym_off..sym_off + symtab.len()].copy_from_slice(&symtab);
    elf[str_off..str_off + strtab.len()].copy_from_slice(strtab);
    elf[shstr_off..shstr_off + shstrtab.len()].copy_from_slice(shstrtab);

    let write_sh = |buf: &mut [u8],
                    idx: usize,
                    name: u32,
                    sh_type: u32,
                    flags: u64,
                    addr: u64,
                    off: usize,
                    sz: usize,
                    link: u32,
                    info: u32,
                    entsize: u64| {
        let s = sh_off + idx * 64;
        buf[s..s + 4].copy_from_slice(&name.to_le_bytes());
        buf[s + 4..s + 8].copy_from_slice(&sh_type.to_le_bytes());
        buf[s + 8..s + 16].copy_from_slice(&flags.to_le_bytes());
        buf[s + 16..s + 24].copy_from_slice(&addr.to_le_bytes());
        buf[s + 24..s + 32].copy_from_slice(&(off as u64).to_le_bytes());
        buf[s + 32..s + 40].copy_from_slice(&(sz as u64).to_le_bytes());
        buf[s + 40..s + 44].copy_from_slice(&link.to_le_bytes());
        buf[s + 44..s + 48].copy_from_slice(&info.to_le_bytes());
        buf[s + 48..s + 56].copy_from_slice(&1u64.to_le_bytes());
        buf[s + 56..s + 64].copy_from_slice(&entsize.to_le_bytes());
    };
    write_sh(
        &mut elf,
        1,
        1,
        1,
        0x6,
        0x401000,
        text_off,
        text.len(),
        0,
        0,
        0,
    ); // .text
    write_sh(&mut elf, 2, 7, 2, 0, 0, sym_off, symtab.len(), 3, 1, 24); // .symtab
    write_sh(&mut elf, 3, 15, 3, 0, 0, str_off, strtab.len(), 0, 0, 0); // .strtab
    write_sh(&mut elf, 4, 23, 3, 0, 0, shstr_off, shstrtab.len(), 0, 0, 0); // .shstrtab

    let path = dir.path().join("pad_sym.elf");
    std::fs::write(&path, &elf).unwrap();
    let p = path.to_str().unwrap();

    // 1. AUD-F02a: `disasm --section .text` must NOT step over `target_fn` at 0x401002.
    let dis = bsed(&["disasm", "--section", ".text", p]);
    assert!(
        dis.status.success(),
        "{}",
        String::from_utf8_lossy(&dis.stderr)
    );
    let dis_out = String::from_utf8(dis.stdout).unwrap();
    assert!(
        dis_out.contains("<target_fn>:"),
        "missing <target_fn>: {dis_out}"
    );
    assert!(dis_out.contains("push rbp"), "missing push rbp: {dis_out}");
    assert!(
        dis_out.contains("mov rbp, rsp"),
        "missing mov rbp, rsp: {dis_out}"
    );
    assert!(
        !dis_out.contains("mov ebp, esp"),
        "desynced prologue: {dis_out}"
    );

    // 2. AUD-F07: `dump --section .text` displays VMA column addresses matching `dump --vma`.
    let dump_sec = bsed(&["dump", "--section", ".text", p]);
    let dump_vma = bsed(&["dump", "--vma", "0x401000", "-l", "7", p]);
    assert!(dump_sec.status.success() && dump_vma.status.success());
    assert_eq!(dump_sec.stdout, dump_vma.stdout);
}

#[test]
fn chunked_stream_region_origin_matches_pipe_for_pos_end_and_target() {
    // AUD-001: Files larger than the 16 MiB STREAM_THRESHOLD enter `stream_bounded_native`
    // (8 MiB chunks). `.pos`, `.end`, `{a.pos}:u32le`, and assembly `t.target` must match
    // piped stdin (`scan`) identically both with and without `-C 16` and `-s 0x1000`.
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("big_stream.bin");
    let total = 17 * 1024 * 1024;
    let mut data = vec![0u8; total];

    let off = 0x90_0000usize; // > 8 MiB chunk boundary
    data[off..off + 4].copy_from_slice(&[0xde, 0xad, 0xbe, 0xef]);
    data[off + 4..off + 8].copy_from_slice(&(off as u32).to_le_bytes());

    let off2 = 0x90_0200usize;
    let rel_off2 = (off2 - 0x1000) as u32;
    data[off2..off2 + 4].copy_from_slice(&[0xca, 0xfe, 0xba, 0xbe]);
    data[off2 + 4..off2 + 8].copy_from_slice(&rel_off2.to_le_bytes());

    // ARM64 `b .+0x100` (encoding: 0x14000040) at 0x90_0400 -> target 0x90_0500.
    let br_off = 0x90_0400usize;
    data[br_off..br_off + 4].copy_from_slice(&0x1400_0040u32.to_le_bytes());

    std::fs::write(&path, &data).unwrap();
    let p = path.to_str().unwrap();

    // 1. `a.pos`, `a.end`, and `{a.pos}:u32le` with `-C 16` (exercises before/after context overlap).
    let pat1 = "a=<de ad be ef> {a.pos}:u32le where { a.pos == 0x900000 && a.end == 0x900004 }";
    let f1 = bsed(&["search", "--bsed", "-C", "16", "--offsets", pat1, p]);
    let s1 = bsed_stdin(
        &["search", "--bsed", "-C", "16", "--offsets", pat1, "-"],
        &data,
    );
    assert!(
        f1.status.success(),
        "{}",
        String::from_utf8_lossy(&f1.stderr)
    );
    assert!(
        s1.status.success(),
        "{}",
        String::from_utf8_lossy(&s1.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&f1.stdout).trim(), "0x900000");
    assert_eq!(f1.stdout, s1.stdout);

    // 2. Non-zero `-s 0x1000` shifts region start so `.pos` is relative to 0x1000.
    let pat2 = "a=<ca fe ba be> {a.pos}:u32le where { a.pos == 0x8ff200 && a.end == 0x8ff204 }";
    let f2 = bsed(&["extract", "--bsed", "-s", "0x1000", "--hex", pat2, p]);
    let s2 = bsed_stdin(
        &["extract", "--bsed", "-s", "0x1000", "--hex", pat2, "-"],
        &data,
    );
    assert!(
        f2.status.success(),
        "{}",
        String::from_utf8_lossy(&f2.stderr)
    );
    assert!(
        s2.status.success(),
        "{}",
        String::from_utf8_lossy(&s2.stderr)
    );
    assert_eq!(f2.stdout, s2.stdout);
    assert!(
        String::from_utf8_lossy(&f2.stdout)
            .trim()
            .starts_with("cafebabe"),
        "unexpected extract output: {}",
        String::from_utf8_lossy(&f2.stdout)
    );

    // 3. Assembly `t.target` in region coordinates across chunk boundary, both from 0 and from `-s 0x1000`.
    let f3 = bsed(&[
        "search",
        "--bsed",
        "--arch",
        "arm64",
        "--offsets",
        "`b $t` where { t.target == 0x900500 }",
        p,
    ]);
    let s3 = bsed_stdin(
        &[
            "search",
            "--bsed",
            "--arch",
            "arm64",
            "--offsets",
            "`b $t` where { t.target == 0x900500 }",
            "-",
        ],
        &data,
    );
    assert!(
        f3.status.success(),
        "{}",
        String::from_utf8_lossy(&f3.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&f3.stdout).trim(), "0x900400");
    assert_eq!(f3.stdout, s3.stdout);

    let f4 = bsed(&[
        "search",
        "--bsed",
        "--arch",
        "arm64",
        "-s",
        "0x1000",
        "--offsets",
        "`b $t` where { t.target == 0x8ff500 }",
        p,
    ]);
    let s4 = bsed_stdin(
        &[
            "search",
            "--bsed",
            "--arch",
            "arm64",
            "-s",
            "0x1000",
            "--offsets",
            "`b $t` where { t.target == 0x8ff500 }",
            "-",
        ],
        &data,
    );
    assert!(
        f4.status.success(),
        "{}",
        String::from_utf8_lossy(&f4.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&f4.stdout).trim(), "0x900400");
    assert_eq!(f4.stdout, s4.stdout);
}

#[test]
fn universal_macho_vma_fails_closed_for_missing_arch_across_cli() {
    // AUD-002: `--vma` with `--arch` naming a missing/unsupported slice on a universal
    // Mach-O must fail closed (exit 2) across `disasm`, `dump`, and `patch`, matching
    // `--section`, `--symbol`, and `info`.
    fn make_slice(cputype: u32, cpusubtype: u32, text: &[u8]) -> Vec<u8> {
        let header_size: u32 = 32;
        let seg_cmd_size: u32 = 72 + 80;
        let fileoff: u32 = header_size + seg_cmd_size;
        let mut buf = Vec::new();
        buf.extend_from_slice(&0xfeed_facf_u32.to_le_bytes());
        buf.extend_from_slice(&cputype.to_le_bytes());
        buf.extend_from_slice(&cpusubtype.to_le_bytes());
        buf.extend_from_slice(&2u32.to_le_bytes());
        buf.extend_from_slice(&1u32.to_le_bytes());
        buf.extend_from_slice(&seg_cmd_size.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&0x19u32.to_le_bytes());
        buf.extend_from_slice(&seg_cmd_size.to_le_bytes());
        let mut seg = [0u8; 16];
        seg[..6].copy_from_slice(b"__TEXT");
        buf.extend_from_slice(&seg);
        buf.extend_from_slice(&0x1_0000_0000u64.to_le_bytes());
        buf.extend_from_slice(&(u64::from(fileoff) + text.len() as u64).to_le_bytes());
        buf.extend_from_slice(&0u64.to_le_bytes());
        buf.extend_from_slice(&(u64::from(fileoff) + text.len() as u64).to_le_bytes());
        buf.extend_from_slice(&5u32.to_le_bytes());
        buf.extend_from_slice(&5u32.to_le_bytes());
        buf.extend_from_slice(&1u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        let mut sec = [0u8; 16];
        sec[..6].copy_from_slice(b"__text");
        buf.extend_from_slice(&sec);
        buf.extend_from_slice(&seg);
        buf.extend_from_slice(&(0x1_0000_0000u64 + u64::from(fileoff)).to_le_bytes());
        buf.extend_from_slice(&(text.len() as u64).to_le_bytes());
        buf.extend_from_slice(&fileoff.to_le_bytes());
        buf.extend_from_slice(&2u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&0x8000_0400u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(text);
        buf
    }

    let s_x64 = make_slice(0x0100_0007, 3, &[0x90, 0x90, 0x90, 0xc3]);
    let s_a64e = make_slice(0x0100_000c, 2 | 0x8000_0000, &[0x1f, 0x20, 0x03, 0xd5]);
    let slices: [(u32, u32, &[u8]); 2] = [
        (0x0100_0007, 3, &s_x64),
        (0x0100_000c, 2 | 0x8000_0000, &s_a64e),
    ];
    let mut fat = Vec::new();
    fat.extend_from_slice(&0xcafe_babe_u32.to_be_bytes());
    fat.extend_from_slice(&(slices.len() as u32).to_be_bytes());
    let mut cursor = (8 + slices.len() * 20).div_ceil(16) * 16;
    let mut offsets = Vec::new();
    for &(_, _, data) in &slices {
        offsets.push(cursor as u32);
        cursor = (cursor + data.len()).div_ceil(16) * 16;
    }
    for (idx, &(cputype, cpusubtype, data)) in slices.iter().enumerate() {
        fat.extend_from_slice(&cputype.to_be_bytes());
        fat.extend_from_slice(&cpusubtype.to_be_bytes());
        fat.extend_from_slice(&offsets[idx].to_be_bytes());
        fat.extend_from_slice(&(data.len() as u32).to_be_bytes());
        fat.extend_from_slice(&4u32.to_be_bytes());
    }
    for (idx, &(_, _, data)) in slices.iter().enumerate() {
        fat.resize(offsets[idx] as usize, 0);
        fat.extend_from_slice(data);
    }

    let dir = tempfile::tempdir().unwrap();
    let fat_path = dir.path().join("univ.macho");
    std::fs::write(&fat_path, &fat).unwrap();
    let fp = fat_path.to_str().unwrap();
    let vma = "0x1000000b8";

    // Missing / unsupported slice architectures must fail closed with exit 2.
    for missing_arch in ["x86", "riscv64"] {
        for cmd in [
            vec![
                "disasm",
                "--vma",
                vma,
                "--arch",
                missing_arch,
                "-n",
                "1",
                fp,
            ],
            vec!["dump", "--vma", vma, "--arch", missing_arch, "-l", "4", fp],
            vec![
                "patch",
                fp,
                "--vma",
                vma,
                "--arch",
                missing_arch,
                "--nop",
                "--remove",
                "4",
                "--dry-run",
            ],
        ] {
            let out = bsed(&cmd);
            assert_eq!(
                out.status.code(),
                Some(2),
                "expected exit 2 for {:?}, got {:?}: {}",
                cmd,
                out.status.code(),
                String::from_utf8_lossy(&out.stderr)
            );
            let err = String::from_utf8_lossy(&out.stderr);
            assert!(
                err.contains("universal Mach-O has no"),
                "expected missing-slice error for {:?}, got: {err}",
                cmd
            );
        }
    }

    // Valid slice architectures select their respective slices accurately.
    let dis_x64 = bsed(&[
        "disasm", "--vma", vma, "--arch", "x86_64", "-n", "1", "--json", fp,
    ]);
    assert!(
        dis_x64.status.success(),
        "{}",
        String::from_utf8_lossy(&dis_x64.stderr)
    );
    let row_x64: Value = serde_json::from_slice(&dis_x64.stdout).unwrap();
    assert_eq!(row_x64["arch"], "x86_64");
    assert_eq!(row_x64["hex"], "90");

    let dis_a64 = bsed(&[
        "disasm", "--vma", vma, "--arch", "arm64e", "-n", "1", "--json", fp,
    ]);
    assert!(
        dis_a64.status.success(),
        "{}",
        String::from_utf8_lossy(&dis_a64.stderr)
    );
    let row_a64: Value = serde_json::from_slice(&dis_a64.stdout).unwrap();
    assert_eq!(row_a64["arch"], "arm64e");
    assert_eq!(row_a64["hex"], "1f2003d5");
}

#[test]
fn cli_arch_validation_and_asm_list_json_explicit_arches() {
    // AUD-005: `dump --arch` without selector and `diff --arch` without --section/--disasm
    // must fail cleanly with exit 2 instead of silently ignoring `--arch`.
    let dir = tempfile::tempdir().unwrap();
    let f1 = dir.path().join("a.bin");
    let f2 = dir.path().join("b.bin");
    std::fs::write(&f1, b"\x90\x90\x90\x90").unwrap();
    std::fs::write(&f2, b"\x90\x90\x90\xc3").unwrap();

    let dump_bad = bsed(&["dump", "--arch", "x86", f1.to_str().unwrap()]);
    assert_eq!(dump_bad.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&dump_bad.stderr)
            .contains("--arch requires --section, --vma, or --symbol")
    );

    let diff_bad = bsed(&[
        "diff",
        "--arch",
        "x86",
        f1.to_str().unwrap(),
        f2.to_str().unwrap(),
    ]);
    assert_eq!(diff_bad.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&diff_bad.stderr).contains("--arch requires --section or --disasm")
    );

    // `asm --list --json` exposes `explicit_architectures` matching text output (`x86_16`).
    let list_json = bsed(&["asm", "--list", "--json"]);
    assert!(list_json.status.success());
    let parsed: Value = serde_json::from_slice(&list_json.stdout).unwrap();
    let explicit = parsed["explicit_architectures"]
        .as_array()
        .expect("explicit_architectures array");
    assert!(
        explicit.iter().any(|v| v == "x86_16"),
        "expected x86_16 in explicit_architectures: {parsed}"
    );
}

#[test]
fn backward_branch_target_evaluates_signed_and_never_aborts_search() {
    // F-01: Backward branches whose target lies before `-s` / `--section` / `--symbol`
    // must evaluate to a signed negative region-relative `t.target` instead of aborting
    // the entire search with `BsedError::Range` (exit 2).
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("branches.bin");
    let mut buf = vec![0u8; 0x80];
    // At 0x20: ARM64 `bl .-0x20` (imm26 = -8 = 0x3fffff8 -> 0x97ff_fff8), target = 0x00.
    buf[0x20..0x24].copy_from_slice(&0x97ff_fff8u32.to_le_bytes());
    // At 0x30: ARM64 `bl .+0x20` (imm26 = +8 -> 0x9400_0008), target = 0x50.
    buf[0x30..0x34].copy_from_slice(&0x9400_0008u32.to_le_bytes());
    std::fs::write(&path, &buf).unwrap();
    let p = path.to_str().unwrap();

    // Scanning from -s 0x10:
    //   0x20 branch reaches 0x00 -> region-relative t.target = -0x10 (< 0)
    //   0x30 branch reaches 0x50 -> region-relative t.target = +0x40 (> 0)
    let fwd = bsed(&[
        "search",
        "--bsed",
        "--arch",
        "arm64",
        "-s",
        "0x10",
        "--offsets",
        "i=`bl $t` where { t.target > 0 }",
        p,
    ]);
    assert!(
        fwd.status.success(),
        "backward branch aborted search: {}",
        String::from_utf8_lossy(&fwd.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&fwd.stdout).trim(), "0x30");

    let bwd = bsed(&[
        "search",
        "--bsed",
        "--arch",
        "arm64",
        "-s",
        "0x10",
        "--offsets",
        "i=`bl $t` where { t.target == -0x10 }",
        p,
    ]);
    assert!(
        bwd.status.success(),
        "negative t.target failed: {}",
        String::from_utf8_lossy(&bwd.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&bwd.stdout).trim(), "0x20");

    // F-01: File-offset-0 underflow (`address + disp < 0`) must evaluate to signed
    // negative `.target` across x86_64, arm64, riscv64, powerpc64, and mips32 (never
    // exit 2 or unsigned u64 wrap), and untyped `jmp $t` must skip non-relative forms
    // like `jmp rax` cleanly without aborting the search.
    // 1. ARM64: `b .-0x10` at offset 0 (`target = -16`) + `nop` + `b .-4` at offset 8 (`target = 4`).
    let a64_stream = b"\xfc\xff\xff\x17\x1f\x20\x03\xd5\xff\xff\xff\x17";
    let a64 = bsed_stdin(
        &[
            "search",
            "--bsed",
            "--arch",
            "arm64",
            "--json",
            "`b $t` where { t.target < t.pos }",
            "-",
        ],
        a64_stream,
    );
    assert!(
        a64.status.success(),
        "arm64 offset-0 backward branch failed: {}",
        String::from_utf8_lossy(&a64.stderr)
    );
    let a64_rows: Vec<Value> = String::from_utf8(a64.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(
        a64_rows.len(),
        2,
        "expected both backward branches: {a64_rows:?}"
    );
    assert_eq!(a64_rows[0]["offset"], 0);
    assert_eq!(a64_rows[0]["captures"]["t"]["target"], -16);
    assert_eq!(a64_rows[1]["offset"], 8);
    assert_eq!(a64_rows[1]["captures"]["t"]["target"], 4);

    // 2. RISC-V64: `jal x0, .-4` at offset 0 must have signed target -4 (not u64::MAX - 3).
    let rv_stream = b"\x6f\xf0\xdf\xff";
    let rv = bsed_stdin(
        &[
            "search",
            "--bsed",
            "--arch",
            "riscv64",
            "--json",
            "`jal x0, $t` where { t.target < t.pos }",
            "-",
        ],
        rv_stream,
    );
    assert!(
        rv.status.success(),
        "riscv64 negative target failed: {}",
        String::from_utf8_lossy(&rv.stderr)
    );
    let rv_row: Value = serde_json::from_slice(&rv.stdout).unwrap();
    assert_eq!(rv_row["offset"], 0);
    assert_eq!(rv_row["captures"]["t"]["target"], -4);

    // 3. x86_64: untyped `jmp $t` over `jmp rax` (ff e0) + `jmp .-4` (eb fc) + huge backward `jmp` (e9 ...).
    let x64_stream = b"\xff\xe0\xeb\xfc\xe9\x31\xc0\xe8\xa6";
    let x64 = bsed_stdin(
        &[
            "search",
            "--bsed",
            "--arch",
            "x86_64",
            "--json",
            "`jmp $t` where { t.target < t.pos }",
            "-",
        ],
        x64_stream,
    );
    assert!(
        x64.status.success(),
        "x86_64 mixed/negative jmp failed: {}",
        String::from_utf8_lossy(&x64.stderr)
    );
    let x64_rows: Vec<Value> = String::from_utf8(x64.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(
        x64_rows.len(),
        2,
        "expected eb fc and e9 ... hits: {x64_rows:?}"
    );
    assert_eq!(x64_rows[0]["offset"], 2);
    assert_eq!(x64_rows[0]["captures"]["t"]["target"], 0);
    assert_eq!(x64_rows[1]["offset"], 4);
    assert!(x64_rows[1]["captures"]["t"]["target"].as_i64().unwrap() < 0);
}

#[test]
fn single_arch_containers_fail_closed_on_invalid_or_mismatched_arch_and_no_dup_path() {
    // F-03 & F-06: Thin Mach-O, ELF, and WebAssembly must fail closed (exit 2) when
    // `--arch` is unknown (`bogus`) or mismatched (`x86_64` on arm64, `arm64` on x86_64),
    // and `search`/`strings` stderr must not duplicate `<path>: <path>:`.
    let dir = tempfile::tempdir().unwrap();

    // 1. ELF64 x86_64
    let elf_bytes = build_elf64(62, 0x401000, &[0x90, 0xc3], 0x402000, b"hello_elf\0", &[]);
    let elf_path = dir.path().join("single.elf");
    std::fs::write(&elf_path, &elf_bytes).unwrap();
    let ep = elf_path.to_str().unwrap();

    // 2. Wasm32
    let wasm_bytes = build_minimal_wasm_module(&[0x01, 0x0b]);
    let wasm_path = dir.path().join("single.wasm");
    std::fs::write(&wasm_path, &wasm_bytes).unwrap();
    let wp = wasm_path.to_str().unwrap();

    for (target, bad_arches, sec, vma) in [
        (ep, vec!["bogus", "arm64"], ".text", Some("0x401000")),
        (wp, vec!["bogus", "x86_64"], "code", None),
    ] {
        for bad in bad_arches {
            let mut cmds: Vec<Vec<&str>> = vec![
                vec!["info", "--arch", bad, target],
                vec!["dump", "--section", sec, "--arch", bad, "-l", "4", target],
                vec!["strings", "--section", sec, "--arch", bad, target],
                vec!["search", "--section", sec, "--arch", bad, "00", target],
                vec!["diff", "--section", sec, "--arch", bad, target, target],
            ];
            if let Some(addr) = vma {
                cmds.push(vec![
                    "dump", "--vma", addr, "--arch", bad, "-l", "4", target,
                ]);
            }
            for cmd in cmds {
                let out = bsed(&cmd);
                assert_eq!(
                    out.status.code(),
                    Some(2),
                    "expected exit 2 for {:?}, got {:?}: {}",
                    cmd,
                    out.status.code(),
                    String::from_utf8_lossy(&out.stderr)
                );
                let err = String::from_utf8_lossy(&out.stderr);
                let dup = format!("{target}: {target}:");
                assert!(
                    !err.contains(&dup),
                    "duplicate path prefix in stderr for {:?}: {err}",
                    cmd
                );
            }
        }
    }

    // Matching architecture still succeeds cleanly.
    assert!(bsed(&["info", "--arch", "x86_64", ep]).status.success());
    assert!(bsed(&["info", "--arch", "wasm32", wp]).status.success());
}

#[test]
fn macho_lc_main_entry_resolves_to_vma_for_disasm_handoff() {
    // F-04: Mach-O executables with LC_MAIN must report `__TEXT.vmaddr + entryoff`
    // in `bsed info` so `bsed disasm --vma <entry>` works seamlessly, matching ELF/PE.
    let header_size: u32 = 32;
    let seg_cmd_size: u32 = 72 + 80;
    let main_cmd_size: u32 = 24;
    let cmds_size: u32 = seg_cmd_size + main_cmd_size;
    let text_off: u32 = 0x200;
    let text: [u8; 8] = [0x1f, 0x20, 0x03, 0xd5, 0xc0, 0x03, 0x5f, 0xd6]; // nop; ret (arm64)
    let total_size = text_off as usize + text.len();
    let vmaddr: u64 = 0x1_0000_0000;

    let mut buf = Vec::with_capacity(total_size);
    // mach_header_64
    buf.extend_from_slice(&0xfeed_facf_u32.to_le_bytes());
    buf.extend_from_slice(&0x0100_000c_u32.to_le_bytes()); // CPU_TYPE_ARM64
    buf.extend_from_slice(&0u32.to_le_bytes());
    buf.extend_from_slice(&2u32.to_le_bytes()); // MH_EXECUTE
    buf.extend_from_slice(&2u32.to_le_bytes()); // ncmds = 2 (__TEXT + LC_MAIN)
    buf.extend_from_slice(&cmds_size.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());

    // LC_SEGMENT_64 (__TEXT) + __text section
    buf.extend_from_slice(&0x19u32.to_le_bytes());
    buf.extend_from_slice(&seg_cmd_size.to_le_bytes());
    let mut seg = [0u8; 16];
    seg[..6].copy_from_slice(b"__TEXT");
    buf.extend_from_slice(&seg);
    buf.extend_from_slice(&vmaddr.to_le_bytes());
    buf.extend_from_slice(&(total_size as u64).to_le_bytes());
    buf.extend_from_slice(&0u64.to_le_bytes());
    buf.extend_from_slice(&(total_size as u64).to_le_bytes());
    buf.extend_from_slice(&5u32.to_le_bytes());
    buf.extend_from_slice(&5u32.to_le_bytes());
    buf.extend_from_slice(&1u32.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());
    let mut sec = [0u8; 16];
    sec[..6].copy_from_slice(b"__text");
    buf.extend_from_slice(&sec);
    buf.extend_from_slice(&seg);
    buf.extend_from_slice(&(vmaddr + u64::from(text_off)).to_le_bytes());
    buf.extend_from_slice(&(text.len() as u64).to_le_bytes());
    buf.extend_from_slice(&text_off.to_le_bytes());
    buf.extend_from_slice(&2u32.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());
    buf.extend_from_slice(&0x8000_0400u32.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());

    // LC_MAIN (0x8000_0028): entryoff = text_off, stacksize = 0
    buf.extend_from_slice(&0x8000_0028_u32.to_le_bytes());
    buf.extend_from_slice(&main_cmd_size.to_le_bytes());
    buf.extend_from_slice(&u64::from(text_off).to_le_bytes());
    buf.extend_from_slice(&0u64.to_le_bytes());
    assert_eq!(buf.len(), (header_size + cmds_size) as usize);

    buf.resize(text_off as usize, 0);
    buf.extend_from_slice(&text);

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("lc_main.macho");
    std::fs::write(&path, &buf).unwrap();
    let p = path.to_str().unwrap();

    let info_out = bsed(&["info", "--json", p]);
    assert!(
        info_out.status.success(),
        "{}",
        String::from_utf8_lossy(&info_out.stderr)
    );
    let info: Value = serde_json::from_slice(&info_out.stdout).unwrap();
    assert_eq!(info["entry"], vmaddr + u64::from(text_off));

    let entry_hex = format!("{:#x}", vmaddr + u64::from(text_off));
    let dis = bsed(&["disasm", "--vma", &entry_hex, "-n", "1", "--json", p]);
    assert!(
        dis.status.success(),
        "{}",
        String::from_utf8_lossy(&dis.stderr)
    );
    let row: Value = serde_json::from_slice(&dis.stdout).unwrap();
    assert_eq!(row["text"], "nop");
}

#[test]
fn strings_chunk_boundary_preserves_monotonic_order_and_first_match() {
    // F-05: Overlapping utf16be/utf16le hits straddling a 64 KiB chunk boundary must
    // still emit in strictly monotonic offset order and return the true earliest hit under `-m 1`.
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("straddle.bin");
    let mut data = vec![0u8; 70_000];
    let payload = b"\x00A\x00B\x00C\x00D\x00E\x01";
    data[65525..65525 + payload.len()].copy_from_slice(payload);
    std::fs::write(&path, &data).unwrap();
    let p = path.to_str().unwrap();

    let all = bsed(&["strings", "-e", "all", "--json", p]);
    assert!(
        all.status.success(),
        "{}",
        String::from_utf8_lossy(&all.stderr)
    );
    let rows: Vec<Value> = String::from_utf8(all.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert!(rows.len() >= 2, "expected utf16be + utf16le hits: {rows:?}");
    let offsets: Vec<u64> = rows.iter().map(|r| r["offset"].as_u64().unwrap()).collect();
    assert_eq!(
        offsets[0], 65525,
        "expected earliest hit 65525 first: {rows:?}"
    );
    assert_eq!(offsets[1], 65526, "expected 65526 second: {rows:?}");
    assert!(
        offsets.windows(2).all(|w| w[0] <= w[1]),
        "non-monotonic offsets: {offsets:?}"
    );

    let first = bsed(&["strings", "-e", "all", "-m", "1", "--json", p]);
    assert!(first.status.success());
    let row: Value = serde_json::from_slice(&first.stdout).unwrap();
    assert_eq!(row["offset"], 65525);
    assert_eq!(row["encoding"], "utf16be");
    assert_eq!(row["text"], "ABCDE");
}

#[test]
fn disasm_arch_validation_and_enoent_path_dedup_across_cli() {
    // AUD-03: Explicit unknown `--arch` with `--disasm` must fail closed (exit 2)
    // across `search` (hex/-F/-E/--json), `diff` (text/--json), and `patch --at`.
    let dir = tempfile::tempdir().unwrap();
    let f1 = dir.path().join("a.bin");
    let f2 = dir.path().join("b.bin");
    std::fs::write(&f1, b"\x90A\x90\x90").unwrap();
    std::fs::write(&f2, b"\xc3A\x90\x90").unwrap();
    let p1 = f1.to_str().unwrap();
    let p2 = f2.to_str().unwrap();

    for cmd in [
        vec!["search", "--disasm", "--arch", "bogus", "90", p1],
        vec!["search", "-F", "--disasm", "--arch", "bogus", "A", p1],
        vec!["search", "-E", "--disasm", "--arch", "bogus", "\\x90", p1],
        vec!["search", "--disasm", "--arch", "bogus", "--json", "90", p1],
        vec!["diff", "--disasm", "--arch", "bogus", p1, p2],
        vec!["diff", "--disasm", "--arch", "bogus", "--json", p1, p2],
        vec![
            "patch",
            p1,
            "--at",
            "0",
            "--replace",
            "c3",
            "--disasm",
            "--arch",
            "bogus",
        ],
    ] {
        let out = bsed(&cmd);
        assert_eq!(
            out.status.code(),
            Some(2),
            "expected exit 2 for {:?}, got {:?}: {}",
            cmd,
            out.status.code(),
            String::from_utf8_lossy(&out.stderr)
        );
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(
            err.contains("unsupported architecture `bogus`"),
            "missing unsupported architecture error for {:?}: {err}",
            cmd
        );
    }

    // AUD-04 + N-01: ENOENT errors must not duplicate the missing path on search, strings, patch, or run.
    let missing = dir.path().join("does_not_exist.bin");
    let mp = missing.to_str().unwrap();
    for cmd in [
        vec!["search", "90", mp],
        vec!["strings", mp],
        vec!["patch", mp, "--at", "0", "--replace", "c3"],
        vec!["run", "-e", "<00> => <01>", mp],
    ] {
        let out = bsed(&cmd);
        assert_eq!(out.status.code(), Some(2));
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(
            err.matches(mp).count(),
            1,
            "missing path appeared {} times in stderr for {:?}: {err}",
            err.matches(mp).count(),
            cmd
        );
    }
}

#[test]
fn disasm_help_examples_and_patch_help_are_coherent() {
    let disasm_help = bsed(&["disasm", "--help"]);
    assert!(disasm_help.status.success());
    let disasm_txt = String::from_utf8(disasm_help.stdout).unwrap();
    assert!(
        disasm_txt.contains("bsed asm --arch x86_64 --raw 'nop; ret' | bsed disasm --arch x86_64"),
        "expected valid disasm --help pipeline example:\n{disasm_txt}"
    );
    assert!(
        !disasm_txt.contains("bsed asm --raw 'nop; ret'"),
        "ambiguous asm --raw example still present in disasm --help:\n{disasm_txt}"
    );

    // Execute the exact documented pipeline live.
    let assembled = bsed(&["asm", "--arch", "x86_64", "--raw", "nop; ret"]);
    assert!(
        assembled.status.success(),
        "{}",
        String::from_utf8_lossy(&assembled.stderr)
    );
    let dis = bsed_stdin(&["disasm", "--arch", "x86_64"], &assembled.stdout);
    assert!(
        dis.status.success(),
        "{}",
        String::from_utf8_lossy(&dis.stderr)
    );
    let out = String::from_utf8(dis.stdout).unwrap();
    assert!(out.contains("nop") && out.contains("ret"), "{out}");

    let patch_help = bsed(&["patch", "--help"]);
    assert!(patch_help.status.success());
    let patch_txt = String::from_utf8(patch_help.stdout).unwrap();
    assert!(
        patch_txt.contains("ELF, Mach-O, PE, or Wasm section")
            && patch_txt.contains("named symbol (ELF, Mach-O, PE, or Wasm)"),
        "patch --help should mention Wasm for both --section and --symbol:\n{patch_txt}"
    );
}

#[test]
fn wasm_over_4096_imports_resolves_exported_function_index() {
    let dir = tempfile::tempdir().unwrap();
    let import_count = 4_100u32;
    let mut wasm = b"\0asm\x01\x00\x00\x00".to_vec();

    // Section 1 (type): 1 empty function type () -> ()
    let type_sec = [1u8, 0x60, 0x00, 0x00];
    wasm.push(1);
    push_uleb_u32(&mut wasm, type_sec.len() as u32);
    wasm.extend_from_slice(&type_sec);

    // Section 2 (import): 4,100 imported functions (indices 0..4099)
    let mut imp_sec = Vec::new();
    push_uleb_u32(&mut imp_sec, import_count);
    for _ in 0..import_count {
        imp_sec.extend_from_slice(&[1, b'm', 1, b'f', 0x00, 0x00]);
    }
    wasm.push(2);
    push_uleb_u32(&mut wasm, imp_sec.len() as u32);
    wasm.extend_from_slice(&imp_sec);

    // Section 3 (function): 1 defined function (index 4100)
    let func_sec = [1u8, 0x00];
    wasm.push(3);
    push_uleb_u32(&mut wasm, func_sec.len() as u32);
    wasm.extend_from_slice(&func_sec);

    // Section 7 (export): export function 4100 as "after_many_imports"
    let mut exp_sec = Vec::new();
    push_uleb_u32(&mut exp_sec, 1);
    let name = b"after_many_imports";
    push_uleb_u32(&mut exp_sec, name.len() as u32);
    exp_sec.extend_from_slice(name);
    exp_sec.push(0x00);
    push_uleb_u32(&mut exp_sec, import_count);
    wasm.push(7);
    push_uleb_u32(&mut wasm, exp_sec.len() as u32);
    wasm.extend_from_slice(&exp_sec);

    // Section 10 (code): 1 body with 0 locals, `nop; end`
    let code_sec = [1u8, 3, 0x00, 0x01, 0x0b];
    wasm.push(10);
    push_uleb_u32(&mut wasm, code_sec.len() as u32);
    wasm.extend_from_slice(&code_sec);

    let path = dir.path().join("many_imports.wasm");
    std::fs::write(&path, &wasm).unwrap();
    let p = path.to_str().unwrap();

    let dis_sec = bsed(&["disasm", "--section", "code", p]);
    assert!(
        dis_sec.status.success(),
        "{}",
        String::from_utf8_lossy(&dis_sec.stderr)
    );
    let sec_txt = String::from_utf8(dis_sec.stdout).unwrap();
    assert!(
        sec_txt.contains("<after_many_imports>:") && sec_txt.contains("nop"),
        "expected exported function label past 4,096 imports:\n{sec_txt}"
    );

    let dis_sym = bsed(&["disasm", "--symbol", "after_many_imports", p]);
    assert!(
        dis_sym.status.success(),
        "failed to resolve Wasm symbol past 4,096 imports: {}",
        String::from_utf8_lossy(&dis_sym.stderr)
    );
    let sym_txt = String::from_utf8(dis_sym.stdout).unwrap();
    assert!(
        sym_txt.contains("nop") && sym_txt.contains("end"),
        "{sym_txt}"
    );
}

#[test]
fn guarded_when_target_handles_untyped_non_relative_assembly_operand() {
    // F-02: `case when { t.target < 0 }` must match `where { t.target < 0 }`
    // semantics when an untyped `jmp $t` matches indirect `jmp rax` (ff e0),
    // cleanly falling through to `case else` instead of aborting with exit 2.
    let input = [0xebu8, 0xf0, 0xff, 0xe0, 0xeb, 0x04];

    let run_out = bsed_stdin(
        &[
            "run",
            "--arch",
            "x86_64",
            "--all",
            "-e",
            "`jmp $t` => { case when { t.target < 0 } => `nop` `nop` case else => `int3` `int3` }",
            "-o",
            "-",
            "-",
        ],
        &input,
    );
    assert!(
        run_out.status.success(),
        "guarded `run` aborted on indirect `jmp rax`: {}",
        String::from_utf8_lossy(&run_out.stderr)
    );
    // eb f0 (target -14 < 0) -> 90 90; ff e0 (indirect -> else) -> cc cc; eb 04 (target 10 -> else) -> cc cc
    assert_eq!(run_out.stdout, [0x90, 0x90, 0xcc, 0xcc, 0xcc, 0xcc]);

    let patch_out = bsed_stdin(
        &[
            "patch",
            "-",
            "--asm",
            "--arch",
            "x86_64",
            "--all",
            "--find",
            "jmp $t",
            "--emit",
            "{ case when { t.target < 0 } => `nop` `nop` case else => `int3` `int3` }",
            "-o",
            "-",
        ],
        &input,
    );
    assert!(
        patch_out.status.success(),
        "guarded `patch --emit` aborted on indirect `jmp rax`: {}",
        String::from_utf8_lossy(&patch_out.stderr)
    );
    assert_eq!(patch_out.stdout, [0x90, 0x90, 0xcc, 0xcc, 0xcc, 0xcc]);
}

#[test]
fn cardinality_errors_format_human_readable_ranges() {
    let dir = tempfile::tempdir().unwrap();
    let sample = dir.path().join("sample.bin");
    std::fs::write(&sample, [0x90u8, 0x90, 0x90, 0x90]).unwrap();
    let p = sample.to_str().unwrap();

    let none_out = bsed(&["patch", p, "--find", "deadbeef", "--replace", "cafebabe"]);
    assert_eq!(none_out.status.code(), Some(2));
    let none_err = String::from_utf8_lossy(&none_out.stderr);
    assert!(
        none_err.contains("cardinality 1")
            && !none_err.contains("Some(")
            && !none_err.contains("None"),
        "raw Option Debug leaked in MatchNone error: {none_err}"
    );

    let range_out = bsed(&[
        "patch",
        p,
        "--find",
        "90",
        "--replace",
        "cc",
        "--expect",
        "1..2",
    ]);
    assert_eq!(range_out.status.code(), Some(2));
    let range_err = String::from_utf8_lossy(&range_out.stderr);
    assert!(
        range_err.contains("cardinality 1..2")
            && !range_err.contains("Some(")
            && !range_err.contains("None"),
        "raw Option Debug leaked in CardinalityMismatch error: {range_err}"
    );

    let open_out = bsed(&[
        "patch",
        p,
        "--find",
        "deadbeef",
        "--replace",
        "cafebabe",
        "--expect",
        "2..",
    ]);
    assert_eq!(open_out.status.code(), Some(2));
    let open_err = String::from_utf8_lossy(&open_out.stderr);
    assert!(
        open_err.contains("cardinality 2..")
            && !open_err.contains("Some(")
            && !open_err.contains("None"),
        "raw Option Debug leaked in open-ended cardinality error: {open_err}"
    );
}

#[test]
fn malformed_macho_sizeofcmds_and_truncated_wasm_sections_fail_closed() {
    let dir = tempfile::tempdir().unwrap();

    // 1. Corrupt Mach-O 64-bit header: ncmds=99999, sizeofcmds=0xffffffff in 96-byte file.
    let mut bad_macho = vec![0u8; 96];
    bad_macho[0..4].copy_from_slice(&0xfeed_facfu32.to_le_bytes()); // MH_MAGIC_64
    bad_macho[4..8].copy_from_slice(&0x0100_000cu32.to_le_bytes()); // CPU_TYPE_ARM64
    bad_macho[16..20].copy_from_slice(&99_999u32.to_le_bytes()); // ncmds
    bad_macho[20..24].copy_from_slice(&0xffff_ffffu32.to_le_bytes()); // sizeofcmds
    let macho_path = dir.path().join("corrupt_macho64.bin");
    std::fs::write(&macho_path, &bad_macho).unwrap();
    let out = bsed(&["info", macho_path.to_str().unwrap()]);
    assert_eq!(
        out.status.code(),
        Some(2),
        "expected fail-closed exit 2 on corrupt Mach-O sizeofcmds, stdout={}",
        String::from_utf8_lossy(&out.stdout)
    );

    // 2. Corrupt Mach-O 64-bit load command with cmdsize=0 (would loop/skip).
    let mut zero_cmd = vec![0u8; 64];
    zero_cmd[0..4].copy_from_slice(&0xfeed_facfu32.to_le_bytes());
    zero_cmd[4..8].copy_from_slice(&0x0100_000cu32.to_le_bytes());
    zero_cmd[16..20].copy_from_slice(&1u32.to_le_bytes()); // ncmds = 1
    zero_cmd[20..24].copy_from_slice(&16u32.to_le_bytes()); // sizeofcmds = 16
    zero_cmd[32..36].copy_from_slice(&0x19u32.to_le_bytes()); // LC_SEGMENT_64
    zero_cmd[36..40].copy_from_slice(&0u32.to_le_bytes()); // cmdsize = 0 (invalid)
    let zero_path = dir.path().join("zero_cmd_macho64.bin");
    std::fs::write(&zero_path, &zero_cmd).unwrap();
    let out = bsed(&["info", zero_path.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(2));

    // 3. Truncated Wasm import section (declares 10 imports, ends mid-entry 2).
    let mut bad_imp = b"\0asm\x01\x00\x00\x00".to_vec();
    let imp_payload = [10u8, 1, b'm', 1, b'f', 0x00, 0x00, 1, b'm'];
    bad_imp.push(2);
    push_uleb_u32(&mut bad_imp, imp_payload.len() as u32);
    bad_imp.extend_from_slice(&imp_payload);
    let bad_imp_path = dir.path().join("bad_imp.wasm");
    std::fs::write(&bad_imp_path, &bad_imp).unwrap();
    let out = bsed(&["info", bad_imp_path.to_str().unwrap()]);
    assert_eq!(
        out.status.code(),
        Some(2),
        "expected fail-closed exit 2 on truncated Wasm import section, stdout={}",
        String::from_utf8_lossy(&out.stdout)
    );

    // 4. Trailing garbage bytes inside Wasm export section.
    let mut bad_exp = b"\0asm\x01\x00\x00\x00".to_vec();
    let exp_payload = [1u8, 1, b'f', 0x00, 0x00, 0xff]; // extra trailing byte
    bad_exp.push(7);
    push_uleb_u32(&mut bad_exp, exp_payload.len() as u32);
    bad_exp.extend_from_slice(&exp_payload);
    let bad_exp_path = dir.path().join("bad_exp.wasm");
    std::fs::write(&bad_exp_path, &bad_exp).unwrap();
    let out = bsed(&["info", bad_exp_path.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(2));

    // 5. Truncated Wasm code section (body missing `0x0b` end / truncated).
    let mut bad_code = b"\0asm\x01\x00\x00\x00".to_vec();
    let code_payload = [1u8, 5, 0x00, 0x01]; // claims body_size=5 but only 2 bytes present
    bad_code.push(10);
    push_uleb_u32(&mut bad_code, code_payload.len() as u32);
    bad_code.extend_from_slice(&code_payload);
    let bad_code_path = dir.path().join("bad_code.wasm");
    std::fs::write(&bad_code_path, &bad_code).unwrap();
    let out = bsed(&["info", bad_code_path.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn kleene_boolean_commutativity_with_unavailable_target() {
    // F-1: `||` and `&&` must be strictly commutative under Kleene 3-valued
    // logic when an untyped `jmp $t` matches indirect `jmp rax` (ff e0, t.value == 0,
    // t.target unavailable), without swallowing RHS evaluation errors.
    // Bytes: offset 0 = `jmp .-4` (eb fa, target -4), offset 2 = `jmp rax` (ff e0, value 0),
    //        offset 4 = `jmp .+0x10` (eb 0e, target 0x14).
    let input = [0xebu8, 0xfa, 0xff, 0xe0, 0xeb, 0x0e];

    let offsets_of = |expr: &str| -> Vec<u64> {
        let out = bsed_stdin(
            &["search", "--bsed", "--arch", "x86_64", "--json", expr, "-"],
            &input,
        );
        assert!(
            out.status.success(),
            "expr `{expr}` failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout)
            .unwrap()
            .lines()
            .map(|l| {
                serde_json::from_str::<Value>(l).unwrap()["offset"]
                    .as_u64()
                    .unwrap()
            })
            .collect()
    };

    // 1. `||` commutativity in `where`
    assert_eq!(
        offsets_of("`jmp $t` where { t.target == 0x14 || t.value == 0 }"),
        vec![2, 4]
    );
    assert_eq!(
        offsets_of("`jmp $t` where { t.value == 0 || t.target == 0x14 }"),
        vec![2, 4]
    );

    // 2. Negated `t.target < 0` still excludes `jmp rax`
    assert_eq!(offsets_of("`jmp $t` where { !(t.target < 0) }"), vec![4]);

    // 3. De Morgan / Kleene commutativity under `!` for both `||` and `&&`
    assert_eq!(
        offsets_of("`jmp $t` where { !(t.target == 0x14 || t.value == 99) }"),
        vec![0]
    );
    assert_eq!(
        offsets_of("`jmp $t` where { !(t.value == 99 || t.target == 0x14) }"),
        vec![0]
    );
    assert_eq!(
        offsets_of("`jmp $t` where { !(t.target == 0x14 && t.value == 99) }"),
        vec![0, 2, 4]
    );
    assert_eq!(
        offsets_of("`jmp $t` where { !(t.value == 99 && t.target == 0x14) }"),
        vec![0, 2, 4]
    );

    // 4. `||` commutativity in guarded `case when`
    let run_a = bsed_stdin(
        &[
            "run",
            "--arch",
            "x86_64",
            "--all",
            "-e",
            "`jmp $t` => { case when { t.target == 0x14 || t.value == 0 } => <90 90> case else => <cc cc> }",
            "-o",
            "-",
            "-",
        ],
        &input,
    );
    let run_b = bsed_stdin(
        &[
            "run",
            "--arch",
            "x86_64",
            "--all",
            "-e",
            "`jmp $t` => { case when { t.value == 0 || t.target == 0x14 } => <90 90> case else => <cc cc> }",
            "-o",
            "-",
            "-",
        ],
        &input,
    );
    assert!(
        run_a.status.success(),
        "{}",
        String::from_utf8_lossy(&run_a.stderr)
    );
    assert!(
        run_b.status.success(),
        "{}",
        String::from_utf8_lossy(&run_b.stderr)
    );
    assert_eq!(run_a.stdout, [0xcc, 0xcc, 0x90, 0x90, 0x90, 0x90]);
    assert_eq!(run_a.stdout, run_b.stdout);

    // 5. RHS evaluation errors (1 / 0) must NOT be silently swallowed when LHS has unavailable `.target`
    let err_out = bsed_stdin(
        &[
            "search",
            "--bsed",
            "--arch",
            "x86_64",
            "`jmp $t` where { t.target == 0x14 || (1 / 0 == 0) }",
            "-",
        ],
        &[0xffu8, 0xe0],
    );
    assert_eq!(
        err_out.status.code(),
        Some(2),
        "expected exit 2 on RHS div-by-zero, stderr={}",
        String::from_utf8_lossy(&err_out.stderr)
    );
    assert!(
        String::from_utf8_lossy(&err_out.stderr).contains("arithmetic failure"),
        "{}",
        String::from_utf8_lossy(&err_out.stderr)
    );
}

#[cfg(unix)]
#[test]
fn eacces_errors_do_not_duplicate_path_across_search_extract_strings() {
    use std::os::unix::fs::PermissionsExt;
    // Skip only when running as root (UID 0 bypasses mode 000 permissions).
    if is_root_uid() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let f = dir.path().join("unreadable.bin");
    std::fs::write(&f, b"hello world").unwrap();
    std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o000)).unwrap();
    let fp = f.to_str().unwrap();

    for cmd in [
        vec!["search", "68", fp],
        vec!["extract", "68", fp],
        vec!["strings", fp],
        vec!["search", "-j", "2", "68", dir.path().to_str().unwrap()],
        vec!["strings", "-j", "2", dir.path().to_str().unwrap()],
    ] {
        let out = bsed(&cmd);
        assert_eq!(
            out.status.code(),
            Some(2),
            "expected exit 2 for {:?}, stderr={}",
            cmd,
            String::from_utf8_lossy(&out.stderr)
        );
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(
            err.matches(fp).count(),
            1,
            "path duplicated in stderr for {:?}: {err}",
            cmd
        );
    }
    // Restore mode so tempdir removes cleanly.
    let _ = std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o644));
}

#[cfg(unix)]
fn is_root_uid() -> bool {
    std::process::Command::new("id")
        .arg("-u")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .is_some_and(|s| s.trim() == "0")
}

#[test]
fn streaming_visit_matches_preserves_json_captures_disasm_and_nested_fields() {
    let dir = tempfile::tempdir().unwrap();
    // 1. Flat assembly capture with `--json`, `--captures`, and `--disasm`
    let arm = dir.path().join("arm.bin");
    std::fs::write(&arm, [0x21u8, 0x04, 0x00, 0x91, 0xc0, 0x03, 0x5f, 0xd6]).unwrap();
    let out = bsed(&[
        "search",
        "--bsed",
        "--arch",
        "arm64",
        "--json",
        "--disasm",
        "`add $r:gpr64, $r, #1`",
        arm.to_str().unwrap(),
    ]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let row: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(row["offset"], 0);
    assert_eq!(row["length"], 4);
    assert_eq!(row["hex"], "21040091");
    assert_eq!(row["arch"], "arm64");
    assert_eq!(row["disasm"], serde_json::json!(["add x1, x1, #1"]));
    assert_eq!(row["captures"]["r"]["assembly_text"], "x1");
    assert_eq!(row["captures"]["r"]["assembly_type"], "arm64.gpr64");
    assert_eq!(row["captures"]["r"]["value"], "1");

    // 2. Nested dotted captures (`h.n`) with `--json` and `--select`
    let rec = dir.path().join("rec.bin");
    std::fs::write(&rec, b"RC\x02AB").unwrap();
    let nested = bsed(&[
        "search",
        "-D",
        "pattern hdr = \"RC\":ascii n=u8",
        "--json",
        "h=hdr body=??#{h.n.value}",
        rec.to_str().unwrap(),
    ]);
    assert!(
        nested.status.success(),
        "{}",
        String::from_utf8_lossy(&nested.stderr)
    );
    let nrow: Value = serde_json::from_slice(&nested.stdout).unwrap();
    assert_eq!(nrow["captures"]["body"]["hex"], "4142");
    assert_eq!(nrow["captures"]["h"]["fields"]["n"]["value"], "2");
}
