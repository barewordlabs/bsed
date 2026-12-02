//! Fixed-field processor catalog built from template-only `mkasm` codecs.
#![allow(dead_code, unused_imports, unused_variables)]

#[cfg(any(feature = "mips", feature = "arc"))]
use std::borrow::Cow;

#[cfg(any(
    feature = "riscv",
    feature = "loongarch",
    feature = "powerpc",
    feature = "sparc",
    feature = "mips",
    feature = "systemz",
    feature = "avr",
    feature = "ebpf",
    feature = "ebc",
    feature = "mos6502",
    feature = "w65c816",
    feature = "msp430",
    feature = "mcs51",
    feature = "pic",
    feature = "tricore",
    feature = "v850",
    feature = "arc",
    feature = "z80",
    feature = "xtensa",
    feature = "hexagon",
    feature = "amdgpu",
))]
use crate::fixed::fixed_codec;
use crate::fixed::{Codec, CodecProfile, InstructionOrder};

// --- RISC-V ---
#[cfg(feature = "riscv")]
fixed_codec!(rv32, carve_isa_riscv::rv32, plain, false);
#[cfg(feature = "riscv")]
fixed_codec!(rv64, carve_isa_riscv::rv64, plain, true);

// --- LoongArch ---
#[cfg(feature = "loongarch")]
fixed_codec!(loongarch32, carve_isa_loongarch::loongarch32, plain, false);
#[cfg(feature = "loongarch")]
fixed_codec!(loongarch64, carve_isa_loongarch::loongarch64, plain, true);

// --- PowerPC ---
#[cfg(feature = "powerpc")]
fixed_codec!(powerpc32, carve_isa_powerpc::powerpc32, plain, false);
#[cfg(feature = "powerpc")]
fixed_codec!(powerpc64, carve_isa_powerpc::powerpc64, plain, true);

// --- SPARC ---
#[cfg(feature = "sparc")]
fixed_codec!(sparc32, carve_isa_sparc::sparc32, plain, false);
#[cfg(feature = "sparc")]
fixed_codec!(sparc64, carve_isa_sparc::sparc64, plain, true);

// --- MIPS ---
#[cfg(feature = "mips")]
fixed_codec!(mips32, carve_isa_mips::mips32, plain, false);
#[cfg(feature = "mips")]
fixed_codec!(mips64, carve_isa_mips::mips64, plain, true);
#[cfg(feature = "mips")]
fixed_codec!(micromips32, carve_isa_mips::micromips32, plain, false);
#[cfg(feature = "mips")]
fixed_codec!(micromips64, carve_isa_mips::micromips64, plain, true);
#[cfg(feature = "mips")]
fixed_codec!(mips16_raw, carve_isa_mips::mips16, plain, false);
#[cfg(feature = "mips")]
fixed_codec!(mips16_64_raw, carve_isa_mips::mips16_64, plain, true);

#[cfg(feature = "mips")]
static MIPS16_CODEC: Codec = Codec {
    compile: |text, address, active| {
        (mips16_raw::CODEC.compile)(&compressed_mips_registers(text), address, active)
    },
    ..mips16_raw::CODEC
};

#[cfg(feature = "mips")]
static MIPS16_64_CODEC: Codec = Codec {
    compile: |text, address, active| {
        (mips16_64_raw::CODEC.compile)(&compressed_mips_registers(text), address, active)
    },
    ..mips16_64_raw::CODEC
};

#[cfg(feature = "mips")]
fn compressed_mips_registers(text: &str) -> Cow<'_, str> {
    let mut output = String::new();
    let mut start = 0;
    for (dollar, _) in text.match_indices('$') {
        let token = &text[dollar + 1..];
        let end = token
            .bytes()
            .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_')
            .count();
        if token.as_bytes().get(end) == Some(&b':') {
            continue;
        }
        const NAMES: [(&str, &str); 8] = [
            ("s0", "16"),
            ("s1", "17"),
            ("v0", "2"),
            ("v1", "3"),
            ("a0", "4"),
            ("a1", "5"),
            ("a2", "6"),
            ("a3", "7"),
        ];
        if let Some((_, number)) = NAMES
            .iter()
            .find(|(name, _)| token[..end].eq_ignore_ascii_case(name))
        {
            output.push_str(&text[start..=dollar]);
            output.push_str(number);
            start = dollar + 1 + end;
        }
    }
    if start == 0 {
        Cow::Borrowed(text)
    } else {
        output.push_str(&text[start..]);
        Cow::Owned(output)
    }
}

#[cfg(feature = "mips")]
const MIPS32_FEATURES: &[&str] = &[
    "HasMips2",
    "HasMips32",
    "HasStdEnc",
    "IsGP32bit",
    "IsPTR32bit",
    "IsNotSoftFloat",
    "NotFP64bit",
    "NotCnMips",
    "NotInMicroMips",
    "NotInMips16Mode",
    "NotMips32r6",
    "NotMips64r6",
];
#[cfg(feature = "mips")]
const MIPS64_FEATURES: &[&str] = &[
    "HasMips2",
    "HasMips3",
    "HasMips32",
    "HasMips64",
    "HasStdEnc",
    "IsGP64bit",
    "IsPTR64bit",
    "IsNotSoftFloat",
    "IsFP64bit",
    "NotCnMips",
    "NotInMicroMips",
    "NotInMips16Mode",
    "NotMips32r6",
    "NotMips64r6",
];
#[cfg(feature = "mips")]
const MIPS32R6_FEATURES: &[&str] = &[
    "HasMips32",
    "HasMips32r6",
    "HasStdEnc",
    "IsGP32bit",
    "IsPTR32bit",
    "IsNotSoftFloat",
    "IsFP64bit",
    "NotCnMips",
    "NotInMicroMips",
    "NotInMips16Mode",
];
#[cfg(feature = "mips")]
const MIPS64R6_FEATURES: &[&str] = &[
    "HasMips32",
    "HasMips32r6",
    "HasMips64",
    "HasMips64r6",
    "HasStdEnc",
    "IsGP64bit",
    "IsPTR64bit",
    "IsNotSoftFloat",
    "IsFP64bit",
    "NotCnMips",
    "NotInMicroMips",
    "NotInMips16Mode",
];
#[cfg(feature = "mips")]
const MIPS16_FEATURES: &[&str] = &["InMips16Mode", "HasMips32", "NotMips16e2"];
#[cfg(feature = "mips")]
const MIPS16_64_FEATURES: &[&str] = &[
    "InMips16Mode",
    "HasMips3",
    "HasMips32",
    "HasMips64",
    "NotMips16e2",
];
#[cfg(feature = "mips")]
const MICROMIPS32_FEATURES: &[&str] =
    &["InMicroMips", "IsNotSoftFloat", "NotFP64bit", "NotMips32r6"];
#[cfg(feature = "mips")]
const MICROMIPS64_FEATURES: &[&str] = &[
    "InMicroMips",
    "HasMips64",
    "IsNotSoftFloat",
    "IsFP64bit",
    "NotMips32r6",
];

// --- SystemZ ---
#[cfg(feature = "systemz")]
fixed_codec!(systemz, carve_isa_systemz, plain, true);

// --- AVR ---
#[cfg(feature = "avr")]
fixed_codec!(avr, carve_isa_avr, plain, false);

// --- eBPF ---
#[cfg(feature = "ebpf")]
fixed_codec!(ebpf, carve_isa_ebpf, plain, true);

// --- EBC ---
#[cfg(feature = "ebc")]
fixed_codec!(ebc, carve_isa_ebc, plain, true);

// --- MOS 6502 ---
#[cfg(feature = "mos6502")]
fixed_codec!(mos6502, carve_isa_mos6502, plain, false);

// --- WDC 65C816 ---
#[cfg(feature = "w65c816")]
fixed_codec!(w65c816, carve_isa_w65c816, plain, false);

// --- MSP430 ---
#[cfg(feature = "msp430")]
fixed_codec!(msp430, carve_isa_msp430::msp430, plain, false);
#[cfg(feature = "msp430")]
fixed_codec!(msp430x, carve_isa_msp430::msp430x, plain, false);

// --- MCS-51 ---
#[cfg(feature = "mcs51")]
fixed_codec!(mcs51, carve_isa_mcs51::mcs51, plain, false);
#[cfg(feature = "mcs51")]
fixed_codec!(mcs80390, carve_isa_mcs51::mcs80390, plain, false);

// --- PIC ---
#[cfg(feature = "pic")]
fixed_codec!(pic12, carve_isa_pic::pic12, plain, false);
#[cfg(feature = "pic")]
fixed_codec!(pic14, carve_isa_pic::pic14, plain, false);
#[cfg(feature = "pic")]
fixed_codec!(pic17, carve_isa_pic::pic17, plain, false);
#[cfg(feature = "pic")]
fixed_codec!(pic18, carve_isa_pic::pic18, plain, false);
#[cfg(feature = "pic")]
fixed_codec!(pic24, carve_isa_pic::pic24, plain, false);
#[cfg(feature = "pic")]
fixed_codec!(dspic, carve_isa_pic::dspic, plain, false);

// --- TriCore ---
#[cfg(feature = "tricore")]
fixed_codec!(tricore, carve_isa_tricore::tricore, plain, false);
#[cfg(feature = "tricore")]
fixed_codec!(tricore_pcp, carve_isa_tricore::tricore_pcp, plain, false);

// --- V850 ---
#[cfg(feature = "v850")]
fixed_codec!(v850, carve_isa_v850, plain, false);

// --- ARC ---
#[cfg(feature = "arc")]
fixed_codec!(arc32_raw, carve_isa_arc::arc32, plain, false);
#[cfg(feature = "arc")]
fixed_codec!(arc32be_raw, carve_isa_arc::arc32be, plain, false);

#[cfg(feature = "arc")]
static ARC32_CODEC: Codec = Codec {
    compile: |text, address, active| {
        (arc32_raw::CODEC.compile)(&arc_branch_mnemonic(text), address, active)
    },
    ..arc32_raw::CODEC
};

#[cfg(feature = "arc")]
static ARC32BE_CODEC: Codec = Codec {
    compile: |text, address, active| {
        (arc32be_raw::CODEC.compile)(&arc_branch_mnemonic(text), address, active)
    },
    ..arc32be_raw::CODEC
};

#[cfg(feature = "arc")]
fn arc_branch_mnemonic(text: &str) -> Cow<'_, str> {
    let Some((mnemonic, operands)) = text.trim_start().split_once(char::is_whitespace) else {
        return Cow::Borrowed(text);
    };
    let mut parts = mnemonic.split('.');
    if let (Some(op), Some(condition), Some(delay), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
        && delay.eq_ignore_ascii_case("d")
        && ["b", "bl", "j", "jl"]
            .iter()
            .any(|name| op.eq_ignore_ascii_case(name))
    {
        return Cow::Owned(format!("{op}.{delay}.{condition} {operands}"));
    }
    Cow::Borrowed(text)
}

// --- Z80 family ---
#[cfg(feature = "z80")]
fixed_codec!(z80, carve_isa_z80::z80, prefixed, false);
#[cfg(feature = "z80")]
fixed_codec!(z180, carve_isa_z80::z180, prefixed, false);
#[cfg(feature = "z80")]
fixed_codec!(ez80, carve_isa_z80::ez80, plain, false);
#[cfg(feature = "z80")]
fixed_codec!(ez80_adl, carve_isa_z80::ez80_adl, plain, false);
#[cfg(feature = "z80")]
fixed_codec!(z80n, carve_isa_z80::z80n, plain, false);
#[cfg(feature = "z80")]
fixed_codec!(r800, carve_isa_z80::r800, plain, false);
#[cfg(feature = "z80")]
fixed_codec!(gbz80, carve_isa_z80::gbz80, plain, false);

// --- Xtensa ---
#[cfg(feature = "xtensa")]
fixed_codec!(xtensa, carve_isa_xtensa::xtensa, bundle, false);
#[cfg(feature = "xtensa")]
fixed_codec!(xtensaeb, carve_isa_xtensa::xtensaeb, bundle, false);

// --- Hexagon ---
#[cfg(feature = "hexagon")]
fixed_codec!(hexagon, carve_isa_hexagon, packet, false);

// --- AMDGPU ---
#[cfg(feature = "amdgpu")]
fixed_codec!(amdgpu, carve_isa_amdgpu, plain, true);

/// Resolve a fixed-field target name (or alias) into its canonical key and codec profile.
pub(crate) fn resolve(lower: &str) -> Option<(&'static str, CodecProfile)> {
    #[allow(unused_imports)]
    use InstructionOrder::*;

    match lower {
        // RISC-V
        #[cfg(feature = "riscv")]
        "riscv32" | "rv32" | "riscv-32" => Some((
            "riscv32",
            rv32::CODEC
                .select()
                .with_address_space(32, 2)
                .with_features(carve_isa_riscv::rv32::profile("rv32gc")?),
        )),
        #[cfg(feature = "riscv")]
        "riscv64" | "rv64" | "riscv-64" => Some((
            "riscv64",
            rv64::CODEC
                .select()
                .with_address_space(64, 2)
                .with_features(carve_isa_riscv::rv64::profile("rv64gc")?),
        )),
        #[cfg(feature = "riscv")]
        "riscv32i" => Some((
            "riscv32i",
            rv32::CODEC
                .select()
                .with_address_space(32, 4)
                .with_features(carve_isa_riscv::rv32::profile("rv32i")?),
        )),
        #[cfg(feature = "riscv")]
        "riscv32ic" => Some((
            "riscv32ic",
            rv32::CODEC
                .select()
                .with_address_space(32, 2)
                .with_features(carve_isa_riscv::rv32::profile("rv32ic")?),
        )),
        #[cfg(feature = "riscv")]
        "riscv32imc" => Some((
            "riscv32imc",
            rv32::CODEC
                .select()
                .with_address_space(32, 2)
                .with_features(carve_isa_riscv::rv32::profile("rv32imc")?),
        )),
        #[cfg(feature = "riscv")]
        "riscv32g" => Some((
            "riscv32g",
            rv32::CODEC
                .select()
                .with_address_space(32, 4)
                .with_features(carve_isa_riscv::rv32::profile("rv32g")?),
        )),
        #[cfg(feature = "riscv")]
        "riscv64i" => Some((
            "riscv64i",
            rv64::CODEC
                .select()
                .with_address_space(64, 4)
                .with_features(carve_isa_riscv::rv64::profile("rv64i")?),
        )),
        #[cfg(feature = "riscv")]
        "riscv64ic" => Some((
            "riscv64ic",
            rv64::CODEC
                .select()
                .with_address_space(64, 2)
                .with_features(carve_isa_riscv::rv64::profile("rv64ic")?),
        )),
        #[cfg(feature = "riscv")]
        "riscv64g" => Some((
            "riscv64g",
            rv64::CODEC
                .select()
                .with_address_space(64, 4)
                .with_features(carve_isa_riscv::rv64::profile("rv64g")?),
        )),

        // LoongArch
        #[cfg(feature = "loongarch")]
        "loongarch32" | "la32" => Some((
            "loongarch32",
            loongarch32::CODEC
                .select()
                .with_address_space(32, 4)
                .with_features(carve_isa_loongarch::loongarch32::profile("base")?),
        )),
        #[cfg(feature = "loongarch")]
        "loongarch64" | "la64" | "loongarch" => Some((
            "loongarch64",
            loongarch64::CODEC
                .select()
                .with_address_space(64, 4)
                .with_features(carve_isa_loongarch::loongarch64::profile("base")?),
        )),

        // PowerPC
        #[cfg(feature = "powerpc")]
        "powerpc32" | "powerpc" | "ppc" | "ppc32" => Some((
            "powerpc32",
            powerpc32::CODEC
                .select()
                .with_address_space(32, 4)
                .with_features(&[]),
        )),
        #[cfg(feature = "powerpc")]
        "powerpc32le" | "ppcle" | "ppc32le" => Some((
            "powerpc32le",
            powerpc32::CODEC
                .select()
                .with_address_space(32, 4)
                .with_features(&[])
                .with_order(SwapWords),
        )),
        #[cfg(feature = "powerpc")]
        "powerpc64" | "ppc64" => Some((
            "powerpc64",
            powerpc64::CODEC
                .select()
                .with_address_space(64, 4)
                .with_features(&[]),
        )),
        #[cfg(feature = "powerpc")]
        "powerpc64le" | "ppc64le" => Some((
            "powerpc64le",
            powerpc64::CODEC
                .select()
                .with_address_space(64, 4)
                .with_features(&[])
                .with_order(SwapWords),
        )),

        // SPARC
        #[cfg(feature = "sparc")]
        "sparc32" | "sparc" | "sparcv8" => Some((
            "sparc32",
            sparc32::CODEC
                .select()
                .with_address_space(32, 4)
                .with_features(carve_isa_sparc::sparc32::profile("v9")?),
        )),
        #[cfg(feature = "sparc")]
        "sparc32le" | "sparcle" => Some((
            "sparc32le",
            sparc32::CODEC
                .select()
                .with_address_space(32, 4)
                .with_features(carve_isa_sparc::sparc32::profile("v9")?)
                .with_order(SwapWords),
        )),
        #[cfg(feature = "sparc")]
        "sparc64" | "sparcv9" | "sparc-v9" => Some((
            "sparc64",
            sparc64::CODEC
                .select()
                .with_address_space(64, 4)
                .with_features(carve_isa_sparc::sparc64::profile("v9")?),
        )),
        #[cfg(feature = "sparc")]
        "sparc64le" => Some((
            "sparc64le",
            sparc64::CODEC
                .select()
                .with_address_space(64, 4)
                .with_features(carve_isa_sparc::sparc64::profile("v9")?)
                .with_order(SwapWords),
        )),

        // MIPS
        #[cfg(feature = "mips")]
        "mips32" | "mips" | "mipsbe" => Some((
            "mips32",
            mips32::CODEC
                .select()
                .with_address_space(32, 4)
                .with_features(MIPS32_FEATURES),
        )),
        #[cfg(feature = "mips")]
        "mips32el" | "mipsel" => Some((
            "mips32el",
            mips32::CODEC
                .select()
                .with_address_space(32, 4)
                .with_features(MIPS32_FEATURES)
                .with_order(SwapWords),
        )),
        #[cfg(feature = "mips")]
        "mips64" | "mips64be" => Some((
            "mips64",
            mips64::CODEC
                .select()
                .with_address_space(64, 4)
                .with_features(MIPS64_FEATURES),
        )),
        #[cfg(feature = "mips")]
        "mips64el" => Some((
            "mips64el",
            mips64::CODEC
                .select()
                .with_address_space(64, 4)
                .with_features(MIPS64_FEATURES)
                .with_order(SwapWords),
        )),
        #[cfg(feature = "mips")]
        "mips32r6" => Some((
            "mips32r6",
            mips32::CODEC
                .select()
                .with_address_space(32, 4)
                .with_features(MIPS32R6_FEATURES),
        )),
        #[cfg(feature = "mips")]
        "mips32r6el" => Some((
            "mips32r6el",
            mips32::CODEC
                .select()
                .with_address_space(32, 4)
                .with_features(MIPS32R6_FEATURES)
                .with_order(SwapWords),
        )),
        #[cfg(feature = "mips")]
        "mips64r6" => Some((
            "mips64r6",
            mips64::CODEC
                .select()
                .with_address_space(64, 4)
                .with_features(MIPS64R6_FEATURES),
        )),
        #[cfg(feature = "mips")]
        "mips64r6el" => Some((
            "mips64r6el",
            mips64::CODEC
                .select()
                .with_address_space(64, 4)
                .with_features(MIPS64R6_FEATURES)
                .with_order(SwapWords),
        )),
        #[cfg(feature = "mips")]
        "micromips32" | "micromips" => Some((
            "micromips32",
            micromips32::CODEC
                .select()
                .with_address_space(32, 2)
                .with_features(MICROMIPS32_FEATURES),
        )),
        #[cfg(feature = "mips")]
        "micromips32el" | "micromipsel" => Some((
            "micromips32el",
            micromips32::CODEC
                .select()
                .with_address_space(32, 2)
                .with_features(MICROMIPS32_FEATURES)
                .with_order(SwapHalfwords),
        )),
        #[cfg(feature = "mips")]
        "micromips64" => Some((
            "micromips64",
            micromips64::CODEC
                .select()
                .with_address_space(64, 2)
                .with_features(MICROMIPS64_FEATURES),
        )),
        #[cfg(feature = "mips")]
        "micromips64el" => Some((
            "micromips64el",
            micromips64::CODEC
                .select()
                .with_address_space(64, 2)
                .with_features(MICROMIPS64_FEATURES)
                .with_order(SwapHalfwords),
        )),
        #[cfg(feature = "mips")]
        "mips16" => Some((
            "mips16",
            MIPS16_CODEC
                .select()
                .with_address_space(32, 2)
                .with_features(MIPS16_FEATURES),
        )),
        #[cfg(feature = "mips")]
        "mips16el" => Some((
            "mips16el",
            MIPS16_CODEC
                .select()
                .with_address_space(32, 2)
                .with_features(MIPS16_FEATURES)
                .with_order(SwapHalfwords),
        )),
        #[cfg(feature = "mips")]
        "mips16-64" | "mips16_64" => Some((
            "mips16-64",
            MIPS16_64_CODEC
                .select()
                .with_address_space(64, 2)
                .with_features(MIPS16_64_FEATURES),
        )),
        #[cfg(feature = "mips")]
        "mips16-64el" | "mips16_64el" => Some((
            "mips16-64el",
            MIPS16_64_CODEC
                .select()
                .with_address_space(64, 2)
                .with_features(MIPS16_64_FEATURES)
                .with_order(SwapHalfwords),
        )),

        // SystemZ
        #[cfg(feature = "systemz")]
        "systemz" | "s390x" | "s390" | "zarch" | "zarchitecture" => Some((
            "systemz",
            systemz::CODEC
                .select()
                .with_address_space(64, 2)
                .with_nop("nopr %r0"),
        )),

        // AVR
        #[cfg(feature = "avr")]
        "avr" | "avr8" => Some((
            "avr",
            avr::CODEC
                .select()
                .with_address_space(24, 2)
                .with_features(carve_isa_avr::profile("avrxmega6")?),
        )),

        // eBPF
        #[cfg(feature = "ebpf")]
        "bpfel" | "ebpf" | "bpf" => Some(("bpfel", ebpf::CODEC.select().with_address_space(64, 8))),
        #[cfg(feature = "ebpf")]
        "bpfeb" | "ebpfbe" | "bpfbe" => Some((
            "bpfeb",
            ebpf::CODEC
                .select()
                .with_address_space(64, 8)
                .with_order(BpfBigEndian),
        )),

        // EBC
        #[cfg(feature = "ebc")]
        "ebc" | "efi-byte-code" | "efi-bytecode" => {
            Some(("ebc", ebc::CODEC.select().with_address_space(64, 2)))
        }

        // MOS 6502
        #[cfg(feature = "mos6502")]
        "mos6502" | "6502" => Some((
            "mos6502",
            mos6502::CODEC
                .select()
                .with_address_space(16, 1)
                .with_features(carve_isa_mos6502::profile("6502")?),
        )),
        #[cfg(feature = "mos6502")]
        "6502x" => Some((
            "6502x",
            mos6502::CODEC
                .select()
                .with_address_space(16, 1)
                .with_features(carve_isa_mos6502::profile("6502x")?),
        )),
        #[cfg(feature = "mos6502")]
        "65sc02" => Some((
            "65sc02",
            mos6502::CODEC
                .select()
                .with_address_space(16, 1)
                .with_features(carve_isa_mos6502::profile("65sc02")?),
        )),
        #[cfg(feature = "mos6502")]
        "65c02" => Some((
            "65c02",
            mos6502::CODEC
                .select()
                .with_address_space(16, 1)
                .with_features(carve_isa_mos6502::profile("65c02")?),
        )),
        #[cfg(feature = "mos6502")]
        "w65c02" => Some((
            "w65c02",
            mos6502::CODEC
                .select()
                .with_address_space(16, 1)
                .with_features(carve_isa_mos6502::profile("w65c02")?),
        )),

        // WDC 65C816
        #[cfg(feature = "w65c816")]
        "w65c816" | "65816" | "65c816" | "w65816" | "w65c816-m8x8" => Some((
            "w65c816",
            w65c816::CODEC
                .select()
                .with_address_space(24, 1)
                .with_bank_bytes(0x1_0000)
                .with_features(carve_isa_w65c816::profile("m8x8")?),
        )),
        #[cfg(feature = "w65c816")]
        "w65c816-emulation" => Some((
            "w65c816-emulation",
            w65c816::CODEC
                .select()
                .with_address_space(24, 1)
                .with_bank_bytes(0x1_0000)
                .with_features(carve_isa_w65c816::profile("emulation")?),
        )),
        #[cfg(feature = "w65c816")]
        "w65c816-m16x16" => Some((
            "w65c816-m16x16",
            w65c816::CODEC
                .select()
                .with_address_space(24, 1)
                .with_bank_bytes(0x1_0000)
                .with_features(carve_isa_w65c816::profile("m16x16")?),
        )),
        #[cfg(feature = "w65c816")]
        "w65c816-m16x8" => Some((
            "w65c816-m16x8",
            w65c816::CODEC
                .select()
                .with_address_space(24, 1)
                .with_bank_bytes(0x1_0000)
                .with_features(carve_isa_w65c816::profile("m16x8")?),
        )),
        #[cfg(feature = "w65c816")]
        "w65c816-m8x16" => Some((
            "w65c816-m8x16",
            w65c816::CODEC
                .select()
                .with_address_space(24, 1)
                .with_bank_bytes(0x1_0000)
                .with_features(carve_isa_w65c816::profile("m8x16")?),
        )),

        // MSP430
        #[cfg(feature = "msp430")]
        "msp430" => Some(("msp430", msp430::CODEC.select().with_address_space(16, 2))),
        #[cfg(feature = "msp430")]
        "msp430x" => Some(("msp430x", msp430x::CODEC.select().with_address_space(20, 2))),

        // MCS-51
        #[cfg(feature = "mcs51")]
        "mcs51" | "8051" | "mcs-51" => {
            Some(("mcs51", mcs51::CODEC.select().with_address_space(16, 1)))
        }
        #[cfg(feature = "mcs51")]
        "mcs80390" | "80390" | "ds390" => Some((
            "mcs80390",
            mcs80390::CODEC.select().with_address_space(24, 1),
        )),

        // PIC
        #[cfg(feature = "pic")]
        "pic12" => Some((
            "pic12",
            pic12::CODEC
                .select()
                .with_address_space(16, 2)
                .with_features(carve_isa_pic::pic12::profile("pic12")?),
        )),
        #[cfg(feature = "pic")]
        "pic16c5x" => Some((
            "pic16c5x",
            pic12::CODEC
                .select()
                .with_address_space(16, 2)
                .with_features(carve_isa_pic::pic12::profile("pic16c5x")?),
        )),
        #[cfg(feature = "pic")]
        "pic14" | "pic16" | "pic16f" => Some((
            "pic14",
            pic14::CODEC
                .select()
                .with_address_space(16, 2)
                .with_features(carve_isa_pic::pic14::profile("pic14")?),
        )),
        #[cfg(feature = "pic")]
        "pic14-enhanced" => Some((
            "pic14-enhanced",
            pic14::CODEC
                .select()
                .with_address_space(16, 2)
                .with_features(carve_isa_pic::pic14::profile("pic14-enhanced")?),
        )),
        #[cfg(feature = "pic")]
        "pic17" => Some((
            "pic17",
            pic17::CODEC
                .select()
                .with_address_space(16, 2)
                .with_features(carve_isa_pic::pic17::profile("pic17")?),
        )),
        #[cfg(feature = "pic")]
        "pic18" => Some((
            "pic18",
            pic18::CODEC
                .select()
                .with_address_space(24, 2)
                .with_features(carve_isa_pic::pic18::profile("pic18")?),
        )),
        #[cfg(feature = "pic")]
        "pic24" | "pic24e" => Some((
            "pic24",
            pic24::CODEC
                .select()
                .with_address_space(24, 4)
                .with_features(carve_isa_pic::pic24::profile("pic24e")?),
        )),
        #[cfg(feature = "pic")]
        "pic24f" => Some((
            "pic24f",
            pic24::CODEC
                .select()
                .with_address_space(24, 4)
                .with_features(carve_isa_pic::pic24::profile("pic24f")?),
        )),
        #[cfg(feature = "pic")]
        "pic24h" => Some((
            "pic24h",
            pic24::CODEC
                .select()
                .with_address_space(24, 4)
                .with_features(carve_isa_pic::pic24::profile("pic24h")?),
        )),
        #[cfg(feature = "pic")]
        "dspic" | "dspic33c" => Some((
            "dspic",
            dspic::CODEC
                .select()
                .with_address_space(24, 4)
                .with_features(carve_isa_pic::dspic::profile("dspic33c")?),
        )),
        #[cfg(feature = "pic")]
        "dspic30f" => Some((
            "dspic30f",
            dspic::CODEC
                .select()
                .with_address_space(24, 4)
                .with_features(carve_isa_pic::dspic::profile("dspic30f")?),
        )),
        #[cfg(feature = "pic")]
        "dspic33e" => Some((
            "dspic33e",
            dspic::CODEC
                .select()
                .with_address_space(24, 4)
                .with_features(carve_isa_pic::dspic::profile("dspic33e")?),
        )),
        #[cfg(feature = "pic")]
        "dspic33f" => Some((
            "dspic33f",
            dspic::CODEC
                .select()
                .with_address_space(24, 4)
                .with_features(carve_isa_pic::dspic::profile("dspic33f")?),
        )),

        // TriCore
        #[cfg(feature = "tricore")]
        "tricore" | "tricore32" | "tricore-32" => {
            Some(("tricore", tricore::CODEC.select().with_address_space(32, 2)))
        }
        #[cfg(feature = "tricore")]
        "tricore-pcp" | "tricore_pcp" | "pcp" => Some((
            "tricore-pcp",
            tricore_pcp::CODEC.select().with_address_space(32, 2),
        )),

        // V850
        #[cfg(feature = "v850")]
        "v850" | "v850e" | "v850e1" | "v850e2" | "v850e2v3" | "v850e3v5" => {
            Some(("v850", v850::CODEC.select().with_address_space(32, 2)))
        }

        // ARC
        #[cfg(feature = "arc")]
        "arc32" | "arc" | "arcv2" | "archs" => Some((
            "arc32",
            ARC32_CODEC
                .select()
                .with_address_space(32, 2)
                .with_nop("nop_s"),
        )),
        #[cfg(feature = "arc")]
        "arc32be" | "arcbe" | "arceb" | "archsbe" => Some((
            "arc32be",
            ARC32BE_CODEC
                .select()
                .with_address_space(32, 2)
                .with_nop("nop_s"),
        )),

        // Z80 family
        #[cfg(feature = "z80")]
        "z80" => Some(("z80", z80::CODEC.select().with_address_space(16, 1))),
        #[cfg(feature = "z80")]
        "z180" => Some(("z180", z180::CODEC.select().with_address_space(16, 1))),
        #[cfg(feature = "z80")]
        "ez80" => Some(("ez80", ez80::CODEC.select().with_address_space(24, 1))),
        #[cfg(feature = "z80")]
        "ez80-adl" | "ez80_adl" | "ez80adl" => Some((
            "ez80-adl",
            ez80_adl::CODEC.select().with_address_space(24, 1),
        )),
        #[cfg(feature = "z80")]
        "z80n" => Some(("z80n", z80n::CODEC.select().with_address_space(16, 1))),
        #[cfg(feature = "z80")]
        "r800" => Some(("r800", r800::CODEC.select().with_address_space(16, 1))),
        #[cfg(feature = "z80")]
        "gbz80" | "lr35902" | "sm83" | "gameboy" => {
            Some(("gbz80", gbz80::CODEC.select().with_address_space(16, 1)))
        }

        // Xtensa
        #[cfg(feature = "xtensa")]
        "xtensa" | "xtensael" | "xtensa32" => Some((
            "xtensa",
            xtensa::CODEC
                .select()
                .with_address_space(32, 1)
                .with_features(carve_isa_xtensa::xtensa::profile("generic")?),
        )),
        #[cfg(feature = "xtensa")]
        "xtensaeb" | "xtensabe" => Some((
            "xtensaeb",
            xtensaeb::CODEC
                .select()
                .with_address_space(32, 1)
                .with_features(carve_isa_xtensa::xtensaeb::profile("generic")?),
        )),

        // Hexagon
        #[cfg(feature = "hexagon")]
        "hexagon" | "hexagon32" => {
            Some(("hexagon", hexagon::CODEC.select().with_address_space(32, 4)))
        }

        // AMDGPU
        #[cfg(feature = "amdgpu")]
        "amdgpu" | "amdgcn" | "gcn" | "rdna" => Some((
            "amdgpu",
            amdgpu::CODEC
                .select()
                .with_address_space(64, 4)
                .with_features(carve_isa_amdgpu::profile("gfx1100")?)
                .with_nop("s_nop 0"),
        )),
        #[cfg(feature = "amdgpu")]
        other if other.starts_with("gfx") => {
            let (name, features) = carve_isa_amdgpu::FEATURE_SETS
                .iter()
                .find(|(name, _)| *name == other)?;
            Some((
                *name,
                amdgpu::CODEC
                    .select()
                    .with_address_space(64, 4)
                    .with_features(features)
                    .with_nop("s_nop 0"),
            ))
        }

        _ => None,
    }
}

/// Canonical fixed-field target names advertised for auto-detection and `--help`.
#[allow(clippy::ptr_arg)]
pub(crate) fn target_names(out: &mut Vec<&'static str>) {
    #[cfg(feature = "riscv")]
    out.extend(["riscv32", "riscv64"]);
    #[cfg(feature = "loongarch")]
    out.extend(["loongarch32", "loongarch64"]);
    #[cfg(feature = "powerpc")]
    out.extend(["powerpc32", "powerpc32le", "powerpc64", "powerpc64le"]);
    #[cfg(feature = "sparc")]
    out.extend(["sparc32", "sparc32le", "sparc64", "sparc64le"]);
    #[cfg(feature = "mips")]
    out.extend([
        "mips32",
        "mips32el",
        "mips64",
        "mips64el",
        "mips32r6",
        "mips32r6el",
        "mips64r6",
        "mips64r6el",
        "micromips32",
        "micromips32el",
        "micromips64",
        "micromips64el",
        "mips16",
        "mips16el",
        "mips16-64",
        "mips16-64el",
    ]);
    #[cfg(feature = "systemz")]
    out.push("systemz");
    #[cfg(feature = "avr")]
    out.push("avr");
    #[cfg(feature = "ebpf")]
    out.extend(["bpfel", "bpfeb"]);
    #[cfg(feature = "ebc")]
    out.push("ebc");
    #[cfg(feature = "mos6502")]
    out.push("mos6502");
    #[cfg(feature = "w65c816")]
    out.push("w65c816");
    #[cfg(feature = "msp430")]
    out.extend(["msp430", "msp430x"]);
    #[cfg(feature = "mcs51")]
    out.extend(["mcs51", "mcs80390"]);
    #[cfg(feature = "pic")]
    out.extend(["pic12", "pic14", "pic17", "pic18", "pic24", "dspic"]);
    #[cfg(feature = "tricore")]
    out.extend(["tricore", "tricore-pcp"]);
    #[cfg(feature = "v850")]
    out.push("v850");
    #[cfg(feature = "arc")]
    out.extend(["arc32", "arc32be"]);
    #[cfg(feature = "z80")]
    out.extend(["z80", "z180", "ez80", "ez80-adl", "z80n", "r800", "gbz80"]);
    #[cfg(feature = "xtensa")]
    out.extend(["xtensa", "xtensaeb"]);
    #[cfg(feature = "hexagon")]
    out.push("hexagon");
    #[cfg(feature = "amdgpu")]
    out.push("amdgpu");
}
