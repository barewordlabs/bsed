//! Offline golden architectural oracle corpus covering all 8 built-in ISA
//! families (`x86`/`x86_16`/`x86_64`, `arm64`, `arm32`/`thumb`, `riscv`,
//! `mips`, `powerpc`, `wasm`, `ebpf`).
//!
//! Every vector pairs canonical architectural machine-code bytes (verified
//! against the ISA reference manuals and independent LLVM/wasm-tools oracles)
//! with assembly syntax at an explicit VMA, and verifies:
//!
//! 1. `parse_template_at(arch, asm, pc)` + `encode(&[])` produces the exact
//!    oracle bytes (with the preferred encoding first when `strict_first`).
//! 2. `describe_instruction_at(arch, bytes, pc)` decodes the exact byte length
//!    and contains the expected mnemonic / PC-relative target text.
//! 3. `template_instruction_len(arch, bytes)` agrees on the exact byte length.
//! 4. Prefilters (`could_match`, `first_bytes`, `start_byte_filter`) have zero
//!    false negatives on the oracle encoding.
//! 5. Parameterized `$hole` templates capture the exact operand values,
//!    round-trip back to the exact oracle bytes, and reject lookalike bytes.

use bsed_isa::{backend, register};
use bsed_lang::{EncodeOperand, InstructionDecodeOutcome, TemplatePosition};

struct OracleVector {
    arch: &'static str,
    pc: u64,
    asm: &'static str,
    bytes: &'static [u8],
    /// Substring that `describe_instruction_at` must contain (case-insensitive).
    expect_disasm: &'static str,
    /// When true, `bytes` must be the preferred (index 0) encoding, not just one
    /// of the valid encodings.
    strict_first: bool,
}

fn bit_set_contains(set: [u64; 4], byte: u8) -> bool {
    ((set[byte as usize / 64] >> (byte % 64)) & 1) != 0
}

fn assert_oracle_vectors(vectors: &[OracleVector]) {
    register();
    let isa = backend();
    for v in vectors {
        let tpl = isa
            .parse_template_at(v.arch, v.asm, v.pc)
            .unwrap_or_else(|e| {
                panic!(
                    "[{}] failed to parse `{}` at {:#x}: {}",
                    v.arch, v.asm, v.pc, e.message
                )
            });

        // 1. Assemble -> exact oracle bytes
        let encodings = tpl.encode(&[]).unwrap_or_else(|e| {
            panic!(
                "[{}] failed to encode `{}` at {:#x}: {}",
                v.arch, v.asm, v.pc, e.message
            )
        });
        assert!(
            !encodings.is_empty(),
            "[{}] `{}` produced zero encodings",
            v.arch,
            v.asm
        );
        if v.strict_first {
            assert_eq!(
                encodings[0].as_slice(),
                v.bytes,
                "[{}] `{}` at {:#x}: preferred encoding {:02x?} != oracle {:02x?} (all={:02x?})",
                v.arch,
                v.asm,
                v.pc,
                encodings[0],
                v.bytes,
                encodings
            );
        } else {
            assert!(
                encodings.iter().any(|enc| enc.as_slice() == v.bytes),
                "[{}] `{}` at {:#x}: oracle {:02x?} not in encodings {:02x?}",
                v.arch,
                v.asm,
                v.pc,
                v.bytes,
                encodings
            );
        }

        // 2. Instruction length decoder matches exact oracle byte length
        assert_eq!(
            isa.template_instruction_len(v.arch, v.bytes),
            InstructionDecodeOutcome::Decoded(v.bytes.len() as u64),
            "[{}] instruction_len mismatch for `{}` ({:02x?})",
            v.arch,
            v.asm,
            v.bytes
        );

        // 3. Disassemble at VMA matches exact byte length and expected text
        let desc = isa
            .describe_instruction_at(v.arch, v.bytes, v.pc)
            .unwrap_or_else(|| {
                panic!(
                    "[{}] failed to describe {:02x?} (`{}`) at {:#x}",
                    v.arch, v.bytes, v.asm, v.pc
                )
            });
        assert_eq!(
            desc.len,
            v.bytes.len(),
            "[{}] describe length {} != {} for `{}` (`{}`)",
            v.arch,
            desc.len,
            v.bytes.len(),
            v.asm,
            desc.text
        );
        assert!(
            desc.text
                .to_ascii_lowercase()
                .contains(&v.expect_disasm.to_ascii_lowercase()),
            "[{}] describe `{}` at {:#x} rendered `{}` (expected substring `{}`)",
            v.arch,
            v.asm,
            v.pc,
            desc.text,
            v.expect_disasm
        );

        // 4. Prefilters have zero false negatives on oracle bytes
        assert!(
            tpl.could_match(v.bytes),
            "[{}] could_match false negative on `{}` ({:02x?})",
            v.arch,
            v.asm,
            v.bytes
        );
        assert!(
            bit_set_contains(tpl.first_bytes(), v.bytes[0]),
            "[{}] first_bytes false negative on `{}` byte0={:#04x}",
            v.arch,
            v.asm,
            v.bytes[0]
        );
        let (off, set, min_len) = tpl.start_byte_filter();
        assert!(
            min_len <= v.bytes.len() && off < min_len,
            "[{}] invalid start_byte_filter (off={off}, min_len={min_len}) for `{}` len={}",
            v.arch,
            v.asm,
            v.bytes.len()
        );
        assert!(
            bit_set_contains(set, v.bytes[off]),
            "[{}] start_byte_filter false negative on `{}` at off={off} byte={:#04x}",
            v.arch,
            v.asm,
            v.bytes[off]
        );

        // 5. Concrete template matches oracle bytes with exact length
        let mut matched = Vec::new();
        assert_eq!(
            tpl.matches(v.bytes, &mut matched),
            Some(v.bytes.len()),
            "[{}] concrete template `{}` failed to match its own oracle bytes {:02x?}",
            v.arch,
            v.asm,
            v.bytes
        );
        assert!(matched.is_empty());
    }
}

#[cfg(feature = "x86")]
#[test]
fn oracle_x86_family() {
    assert_oracle_vectors(&[
        // x86-64 core, REX, RIP-relative, PC-relative, multi-byte prefixes
        OracleVector {
            arch: "x86_64",
            pc: 0x401000,
            asm: "nop",
            bytes: &[0x90],
            expect_disasm: "nop",
            strict_first: true,
        },
        OracleVector {
            arch: "x86_64",
            pc: 0x401000,
            asm: "ret",
            bytes: &[0xc3],
            expect_disasm: "ret",
            strict_first: true,
        },
        OracleVector {
            arch: "x86_64",
            pc: 0x401000,
            asm: "push rbp",
            bytes: &[0x55],
            expect_disasm: "push rbp",
            strict_first: true,
        },
        OracleVector {
            arch: "x86_64",
            pc: 0x401000,
            asm: "mov rbp, rsp",
            bytes: &[0x48, 0x89, 0xe5],
            expect_disasm: "mov rbp, rsp",
            strict_first: true,
        },
        OracleVector {
            arch: "x86_64",
            pc: 0x401000,
            asm: "sub rsp, 0x20",
            bytes: &[0x48, 0x83, 0xec, 0x20],
            expect_disasm: "sub rsp,",
            strict_first: true,
        },
        OracleVector {
            arch: "x86_64",
            pc: 0x401000,
            asm: "add r8d, 1",
            bytes: &[0x41, 0x83, 0xc0, 0x01],
            expect_disasm: "add r8d,",
            strict_first: true,
        },
        OracleVector {
            arch: "x86_64",
            pc: 0x401000,
            asm: "mov rax, qword ptr [rip + 0x10]",
            bytes: &[0x48, 0x8b, 0x05, 0x10, 0x00, 0x00, 0x00],
            expect_disasm: "rip",
            strict_first: true,
        },
        OracleVector {
            arch: "x86_64",
            pc: 0x401000,
            asm: "call 0x401020",
            bytes: &[0xe8, 0x1b, 0x00, 0x00, 0x00],
            expect_disasm: "0x401020",
            strict_first: true,
        },
        OracleVector {
            arch: "x86_64",
            pc: 0x401000,
            asm: "jne 0x401100",
            bytes: &[0x0f, 0x85, 0xfa, 0x00, 0x00, 0x00],
            expect_disasm: "0x401100",
            strict_first: true,
        },
        OracleVector {
            arch: "x86_64",
            pc: 0x401000,
            asm: "jmp 0x401010",
            bytes: &[0xeb, 0x0e],
            expect_disasm: "0x401010",
            strict_first: true,
        },
        OracleVector {
            arch: "x86_64",
            pc: 0x401000,
            asm: "xor eax, eax",
            bytes: &[0x31, 0xc0],
            expect_disasm: "xor eax, eax",
            strict_first: true,
        },
        OracleVector {
            arch: "x86_64",
            pc: 0x401000,
            asm: "syscall",
            bytes: &[0x0f, 0x05],
            expect_disasm: "syscall",
            strict_first: true,
        },
        OracleVector {
            arch: "x86_64",
            pc: 0x401000,
            asm: "endbr64",
            bytes: &[0xf3, 0x0f, 0x1e, 0xfa],
            expect_disasm: "endbr64",
            strict_first: true,
        },
        // x86 32-bit mode: native rel32 without 0x66 override + SIB addressing
        OracleVector {
            arch: "x86",
            pc: 0x1000,
            asm: "call 0x1020",
            bytes: &[0xe8, 0x1b, 0x00, 0x00, 0x00],
            expect_disasm: "0x1020",
            strict_first: true,
        },
        OracleVector {
            arch: "x86",
            pc: 0x1000,
            asm: "jmp 0x1120",
            bytes: &[0xe9, 0x1b, 0x01, 0x00, 0x00],
            expect_disasm: "0x1120",
            strict_first: true,
        },
        OracleVector {
            arch: "x86",
            pc: 0x1000,
            asm: "je 0x1120",
            bytes: &[0x0f, 0x84, 0x1a, 0x01, 0x00, 0x00],
            expect_disasm: "0x1120",
            strict_first: true,
        },
        OracleVector {
            arch: "x86",
            pc: 0x1000,
            asm: "mov eax, dword ptr [esp + 4]",
            bytes: &[0x8b, 0x44, 0x24, 0x04],
            expect_disasm: "esp",
            strict_first: true,
        },
        // x86 16-bit real mode: no 0x66 override on 16-bit registers or rel16 calls
        OracleVector {
            arch: "x86_16",
            pc: 0x1000,
            asm: "mov ax, bx",
            bytes: &[0x89, 0xd8],
            expect_disasm: "mov ax, bx",
            strict_first: true,
        },
        OracleVector {
            arch: "x86_16",
            pc: 0x1000,
            asm: "call 0x1020",
            bytes: &[0xe8, 0x1d, 0x00],
            expect_disasm: "0x1020",
            strict_first: true,
        },
    ]);
}

#[cfg(feature = "arm64")]
#[test]
fn oracle_arm64_family() {
    assert_oracle_vectors(&[
        OracleVector {
            arch: "arm64",
            pc: 0x401000,
            asm: "nop",
            bytes: &[0x1f, 0x20, 0x03, 0xd5],
            expect_disasm: "nop",
            strict_first: true,
        },
        OracleVector {
            arch: "arm64",
            pc: 0x401000,
            asm: "ret",
            bytes: &[0xc0, 0x03, 0x5f, 0xd6],
            expect_disasm: "ret",
            strict_first: true,
        },
        OracleVector {
            arch: "arm64",
            pc: 0x401000,
            asm: "add x1, x1, #1",
            bytes: &[0x21, 0x04, 0x00, 0x91],
            expect_disasm: "add x1, x1, #1",
            strict_first: true,
        },
        OracleVector {
            arch: "arm64",
            pc: 0x401000,
            asm: "sub sp, sp, #32",
            bytes: &[0xff, 0x83, 0x00, 0xd1],
            expect_disasm: "sub sp, sp, #32",
            strict_first: true,
        },
        OracleVector {
            arch: "arm64",
            pc: 0x401000,
            asm: "stp x29, x30, [sp, #-16]!",
            bytes: &[0xfd, 0x7b, 0xbf, 0xa9],
            expect_disasm: "stp x29, x30",
            strict_first: true,
        },
        OracleVector {
            arch: "arm64",
            pc: 0x401000,
            asm: "ldp x29, x30, [sp], #16",
            bytes: &[0xfd, 0x7b, 0xc1, 0xa8],
            expect_disasm: "ldp x29, x30",
            strict_first: true,
        },
        OracleVector {
            arch: "arm64",
            pc: 0x401000,
            asm: "movz x0, #0x1234, lsl #16",
            bytes: &[0x80, 0x46, 0xa2, 0xd2],
            expect_disasm: "0x1234",
            strict_first: true,
        },
        OracleVector {
            arch: "arm64",
            pc: 0x401000,
            asm: "bl 0x401020",
            bytes: &[0x08, 0x00, 0x00, 0x94],
            expect_disasm: "bl 0x401020",
            strict_first: true,
        },
        OracleVector {
            arch: "arm64",
            pc: 0x401000,
            asm: "b.eq 0x401010",
            bytes: &[0x80, 0x00, 0x00, 0x54],
            expect_disasm: "0x401010",
            strict_first: true,
        },
        OracleVector {
            arch: "arm64",
            pc: 0x401004,
            asm: "adrp x0, 0x404000",
            bytes: &[0x00, 0x00, 0x00, 0xf0],
            expect_disasm: "adrp x0, 0x404000",
            strict_first: true,
        },
        OracleVector {
            arch: "arm64",
            pc: 0x401000,
            asm: "cbz x0, 0x401010",
            bytes: &[0x80, 0x00, 0x00, 0xb4],
            expect_disasm: "cbz x0, 0x401010",
            strict_first: true,
        },
        OracleVector {
            arch: "arm64",
            pc: 0x401000,
            asm: "svc #0",
            bytes: &[0x01, 0x00, 0x00, 0xd4],
            expect_disasm: "svc",
            strict_first: true,
        },
    ]);
}

#[cfg(feature = "arm32")]
#[test]
fn oracle_arm32_and_thumb_family() {
    assert_oracle_vectors(&[
        OracleVector {
            arch: "arm32",
            pc: 0x401000,
            asm: "nop",
            bytes: &[0x00, 0xf0, 0x20, 0xe3],
            expect_disasm: "nop",
            strict_first: true,
        },
        OracleVector {
            arch: "arm32",
            pc: 0x401000,
            asm: "bx lr",
            bytes: &[0x1e, 0xff, 0x2f, 0xe1],
            expect_disasm: "bx lr",
            strict_first: true,
        },
        OracleVector {
            arch: "arm32",
            pc: 0x401000,
            asm: "add r2, r3, #4",
            bytes: &[0x04, 0x20, 0x83, 0xe2],
            expect_disasm: "add r2, r3, #4",
            strict_first: true,
        },
        OracleVector {
            arch: "arm32",
            pc: 0x401000,
            asm: "sub sp, sp, #16",
            bytes: &[0x10, 0xd0, 0x4d, 0xe2],
            expect_disasm: "sub sp, sp, #16",
            strict_first: true,
        },
        OracleVector {
            arch: "arm32",
            pc: 0x401000,
            asm: "bl 0x401010",
            bytes: &[0x02, 0x00, 0x00, 0xeb],
            expect_disasm: "0x401010",
            strict_first: true,
        },
        OracleVector {
            arch: "arm32",
            pc: 0x401000,
            asm: "ldr r0, [r1, #4]",
            bytes: &[0x04, 0x00, 0x91, 0xe5],
            expect_disasm: "ldr r0, [r1, #+4]",
            strict_first: true,
        },
        OracleVector {
            arch: "arm32eb",
            pc: 0x401000,
            asm: "bx lr",
            bytes: &[0xe1, 0x2f, 0xff, 0x1e],
            expect_disasm: "bx lr",
            strict_first: true,
        },
        OracleVector {
            arch: "arm32eb",
            pc: 0x401000,
            asm: "add r2, r3, #4",
            bytes: &[0xe2, 0x83, 0x20, 0x04],
            expect_disasm: "add r2, r3, #4",
            strict_first: true,
        },
        OracleVector {
            arch: "thumb",
            pc: 0x401000,
            asm: "nop",
            bytes: &[0x00, 0xbf],
            expect_disasm: "nop",
            strict_first: true,
        },
        OracleVector {
            arch: "thumb",
            pc: 0x401000,
            asm: "bx lr",
            bytes: &[0x70, 0x47],
            expect_disasm: "bx lr",
            strict_first: true,
        },
        OracleVector {
            arch: "thumb",
            pc: 0x401000,
            asm: "push {r4, lr}",
            bytes: &[0x10, 0xb5],
            expect_disasm: "push",
            strict_first: true,
        },
        OracleVector {
            arch: "thumb",
            pc: 0x401000,
            asm: "pop {r4, pc}",
            bytes: &[0x10, 0xbd],
            expect_disasm: "pop",
            strict_first: true,
        },
        OracleVector {
            arch: "thumb",
            pc: 0x401000,
            asm: "bl 0x401010",
            bytes: &[0x00, 0xf0, 0x06, 0xf8],
            expect_disasm: "0x401010",
            strict_first: true,
        },
        OracleVector {
            arch: "thumb",
            pc: 0x401000,
            asm: "add.w r0, r1, #256",
            bytes: &[0x01, 0xf5, 0x80, 0x70],
            expect_disasm: "add",
            strict_first: true,
        },
        OracleVector {
            arch: "thumbeb",
            pc: 0x401000,
            asm: "nop",
            bytes: &[0xbf, 0x00],
            expect_disasm: "nop",
            strict_first: true,
        },
        OracleVector {
            arch: "thumbeb",
            pc: 0x401000,
            asm: "push {r4, lr}",
            bytes: &[0xb5, 0x10],
            expect_disasm: "push",
            strict_first: true,
        },
    ]);
}

#[cfg(feature = "riscv")]
#[test]
fn oracle_riscv_family() {
    assert_oracle_vectors(&[
        OracleVector {
            arch: "riscv64",
            pc: 0x401000,
            asm: "c.nop",
            bytes: &[0x01, 0x00],
            expect_disasm: "nop",
            strict_first: true,
        },
        OracleVector {
            arch: "riscv64",
            pc: 0x401000,
            asm: "addi x0, x0, 0",
            bytes: &[0x13, 0x00, 0x00, 0x00],
            expect_disasm: "nop",
            strict_first: true,
        },
        OracleVector {
            arch: "riscv64",
            pc: 0x401000,
            asm: "addi a0, a0, 1",
            bytes: &[0x13, 0x05, 0x15, 0x00],
            expect_disasm: "addi",
            strict_first: false,
        },
        OracleVector {
            arch: "riscv64",
            pc: 0x401000,
            asm: "add a0, a1, a2",
            bytes: &[0x33, 0x85, 0xc5, 0x00],
            expect_disasm: "add",
            strict_first: true,
        },
        OracleVector {
            arch: "riscv64",
            pc: 0x401000,
            asm: "ld a0, 8(sp)",
            bytes: &[0x03, 0x35, 0x81, 0x00],
            expect_disasm: "ld",
            strict_first: false,
        },
        OracleVector {
            arch: "riscv64",
            pc: 0x401000,
            asm: "jal x0, 0x401010",
            bytes: &[0x6f, 0x00, 0x00, 0x01],
            expect_disasm: "0x401010",
            strict_first: true,
        },
        OracleVector {
            arch: "riscv64",
            pc: 0x401000,
            asm: "auipc a0, 1",
            bytes: &[0x17, 0x15, 0x00, 0x00],
            expect_disasm: "auipc",
            strict_first: true,
        },
        OracleVector {
            arch: "riscv64",
            pc: 0x401000,
            asm: "ecall",
            bytes: &[0x73, 0x00, 0x00, 0x00],
            expect_disasm: "ecall",
            strict_first: true,
        },
        OracleVector {
            arch: "riscv64",
            pc: 0x401000,
            asm: "vadd.vv v1, v2, v3",
            bytes: &[0xd7, 0x80, 0x21, 0x02],
            expect_disasm: "vadd.vv",
            strict_first: true,
        },
        OracleVector {
            arch: "riscv32",
            pc: 0x401000,
            asm: "lw a0, 4(sp)",
            bytes: &[0x03, 0x25, 0x41, 0x00],
            expect_disasm: "lw",
            strict_first: false,
        },
        OracleVector {
            arch: "riscv32",
            pc: 0x401000,
            asm: "addi a0, a0, -1",
            bytes: &[0x13, 0x05, 0xf5, 0xff],
            expect_disasm: "addi",
            strict_first: false,
        },
    ]);
}

#[cfg(feature = "mips")]
#[test]
fn oracle_mips_family() {
    assert_oracle_vectors(&[
        OracleVector {
            arch: "mips32",
            pc: 0x401000,
            asm: "nop",
            bytes: &[0x00, 0x00, 0x00, 0x00],
            expect_disasm: "nop",
            strict_first: true,
        },
        OracleVector {
            arch: "mips32",
            pc: 0x401000,
            asm: "addiu $sp, $sp, -16",
            bytes: &[0x27, 0xbd, 0xff, 0xf0],
            expect_disasm: "addiu",
            strict_first: true,
        },
        OracleVector {
            arch: "mips32",
            pc: 0x401000,
            asm: "addu $v0, $a0, $a1",
            bytes: &[0x00, 0x85, 0x10, 0x21],
            expect_disasm: "addu",
            strict_first: true,
        },
        OracleVector {
            arch: "mips32",
            pc: 0x401000,
            asm: "jr $ra",
            bytes: &[0x03, 0xe0, 0x00, 0x08],
            expect_disasm: "jr",
            strict_first: true,
        },
        OracleVector {
            arch: "mips32",
            pc: 0x401000,
            asm: "beq $a0, $a1, 0x401010",
            bytes: &[0x10, 0x85, 0x00, 0x03],
            expect_disasm: "0x401010",
            strict_first: true,
        },
        OracleVector {
            arch: "mips32",
            pc: 0x401000,
            asm: "seb $v0, $a0",
            bytes: &[0x7c, 0x04, 0x14, 0x20],
            expect_disasm: "seb",
            strict_first: true,
        },
        OracleVector {
            arch: "mips32el",
            pc: 0x401000,
            asm: "addiu $sp, $sp, -16",
            bytes: &[0xf0, 0xff, 0xbd, 0x27],
            expect_disasm: "addiu",
            strict_first: true,
        },
        OracleVector {
            arch: "mips32el",
            pc: 0x401000,
            asm: "addu $v0, $a0, $a1",
            bytes: &[0x21, 0x10, 0x85, 0x00],
            expect_disasm: "addu",
            strict_first: true,
        },
        OracleVector {
            arch: "mips64",
            pc: 0x401000,
            asm: "daddiu $v0, $a0, 1",
            bytes: &[0x64, 0x82, 0x00, 0x01],
            expect_disasm: "daddiu",
            strict_first: true,
        },
        OracleVector {
            arch: "mips32r6",
            pc: 0x401000,
            asm: "nop",
            bytes: &[0x00, 0x00, 0x00, 0x00],
            expect_disasm: "nop",
            strict_first: true,
        },
    ]);
}

#[cfg(feature = "powerpc")]
#[test]
fn oracle_powerpc_family() {
    assert_oracle_vectors(&[
        OracleVector {
            arch: "powerpc64",
            pc: 0x401000,
            asm: "nop",
            bytes: &[0x60, 0x00, 0x00, 0x00],
            expect_disasm: "nop",
            strict_first: true,
        },
        OracleVector {
            arch: "powerpc64",
            pc: 0x401000,
            asm: "blr",
            bytes: &[0x4e, 0x80, 0x00, 0x20],
            expect_disasm: "blr",
            strict_first: true,
        },
        OracleVector {
            arch: "powerpc64",
            pc: 0x401000,
            asm: "addi r3, r3, 1",
            bytes: &[0x38, 0x63, 0x00, 0x01],
            expect_disasm: "addi",
            strict_first: true,
        },
        OracleVector {
            arch: "powerpc64",
            pc: 0x401000,
            asm: "ld r3, 8(r1)",
            bytes: &[0xe8, 0x61, 0x00, 0x08],
            expect_disasm: "ld",
            strict_first: true,
        },
        OracleVector {
            arch: "powerpc64",
            pc: 0x401000,
            asm: "bl 0x401010",
            bytes: &[0x48, 0x00, 0x00, 0x11],
            expect_disasm: "0x401010",
            strict_first: true,
        },
        OracleVector {
            arch: "powerpc64le",
            pc: 0x401000,
            asm: "nop",
            bytes: &[0x00, 0x00, 0x00, 0x60],
            expect_disasm: "nop",
            strict_first: true,
        },
        OracleVector {
            arch: "powerpc64le",
            pc: 0x401000,
            asm: "blr",
            bytes: &[0x20, 0x00, 0x80, 0x4e],
            expect_disasm: "blr",
            strict_first: true,
        },
        OracleVector {
            arch: "powerpc64le",
            pc: 0x401000,
            asm: "addi r3, r3, 1",
            bytes: &[0x01, 0x00, 0x63, 0x38],
            expect_disasm: "addi",
            strict_first: true,
        },
        OracleVector {
            arch: "powerpc64le",
            pc: 0x401000,
            asm: "ld r3, 8(r1)",
            bytes: &[0x08, 0x00, 0x61, 0xe8],
            expect_disasm: "ld",
            strict_first: true,
        },
        OracleVector {
            arch: "powerpc32",
            pc: 0x401000,
            asm: "lwz r3, 4(r1)",
            bytes: &[0x80, 0x61, 0x00, 0x04],
            expect_disasm: "lwz",
            strict_first: true,
        },
    ]);
}

#[cfg(feature = "wasm")]
#[test]
fn oracle_wasm_family() {
    assert_oracle_vectors(&[
        OracleVector {
            arch: "wasm32",
            pc: 0,
            asm: "nop",
            bytes: &[0x01],
            expect_disasm: "nop",
            strict_first: true,
        },
        OracleVector {
            arch: "wasm32",
            pc: 0,
            asm: "end",
            bytes: &[0x0b],
            expect_disasm: "end",
            strict_first: true,
        },
        OracleVector {
            arch: "wasm32",
            pc: 0,
            asm: "return",
            bytes: &[0x0f],
            expect_disasm: "return",
            strict_first: true,
        },
        OracleVector {
            arch: "wasm32",
            pc: 0,
            asm: "i32.const 42",
            bytes: &[0x41, 0x2a],
            expect_disasm: "i32.const 42",
            strict_first: true,
        },
        OracleVector {
            arch: "wasm32",
            pc: 0,
            asm: "i32.const -1",
            bytes: &[0x41, 0x7f],
            expect_disasm: "i32.const -1",
            strict_first: true,
        },
        OracleVector {
            arch: "wasm32",
            pc: 0,
            asm: "i64.const 1000",
            bytes: &[0x42, 0xe8, 0x07],
            expect_disasm: "i64.const 1000",
            strict_first: true,
        },
        OracleVector {
            arch: "wasm32",
            pc: 0,
            asm: "i32.add",
            bytes: &[0x6a],
            expect_disasm: "i32.add",
            strict_first: true,
        },
        OracleVector {
            arch: "wasm32",
            pc: 0,
            asm: "local.get 0",
            bytes: &[0x20, 0x00],
            expect_disasm: "local.get 0",
            strict_first: true,
        },
        OracleVector {
            arch: "wasm32",
            pc: 0,
            asm: "call 5",
            bytes: &[0x10, 0x05],
            expect_disasm: "call 5",
            strict_first: true,
        },
        OracleVector {
            arch: "wasm32",
            pc: 0,
            asm: "i32.load",
            bytes: &[0x28, 0x02, 0x00],
            expect_disasm: "i32.load",
            strict_first: true,
        },
        OracleVector {
            arch: "wasm32",
            pc: 0,
            asm: "i32.load offset=8",
            bytes: &[0x28, 0x02, 0x08],
            expect_disasm: "i32.load offset=8",
            strict_first: true,
        },
        OracleVector {
            arch: "wasm32",
            pc: 0,
            asm: "i32.load offset=8 align=2",
            bytes: &[0x28, 0x01, 0x08],
            expect_disasm: "i32.load offset=8 align=2",
            strict_first: true,
        },
        OracleVector {
            arch: "wasm32",
            pc: 0,
            asm: "i32.load 1 offset=16 align=4",
            bytes: &[0x28, 0x42, 0x01, 0x10],
            expect_disasm: "i32.load 1 offset=16",
            strict_first: true,
        },
        OracleVector {
            arch: "wasm32",
            pc: 0,
            asm: "v128.const i32x4 1 2 3 4",
            bytes: &[
                0xfd, 0x0c, 0x01, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x03, 0x00, 0x00, 0x00,
                0x04, 0x00, 0x00, 0x00,
            ],
            expect_disasm: "v128.const i8x16 1 0 0 0 2 0 0 0 3 0 0 0 4 0 0 0",
            strict_first: true,
        },
        OracleVector {
            arch: "wasm32",
            pc: 0,
            asm: "i8x16.shuffle 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15",
            bytes: &[
                0xfd, 0x0d, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b,
                0x0c, 0x0d, 0x0e, 0x0f,
            ],
            expect_disasm: "i8x16.shuffle 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15",
            strict_first: true,
        },
        OracleVector {
            arch: "wasm64",
            pc: 0,
            asm: "i64.load offset=16",
            bytes: &[0x29, 0x03, 0x10],
            expect_disasm: "i64.load offset=16",
            strict_first: true,
        },
    ]);
}

#[cfg(feature = "ebpf")]
#[test]
fn oracle_ebpf_family() {
    assert_oracle_vectors(&[
        OracleVector {
            arch: "bpfel",
            pc: 0,
            asm: "exit",
            bytes: &[0x95, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
            expect_disasm: "exit",
            strict_first: true,
        },
        OracleVector {
            arch: "bpfel",
            pc: 0,
            asm: "r0 = 0",
            bytes: &[0xb7, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
            expect_disasm: "r0 = 0",
            strict_first: true,
        },
        OracleVector {
            arch: "bpfel",
            pc: 0,
            asm: "r0 = r1",
            bytes: &[0xbf, 0x10, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
            expect_disasm: "r0 = r1",
            strict_first: true,
        },
        OracleVector {
            arch: "bpfel",
            pc: 0,
            asm: "w0 = w1",
            bytes: &[0xbc, 0x10, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
            expect_disasm: "w0 = w1",
            strict_first: true,
        },
        OracleVector {
            arch: "bpfel",
            pc: 0,
            asm: "r0 += r1",
            bytes: &[0x0f, 0x10, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
            expect_disasm: "r0 += r1",
            strict_first: true,
        },
        OracleVector {
            arch: "bpfel",
            pc: 0,
            asm: "r0 = *(u64 *)(r1 + 8)",
            bytes: &[0x79, 0x10, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00],
            expect_disasm: "r1 + 8",
            strict_first: true,
        },
        OracleVector {
            arch: "bpfel",
            pc: 0,
            asm: "call 1",
            bytes: &[0x85, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00],
            expect_disasm: "call 1",
            strict_first: true,
        },
        OracleVector {
            arch: "bpfeb",
            pc: 0,
            asm: "exit",
            bytes: &[0x95, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
            expect_disasm: "exit",
            strict_first: true,
        },
        OracleVector {
            arch: "bpfeb",
            pc: 0,
            asm: "r0 = r1",
            bytes: &[0xbf, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
            expect_disasm: "r0 = r1",
            strict_first: true,
        },
        OracleVector {
            arch: "bpfeb",
            pc: 0,
            asm: "w0 = w1",
            bytes: &[0xbc, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
            expect_disasm: "w0 = w1",
            strict_first: true,
        },
        OracleVector {
            arch: "bpfeb",
            pc: 0,
            asm: "r0 = *(u64 *)(r1 + 8)",
            bytes: &[0x79, 0x01, 0x00, 0x08, 0x00, 0x00, 0x00, 0x00],
            expect_disasm: "r1 + 8",
            strict_first: true,
        },
    ]);
}

/// Cross-family parameterized `$hole` capture, round-trip re-encode, prefilter
/// soundness, and negative rejection across all 8 built-in ISA families.
#[test]
fn oracle_parameterized_capture_and_negative_rejection() {
    register();
    let isa = backend();
    let cases: &[(&str, &str, &[u8], &[u8], &[i128])] = &[
        #[cfg(feature = "x86")]
        (
            "x86_64",
            "add $r:gpr32, 1",
            &[0x83, 0xc1, 0x01],       // add ecx, 1
            &[0x48, 0x83, 0xc1, 0x01], // add rcx, 1 (wrong width)
            &[1],                      // ecx = 1
        ),
        #[cfg(feature = "arm64")]
        (
            "arm64",
            "add $r:gpr64, $r, #1",
            &[0x21, 0x04, 0x00, 0x91], // add x1, x1, #1
            &[0xff, 0x07, 0x00, 0x91], // add sp, sp, #1 (sp excluded by :gpr64)
            &[1],
        ),
        #[cfg(feature = "arm32")]
        (
            "arm32",
            "add $d, $n, #4",
            &[0x04, 0x20, 0x83, 0xe2], // add r2, r3, #4
            &[0x08, 0x20, 0x83, 0xe2], // add r2, r3, #8 (wrong imm)
            &[2, 3],
        ),
        #[cfg(feature = "riscv")]
        (
            "riscv64",
            "addi $rd, $rs1, 1",
            &[0x13, 0x05, 0x15, 0x00], // addi a0, a0, 1
            &[0x13, 0x05, 0x25, 0x00], // addi a0, a0, 2 (wrong imm)
            &[10, 10],
        ),
        #[cfg(feature = "mips")]
        (
            "mips32",
            "addiu $rt, $rs, -16",
            &[0x27, 0xbd, 0xff, 0xf0], // addiu $sp, $sp, -16
            &[0x27, 0xbd, 0xff, 0xe0], // addiu $sp, $sp, -32 (wrong imm)
            &[29, 29],
        ),
        #[cfg(feature = "powerpc")]
        (
            "powerpc64le",
            "addi $d, $a, 1",
            &[0x01, 0x00, 0x63, 0x38], // addi r3, r3, 1
            &[0x02, 0x00, 0x63, 0x38], // addi r3, r3, 2 (wrong imm)
            &[3, 3],
        ),
        #[cfg(feature = "wasm")]
        (
            "wasm32",
            "i32.const $v",
            &[0x41, 0x2a], // i32.const 42
            &[0x42, 0x2a], // i64.const 42 (wrong opcode)
            &[42],
        ),
        #[cfg(feature = "ebpf")]
        (
            "bpfel",
            "$d = $s",
            &[0xbc, 0x10, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00], // w0 = w1
            &[0x0f, 0x10, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00], // r0 += r1 (wrong opcode)
            &[0, 1],
        ),
    ];

    let mut matched = Vec::new();
    for &(arch, template, good, bad, want_values) in cases {
        let tpl = isa
            .parse_template(arch, template)
            .unwrap_or_else(|e| panic!("[{arch}] parse `{template}` failed: {}", e.message));

        // Positive capture + prefilter check
        assert!(tpl.could_match(good), "[{arch}] could_match rejected good");
        let (off, set, min_len) = tpl.start_byte_filter();
        assert!(min_len <= good.len() && off < min_len);
        assert!(bit_set_contains(set, good[off]));

        assert_eq!(
            tpl.matches(good, &mut matched),
            Some(good.len()),
            "[{arch}] `{template}` failed to match {:02x?}",
            good
        );
        let got_values: Vec<i128> = matched.iter().map(|m| m.value).collect();
        assert_eq!(
            got_values, want_values,
            "[{arch}] `{template}` captured values mismatch"
        );

        // Round-trip re-encode using captured classes/values
        let encode_ops: Vec<EncodeOperand> = matched
            .iter()
            .map(|m| EncodeOperand {
                class: m.class,
                value: m.value,
                position: TemplatePosition::Fixed,
            })
            .collect();
        let reencoded = tpl
            .encode(&encode_ops)
            .unwrap_or_else(|e| panic!("[{arch}] `{template}` re-encode failed: {}", e.message));
        assert!(
            reencoded.iter().any(|enc| enc.as_slice() == good),
            "[{arch}] `{template}` re-encode {:02x?} missing oracle {:02x?}",
            reencoded,
            good
        );

        // Negative rejection
        assert_eq!(
            tpl.matches(bad, &mut matched),
            None,
            "[{arch}] `{template}` falsely matched lookalike {:02x?}",
            bad
        );
    }
}
