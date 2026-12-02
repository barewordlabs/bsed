use std::fs;

use tempfile::tempdir;

use crate::cli::bsed;

#[test]
fn standalone_bsed_supports_builtin_asm_across_processor_families() {
    let tmp = tempdir().unwrap();

    // ARM64: add x1, x1, #1 => 21 04 00 91; rewritten to add x1, x1, #2 => 21 08 00 91
    let arm_out = bsed(
        tmp.path(),
        &[
            "run",
            "--asm",
            "-e",
            "add x1, x1, #1 => add x1, x1, #2",
            "-o",
            "-",
        ],
        &[0x21, 0x04, 0x00, 0x91],
        0,
    );
    assert_eq!(arm_out.stdout, [0x21, 0x08, 0x00, 0x91]);

    // x86_64: add ecx, 1 (83 c1 01); add ecx, 2 (83 c1 02)
    let x86_file = tmp.path().join("x86.bin");
    fs::write(&x86_file, [0x90, 0x83, 0xc1, 0x01, 0x83, 0xc1, 0x02]).unwrap();
    let x86_out = bsed(
        tmp.path(),
        &[
            "--asm",
            "--arch",
            "x86_64",
            "add $r:gpr32, 1; add $r, 2",
            x86_file.to_str().unwrap(),
            "--offsets",
        ],
        b"",
        0,
    );
    assert_eq!(String::from_utf8_lossy(&x86_out.stdout).trim(), "0x1");

    // RISC-V 64: addi a0, a0, 1 => 13 05 15 00; rewritten to addi a0, a0, 2 => 13 05 25 00
    let rv_out = bsed(
        tmp.path(),
        &[
            "run",
            "--asm",
            "--arch",
            "riscv64",
            "-e",
            "addi a0, a0, 1 => addi a0, a0, 2",
            "-o",
            "-",
        ],
        &[0x13, 0x05, 0x15, 0x00],
        0,
    );
    assert_eq!(rv_out.stdout, [0x13, 0x05, 0x25, 0x00]);

    // Wasm32: i32.const 1 => 41 01; rewritten to i32.const 2 => 41 02
    let wasm_out = bsed(
        tmp.path(),
        &[
            "run",
            "--asm",
            "--arch",
            "wasm32",
            "-e",
            "i32.const 1 => i32.const 2",
            "-o",
            "-",
        ],
        &[0x41, 0x01],
        0,
    );
    assert_eq!(wasm_out.stdout, [0x41, 0x02]);

    // PowerPC64 LE, MIPS32, and eBPF are included in the default 7 mainstream families.
    let ppc_le = bsed(
        tmp.path(),
        &["--asm", "--arch", "powerpc64le", "nop", "-", "--offsets"],
        &[0x00, 0x00, 0x00, 0x60],
        0,
    );
    assert_eq!(String::from_utf8_lossy(&ppc_le.stdout).trim(), "0x0");

    let mips_out = bsed(
        tmp.path(),
        &["--asm", "--arch", "mips32", "nop", "-", "--offsets"],
        &[0x00, 0x00, 0x00, 0x00],
        0,
    );
    assert_eq!(String::from_utf8_lossy(&mips_out.stdout).trim(), "0x0");

    let ebpf_out = bsed(
        tmp.path(),
        &["--asm", "--arch", "bpfel", "exit", "-", "--offsets"],
        &[0x95, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        0,
    );
    assert_eq!(String::from_utf8_lossy(&ebpf_out.stdout).trim(), "0x0");

    // Opt-in extended ISA families when built with `--features all-isas`.
    #[cfg(feature = "all-isas")]
    {
        let hex_out = bsed(
            tmp.path(),
            &["--asm", "--arch", "hexagon", "{ nop }", "-", "--offsets"],
            &0x7f00_c000_u32.to_le_bytes(),
            0,
        );
        assert_eq!(String::from_utf8_lossy(&hex_out.stdout).trim(), "0x0");

        let z80_out = bsed(
            tmp.path(),
            &["--asm", "--arch", "z80", "nop", "-", "--offsets"],
            &[0x00],
            0,
        );
        assert_eq!(String::from_utf8_lossy(&z80_out.stdout).trim(), "0x0");
    }
}

#[test]
fn unknown_arch_reports_clean_error_listing_available_targets() {
    let tmp = tempdir().unwrap();
    for args in [
        &["--asm", "--arch", "nonexistent", "nop", "-"][..],
        &[
            "check",
            "--asm",
            "--arch",
            "nonexistent",
            "-e",
            "nop => nop",
        ][..],
    ] {
        let out = bsed(tmp.path(), args, b"", 2);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains("unsupported architecture `nonexistent`"),
            "unexpected stderr for {args:?}: {stderr}"
        );
        assert!(
            stderr.contains("available:")
                && stderr.contains("x86_64")
                && stderr.contains("riscv64"),
            "expected available target list in stderr for {args:?}: {stderr}"
        );
    }
}

#[test]
fn header_first_auto_inference_and_concise_error_summaries() {
    let tmp = tempdir().unwrap();

    // Minimal 64-byte ELF64 little-endian AArch64 header + ARM64 `nop` (1f 20 03 d5)
    let mut elf = vec![0u8; 68];
    elf[..4].copy_from_slice(b"\x7fELF");
    elf[4] = 2; // ELFCLASS64
    elf[5] = 1; // ELFDATA2LSB
    elf[18..20].copy_from_slice(&183u16.to_le_bytes()); // EM_AARCH64
    elf[64..68].copy_from_slice(&[0x1f, 0x20, 0x03, 0xd5]);
    let elf_path = tmp.path().join("aarch64.elf");
    fs::write(&elf_path, &elf).unwrap();

    // Ambiguous mnemonic `nop` resolves cleanly via ELF header without --arch.
    let found = bsed(
        tmp.path(),
        &["--asm", "nop", elf_path.to_str().unwrap(), "--offsets"],
        b"",
        0,
    );
    assert_eq!(String::from_utf8_lossy(&found.stdout).trim(), "0x40");

    // Patch --at --asm resolves via ELF header without --arch.
    let patched_path = tmp.path().join("aarch64.patched.elf");
    bsed(
        tmp.path(),
        &[
            "patch",
            "--asm",
            "--at",
            "0x40",
            "--replace",
            "ret",
            "-o",
            patched_path.to_str().unwrap(),
            elf_path.to_str().unwrap(),
        ],
        b"",
        0,
    );
    let patched = fs::read(&patched_path).unwrap();
    assert_eq!(&patched[64..68], &[0xc0, 0x03, 0x5f, 0xd6]);

    // Ambiguous raw binary without --arch summarizes long candidate list cleanly.
    let raw_path = tmp.path().join("raw.bin");
    fs::write(&raw_path, [0x90, 0x90, 0x90, 0x90]).unwrap();
    let ambig = bsed(
        tmp.path(),
        &["--asm", "nop", raw_path.to_str().unwrap()],
        b"",
        2,
    );
    let ambig_err = String::from_utf8_lossy(&ambig.stderr);
    assert!(
        ambig_err.contains("ambiguous assembly (") && ambig_err.contains("total)"),
        "expected summarized candidate list, got: {ambig_err}"
    );

    // Unknown mnemonic without --arch summarizes diagnostics instead of dumping 68 lines.
    let bogus = bsed(
        tmp.path(),
        &[
            "--asm",
            "not_a_real_mnemonic_xyz",
            raw_path.to_str().unwrap(),
        ],
        b"",
        2,
    );
    let bogus_err = String::from_utf8_lossy(&bogus.stderr);
    assert!(
        bogus_err.contains("architectures checked; pass --arch ARCH")
            && bogus_err.contains("more)"),
        "expected summarized diagnostics, got: {bogus_err}"
    );
}

#[test]
fn completions_generates_shell_script() {
    let tmp = tempdir().unwrap();
    let out = bsed(tmp.path(), &["completions", "zsh"], b"", 0);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("#compdef bsed"),
        "unexpected zsh completion:\n{stdout}"
    );
}
