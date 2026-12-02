//! Fixed-field processor catalog for the 7 mainstream ISA families (`riscv`, `powerpc`, `mips`, `ebpf`).
#![allow(dead_code, unused_imports, unused_variables)]

#[cfg(feature = "mips")]
use std::borrow::Cow;

#[cfg(any(
    feature = "riscv",
    feature = "powerpc",
    feature = "mips",
    feature = "ebpf",
))]
use crate::fixed::fixed_codec;
use crate::fixed::{Codec, CodecProfile, InstructionOrder};

// --- RISC-V ---
#[cfg(feature = "riscv")]
fixed_codec!(rv32, bsed_isa_riscv::rv32, plain, false);
#[cfg(feature = "riscv")]
fixed_codec!(rv64, bsed_isa_riscv::rv64, plain, true);

// --- PowerPC ---
#[cfg(feature = "powerpc")]
fixed_codec!(powerpc32, bsed_isa_powerpc::powerpc32, plain, false);
#[cfg(feature = "powerpc")]
fixed_codec!(powerpc64, bsed_isa_powerpc::powerpc64, plain, true);

// --- MIPS ---
#[cfg(feature = "mips")]
fixed_codec!(mips32, bsed_isa_mips::mips32, plain, false);
#[cfg(feature = "mips")]
fixed_codec!(mips64, bsed_isa_mips::mips64, plain, true);
#[cfg(feature = "mips")]
fixed_codec!(micromips32, bsed_isa_mips::micromips32, plain, false);
#[cfg(feature = "mips")]
fixed_codec!(micromips64, bsed_isa_mips::micromips64, plain, true);
#[cfg(feature = "mips")]
fixed_codec!(mips16_raw, bsed_isa_mips::mips16, plain, false);
#[cfg(feature = "mips")]
fixed_codec!(mips16_64_raw, bsed_isa_mips::mips16_64, plain, true);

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

// --- eBPF ---
#[cfg(feature = "ebpf")]
fixed_codec!(ebpf, bsed_isa_ebpf, plain, true);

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
                .with_features(bsed_isa_riscv::rv32::profile("rv32gc")?),
        )),
        #[cfg(feature = "riscv")]
        "riscv64" | "rv64" | "riscv-64" => Some((
            "riscv64",
            rv64::CODEC
                .select()
                .with_address_space(64, 2)
                .with_features(bsed_isa_riscv::rv64::profile("rv64gc")?),
        )),
        #[cfg(feature = "riscv")]
        "riscv32i" => Some((
            "riscv32i",
            rv32::CODEC
                .select()
                .with_address_space(32, 4)
                .with_features(bsed_isa_riscv::rv32::profile("rv32i")?),
        )),
        #[cfg(feature = "riscv")]
        "riscv32ic" => Some((
            "riscv32ic",
            rv32::CODEC
                .select()
                .with_address_space(32, 2)
                .with_features(bsed_isa_riscv::rv32::profile("rv32ic")?),
        )),
        #[cfg(feature = "riscv")]
        "riscv32imc" => Some((
            "riscv32imc",
            rv32::CODEC
                .select()
                .with_address_space(32, 2)
                .with_features(bsed_isa_riscv::rv32::profile("rv32imc")?),
        )),
        #[cfg(feature = "riscv")]
        "riscv32g" => Some((
            "riscv32g",
            rv32::CODEC
                .select()
                .with_address_space(32, 4)
                .with_features(bsed_isa_riscv::rv32::profile("rv32g")?),
        )),
        #[cfg(feature = "riscv")]
        "riscv64i" => Some((
            "riscv64i",
            rv64::CODEC
                .select()
                .with_address_space(64, 4)
                .with_features(bsed_isa_riscv::rv64::profile("rv64i")?),
        )),
        #[cfg(feature = "riscv")]
        "riscv64ic" => Some((
            "riscv64ic",
            rv64::CODEC
                .select()
                .with_address_space(64, 2)
                .with_features(bsed_isa_riscv::rv64::profile("rv64ic")?),
        )),
        #[cfg(feature = "riscv")]
        "riscv64g" => Some((
            "riscv64g",
            rv64::CODEC
                .select()
                .with_address_space(64, 4)
                .with_features(bsed_isa_riscv::rv64::profile("rv64g")?),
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

        _ => None,
    }
}

/// Canonical fixed-field target names advertised for auto-detection and `--help`.
#[allow(clippy::ptr_arg)]
pub(crate) fn target_names(out: &mut Vec<&'static str>) {
    #[cfg(feature = "riscv")]
    out.extend(["riscv32", "riscv64"]);
    #[cfg(feature = "powerpc")]
    out.extend(["powerpc32", "powerpc32le", "powerpc64", "powerpc64le"]);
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
    #[cfg(feature = "ebpf")]
    out.extend(["bpfel", "bpfeb"]);
}
