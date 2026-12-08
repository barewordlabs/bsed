//! Opt-in extended processor catalog (17 additional ISA families beyond the mainstream 7).
#![allow(dead_code, unused_imports, unused_variables)]

#[cfg(any(feature = "arc", feature = "mos6502", feature = "w65c816"))]
use std::borrow::Cow;

use bsed_isa::fixed::{Codec, CodecProfile, InstructionOrder, fixed_codec};

#[cfg(feature = "loongarch")]
fixed_codec!(loongarch32, bsed_isa_loongarch::loongarch32, plain, false);
#[cfg(feature = "loongarch")]
fixed_codec!(loongarch64, bsed_isa_loongarch::loongarch64, plain, true);

#[cfg(feature = "sparc")]
fixed_codec!(sparc32, bsed_isa_sparc::sparc32, plain, false);
#[cfg(feature = "sparc")]
fixed_codec!(sparc64, bsed_isa_sparc::sparc64, plain, true);

#[cfg(feature = "systemz")]
fixed_codec!(systemz, bsed_isa_systemz, plain, true);

#[cfg(feature = "avr")]
fixed_codec!(avr, bsed_isa_avr, plain, false);

#[cfg(feature = "ebc")]
fixed_codec!(ebc, bsed_isa_ebc, plain, true);

#[cfg(feature = "mos6502")]
fixed_codec!(mos6502_raw, bsed_isa_mos6502, plain, false);

#[cfg(feature = "w65c816")]
fixed_codec!(w65c816_raw, bsed_isa_w65c816, plain, false);

#[cfg(feature = "mos6502")]
static MOS6502_CODEC: Codec = Codec {
    compile: |text, address, active, order| {
        (mos6502_raw::CODEC.compile)(&mos_hex_literals(text), address, active, order)
    },
    ..mos6502_raw::CODEC
};

#[cfg(feature = "w65c816")]
static W65C816_CODEC: Codec = Codec {
    compile: |text, address, active, order| {
        (w65c816_raw::CODEC.compile)(&mos_hex_literals(text), address, active, order)
    },
    ..w65c816_raw::CODEC
};

/// Translate classic 6502/65816 `$HH` / `$HHHH` / `$HHHHHH` hex operands into `0x...`
/// while keeping Bsed template captures (`$val`, `$addr`, `$a`, `$ff:imm`) intact.
#[cfg(any(feature = "mos6502", feature = "w65c816"))]
fn mos_hex_literals(text: &str) -> Cow<'_, str> {
    let mut output = String::new();
    let mut start = 0;
    for (dollar, _) in text.match_indices('$') {
        let token = &text[dollar + 1..];
        let end = token
            .bytes()
            .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_')
            .count();
        if end < 2 || token.as_bytes().get(end) == Some(&b':') {
            continue;
        }
        let body = &token[..end];
        if body.len() <= 6 && body.bytes().all(|b| b.is_ascii_hexdigit()) {
            output.push_str(&text[start..dollar]);
            output.push_str("0x");
            output.push_str(body);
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

#[cfg(feature = "msp430")]
fixed_codec!(msp430, bsed_isa_msp430::msp430, plain, false);
#[cfg(feature = "msp430")]
fixed_codec!(msp430x, bsed_isa_msp430::msp430x, plain, false);

#[cfg(feature = "mcs51")]
fixed_codec!(mcs51, bsed_isa_mcs51::mcs51, plain, false);
#[cfg(feature = "mcs51")]
fixed_codec!(mcs80390, bsed_isa_mcs51::mcs80390, plain, false);

#[cfg(feature = "pic")]
fixed_codec!(pic12, bsed_isa_pic::pic12, plain, false);
#[cfg(feature = "pic")]
fixed_codec!(pic14, bsed_isa_pic::pic14, plain, false);
#[cfg(feature = "pic")]
fixed_codec!(pic17, bsed_isa_pic::pic17, plain, false);
#[cfg(feature = "pic")]
fixed_codec!(pic18, bsed_isa_pic::pic18, plain, false);
#[cfg(feature = "pic")]
fixed_codec!(pic24, bsed_isa_pic::pic24, plain, false);
#[cfg(feature = "pic")]
fixed_codec!(dspic, bsed_isa_pic::dspic, plain, false);

#[cfg(feature = "tricore")]
fixed_codec!(tricore, bsed_isa_tricore::tricore, plain, false);
#[cfg(feature = "tricore")]
fixed_codec!(tricore_pcp, bsed_isa_tricore::tricore_pcp, plain, false);

#[cfg(feature = "v850")]
fixed_codec!(v850, bsed_isa_v850, plain, false);

#[cfg(feature = "arc")]
fixed_codec!(arc32_raw, bsed_isa_arc::arc32, plain, false);
#[cfg(feature = "arc")]
fixed_codec!(arc32be_raw, bsed_isa_arc::arc32be, plain, false);

#[cfg(feature = "arc")]
static ARC32_CODEC: Codec = Codec {
    compile: |text, address, active, order| {
        (arc32_raw::CODEC.compile)(&arc_branch_mnemonic(text), address, active, order)
    },
    ..arc32_raw::CODEC
};

#[cfg(feature = "arc")]
static ARC32BE_CODEC: Codec = Codec {
    compile: |text, address, active, order| {
        (arc32be_raw::CODEC.compile)(&arc_branch_mnemonic(text), address, active, order)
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

#[cfg(feature = "z80")]
fixed_codec!(z80, bsed_isa_z80::z80, prefixed, false);
#[cfg(feature = "z80")]
fixed_codec!(z180, bsed_isa_z80::z180, prefixed, false);
#[cfg(feature = "z80")]
fixed_codec!(ez80, bsed_isa_z80::ez80, plain, false);
#[cfg(feature = "z80")]
fixed_codec!(ez80_adl, bsed_isa_z80::ez80_adl, plain, false);
#[cfg(feature = "z80")]
fixed_codec!(z80n, bsed_isa_z80::z80n, plain, false);
#[cfg(feature = "z80")]
fixed_codec!(r800, bsed_isa_z80::r800, plain, false);
#[cfg(feature = "z80")]
fixed_codec!(gbz80, bsed_isa_z80::gbz80, plain, false);

#[cfg(feature = "xtensa")]
fixed_codec!(xtensa, bsed_isa_xtensa::xtensa, bundle, false);
#[cfg(feature = "xtensa")]
fixed_codec!(xtensaeb, bsed_isa_xtensa::xtensaeb, bundle, false);

#[cfg(feature = "hexagon")]
fixed_codec!(hexagon, bsed_isa_hexagon, packet, false);

#[cfg(feature = "amdgpu")]
fixed_codec!(amdgpu, bsed_isa_amdgpu, plain, true);

pub(crate) fn resolve(lower: &str) -> Option<(&'static str, CodecProfile)> {
    #[allow(unused_imports)]
    use InstructionOrder::*;

    match lower {
        #[cfg(feature = "loongarch")]
        "loongarch32" | "la32" => Some((
            "loongarch32",
            loongarch32::CODEC.select().with_address_space(32, 4),
        )),
        #[cfg(feature = "loongarch")]
        "loongarch32-base" | "la32-base" => Some((
            "loongarch32-base",
            loongarch32::CODEC
                .select()
                .with_address_space(32, 4)
                .with_features(bsed_isa_loongarch::loongarch32::profile("base")?),
        )),
        #[cfg(feature = "loongarch")]
        "loongarch64" | "la64" | "loongarch" => Some((
            "loongarch64",
            loongarch64::CODEC.select().with_address_space(64, 4),
        )),
        #[cfg(feature = "loongarch")]
        "loongarch64-base" | "la64-base" => Some((
            "loongarch64-base",
            loongarch64::CODEC
                .select()
                .with_address_space(64, 4)
                .with_features(bsed_isa_loongarch::loongarch64::profile("base")?),
        )),
        #[cfg(feature = "sparc")]
        "sparc32" | "sparc" | "sparc32-all" => Some((
            "sparc32",
            sparc32::CODEC
                .select()
                .with_address_space(32, 4)
                .with_features(bsed_isa_sparc::sparc32::profile("v9-all")?),
        )),
        #[cfg(feature = "sparc")]
        "sparcv8" | "sparc32-v8" => Some((
            "sparcv8",
            sparc32::CODEC
                .select()
                .with_address_space(32, 4)
                .with_features(bsed_isa_sparc::sparc32::profile("v8")?),
        )),
        #[cfg(feature = "sparc")]
        "sparc32-v9" => Some((
            "sparc32-v9",
            sparc32::CODEC
                .select()
                .with_address_space(32, 4)
                .with_features(bsed_isa_sparc::sparc32::profile("v9")?),
        )),
        #[cfg(feature = "sparc")]
        "sparc32le" | "sparcle" => Some((
            "sparc32le",
            sparc32::CODEC
                .select()
                .with_address_space(32, 4)
                .with_features(bsed_isa_sparc::sparc32::profile("v9-all")?)
                .with_order(SwapWords),
        )),
        #[cfg(feature = "sparc")]
        "sparc64" | "sparcv9" | "sparc-v9" | "sparc64-all" => Some((
            "sparc64",
            sparc64::CODEC
                .select()
                .with_address_space(64, 4)
                .with_features(bsed_isa_sparc::sparc64::profile("v9-all")?),
        )),
        #[cfg(feature = "sparc")]
        "sparc64-v9" => Some((
            "sparc64-v9",
            sparc64::CODEC
                .select()
                .with_address_space(64, 4)
                .with_features(bsed_isa_sparc::sparc64::profile("v9")?),
        )),
        #[cfg(feature = "sparc")]
        "sparc64le" => Some((
            "sparc64le",
            sparc64::CODEC
                .select()
                .with_address_space(64, 4)
                .with_features(bsed_isa_sparc::sparc64::profile("v9-all")?)
                .with_order(SwapWords),
        )),
        #[cfg(feature = "systemz")]
        "systemz" | "s390x" | "s390" | "zarch" | "zarchitecture" => Some((
            "systemz",
            systemz::CODEC
                .select()
                .with_address_space(64, 2)
                .with_nop("nopr %r0"),
        )),
        #[cfg(feature = "avr")]
        "avr" | "avr8" => Some((
            "avr",
            avr::CODEC
                .select()
                .with_address_space(24, 2)
                .with_features(bsed_isa_avr::profile("avrxmega6")?),
        )),
        #[cfg(feature = "ebc")]
        "ebc" | "efi-byte-code" | "efi-bytecode" => {
            Some(("ebc", ebc::CODEC.select().with_address_space(64, 2)))
        }
        #[cfg(feature = "mos6502")]
        "mos6502" | "6502" => Some((
            "mos6502",
            MOS6502_CODEC
                .select()
                .with_address_space(16, 1)
                .with_features(bsed_isa_mos6502::profile("6502")?),
        )),
        #[cfg(feature = "mos6502")]
        "6502x" => Some((
            "6502x",
            MOS6502_CODEC
                .select()
                .with_address_space(16, 1)
                .with_features(bsed_isa_mos6502::profile("6502x")?),
        )),
        #[cfg(feature = "mos6502")]
        "65sc02" => Some((
            "65sc02",
            MOS6502_CODEC
                .select()
                .with_address_space(16, 1)
                .with_features(bsed_isa_mos6502::profile("65sc02")?),
        )),
        #[cfg(feature = "mos6502")]
        "65c02" => Some((
            "65c02",
            MOS6502_CODEC
                .select()
                .with_address_space(16, 1)
                .with_features(bsed_isa_mos6502::profile("65c02")?),
        )),
        #[cfg(feature = "mos6502")]
        "w65c02" => Some((
            "w65c02",
            MOS6502_CODEC
                .select()
                .with_address_space(16, 1)
                .with_features(bsed_isa_mos6502::profile("w65c02")?),
        )),
        #[cfg(feature = "w65c816")]
        "w65c816" | "65816" | "65c816" | "w65816" | "w65c816-m8x8" => Some((
            "w65c816",
            W65C816_CODEC
                .select()
                .with_address_space(24, 1)
                .with_bank_bytes(0x1_0000)
                .with_features(bsed_isa_w65c816::profile("m8x8")?),
        )),
        #[cfg(feature = "w65c816")]
        "w65c816-emulation" => Some((
            "w65c816-emulation",
            W65C816_CODEC
                .select()
                .with_address_space(24, 1)
                .with_bank_bytes(0x1_0000)
                .with_features(bsed_isa_w65c816::profile("emulation")?),
        )),
        #[cfg(feature = "w65c816")]
        "w65c816-m16x16" => Some((
            "w65c816-m16x16",
            W65C816_CODEC
                .select()
                .with_address_space(24, 1)
                .with_bank_bytes(0x1_0000)
                .with_features(bsed_isa_w65c816::profile("m16x16")?),
        )),
        #[cfg(feature = "w65c816")]
        "w65c816-m16x8" => Some((
            "w65c816-m16x8",
            W65C816_CODEC
                .select()
                .with_address_space(24, 1)
                .with_bank_bytes(0x1_0000)
                .with_features(bsed_isa_w65c816::profile("m16x8")?),
        )),
        #[cfg(feature = "w65c816")]
        "w65c816-m8x16" => Some((
            "w65c816-m8x16",
            W65C816_CODEC
                .select()
                .with_address_space(24, 1)
                .with_bank_bytes(0x1_0000)
                .with_features(bsed_isa_w65c816::profile("m8x16")?),
        )),
        #[cfg(feature = "msp430")]
        "msp430" => Some(("msp430", msp430::CODEC.select().with_address_space(16, 2))),
        #[cfg(feature = "msp430")]
        "msp430x" => Some(("msp430x", msp430x::CODEC.select().with_address_space(20, 2))),
        #[cfg(feature = "mcs51")]
        "mcs51" | "8051" | "i8051" | "mcs-51" => {
            Some(("mcs51", mcs51::CODEC.select().with_address_space(16, 1)))
        }
        #[cfg(feature = "mcs51")]
        "mcs80390" | "80390" | "ds390" => Some((
            "mcs80390",
            mcs80390::CODEC.select().with_address_space(24, 1),
        )),
        #[cfg(feature = "pic")]
        "pic12" => Some((
            "pic12",
            pic12::CODEC
                .select()
                .with_address_space(16, 2)
                .with_features(bsed_isa_pic::pic12::profile("pic12")?),
        )),
        #[cfg(feature = "pic")]
        "pic16c5x" => Some((
            "pic16c5x",
            pic12::CODEC
                .select()
                .with_address_space(16, 2)
                .with_features(bsed_isa_pic::pic12::profile("pic16c5x")?),
        )),
        #[cfg(feature = "pic")]
        "pic14" | "pic16" | "pic16f" | "pic" => Some((
            "pic14",
            pic14::CODEC
                .select()
                .with_address_space(16, 2)
                .with_features(bsed_isa_pic::pic14::profile("pic14")?),
        )),
        #[cfg(feature = "pic")]
        "pic14-enhanced" => Some((
            "pic14-enhanced",
            pic14::CODEC
                .select()
                .with_address_space(16, 2)
                .with_features(bsed_isa_pic::pic14::profile("pic14-enhanced")?),
        )),
        #[cfg(feature = "pic")]
        "pic17" => Some((
            "pic17",
            pic17::CODEC
                .select()
                .with_address_space(16, 2)
                .with_features(bsed_isa_pic::pic17::profile("pic17")?),
        )),
        #[cfg(feature = "pic")]
        "pic18" => Some((
            "pic18",
            pic18::CODEC
                .select()
                .with_address_space(24, 2)
                .with_features(bsed_isa_pic::pic18::profile("pic18")?),
        )),
        #[cfg(feature = "pic")]
        "pic24" | "pic24e" => Some((
            "pic24",
            pic24::CODEC
                .select()
                .with_address_space(24, 4)
                .with_features(bsed_isa_pic::pic24::profile("pic24e")?),
        )),
        #[cfg(feature = "pic")]
        "pic24f" => Some((
            "pic24f",
            pic24::CODEC
                .select()
                .with_address_space(24, 4)
                .with_features(bsed_isa_pic::pic24::profile("pic24f")?),
        )),
        #[cfg(feature = "pic")]
        "pic24h" => Some((
            "pic24h",
            pic24::CODEC
                .select()
                .with_address_space(24, 4)
                .with_features(bsed_isa_pic::pic24::profile("pic24h")?),
        )),
        #[cfg(feature = "pic")]
        "dspic" | "dspic33c" => Some((
            "dspic",
            dspic::CODEC
                .select()
                .with_address_space(24, 4)
                .with_features(bsed_isa_pic::dspic::profile("dspic33c")?),
        )),
        #[cfg(feature = "pic")]
        "dspic30f" => Some((
            "dspic30f",
            dspic::CODEC
                .select()
                .with_address_space(24, 4)
                .with_features(bsed_isa_pic::dspic::profile("dspic30f")?),
        )),
        #[cfg(feature = "pic")]
        "dspic33e" => Some((
            "dspic33e",
            dspic::CODEC
                .select()
                .with_address_space(24, 4)
                .with_features(bsed_isa_pic::dspic::profile("dspic33e")?),
        )),
        #[cfg(feature = "pic")]
        "dspic33f" => Some((
            "dspic33f",
            dspic::CODEC
                .select()
                .with_address_space(24, 4)
                .with_features(bsed_isa_pic::dspic::profile("dspic33f")?),
        )),
        #[cfg(feature = "tricore")]
        "tricore" | "tricore32" | "tricore-32" => {
            Some(("tricore", tricore::CODEC.select().with_address_space(32, 2)))
        }
        #[cfg(feature = "tricore")]
        "tricore-pcp" | "tricore_pcp" | "pcp" => Some((
            "tricore-pcp",
            tricore_pcp::CODEC.select().with_address_space(32, 2),
        )),
        #[cfg(feature = "v850")]
        "v850" | "v850e" | "v850e1" | "v850e2" | "v850e2v3" | "v850e3v5" | "rh850" => {
            Some(("v850", v850::CODEC.select().with_address_space(32, 2)))
        }
        #[cfg(feature = "arc")]
        "arc32" | "arc" | "arcv2" | "archs" | "arcompact" => Some((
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
        #[cfg(feature = "xtensa")]
        "xtensa" | "xtensael" | "xtensa32" | "xtensa-all" => Some((
            "xtensa",
            xtensa::CODEC
                .select()
                .with_address_space(32, 1)
                .with_features(bsed_isa_xtensa::xtensa::profile("all")?),
        )),
        #[cfg(feature = "xtensa")]
        "xtensa-generic" => Some((
            "xtensa-generic",
            xtensa::CODEC
                .select()
                .with_address_space(32, 1)
                .with_features(bsed_isa_xtensa::xtensa::profile("generic")?),
        )),
        #[cfg(feature = "xtensa")]
        "esp32" => Some((
            "esp32",
            xtensa::CODEC
                .select()
                .with_address_space(32, 1)
                .with_features(bsed_isa_xtensa::xtensa::profile("esp32")?),
        )),
        #[cfg(feature = "xtensa")]
        "esp32s2" | "esp32-s2" => Some((
            "esp32s2",
            xtensa::CODEC
                .select()
                .with_address_space(32, 1)
                .with_features(bsed_isa_xtensa::xtensa::profile("esp32s2")?),
        )),
        #[cfg(feature = "xtensa")]
        "esp32s3" | "esp32-s3" => Some((
            "esp32s3",
            xtensa::CODEC
                .select()
                .with_address_space(32, 1)
                .with_features(bsed_isa_xtensa::xtensa::profile("esp32s3")?),
        )),
        #[cfg(feature = "xtensa")]
        "esp8266" => Some((
            "esp8266",
            xtensa::CODEC
                .select()
                .with_address_space(32, 1)
                .with_features(bsed_isa_xtensa::xtensa::profile("esp8266")?),
        )),
        #[cfg(feature = "xtensa")]
        "dc233l" | "de233_fpu" | "dsp3400" => {
            let (name, features) = bsed_isa_xtensa::xtensa::FEATURE_SETS
                .iter()
                .find(|(name, _)| *name == lower)?;
            Some((
                *name,
                xtensa::CODEC
                    .select()
                    .with_address_space(32, 1)
                    .with_features(features),
            ))
        }
        #[cfg(feature = "xtensa")]
        "xtensaeb" | "xtensabe" | "xtensaeb-all" => Some((
            "xtensaeb",
            xtensaeb::CODEC
                .select()
                .with_address_space(32, 1)
                .with_features(bsed_isa_xtensa::xtensaeb::profile("all")?),
        )),
        #[cfg(feature = "xtensa")]
        "xtensaeb-generic" => Some((
            "xtensaeb-generic",
            xtensaeb::CODEC
                .select()
                .with_address_space(32, 1)
                .with_features(bsed_isa_xtensa::xtensaeb::profile("generic")?),
        )),
        #[cfg(feature = "hexagon")]
        "hexagon" | "hexagon32" | "q6" => {
            Some(("hexagon", hexagon::CODEC.select().with_address_space(32, 4)))
        }
        #[cfg(feature = "amdgpu")]
        "amdgpu" | "amdgcn" | "gcn" | "rdna" => Some((
            "amdgpu",
            amdgpu::CODEC
                .select()
                .with_address_space(64, 4)
                .with_features(bsed_isa_amdgpu::profile("gfx1100")?)
                .with_nop("s_nop 0"),
        )),
        #[cfg(feature = "amdgpu")]
        other if other.starts_with("gfx") => {
            let (name, features) = bsed_isa_amdgpu::FEATURE_SETS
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

#[allow(clippy::ptr_arg)]
pub(crate) fn target_names(out: &mut Vec<&'static str>) {
    #[cfg(feature = "loongarch")]
    out.extend(["loongarch32", "loongarch64"]);
    #[cfg(feature = "sparc")]
    out.extend(["sparc32", "sparc32le", "sparc64", "sparc64le"]);
    #[cfg(feature = "systemz")]
    out.push("systemz");
    #[cfg(feature = "avr")]
    out.push("avr");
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
