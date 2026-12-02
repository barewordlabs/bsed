//! Generated instruction codec. Catalog and runtime are self contained.
use std::fmt;

#[derive(Clone, Copy, Debug)]
pub struct BitSlice { pub instruction: usize, pub value: u32, pub width: u32 }
#[derive(Debug)]
pub struct Operand {
    pub name: &'static str, pub kind: &'static str, pub class: &'static str,
    pub identity_names:bool, pub signed: bool, pub input_signed_bits:u32, pub implicit:bool, pub optional:bool, pub scale: i128, pub bias: i128, pub bias_operand: &'static str, pub bias_scale: i128, pub xor: u64,
    pub relative: bool, pub pc_bias: i128, pub pc_pre_align_bias:i128, pub pc_align_bits:u32, pub pc_region_bits:u32, pub pc_wrap_bits:u32, pub pc_low_wrap_bits:u32, pub pc_bank_bits:u32, pub prefix: &'static str,
    pub bits: &'static [BitSlice], pub names: &'static [&'static str],
    pub lookup: &'static [i128],
    pub aliases: &'static [(&'static str, i128)],
    pub name_index: u32,
    comma_names:u32,
    encoded_width:u8,
    domain_index:OperandDomainIndex,
}
#[derive(Debug)]
pub struct Constraint { pub kind: &'static str, pub left: &'static str, pub right: &'static str, pub unless_zero: &'static str, pub limit:i128, pub left_when_mask:i128, pub right_when_mask:i128, pub equal_mask:i128, pub left_span:usize, pub right_span:usize, pub operands:&'static [&'static str], pub allowed:&'static [&'static [i128]] }
#[derive(Debug)]
pub struct Encoding {
    pub id: &'static str, pub mnemonic: &'static str, pub syntax: &'static str,
    pub mask: &'static [u8], pub value: &'static [u8],
    pub operands: &'static [Operand], pub features: &'static [&'static str],
    pub flow_control: &'static str, pub fixed_target:Option<u64>, pub target_mask:u64, pub assembly_only:bool, value_flags:u8, pub delay_slots:usize, pub constraints: &'static [Constraint],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error { Truncated, Unknown, Operand, BufferTooSmall, Syntax }
impl fmt::Display for Error { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f,"{self:?}") } }
impl std::error::Error for Error {}


// Shared by generated formatters. Numeric text needs no Formatter state,
// temporary String, runtime cache or heap storage.
#[allow(dead_code)]
mod number_text {
    use std::fmt::{self, Write};
    const PAIRS:&str="00010203040506070809101112131415161718192021222324252627282930313233343536373839404142434445464748495051525354555657585960616263646566676869707172737475767778798081828384858687888990919293949596979899";
    const DIGITS:&str="0123456789";
    const HEX:&[u8;16]=b"0123456789abcdef";
    const SMALL_HEX:&str="0x00x10x20x30x40x50x60x70x80x90xa0xb0xc0xd0xe0xf";

    #[inline]
    pub fn unsigned(out:&mut (impl Write+?Sized),mut value:u64)->fmt::Result {
        if value<10 {let i=value as usize;return out.write_str(&DIGITS[i..i+1])}
        if value<100 {let i=value as usize*2;return out.write_str(&PAIRS[i..i+2])}
        let mut buffer=[0u8;20];let mut at=buffer.len();
        while value>=100 {
            let pair=(value%100) as usize*2;value/=100;at-=2;
            buffer[at..at+2].copy_from_slice(&PAIRS.as_bytes()[pair..pair+2]);
        }
        if value<10 {at-=1;buffer[at]=b'0'+value as u8;}
        else {at-=2;let pair=value as usize*2;buffer[at..at+2].copy_from_slice(&PAIRS.as_bytes()[pair..pair+2]);}
        // Every byte in the initialized suffix is an ASCII decimal digit.
        out.write_str(std::str::from_utf8(&buffer[at..]).map_err(|_|fmt::Error)?)
    }
    #[inline]
    pub fn signed(out:&mut (impl Write+?Sized),value:i64)->fmt::Result {
        if value<0 {out.write_char('-')?;}unsigned(out,value.unsigned_abs())
    }
    #[inline]
    pub fn integer(out:&mut (impl Write+?Sized),value:i128)->fmt::Result {
        if value<0 {out.write_char('-')?;}
        let mut value=value.unsigned_abs();
        if value<=u64::MAX as u128 {return unsigned(out,value as u64)}
        let mut buffer=[0u8;39];let mut at=buffer.len();
        while value>=100 {
            let pair=(value%100) as usize*2;value/=100;at-=2;
            buffer[at..at+2].copy_from_slice(&PAIRS.as_bytes()[pair..pair+2]);
        }
        if value<10 {at-=1;buffer[at]=b'0'+value as u8;}
        else {at-=2;let pair=value as usize*2;buffer[at..at+2].copy_from_slice(&PAIRS.as_bytes()[pair..pair+2]);}
        // Every byte in the initialized suffix is an ASCII decimal digit.
        out.write_str(std::str::from_utf8(&buffer[at..]).map_err(|_|fmt::Error)?)
    }
    #[inline]
    pub fn hex(out:&mut (impl Write+?Sized),mut value:u64)->fmt::Result {
        if value<16 {let i=value as usize*3;return out.write_str(&SMALL_HEX[i..i+3])}
        let mut buffer=[0u8;18];let mut at=buffer.len();
        loop {at-=1;buffer[at]=HEX[(value&15) as usize];value>>=4;if value==0{break}}
        at-=2;buffer[at]=b'0';buffer[at+1]=b'x';
        // The suffix contains the ASCII prefix and lowercase hexadecimal digits.
        out.write_str(std::str::from_utf8(&buffer[at..]).map_err(|_|fmt::Error)?)
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        fn check(value:u64) {
            let mut text=String::new();unsigned(&mut text,value).unwrap();assert_eq!(text,format!("{value}"));
            text.clear();hex(&mut text,value).unwrap();assert_eq!(text,format!("0x{value:x}"));
            let signed_value=value as i64;text.clear();signed(&mut text,signed_value).unwrap();assert_eq!(text,format!("{signed_value}"));
        }
        #[test]
        fn decimal_and_hex_match_standard_formatting_at_boundaries_and_random_values() {
            for value in 0..=1024 {check(value)}
            for bit in 0..64 {let value=1u64<<bit;for v in [value-1,value,value.saturating_add(1)]{check(v)}}
            let mut power=1u64;while let Some(next)=power.checked_mul(10){power=next;for v in [power-1,power,power+1]{check(v)}}
            for value in [u64::MAX,i64::MIN as u64,i64::MAX as u64]{check(value)}
            let mut random=0x9e3779b97f4a7c15u64;
            for _ in 0..10000 {random=random.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);check(random)}
        }
        #[test]
        fn full_width_signed_values_match_standard_formatting() {
            let mut text=String::new();
            for value in [0,1,-1,i64::MIN as i128,i64::MAX as i128,u64::MAX as i128,u64::MAX as i128+1,-(u64::MAX as i128)-1,i128::MIN,i128::MAX] {
                text.clear();integer(&mut text,value).unwrap();assert_eq!(text,format!("{value}"));
            }
            let mut random=1u128;
            for _ in 0..10000 {random=random.wrapping_mul(0xda942042e4dd58b5).wrapping_add(1);let value=random as i128;text.clear();integer(&mut text,value).unwrap();assert_eq!(text,format!("{value}"));}
        }
        #[test]
        fn writer_failures_are_propagated() {
            struct Reject;
            impl Write for Reject {fn write_str(&mut self,_:&str)->fmt::Result{Err(fmt::Error)}}
            for value in [0,9,10,99,100,u64::MAX]{assert!(unsigned(&mut Reject,value).is_err());assert!(hex(&mut Reject,value).is_err());}
            for value in [0,-1,i64::MIN,i64::MAX]{assert!(signed(&mut Reject,value).is_err());}
            for value in [0,-1,i128::MIN,i128::MAX]{assert!(integer(&mut Reject,value).is_err());}
        }
    }
}
type OperandDomainIndex=u16;
static OPERAND_DOMAINS:&[Domain]=&[
Domain{min:0,max:31,step:1,exact:true},
Domain{min:0,max:7,step:1,exact:true},
Domain{min:-16777216,max:16777212,step:4,exact:true},
Domain{min:-1048576,max:1048572,step:4,exact:true},
Domain{min:0,max:252,step:4,exact:true},
Domain{min:-1,max:24,step:1,exact:false},
Domain{min:-8,max:7,step:1,exact:true},
Domain{min:-1032,max:1028,step:4,exact:false},
Domain{min:-32768,max:32767,step:1,exact:true},
Domain{min:0,max:3,step:1,exact:true},
Domain{min:1,max:65535,step:1,exact:false},
Domain{min:0,max:65535,step:1,exact:true},
Domain{min:-1024,max:1022,step:2,exact:true},
Domain{min:-67108864,max:67108862,step:2,exact:true},
Domain{min:-65536,max:65534,step:2,exact:true},
Domain{min:-131072,max:131068,step:4,exact:true},
Domain{min:-128,max:126,step:2,exact:true},
Domain{min:-4194304,max:4194300,step:4,exact:true},
Domain{min:0,max:15,step:1,exact:true},
Domain{min:0,max:1023,step:1,exact:true},
Domain{min:-256,max:255,step:1,exact:true},
Domain{min:-2048,max:2047,step:1,exact:true},
Domain{min:0,max:30,step:2,exact:true},
Domain{min:1,max:32,step:1,exact:true},
Domain{min:-170141183460469231731687303715884105728,max:170141183460469231731687303715884105727,step:1,exact:false},
Domain{min:0,max:134217726,step:2,exact:true},
Domain{min:0,max:268435452,step:4,exact:true},
Domain{min:0,max:124,step:4,exact:true},
Domain{min:-1,max:14,step:1,exact:true},
Domain{min:-1024,max:1023,step:1,exact:true},
Domain{min:-1,max:126,step:1,exact:true},
Domain{min:1,max:4,step:1,exact:true},
Domain{min:0,max:60,step:4,exact:true},
Domain{min:-256,max:252,step:4,exact:true},
Domain{min:1,max:25,step:1,exact:false},
Domain{min:0,max:127,step:1,exact:true},
Domain{min:-512,max:511,step:1,exact:true},
Domain{min:0,max:255,step:1,exact:true},
Domain{min:-32,max:31,step:1,exact:true},
Domain{min:1,max:8,step:1,exact:true},
Domain{min:33,max:64,step:1,exact:true},
Domain{min:32,max:63,step:1,exact:true},
Domain{min:0,max:1,step:1,exact:true},
];
static OPERAND_NAMES:&[&[(&str,u64)]]=&[
&[],
&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$fp",30),("$gp",28),("$ra",31),("$sp",29),("$zero",0),],
&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$a4",8),("$a5",9),("$a6",10),("$a7",11),("$fp",30),("$gp",28),("$ra",31),("$s8",30),("$sp",29),("$t0",12),("$t1",13),("$t2",14),("$t3",15),("$zero",0),],
&[("$16",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],
&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$f0",0),("$f1",1),("$f10",10),("$f11",11),("$f12",12),("$f13",13),("$f14",14),("$f15",15),("$f16",16),("$f17",17),("$f18",18),("$f19",19),("$f2",2),("$f20",20),("$f21",21),("$f22",22),("$f23",23),("$f24",24),("$f25",25),("$f26",26),("$f27",27),("$f28",28),("$f29",29),("$f3",3),("$f30",30),("$f31",31),("$f4",4),("$f5",5),("$f6",6),("$f7",7),("$f8",8),("$f9",9),],
&[("$0",0),("$1",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),("$fcc0",0),("$fcc1",1),("$fcc2",2),("$fcc3",3),("$fcc4",4),("$fcc5",5),("$fcc6",6),("$fcc7",7),],
&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],
&[("$0",0),("$10",10),("$12",12),("$14",14),("$16",16),("$18",18),("$2",2),("$20",20),("$22",22),("$24",24),("$26",26),("$28",28),("$30",30),("$4",4),("$6",6),("$8",8),("$f0",0),("$f10",10),("$f12",12),("$f14",14),("$f16",16),("$f18",18),("$f2",2),("$f20",20),("$f22",22),("$f24",24),("$f26",26),("$f28",28),("$f30",30),("$f4",4),("$f6",6),("$f8",8),],
&[("$0",0),("$1",1),("$2",2),("$3",3),("$ac0",0),("$ac1",1),("$ac2",2),("$ac3",3),],
&[("eq",2),("f",0),("le",14),("lt",12),("nge",13),("ngl",11),("ngle",9),("ngt",15),("ole",6),("olt",4),("seq",10),("sf",8),("ueq",3),("ule",7),("ult",5),("un",1),],
&[("$s0,$ra",0),("$s0,$s1,$ra",1),("$s0,$s1,$s2,$ra",2),("$s0,$s1,$s2,$s3,$ra",3),],
&[("$ra",16),("$s0",1),("$s0,$ra",17),("$s0,$s1",2),("$s0,$s1,$ra",18),("$s0,$s1,$s2",3),("$s0,$s1,$s2,$ra",19),("$s0,$s1,$s2,$s3",4),("$s0,$s1,$s2,$s3,$ra",20),("$s0,$s1,$s2,$s3,$s4",5),("$s0,$s1,$s2,$s3,$s4,$ra",21),("$s0,$s1,$s2,$s3,$s4,$s5",6),("$s0,$s1,$s2,$s3,$s4,$s5,$ra",22),("$s0,$s1,$s2,$s3,$s4,$s5,$s6",7),("$s0,$s1,$s2,$s3,$s4,$s5,$s6,$ra",23),("$s0,$s1,$s2,$s3,$s4,$s5,$s6,$s7",8),("$s0,$s1,$s2,$s3,$s4,$s5,$s6,$s7,$fp",9),("$s0,$s1,$s2,$s3,$s4,$s5,$s6,$s7,$fp,$ra",25),("$s0,$s1,$s2,$s3,$s4,$s5,$s6,$s7,$ra",24),],
&[("$a0,$a1",5),("$a0,$a2",6),("$a0,$a3",7),("$a0,$s5",3),("$a0,$s6",4),("$a1,$a2",0),("$a1,$a3",1),("$a2,$a3",2),],
&[("$0",0),("$16",4),("$17",1),("$18",5),("$19",6),("$2",2),("$20",7),("$3",3),("$zero",0),],
&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$hwr_cc",2),("$hwr_ccres",3),("$hwr_cpunum",0),("$hwr_synci_step",1),],
&[("$0",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),("$zero",0),],
&[("$f0",0),("$f1",1),("$f10",10),("$f11",11),("$f12",12),("$f13",13),("$f14",14),("$f15",15),("$f16",16),("$f17",17),("$f18",18),("$f19",19),("$f2",2),("$f20",20),("$f21",21),("$f22",22),("$f23",23),("$f24",24),("$f25",25),("$f26",26),("$f27",27),("$f28",28),("$f29",29),("$f3",3),("$f30",30),("$f31",31),("$f4",4),("$f5",5),("$f6",6),("$f7",7),("$f8",8),("$f9",9),],
&[("$16",1),("$16,$31",17),("$16-$17",2),("$16-$17,$31",18),("$16-$18",3),("$16-$18,$31",19),("$16-$19",4),("$16-$19,$31",20),("$16-$20",5),("$16-$20,$31",21),("$16-$21",6),("$16-$21,$31",22),("$16-$22",7),("$16-$22,$31",23),("$16-$23",8),("$16-$23,$30",9),("$16-$23,$30,$31",25),("$16-$23,$31",24),("$31",16),("$ra",16),("$s0",1),("$s0,$ra",17),("$s0,$s1",2),("$s0,$s1,$ra",18),("$s0,$s1,$s2",3),("$s0,$s1,$s2,$ra",19),("$s0,$s1,$s2,$s3",4),("$s0,$s1,$s2,$s3,$ra",20),("$s0,$s1,$s2,$s3,$s4",5),("$s0,$s1,$s2,$s3,$s4,$ra",21),("$s0,$s1,$s2,$s3,$s4,$s5",6),("$s0,$s1,$s2,$s3,$s4,$s5,$ra",22),("$s0,$s1,$s2,$s3,$s4,$s5,$s6",7),("$s0,$s1,$s2,$s3,$s4,$s5,$s6,$ra",23),("$s0,$s1,$s2,$s3,$s4,$s5,$s6,$s7",8),("$s0,$s1,$s2,$s3,$s4,$s5,$s6,$s7,$fp",9),("$s0,$s1,$s2,$s3,$s4,$s5,$s6,$s7,$fp,$ra",25),("$s0,$s1,$s2,$s3,$s4,$s5,$s6,$s7,$ra",24),],
&[("$w0",0),("$w1",1),("$w10",10),("$w11",11),("$w12",12),("$w13",13),("$w14",14),("$w15",15),("$w16",16),("$w17",17),("$w18",18),("$w19",19),("$w2",2),("$w20",20),("$w21",21),("$w22",22),("$w23",23),("$w24",24),("$w25",25),("$w26",26),("$w27",27),("$w28",28),("$w29",29),("$w3",3),("$w30",30),("$w31",31),("$w4",4),("$w5",5),("$w6",6),("$w7",7),("$w8",8),("$w9",9),],
];
static COMMA_NAMES:&[&[&str]]=&[
&[],
&["$zero, ","$1, ","$2, ","$3, ","$4, ","$5, ","$6, ","$7, ","$8, ","$9, ","$10, ","$11, ","$12, ","$13, ","$14, ","$15, ","$16, ","$17, ","$18, ","$19, ","$20, ","$21, ","$22, ","$23, ","$24, ","$25, ","$26, ","$27, ","$gp, ","$sp, ","$fp, ","$ra, ",],
&["$zero, ","$1, ","$2, ","$3, ","$4, ","$5, ","$6, ","$7, ","$a4, ","$a5, ","$a6, ","$a7, ","$t0, ","$t1, ","$t2, ","$t3, ","$16, ","$17, ","$18, ","$19, ","$20, ","$21, ","$22, ","$23, ","$24, ","$25, ","$26, ","$27, ","$gp, ","$sp, ","$fp, ","$ra, ",],
&["$16, ","$17, ","$2, ","$3, ","$4, ","$5, ","$6, ","$7, ",],
&["$f0, ","$f1, ","$f2, ","$f3, ","$f4, ","$f5, ","$f6, ","$f7, ","$f8, ","$f9, ","$f10, ","$f11, ","$f12, ","$f13, ","$f14, ","$f15, ","$f16, ","$f17, ","$f18, ","$f19, ","$f20, ","$f21, ","$f22, ","$f23, ","$f24, ","$f25, ","$f26, ","$f27, ","$f28, ","$f29, ","$f30, ","$f31, ",],
&["$fcc0, ","$fcc1, ","$fcc2, ","$fcc3, ","$fcc4, ","$fcc5, ","$fcc6, ","$fcc7, ",],
&["$0, ","$1, ","$2, ","$3, ","$4, ","$5, ","$6, ","$7, ","$8, ","$9, ","$10, ","$11, ","$12, ","$13, ","$14, ","$15, ","$16, ","$17, ","$18, ","$19, ","$20, ","$21, ","$22, ","$23, ","$24, ","$25, ","$26, ","$27, ","$28, ","$29, ","$30, ","$31, ",],
&["$f0, ","","$f2, ","","$f4, ","","$f6, ","","$f8, ","","$f10, ","","$f12, ","","$f14, ","","$f16, ","","$f18, ","","$f20, ","","$f22, ","","$f24, ","","$f26, ","","$f28, ","","$f30, ","",],
&["$ac0, ","$ac1, ","$ac2, ","$ac3, ",],
&["f, ","un, ","eq, ","ueq, ","olt, ","ult, ","ole, ","ule, ","sf, ","ngle, ","seq, ","ngl, ","lt, ","nge, ","le, ","ngt, ",],
&["$s0, $ra, ","$s0, $s1, $ra, ","$s0, $s1, $s2, $ra, ","$s0, $s1, $s2, $s3, $ra, ",],
&["","$s0, ","$s0, $s1, ","$s0, $s1, $s2, ","$s0, $s1, $s2, $s3, ","$s0, $s1, $s2, $s3, $s4, ","$s0, $s1, $s2, $s3, $s4, $s5, ","$s0, $s1, $s2, $s3, $s4, $s5, $s6, ","$s0, $s1, $s2, $s3, $s4, $s5, $s6, $s7, ","$s0, $s1, $s2, $s3, $s4, $s5, $s6, $s7, $fp, ","","","","","","","$ra, ","$s0, $ra, ","$s0, $s1, $ra, ","$s0, $s1, $s2, $ra, ","$s0, $s1, $s2, $s3, $ra, ","$s0, $s1, $s2, $s3, $s4, $ra, ","$s0, $s1, $s2, $s3, $s4, $s5, $ra, ","$s0, $s1, $s2, $s3, $s4, $s5, $s6, $ra, ","$s0, $s1, $s2, $s3, $s4, $s5, $s6, $s7, $ra, ","$s0, $s1, $s2, $s3, $s4, $s5, $s6, $s7, $fp, $ra, ","","","","","","",],
&["$a1, $a2, ","$a1, $a3, ","$a2, $a3, ","$a0, $s5, ","$a0, $s6, ","$a0, $a1, ","$a0, $a2, ","$a0, $a3, ",],
&["$zero, ","$17, ","$2, ","$3, ","$16, ","$18, ","$19, ","$20, ",],
&["$hwr_cpunum, ","$hwr_synci_step, ","$hwr_cc, ","$hwr_ccres, ","$4, ","$5, ","$6, ","$7, ","$8, ","$9, ","$10, ","$11, ","$12, ","$13, ","$14, ","$15, ","$16, ","$17, ","$18, ","$19, ","$20, ","$21, ","$22, ","$23, ","$24, ","$25, ","$26, ","$27, ","$28, ","$29, ","$30, ","$31, ",],
&["$zero, ","$17, ","$2, ","$3, ","$4, ","$5, ","$6, ","$7, ",],
&["$w0, ","$w1, ","$w2, ","$w3, ","$w4, ","$w5, ","$w6, ","$w7, ","$w8, ","$w9, ","$w10, ","$w11, ","$w12, ","$w13, ","$w14, ","$w15, ","$w16, ","$w17, ","$w18, ","$w19, ","$w20, ","$w21, ","$w22, ","$w23, ","$w24, ","$w25, ","$w26, ","$w27, ","$w28, ","$w29, ","$w30, ","$w31, ",],
];
static REGISTER_NAMES_0:&[&str]=&["$zero","$1","$2","$3","$4","$5","$6","$7","$8","$9","$10","$11","$12","$13","$14","$15","$16","$17","$18","$19","$20","$21","$22","$23","$24","$25","$26","$27","$gp","$sp","$fp","$ra",];
static REGISTER_NAMES_1:&[&str]=&["$zero","$1","$2","$3","$4","$5","$6","$7","$a4","$a5","$a6","$a7","$t0","$t1","$t2","$t3","$16","$17","$18","$19","$20","$21","$22","$23","$24","$25","$26","$27","$gp","$sp","$fp","$ra",];
static REGISTER_NAMES_2:&[&str]=&["$16","$17","$2","$3","$4","$5","$6","$7",];
static REGISTER_NAMES_3:&[&str]=&["$f0","$f1","$f2","$f3","$f4","$f5","$f6","$f7","$f8","$f9","$f10","$f11","$f12","$f13","$f14","$f15","$f16","$f17","$f18","$f19","$f20","$f21","$f22","$f23","$f24","$f25","$f26","$f27","$f28","$f29","$f30","$f31",];
static REGISTER_NAMES_4:&[&str]=&["$fcc0","$fcc1","$fcc2","$fcc3","$fcc4","$fcc5","$fcc6","$fcc7",];
static REGISTER_NAMES_5:&[&str]=&["$0","$1","$2","$3","$4","$5","$6","$7","$8","$9","$10","$11","$12","$13","$14","$15","$16","$17","$18","$19","$20","$21","$22","$23","$24","$25","$26","$27","$28","$29","$30","$31",];
static REGISTER_NAMES_6:&[&str]=&["$f0","","$f2","","$f4","","$f6","","$f8","","$f10","","$f12","","$f14","","$f16","","$f18","","$f20","","$f22","","$f24","","$f26","","$f28","","$f30","",];
static REGISTER_NAMES_7:&[&str]=&["$ac0","$ac1","$ac2","$ac3",];
static REGISTER_NAMES_8:&[&str]=&["f","un","eq","ueq","olt","ult","ole","ule","sf","ngle","seq","ngl","lt","nge","le","ngt",];
static REGISTER_NAMES_9:&[&str]=&["$s0, $ra","$s0, $s1, $ra","$s0, $s1, $s2, $ra","$s0, $s1, $s2, $s3, $ra",];
static REGISTER_NAMES_10:&[&str]=&["","$s0","$s0, $s1","$s0, $s1, $s2","$s0, $s1, $s2, $s3","$s0, $s1, $s2, $s3, $s4","$s0, $s1, $s2, $s3, $s4, $s5","$s0, $s1, $s2, $s3, $s4, $s5, $s6","$s0, $s1, $s2, $s3, $s4, $s5, $s6, $s7","$s0, $s1, $s2, $s3, $s4, $s5, $s6, $s7, $fp","","","","","","","$ra","$s0, $ra","$s0, $s1, $ra","$s0, $s1, $s2, $ra","$s0, $s1, $s2, $s3, $ra","$s0, $s1, $s2, $s3, $s4, $ra","$s0, $s1, $s2, $s3, $s4, $s5, $ra","$s0, $s1, $s2, $s3, $s4, $s5, $s6, $ra","$s0, $s1, $s2, $s3, $s4, $s5, $s6, $s7, $ra","$s0, $s1, $s2, $s3, $s4, $s5, $s6, $s7, $fp, $ra","","","","","","",];
static REGISTER_NAMES_11:&[&str]=&["$a1, $a2","$a1, $a3","$a2, $a3","$a0, $s5","$a0, $s6","$a0, $a1","$a0, $a2","$a0, $a3",];
static REGISTER_NAMES_12:&[&str]=&["$zero","$17","$2","$3","$16","$18","$19","$20",];
static REGISTER_NAMES_13:&[&str]=&["$hwr_cpunum","$hwr_synci_step","$hwr_cc","$hwr_ccres","$4","$5","$6","$7","$8","$9","$10","$11","$12","$13","$14","$15","$16","$17","$18","$19","$20","$21","$22","$23","$24","$25","$26","$27","$28","$29","$30","$31",];
static REGISTER_NAMES_14:&[&str]=&["$zero","$17","$2","$3","$4","$5","$6","$7",];
static REGISTER_NAMES_15:&[&str]=&["$w0","$w1","$w2","$w3","$w4","$w5","$w6","$w7","$w8","$w9","$w10","$w11","$w12","$w13","$w14","$w15","$w16","$w17","$w18","$w19","$w20","$w21","$w22","$w23","$w24","$w25","$w26","$w27","$w28","$w29","$w30","$w31",];
static FEATURES_0:&[&str]=&["InMicroMips","HasDSP",];
static FEATURES_1:&[&str]=&["InMicroMips","HasDSPR2",];
static FEATURES_2:&[&str]=&["InMicroMips","NotMips32r6",];
static FEATURES_3:&[&str]=&["InMicroMips","HasMips32r6",];
static FEATURES_4:&[&str]=&["InMicroMips",];
static FEATURES_5:&[&str]=&["RelocPIC","InMicroMips",];
static FEATURES_6:&[&str]=&["InMicroMips","HasMips32r6","RelocPIC",];
static FEATURES_7:&[&str]=&["InMicroMips","HasMips32r6","IsNotSoftFloat",];
static FEATURES_8:&[&str]=&["InMicroMips","NotMips32r6","IsNotSoftFloat",];
static FEATURES_9:&[&str]=&["InMicroMips","HasDSPR3",];
static FEATURES_10:&[&str]=&["InMicroMips","NotMips32r6","HasDSP",];
static FEATURES_11:&[&str]=&["InMicroMips","HasEVA",];
static FEATURES_12:&[&str]=&["InMicroMips","NotFP64bit","IsNotSoftFloat",];
static FEATURES_13:&[&str]=&["InMicroMips","IsNotSoftFloat",];
static FEATURES_14:&[&str]=&["InMicroMips","IsFP64bit","IsNotSoftFloat",];
static FEATURES_15:&[&str]=&["InMicroMips","IsFP64bit","HasMips32r6","IsNotSoftFloat",];
static FEATURES_16:&[&str]=&["InMicroMips","NotFP64bit","NotMips32r6","IsNotSoftFloat",];
static FEATURES_17:&[&str]=&["InMicroMips","IsFP64bit","NotMips32r6","IsNotSoftFloat",];
static FEATURES_18:&[&str]=&["InMicroMips","IsNotSoftFloat","UseAbs",];
static FEATURES_19:&[&str]=&["InMicroMips","HasMips32r6","HasGINV",];
static FEATURES_20:&[&str]=&["InMicroMips","HasMips32r5","HasVirt",];
static FEATURES_21:&[&str]=&["InMicroMips","NotMips32r6","RelocNotPIC",];
static FEATURES_22:&[&str]=&["InMicroMips","NotMips32r6","HasEVA",];
static FEATURES_23:&[&str]=&["InMicroMips","NotFP64bit","NotMips32r6","IsNotSoftFloat","HasMadd4",];
static FEATURES_24:&[&str]=&["InMicroMips","NotMips32r6","IsNotSoftFloat","HasMadd4",];
static FEATURES_25:&[&str]=&["InMicroMips","NotFP64bit","NotMips32r6","IsNotSoftFloat","NoNaNsFPMath","HasMadd4",];
static FEATURES_26:&[&str]=&["InMicroMips","NotMips32r6","IsNotSoftFloat","NoNaNsFPMath","HasMadd4",];
static FEATURES_27:&[&str]=&["InMicroMips","InMicroMips",];
static FEATURES_28:&[&str]=&["InMicroMips","NotMips32r6","InMicroMips",];
static FEATURES_29:&[&str]=&["InMicroMips","NotMips32r6","InMicroMips","NotMips32r6",];
static FEATURES_30:&[&str]=&["InMicroMips","HasMips32r5","HasVirt","InMicroMips","HasMips32r5","HasVirt",];
static FEATURES_31:&[&str]=&["InMicroMips","NotMips32r6","IsNotSoftFloat","InMicroMips","NotMips32r6","IsNotSoftFloat",];
static FEATURES_32:&[&str]=&["InMicroMips","NotFP64bit","NotMips32r6","IsNotSoftFloat","InMicroMips","NotFP64bit","NotMips32r6","IsNotSoftFloat",];
static FEATURES_33:&[&str]=&["InMicroMips","IsFP64bit","NotMips32r6","IsNotSoftFloat","InMicroMips","IsFP64bit","NotMips32r6","IsNotSoftFloat",];
static FEATURES_34:&[&str]=&["InMicroMips","HasMips32r6","InMicroMips","HasMips32r6",];
static FEATURES_35:&[&str]=&["InMicroMips","HasMips32r6","RelocPIC","InMicroMips","HasMips32r6",];
static FEATURES_36:&[&str]=&["InMicroMips","HasDSP","HasDSP","InMicroMips",];
static FEATURES_37:&[&str]=&["InMicroMips","HasMips64",];
static FEATURES_38:&[&str]=&["InMicroMips","HasMips64","HasVirt",];
static FEATURES_39:&[&str]=&["InMicroMips","HasMips64","HasMSA",];
static OPERANDS_0:&[Operand]=&[Operand{name:"rt",kind:"register",class:"DSPROpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:1,comma_names:1,encoded_width:5,domain_index:0},Operand{name:"rs",kind:"register",class:"DSPROpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:1,comma_names:1,encoded_width:5,domain_index:0},];
static OPERANDS_1:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_2:&[Operand]=&[Operand{name:"rs",kind:"register",class:"GPRMM16Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:1,width:2},BitSlice{instruction:15,value:0,width:1},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[("$16",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:3,comma_names:3,encoded_width:3,domain_index:1},Operand{name:"imm",kind:"immediate",class:"simm23_lsl2",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:4,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:16,width:7},BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:23,domain_index:2},];
static OPERANDS_3:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"imm",kind:"immediate",class:"simm19_lsl2",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:4,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:16,width:3},BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:19,domain_index:3},];
static OPERANDS_4:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPRMM16Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:1,width:2},BitSlice{instruction:15,value:0,width:1},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[("$16",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:3,comma_names:3,encoded_width:3,domain_index:1},Operand{name:"imm",kind:"immediate",class:"uimm6_lsl2",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:4,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:9,value:0,width:6},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:6,domain_index:4},];
static OPERANDS_5:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPRMM16Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:1,width:2},BitSlice{instruction:15,value:0,width:1},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[("$16",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:3,comma_names:3,encoded_width:3,domain_index:1},Operand{name:"rs",kind:"register",class:"GPRMM16Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[("$16",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:3,comma_names:3,encoded_width:3,domain_index:1},Operand{name:"imm",kind:"immediate",class:"simm3_lsa2",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:9,value:0,width:3},],names:&[],lookup:&[1,4,8,12,16,20,24,-1,],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},];
static OPERANDS_6:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"imm",kind:"immediate",class:"simm4",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:9,value:0,width:4},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:4,domain_index:6},];
static OPERANDS_7:&[Operand]=&[Operand{name:"imm",kind:"immediate",class:"simm9_addiusp",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:7,width:2},BitSlice{instruction:9,value:0,width:7},],names:&[],lookup:&[1024,1028,8,12,16,20,24,28,32,36,40,44,48,52,56,60,64,68,72,76,80,84,88,92,96,100,104,108,112,116,120,124,128,132,136,140,144,148,152,156,160,164,168,172,176,180,184,188,192,196,200,204,208,212,216,220,224,228,232,236,240,244,248,252,256,260,264,268,272,276,280,284,288,292,296,300,304,308,312,316,320,324,328,332,336,340,344,348,352,356,360,364,368,372,376,380,384,388,392,396,400,404,408,412,416,420,424,428,432,436,440,444,448,452,456,460,464,468,472,476,480,484,488,492,496,500,504,508,512,516,520,524,528,532,536,540,544,548,552,556,560,564,568,572,576,580,584,588,592,596,600,604,608,612,616,620,624,628,632,636,640,644,648,652,656,660,664,668,672,676,680,684,688,692,696,700,704,708,712,716,720,724,728,732,736,740,744,748,752,756,760,764,768,772,776,780,784,788,792,796,800,804,808,812,816,820,824,828,832,836,840,844,848,852,856,860,864,868,872,876,880,884,888,892,896,900,904,908,912,916,920,924,928,932,936,940,944,948,952,956,960,964,968,972,976,980,984,988,992,996,1000,1004,1008,1012,1016,1020,-1024,-1020,-1016,-1012,-1008,-1004,-1000,-996,-992,-988,-984,-980,-976,-972,-968,-964,-960,-956,-952,-948,-944,-940,-936,-932,-928,-924,-920,-916,-912,-908,-904,-900,-896,-892,-888,-884,-880,-876,-872,-868,-864,-860,-856,-852,-848,-844,-840,-836,-832,-828,-824,-820,-816,-812,-808,-804,-800,-796,-792,-788,-784,-780,-776,-772,-768,-764,-760,-756,-752,-748,-744,-740,-736,-732,-728,-724,-720,-716,-712,-708,-704,-700,-696,-692,-688,-684,-680,-676,-672,-668,-664,-660,-656,-652,-648,-644,-640,-636,-632,-628,-624,-620,-616,-612,-608,-604,-600,-596,-592,-588,-584,-580,-576,-572,-568,-564,-560,-556,-552,-548,-544,-540,-536,-532,-528,-524,-520,-516,-512,-508,-504,-500,-496,-492,-488,-484,-480,-476,-472,-468,-464,-460,-456,-452,-448,-444,-440,-436,-432,-428,-424,-420,-416,-412,-408,-404,-400,-396,-392,-388,-384,-380,-376,-372,-368,-364,-360,-356,-352,-348,-344,-340,-336,-332,-328,-324,-320,-316,-312,-308,-304,-300,-296,-292,-288,-284,-280,-276,-272,-268,-264,-260,-256,-252,-248,-244,-240,-236,-232,-228,-224,-220,-216,-212,-208,-204,-200,-196,-192,-188,-184,-180,-176,-172,-168,-164,-160,-156,-152,-148,-144,-140,-136,-132,-128,-124,-120,-116,-112,-108,-104,-100,-96,-92,-88,-84,-80,-76,-72,-68,-64,-60,-56,-52,-48,-44,-40,-36,-32,-28,-24,-20,-16,-12,-1032,-1028,],aliases:&[],name_index:0,comma_names:0,encoded_width:9,domain_index:7},];
static OPERANDS_8:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"imm16",kind:"immediate",class:"simm16",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:8},];
static OPERANDS_9:&[Operand]=&[Operand{name:"rd",kind:"register",class:"DSPROpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:1,comma_names:1,encoded_width:5,domain_index:0},Operand{name:"rs",kind:"register",class:"DSPROpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:1,comma_names:1,encoded_width:5,domain_index:0},Operand{name:"rt",kind:"register",class:"DSPROpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:1,comma_names:1,encoded_width:5,domain_index:0},];
static OPERANDS_10:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_11:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPRMM16Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:1,width:2},BitSlice{instruction:15,value:0,width:1},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[("$16",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:3,comma_names:3,encoded_width:3,domain_index:1},Operand{name:"rs",kind:"register",class:"GPRMM16Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:9,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[("$16",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:3,comma_names:3,encoded_width:3,domain_index:1},Operand{name:"rt",kind:"register",class:"GPRMM16Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[("$16",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:3,comma_names:3,encoded_width:3,domain_index:1},];
static OPERANDS_12:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPRMM16Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:9,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[("$16",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:3,comma_names:3,encoded_width:3,domain_index:1},Operand{name:"rs",kind:"register",class:"GPRMM16Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:1,width:2},BitSlice{instruction:15,value:0,width:1},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[("$16",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:3,comma_names:3,encoded_width:3,domain_index:1},Operand{name:"rt",kind:"register",class:"GPRMM16Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[("$16",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:3,comma_names:3,encoded_width:3,domain_index:1},];
static OPERANDS_13:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"bp",kind:"immediate",class:"uimm2",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:17,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:9},];
static OPERANDS_14:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"imm",kind:"immediate",class:"simm16",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:8},];
static OPERANDS_15:&[Operand]=&[Operand{name:"rs",kind:"register",class:"GPRMM16Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[("$16",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:3,comma_names:3,encoded_width:3,domain_index:1},Operand{name:"rt",kind:"register",class:"GPRMM16Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[("$16",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:3,comma_names:3,encoded_width:3,domain_index:1},];
static OPERANDS_16:&[Operand]=&[Operand{name:"rs",kind:"register",class:"GPRMM16Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[("$16",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:3,comma_names:3,encoded_width:3,domain_index:1},Operand{name:"rt",kind:"register",class:"GPRMM16Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:1,width:2},BitSlice{instruction:15,value:0,width:1},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[("$16",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:3,comma_names:3,encoded_width:3,domain_index:1},];
static OPERANDS_17:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPRMM16Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:1,width:2},BitSlice{instruction:15,value:0,width:1},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[("$16",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:3,comma_names:3,encoded_width:3,domain_index:1},Operand{name:"rs",kind:"register",class:"GPRMM16Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[("$16",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:3,comma_names:3,encoded_width:3,domain_index:1},Operand{name:"imm",kind:"immediate",class:"uimm4_andi",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:4},],names:&[],lookup:&[128,1,2,3,4,7,8,15,16,31,32,63,64,255,32768,65535,],aliases:&[],name_index:0,comma_names:0,encoded_width:4,domain_index:10},];
static OPERANDS_18:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"imm16",kind:"immediate",class:"uimm16",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:11},];
static OPERANDS_19:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"sa",kind:"immediate",class:"uimm5",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:19,value:0,width:5},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:0},];
static OPERANDS_20:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"imm",kind:"immediate",class:"uimm16",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:11},];
static OPERANDS_21:&[Operand]=&[Operand{name:"offset",kind:"displacement",class:"brtarget10_mm",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:2,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:2,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:8,width:2},BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:10,domain_index:12},];
static OPERANDS_22:&[Operand]=&[Operand{name:"offset",kind:"displacement",class:"brtarget26_mm",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:2,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:4,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:24,width:2},BitSlice{instruction:8,value:16,width:8},BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:26,domain_index:13},];
static OPERANDS_23:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"bp",kind:"immediate",class:"uimm2",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:22,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:9},];
static OPERANDS_24:&[Operand]=&[Operand{name:"rt",kind:"register",class:"FGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"offset",kind:"displacement",class:"brtarget_mm",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:2,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:4,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:14},];
static OPERANDS_25:&[Operand]=&[Operand{name:"fcc",kind:"register",class:"FCCRegsOpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:10,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[("$0",0),("$1",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:5,comma_names:5,encoded_width:3,domain_index:1},Operand{name:"offset",kind:"displacement",class:"brtarget_mm",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:2,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:4,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:14},];
static OPERANDS_26:&[Operand]=&[Operand{name:"rt",kind:"register",class:"COP2Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"offset",kind:"displacement",class:"brtarget_mm",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:2,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:4,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:14},];
static OPERANDS_27:&[Operand]=&[Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"offset",kind:"displacement",class:"brtarget_lsl2_mm",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:4,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:4,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:15},];
static OPERANDS_28:&[Operand]=&[Operand{name:"rs",kind:"register",class:"GPRMM16Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:1,width:2},BitSlice{instruction:15,value:0,width:1},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[("$16",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:3,comma_names:3,encoded_width:3,domain_index:1},Operand{name:"offset",kind:"displacement",class:"brtarget7_mm",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:2,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:2,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:7},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:7,domain_index:16},];
static OPERANDS_29:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"offset",kind:"displacement",class:"brtarget_mm",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:2,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:4,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:14},];
static OPERANDS_30:&[Operand]=&[Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"offset",kind:"displacement",class:"brtarget_mm",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:2,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:4,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:14},];
static OPERANDS_31:&[Operand]=&[Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"offset",kind:"displacement",class:"brtarget21_mm",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:4,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:4,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:16,width:5},BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:21,domain_index:17},];
static OPERANDS_32:&[Operand]=&[Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"offset",kind:"displacement",class:"brtarget_mm",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:2,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:4,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:14},];
static OPERANDS_33:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:8,value:0,width:5},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"offset",kind:"displacement",class:"brtarget_mm",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:2,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:4,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:14},];
static OPERANDS_34:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:8,value:0,width:5},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"offset",kind:"displacement",class:"brtarget_lsl2_mm",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:4,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:4,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:15},];
static OPERANDS_35:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"offset",kind:"displacement",class:"brtarget_lsl2_mm",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:4,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:4,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:15},];
static OPERANDS_36:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_37:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"offset",kind:"displacement",class:"brtargetr6",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:2,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:4,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:14},];
static OPERANDS_38:&[Operand]=&[Operand{name:"offset",kind:"displacement",class:"brtarget1SImm16",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:2,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:4,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:14},];
static OPERANDS_39:&[Operand]=&[Operand{name:"offset",kind:"displacement",class:"brtarget_mm",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:2,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:4,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:14},];
static OPERANDS_40:&[Operand]=&[Operand{name:"code_",kind:"immediate",class:"uimm4",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:4},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:4,domain_index:18},];
static OPERANDS_41:&[Operand]=&[Operand{name:"code_",kind:"immediate",class:"uimm4",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:2,width:2},BitSlice{instruction:14,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:4,domain_index:18},];
static OPERANDS_42:&[Operand]=&[Operand{name:"code_1",kind:"immediate",class:"uimm10",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:8,width:2},BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:10,domain_index:19},Operand{name:"code_2",kind:"immediate",class:"uimm10",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:2,width:8},BitSlice{instruction:30,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:10,domain_index:19},];
static OPERANDS_43:&[Operand]=&[Operand{name:"addr_offset",kind:"displacement",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:1},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:9,domain_index:20},Operand{name:"addr_base",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"hint",kind:"immediate",class:"uimm5",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:0},];
static OPERANDS_44:&[Operand]=&[Operand{name:"addr_offset",kind:"displacement",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:4},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:12,domain_index:21},Operand{name:"addr_base",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"hint",kind:"immediate",class:"uimm5",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:0},];
static OPERANDS_45:&[Operand]=&[Operand{name:"ft",kind:"register",class:"FGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"fs",kind:"register",class:"FGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},];
static OPERANDS_46:&[Operand]=&[Operand{name:"ft",kind:"register",class:"FGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"fs",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},];
static OPERANDS_47:&[Operand]=&[Operand{name:"ft",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"fs",kind:"register",class:"AFGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_6,lookup:&[],aliases:&[("$0",0),("$10",10),("$12",12),("$14",14),("$16",16),("$18",18),("$2",2),("$20",20),("$22",22),("$24",24),("$26",26),("$28",28),("$30",30),("$4",4),("$6",6),("$8",8),],name_index:7,comma_names:7,encoded_width:5,domain_index:22},];
static OPERANDS_48:&[Operand]=&[Operand{name:"fd",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"fs",kind:"register",class:"AFGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_6,lookup:&[],aliases:&[("$0",0),("$10",10),("$12",12),("$14",14),("$16",16),("$18",18),("$2",2),("$20",20),("$22",22),("$24",24),("$26",26),("$28",28),("$30",30),("$4",4),("$6",6),("$8",8),],name_index:7,comma_names:7,encoded_width:5,domain_index:22},];
static OPERANDS_49:&[Operand]=&[Operand{name:"fd",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"fs",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},];
static OPERANDS_50:&[Operand]=&[Operand{name:"ft",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"fs",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},];
static OPERANDS_51:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"fs",kind:"register",class:"CCROpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:6,comma_names:6,encoded_width:5,domain_index:0},];
static OPERANDS_52:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"impl",kind:"register",class:"COP2Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:6,comma_names:6,encoded_width:5,domain_index:0},];
static OPERANDS_53:&[Operand]=&[Operand{name:"fd",kind:"register",class:"FGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"fs",kind:"register",class:"FGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},];
static OPERANDS_54:&[Operand]=&[Operand{name:"fd",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"fs",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},];
static OPERANDS_55:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_56:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_57:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rs",kind:"register",class:"DSPROpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:1,comma_names:1,encoded_width:5,domain_index:0},Operand{name:"rt",kind:"register",class:"DSPROpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:1,comma_names:1,encoded_width:5,domain_index:0},];
static OPERANDS_58:&[Operand]=&[Operand{name:"rs",kind:"register",class:"DSPROpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:1,comma_names:1,encoded_width:5,domain_index:0},Operand{name:"rt",kind:"register",class:"DSPROpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:1,comma_names:1,encoded_width:5,domain_index:0},];
static OPERANDS_59:&[Operand]=&[Operand{name:"fd",kind:"register",class:"FGR64CCOpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"fs",kind:"register",class:"FGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"ft",kind:"register",class:"FGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},];
static OPERANDS_60:&[Operand]=&[Operand{name:"fd",kind:"register",class:"FGR32CCOpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"fs",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"ft",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},];
static OPERANDS_61:&[Operand]=&[Operand{name:"fs",kind:"register",class:"CCROpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_62:&[Operand]=&[Operand{name:"impl",kind:"register",class:"COP2Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_63:&[Operand]=&[Operand{name:"fd",kind:"register",class:"AFGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_6,lookup:&[],aliases:&[("$0",0),("$10",10),("$12",12),("$14",14),("$16",16),("$18",18),("$2",2),("$20",20),("$22",22),("$24",24),("$26",26),("$28",28),("$30",30),("$4",4),("$6",6),("$8",8),],name_index:7,comma_names:7,encoded_width:5,domain_index:22},Operand{name:"fs",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},];
static OPERANDS_64:&[Operand]=&[Operand{name:"fd",kind:"register",class:"FGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"fs",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},];
static OPERANDS_65:&[Operand]=&[Operand{name:"fd",kind:"register",class:"FGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"fs",kind:"register",class:"FGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},];
static OPERANDS_66:&[Operand]=&[Operand{name:"fd",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"fs",kind:"register",class:"FGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},];
static OPERANDS_67:&[Operand]=&[Operand{name:"fcc",kind:"register",class:"FCCRegsOpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:21,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[("$0",0),("$1",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:5,comma_names:5,encoded_width:3,domain_index:1},Operand{name:"fs",kind:"register",class:"AFGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_6,lookup:&[],aliases:&[("$0",0),("$10",10),("$12",12),("$14",14),("$16",16),("$18",18),("$2",2),("$20",20),("$22",22),("$24",24),("$26",26),("$28",28),("$30",30),("$4",4),("$6",6),("$8",8),],name_index:7,comma_names:7,encoded_width:5,domain_index:22},Operand{name:"ft",kind:"register",class:"AFGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_6,lookup:&[],aliases:&[("$0",0),("$10",10),("$12",12),("$14",14),("$16",16),("$18",18),("$2",2),("$20",20),("$22",22),("$24",24),("$26",26),("$28",28),("$30",30),("$4",4),("$6",6),("$8",8),],name_index:7,comma_names:7,encoded_width:5,domain_index:22},];
static OPERANDS_68:&[Operand]=&[Operand{name:"fcc",kind:"register",class:"FCCRegsOpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:21,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[("$0",0),("$1",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:5,comma_names:5,encoded_width:3,domain_index:1},Operand{name:"fs",kind:"register",class:"FGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"ft",kind:"register",class:"FGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},];
static OPERANDS_69:&[Operand]=&[Operand{name:"fcc",kind:"register",class:"FCCRegsOpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:21,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[("$0",0),("$1",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:5,comma_names:5,encoded_width:3,domain_index:1},Operand{name:"fs",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"ft",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},];
static OPERANDS_70:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_71:&[Operand]=&[Operand{name:"ac",kind:"register",class:"ACC64DSPOpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:22,value:0,width:2},],names:REGISTER_NAMES_7,lookup:&[],aliases:&[("$0",0),("$1",1),("$2",2),("$3",3),],name_index:8,comma_names:8,encoded_width:2,domain_index:9},Operand{name:"rs",kind:"register",class:"DSPROpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:1,comma_names:1,encoded_width:5,domain_index:0},Operand{name:"rt",kind:"register",class:"DSPROpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:1,comma_names:1,encoded_width:5,domain_index:0},];
static OPERANDS_72:&[Operand]=&[Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_73:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"ac",kind:"register",class:"ACC64DSPOpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:22,value:0,width:2},],names:REGISTER_NAMES_7,lookup:&[],aliases:&[("$0",0),("$1",1),("$2",2),("$3",3),],name_index:8,comma_names:8,encoded_width:2,domain_index:9},Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_74:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"ac",kind:"register",class:"ACC64DSPOpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:22,value:0,width:2},],names:REGISTER_NAMES_7,lookup:&[],aliases:&[("$0",0),("$1",1),("$2",2),("$3",3),],name_index:8,comma_names:8,encoded_width:2,domain_index:9},Operand{name:"imm",kind:"immediate",class:"uimm5",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:5},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:0},];
static OPERANDS_75:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"pos",kind:"immediate",class:"uimm5",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:2,width:3},BitSlice{instruction:30,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:0},Operand{name:"size",kind:"immediate",class:"uimm5_plus1",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:1,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:19,value:0,width:5},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:23},];
static OPERANDS_76:&[Operand]=&[Operand{name:"fd",kind:"register",class:"AFGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_6,lookup:&[],aliases:&[("$0",0),("$10",10),("$12",12),("$14",14),("$16",16),("$18",18),("$2",2),("$20",20),("$22",22),("$24",24),("$26",26),("$28",28),("$30",30),("$4",4),("$6",6),("$8",8),],name_index:7,comma_names:7,encoded_width:5,domain_index:22},Operand{name:"fs",kind:"register",class:"AFGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_6,lookup:&[],aliases:&[("$0",0),("$10",10),("$12",12),("$14",14),("$16",16),("$18",18),("$2",2),("$20",20),("$22",22),("$24",24),("$26",26),("$28",28),("$30",30),("$4",4),("$6",6),("$8",8),],name_index:7,comma_names:7,encoded_width:5,domain_index:22},];
static OPERANDS_77:&[Operand]=&[Operand{name:"fd",kind:"register",class:"AFGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_6,lookup:&[],aliases:&[("$0",0),("$10",10),("$12",12),("$14",14),("$16",16),("$18",18),("$2",2),("$20",20),("$22",22),("$24",24),("$26",26),("$28",28),("$30",30),("$4",4),("$6",6),("$8",8),],name_index:7,comma_names:7,encoded_width:5,domain_index:22},Operand{name:"fs",kind:"register",class:"AFGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_6,lookup:&[],aliases:&[("$0",0),("$10",10),("$12",12),("$14",14),("$16",16),("$18",18),("$2",2),("$20",20),("$22",22),("$24",24),("$26",26),("$28",28),("$30",30),("$4",4),("$6",6),("$8",8),],name_index:7,comma_names:7,encoded_width:5,domain_index:22},Operand{name:"ft",kind:"register",class:"AFGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_6,lookup:&[],aliases:&[("$0",0),("$10",10),("$12",12),("$14",14),("$16",16),("$18",18),("$2",2),("$20",20),("$22",22),("$24",24),("$26",26),("$28",28),("$30",30),("$4",4),("$6",6),("$8",8),],name_index:7,comma_names:7,encoded_width:5,domain_index:22},];
static OPERANDS_78:&[Operand]=&[Operand{name:"fd",kind:"register",class:"FGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"fs",kind:"register",class:"FGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"ft",kind:"register",class:"FGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},];
static OPERANDS_79:&[Operand]=&[Operand{name:"fd",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"fs",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"ft",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},];
static OPERANDS_80:&[Operand]=&[Operand{name:"fd",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"ft",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"fs",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},];
static OPERANDS_81:&[Operand]=&[Operand{name:"fs",kind:"register",class:"AFGR64",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_6,lookup:&[],aliases:&[("$0",0),("$10",10),("$12",12),("$14",14),("$16",16),("$18",18),("$2",2),("$20",20),("$22",22),("$24",24),("$26",26),("$28",28),("$30",30),("$4",4),("$6",6),("$8",8),],name_index:7,comma_names:7,encoded_width:5,domain_index:22},Operand{name:"ft",kind:"register",class:"AFGR64",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_6,lookup:&[],aliases:&[("$0",0),("$10",10),("$12",12),("$14",14),("$16",16),("$18",18),("$2",2),("$20",20),("$22",22),("$24",24),("$26",26),("$28",28),("$30",30),("$4",4),("$6",6),("$8",8),],name_index:7,comma_names:7,encoded_width:5,domain_index:22},Operand{name:"cond",kind:"immediate",class:"condcode",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:16,value:2,width:2},BitSlice{instruction:30,value:0,width:2},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:4,domain_index:18},];
static OPERANDS_82:&[Operand]=&[Operand{name:"fs",kind:"register",class:"FGR32",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"ft",kind:"register",class:"FGR32",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"cond",kind:"immediate",class:"condcode",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:16,value:2,width:2},BitSlice{instruction:30,value:0,width:2},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:4,domain_index:18},];
static OPERANDS_83:&[Operand]=&[Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"type",kind:"immediate",class:"uimm2",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:17,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:9},];
static OPERANDS_84:&[Operand]=&[Operand{name:"code_",kind:"immediate",class:"uimm10",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:8,width:2},BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:10,domain_index:19},];
static OPERANDS_85:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"pos",kind:"immediate",class:"uimm5",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:2,width:3},BitSlice{instruction:30,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:0},Operand{name:"size",kind:"immediate",class:"uimm5_inssize_plus1",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:1,bias_operand:"pos",bias_scale:-1,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:19,value:0,width:5},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:24},];
static OPERANDS_86:&[Operand]=&[Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_87:&[Operand]=&[Operand{name:"target",kind:"address",class:"calltarget_mm",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:2,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:4,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:27,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:24,width:2},BitSlice{instruction:8,value:16,width:8},BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:26,domain_index:25},];
static OPERANDS_88:&[Operand]=&[Operand{name:"target",kind:"address",class:"calltarget",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:4,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:4,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:28,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:24,width:2},BitSlice{instruction:8,value:16,width:8},BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:26,domain_index:26},];
static OPERANDS_89:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"offset",kind:"immediate",class:"calloffset16",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:8},];
static OPERANDS_90:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"offset",kind:"immediate",class:"jmpoffset16",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:8},];
static OPERANDS_91:&[Operand]=&[Operand{name:"imm",kind:"immediate",class:"uimm5_lsl2",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:4,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:5},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:27},];
static OPERANDS_92:&[Operand]=&[Operand{name:"imm",kind:"immediate",class:"uimm5_lsl2",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:4,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:27},];
static OPERANDS_93:&[Operand]=&[Operand{name:"target",kind:"address",class:"jmptarget_mm",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:2,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:4,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:27,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:24,width:2},BitSlice{instruction:8,value:16,width:8},BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:26,domain_index:25},];
static OPERANDS_94:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"addr_offset",kind:"displacement",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:1},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:9,domain_index:20},Operand{name:"addr_base",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_95:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPRMM16Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:1,width:2},BitSlice{instruction:15,value:0,width:1},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[("$16",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:3,comma_names:3,encoded_width:3,domain_index:1},Operand{name:"addr_offset",kind:"displacement",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:4},],names:&[],lookup:&[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,-1,],aliases:&[],name_index:0,comma_names:0,encoded_width:4,domain_index:28},Operand{name:"addr_base",kind:"register",class:"GPRMM16Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[("$16",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:3,comma_names:3,encoded_width:3,domain_index:1},];
static OPERANDS_96:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"base",kind:"register",class:"PtrRC",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"index",kind:"register",class:"PtrRC",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_97:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"addr_offset",kind:"displacement",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:8},Operand{name:"addr_base",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_98:&[Operand]=&[Operand{name:"ft",kind:"register",class:"FGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"addr_offset",kind:"displacement",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:8},Operand{name:"addr_base",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_99:&[Operand]=&[Operand{name:"rt",kind:"register",class:"AFGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_6,lookup:&[],aliases:&[("$0",0),("$10",10),("$12",12),("$14",14),("$16",16),("$18",18),("$2",2),("$20",20),("$22",22),("$24",24),("$26",26),("$28",28),("$30",30),("$4",4),("$6",6),("$8",8),],name_index:7,comma_names:7,encoded_width:5,domain_index:22},Operand{name:"addr_offset",kind:"displacement",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:8},Operand{name:"addr_base",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_100:&[Operand]=&[Operand{name:"rt",kind:"register",class:"FGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"addr_offset",kind:"displacement",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:8},Operand{name:"addr_base",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_101:&[Operand]=&[Operand{name:"rt",kind:"register",class:"COP2Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"addr_offset",kind:"displacement",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:3},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:11,domain_index:29},Operand{name:"addr_base",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_102:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPRMM16Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:1,width:2},BitSlice{instruction:15,value:0,width:1},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[("$16",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:3,comma_names:3,encoded_width:3,domain_index:1},Operand{name:"addr_offset",kind:"displacement",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:2,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:4},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:4,domain_index:22},Operand{name:"addr_base",kind:"register",class:"GPRMM16Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[("$16",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:3,comma_names:3,encoded_width:3,domain_index:1},];
static OPERANDS_103:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPRMM16Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:1,width:2},BitSlice{instruction:15,value:0,width:1},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[("$16",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:3,comma_names:3,encoded_width:3,domain_index:1},Operand{name:"imm",kind:"immediate",class:"li16_imm",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:7},],names:&[],lookup:&[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32,33,34,35,36,37,38,39,40,41,42,43,44,45,46,47,48,49,50,51,52,53,54,55,56,57,58,59,60,61,62,63,64,65,66,67,68,69,70,71,72,73,74,75,76,77,78,79,80,81,82,83,84,85,86,87,88,89,90,91,92,93,94,95,96,97,98,99,100,101,102,103,104,105,106,107,108,109,110,111,112,113,114,115,116,117,118,119,120,121,122,123,124,125,126,-1,],aliases:&[],name_index:0,comma_names:0,encoded_width:7,domain_index:30},];
static OPERANDS_104:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"addr_offset",kind:"displacement",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:4},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:12,domain_index:21},Operand{name:"addr_base",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_105:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"imm2",kind:"immediate",class:"uimm2_plus1",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:1,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:17,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:31},];
static OPERANDS_106:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"imm16",kind:"immediate",class:"uimm16",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:11},];
static OPERANDS_107:&[Operand]=&[Operand{name:"fd",kind:"register",class:"FGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"base",kind:"register",class:"PtrRC",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"index",kind:"register",class:"PtrRC",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_108:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"imm16",kind:"immediate",class:"uimm16_relaxed",signed:false,input_signed_bits:16,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:11},];
static OPERANDS_109:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPRMM16Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:1,width:2},BitSlice{instruction:15,value:0,width:1},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[("$16",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:3,comma_names:3,encoded_width:3,domain_index:1},Operand{name:"addr_offset",kind:"displacement",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:4,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:4},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:4,domain_index:32},Operand{name:"addr_base",kind:"register",class:"GPRMM16Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[("$16",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:3,comma_names:3,encoded_width:3,domain_index:1},];
static OPERANDS_110:&[Operand]=&[Operand{name:"rt",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"addr_offset",kind:"displacement",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:8},Operand{name:"addr_base",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_111:&[Operand]=&[Operand{name:"rt",kind:"register",class:"DSPROpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:1,comma_names:1,encoded_width:5,domain_index:0},Operand{name:"addr_offset",kind:"displacement",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:8},Operand{name:"addr_base",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_112:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPRMM16Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:1,width:2},BitSlice{instruction:15,value:0,width:1},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[("$16",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:3,comma_names:3,encoded_width:3,domain_index:1},Operand{name:"offset_offset",kind:"displacement",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:4,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:7},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:7,domain_index:33},];
static OPERANDS_113:&[Operand]=&[Operand{name:"rt",kind:"immediate",class:"reglist16",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:2},],names:REGISTER_NAMES_9,lookup:&[],aliases:&[],name_index:10,comma_names:10,encoded_width:2,domain_index:9},Operand{name:"addr_offset",kind:"displacement",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:4,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:4},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:4,domain_index:32},];
static OPERANDS_114:&[Operand]=&[Operand{name:"rt",kind:"immediate",class:"reglist16",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:2},],names:REGISTER_NAMES_9,lookup:&[],aliases:&[],name_index:10,comma_names:10,encoded_width:2,domain_index:9},Operand{name:"addr_offset",kind:"displacement",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:4,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:12,value:0,width:4},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:4,domain_index:32},];
static OPERANDS_115:&[Operand]=&[Operand{name:"rt",kind:"immediate",class:"reglist",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:5,domain_index:34},Operand{name:"addr_offset",kind:"displacement",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:4},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:12,domain_index:21},Operand{name:"addr_base",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_116:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"offset_offset",kind:"displacement",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:4,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:5},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:27},];
static OPERANDS_117:&[Operand]=&[Operand{name:"fd",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"base",kind:"register",class:"PtrRC",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"index",kind:"register",class:"PtrRC",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_118:&[Operand]=&[Operand{name:"ac",kind:"register",class:"ACC64DSPOpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:22,value:0,width:2},],names:REGISTER_NAMES_7,lookup:&[],aliases:&[("$0",0),("$1",1),("$2",2),("$3",3),],name_index:8,comma_names:8,encoded_width:2,domain_index:9},Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_119:&[Operand]=&[Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_120:&[Operand]=&[Operand{name:"fd",kind:"register",class:"AFGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_6,lookup:&[],aliases:&[("$0",0),("$10",10),("$12",12),("$14",14),("$16",16),("$18",18),("$2",2),("$20",20),("$22",22),("$24",24),("$26",26),("$28",28),("$30",30),("$4",4),("$6",6),("$8",8),],name_index:7,comma_names:7,encoded_width:5,domain_index:22},Operand{name:"fr",kind:"register",class:"AFGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:16,value:2,width:3},BitSlice{instruction:30,value:0,width:2},],names:REGISTER_NAMES_6,lookup:&[],aliases:&[("$0",0),("$10",10),("$12",12),("$14",14),("$16",16),("$18",18),("$2",2),("$20",20),("$22",22),("$24",24),("$26",26),("$28",28),("$30",30),("$4",4),("$6",6),("$8",8),],name_index:7,comma_names:7,encoded_width:5,domain_index:22},Operand{name:"fs",kind:"register",class:"AFGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_6,lookup:&[],aliases:&[("$0",0),("$10",10),("$12",12),("$14",14),("$16",16),("$18",18),("$2",2),("$20",20),("$22",22),("$24",24),("$26",26),("$28",28),("$30",30),("$4",4),("$6",6),("$8",8),],name_index:7,comma_names:7,encoded_width:5,domain_index:22},Operand{name:"ft",kind:"register",class:"AFGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_6,lookup:&[],aliases:&[("$0",0),("$10",10),("$12",12),("$14",14),("$16",16),("$18",18),("$2",2),("$20",20),("$22",22),("$24",24),("$26",26),("$28",28),("$30",30),("$4",4),("$6",6),("$8",8),],name_index:7,comma_names:7,encoded_width:5,domain_index:22},];
static OPERANDS_121:&[Operand]=&[Operand{name:"fd",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"fr",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:16,value:2,width:3},BitSlice{instruction:30,value:0,width:2},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"fs",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"ft",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},];
static OPERANDS_122:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rs",kind:"register",class:"COP0Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"sel",kind:"immediate",class:"uimm3",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:19,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:1},];
static OPERANDS_123:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"fs",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},];
static OPERANDS_124:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"fs",kind:"register",class:"AFGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_6,lookup:&[],aliases:&[("$0",0),("$10",10),("$12",12),("$14",14),("$16",16),("$18",18),("$2",2),("$20",20),("$22",22),("$24",24),("$26",26),("$28",28),("$30",30),("$4",4),("$6",6),("$8",8),],name_index:7,comma_names:7,encoded_width:5,domain_index:22},];
static OPERANDS_125:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"fs",kind:"register",class:"FGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},];
static OPERANDS_126:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_127:&[Operand]=&[Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"ac",kind:"register",class:"ACC64DSPOpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:22,value:0,width:2},],names:REGISTER_NAMES_7,lookup:&[],aliases:&[("$0",0),("$1",1),("$2",2),("$3",3),],name_index:8,comma_names:8,encoded_width:2,domain_index:9},];
static OPERANDS_128:&[Operand]=&[Operand{name:"rdpair",kind:"immediate",class:"micromips_regpair",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:1,width:2},BitSlice{instruction:15,value:0,width:1},],names:REGISTER_NAMES_11,lookup:&[],aliases:&[],name_index:12,comma_names:12,encoded_width:3,domain_index:1},Operand{name:"rs",kind:"register",class:"GPRMM16OpndMoveP",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:9,value:0,width:3},],names:REGISTER_NAMES_12,lookup:&[],aliases:&[("$0",0),("$16",4),("$17",1),("$18",5),("$19",6),("$2",2),("$20",7),("$3",3),],name_index:13,comma_names:13,encoded_width:3,domain_index:1},Operand{name:"rt",kind:"register",class:"GPRMM16OpndMoveP",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:3},],names:REGISTER_NAMES_12,lookup:&[],aliases:&[("$0",0),("$16",4),("$17",1),("$18",5),("$19",6),("$2",2),("$20",7),("$3",3),],name_index:13,comma_names:13,encoded_width:3,domain_index:1},];
static OPERANDS_129:&[Operand]=&[Operand{name:"rdpair",kind:"immediate",class:"micromips_regpair",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:1,width:2},BitSlice{instruction:15,value:0,width:1},],names:REGISTER_NAMES_11,lookup:&[],aliases:&[],name_index:12,comma_names:12,encoded_width:3,domain_index:1},Operand{name:"rs",kind:"register",class:"GPRMM16OpndMoveP",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:2},BitSlice{instruction:11,value:2,width:1},],names:REGISTER_NAMES_12,lookup:&[],aliases:&[("$0",0),("$16",4),("$17",1),("$18",5),("$19",6),("$2",2),("$20",7),("$3",3),],name_index:13,comma_names:13,encoded_width:3,domain_index:1},Operand{name:"rt",kind:"register",class:"GPRMM16OpndMoveP",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:3},],names:REGISTER_NAMES_12,lookup:&[],aliases:&[("$0",0),("$16",4),("$17",1),("$18",5),("$19",6),("$2",2),("$20",7),("$3",3),],name_index:13,comma_names:13,encoded_width:3,domain_index:1},];
static OPERANDS_130:&[Operand]=&[Operand{name:"fd",kind:"register",class:"AFGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_6,lookup:&[],aliases:&[("$0",0),("$10",10),("$12",12),("$14",14),("$16",16),("$18",18),("$2",2),("$20",20),("$22",22),("$24",24),("$26",26),("$28",28),("$30",30),("$4",4),("$6",6),("$8",8),],name_index:7,comma_names:7,encoded_width:5,domain_index:22},Operand{name:"fs",kind:"register",class:"AFGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_6,lookup:&[],aliases:&[("$0",0),("$10",10),("$12",12),("$14",14),("$16",16),("$18",18),("$2",2),("$20",20),("$22",22),("$24",24),("$26",26),("$28",28),("$30",30),("$4",4),("$6",6),("$8",8),],name_index:7,comma_names:7,encoded_width:5,domain_index:22},Operand{name:"fcc",kind:"register",class:"FCCRegsOpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:21,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[("$0",0),("$1",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:5,comma_names:5,encoded_width:3,domain_index:1},];
static OPERANDS_131:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"fcc",kind:"register",class:"FCCRegsOpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:21,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[("$0",0),("$1",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:5,comma_names:5,encoded_width:3,domain_index:1},];
static OPERANDS_132:&[Operand]=&[Operand{name:"fd",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"fs",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"fcc",kind:"register",class:"FCCRegsOpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:21,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[("$0",0),("$1",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:5,comma_names:5,encoded_width:3,domain_index:1},];
static OPERANDS_133:&[Operand]=&[Operand{name:"fd",kind:"register",class:"AFGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_6,lookup:&[],aliases:&[("$0",0),("$10",10),("$12",12),("$14",14),("$16",16),("$18",18),("$2",2),("$20",20),("$22",22),("$24",24),("$26",26),("$28",28),("$30",30),("$4",4),("$6",6),("$8",8),],name_index:7,comma_names:7,encoded_width:5,domain_index:22},Operand{name:"fs",kind:"register",class:"AFGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_6,lookup:&[],aliases:&[("$0",0),("$10",10),("$12",12),("$14",14),("$16",16),("$18",18),("$2",2),("$20",20),("$22",22),("$24",24),("$26",26),("$28",28),("$30",30),("$4",4),("$6",6),("$8",8),],name_index:7,comma_names:7,encoded_width:5,domain_index:22},Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_134:&[Operand]=&[Operand{name:"fd",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"fs",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_135:&[Operand]=&[Operand{name:"rs",kind:"register",class:"COP0Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"sel",kind:"immediate",class:"uimm3",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:19,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:1},];
static OPERANDS_136:&[Operand]=&[Operand{name:"fs",kind:"register",class:"FGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_137:&[Operand]=&[Operand{name:"fs",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_138:&[Operand]=&[Operand{name:"fs",kind:"register",class:"AFGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_6,lookup:&[],aliases:&[("$0",0),("$10",10),("$12",12),("$14",14),("$16",16),("$18",18),("$2",2),("$20",20),("$22",22),("$24",24),("$26",26),("$28",28),("$30",30),("$4",4),("$6",6),("$8",8),],name_index:7,comma_names:7,encoded_width:5,domain_index:22},Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_139:&[Operand]=&[Operand{name:"ac",kind:"register",class:"HI32DSPOpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:22,value:0,width:2},],names:REGISTER_NAMES_7,lookup:&[],aliases:&[("$0",0),("$1",1),("$2",2),("$3",3),],name_index:8,comma_names:8,encoded_width:2,domain_index:9},Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_140:&[Operand]=&[Operand{name:"ac",kind:"register",class:"ACC64DSPOpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:22,value:0,width:2},],names:REGISTER_NAMES_7,lookup:&[],aliases:&[("$0",0),("$1",1),("$2",2),("$3",3),],name_index:8,comma_names:8,encoded_width:2,domain_index:9},Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_141:&[Operand]=&[Operand{name:"ac",kind:"register",class:"LO32DSPOpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:22,value:0,width:2},],names:REGISTER_NAMES_7,lookup:&[],aliases:&[("$0",0),("$1",1),("$2",2),("$3",3),],name_index:8,comma_names:8,encoded_width:2,domain_index:9},Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_142:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPRMM16Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[("$16",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:3,comma_names:3,encoded_width:3,domain_index:1},Operand{name:"rs",kind:"register",class:"GPRMM16Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[("$16",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:3,comma_names:3,encoded_width:3,domain_index:1},];
static OPERANDS_143:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPRMM16Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:1,width:2},BitSlice{instruction:15,value:0,width:1},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[("$16",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:3,comma_names:3,encoded_width:3,domain_index:1},Operand{name:"rs",kind:"register",class:"GPRMM16Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[("$16",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:3,comma_names:3,encoded_width:3,domain_index:1},];
static OPERANDS_144:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rs",kind:"register",class:"DSPROpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:1,comma_names:1,encoded_width:5,domain_index:0},];
static OPERANDS_145:&[Operand]=&[Operand{name:"rd",kind:"register",class:"DSPROpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:1,comma_names:1,encoded_width:5,domain_index:0},Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_146:&[Operand]=&[Operand{name:"rt",kind:"register",class:"DSPROpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:1,comma_names:1,encoded_width:5,domain_index:0},Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"sa",kind:"immediate",class:"uimm5",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:19,value:0,width:5},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:0},];
static OPERANDS_147:&[Operand]=&[Operand{name:"base",kind:"register",class:"PtrRC",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"index",kind:"register",class:"PtrRC",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"hint",kind:"immediate",class:"uimm5",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:19,value:0,width:5},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:0},];
static OPERANDS_148:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"mask",kind:"immediate",class:"uimm7",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:2,width:5},BitSlice{instruction:22,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:7,domain_index:35},];
static OPERANDS_149:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rd",kind:"register",class:"HWRegsOpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_13,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:14,comma_names:14,encoded_width:5,domain_index:0},];
static OPERANDS_150:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rs",kind:"register",class:"HWRegsOpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_13,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:14,comma_names:14,encoded_width:5,domain_index:0},Operand{name:"sel",kind:"immediate",class:"uimm3",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:19,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:1},];
static OPERANDS_151:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rd",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_152:&[Operand]=&[Operand{name:"rt",kind:"register",class:"DSPROpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:1,comma_names:1,encoded_width:5,domain_index:0},Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_153:&[Operand]=&[Operand{name:"rd",kind:"register",class:"DSPROpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:1,comma_names:1,encoded_width:5,domain_index:0},Operand{name:"imm",kind:"immediate",class:"simm10",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:8,width:2},BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:10,domain_index:36},];
static OPERANDS_154:&[Operand]=&[Operand{name:"rt",kind:"register",class:"DSPROpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:1,comma_names:1,encoded_width:5,domain_index:0},Operand{name:"imm",kind:"immediate",class:"uimm8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:3,width:5},BitSlice{instruction:21,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:37},];
static OPERANDS_155:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_156:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"shamt",kind:"immediate",class:"uimm5",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:19,value:0,width:5},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:0},];
static OPERANDS_157:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPRMM16OpndZero",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:1,width:2},BitSlice{instruction:15,value:0,width:1},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[("$0",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:15,comma_names:15,encoded_width:3,domain_index:1},Operand{name:"addr_offset",kind:"displacement",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:4},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:4,domain_index:18},Operand{name:"addr_base",kind:"register",class:"GPRMM16Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[("$16",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:3,comma_names:3,encoded_width:3,domain_index:1},];
static OPERANDS_158:&[Operand]=&[Operand{name:"code_",kind:"immediate",class:"uimm20",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:8,width:2},BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:10,domain_index:19},];
static OPERANDS_159:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_160:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPRMM16OpndZero",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:1,width:2},BitSlice{instruction:15,value:0,width:1},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[("$0",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:15,comma_names:15,encoded_width:3,domain_index:1},Operand{name:"addr_offset",kind:"displacement",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:2,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:4},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:4,domain_index:22},Operand{name:"addr_base",kind:"register",class:"GPRMM16Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[("$16",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:3,comma_names:3,encoded_width:3,domain_index:1},];
static OPERANDS_161:&[Operand]=&[Operand{name:"ac",kind:"register",class:"ACC64DSPOpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:22,value:0,width:2},],names:REGISTER_NAMES_7,lookup:&[],aliases:&[("$0",0),("$1",1),("$2",2),("$3",3),],name_index:8,comma_names:8,encoded_width:2,domain_index:9},Operand{name:"shift",kind:"immediate",class:"simm6",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:6},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:6,domain_index:38},];
static OPERANDS_162:&[Operand]=&[Operand{name:"rd",kind:"register",class:"DSPROpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:1,comma_names:1,encoded_width:5,domain_index:0},Operand{name:"rt",kind:"register",class:"DSPROpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:1,comma_names:1,encoded_width:5,domain_index:0},Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_163:&[Operand]=&[Operand{name:"rt",kind:"register",class:"DSPROpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:1,comma_names:1,encoded_width:5,domain_index:0},Operand{name:"rs",kind:"register",class:"DSPROpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:1,comma_names:1,encoded_width:5,domain_index:0},Operand{name:"sa",kind:"immediate",class:"uimm4",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:20,value:0,width:4},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:4,domain_index:18},];
static OPERANDS_164:&[Operand]=&[Operand{name:"rt",kind:"register",class:"DSPROpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:1,comma_names:1,encoded_width:5,domain_index:0},Operand{name:"rs",kind:"register",class:"DSPROpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:1,comma_names:1,encoded_width:5,domain_index:0},Operand{name:"sa",kind:"immediate",class:"uimm3",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:21,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:1},];
static OPERANDS_165:&[Operand]=&[Operand{name:"code_",kind:"immediate",class:"uimm16",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:10,width:6},BitSlice{instruction:16,value:2,width:8},BitSlice{instruction:30,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:11},];
static OPERANDS_166:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPRMM16Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:1,width:2},BitSlice{instruction:15,value:0,width:1},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[("$16",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:3,comma_names:3,encoded_width:3,domain_index:1},Operand{name:"rt",kind:"register",class:"GPRMM16Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[("$16",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:3,comma_names:3,encoded_width:3,domain_index:1},Operand{name:"shamt",kind:"immediate",class:"uimm3_shift",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:9,value:0,width:3},],names:&[],lookup:&[8,1,2,3,4,5,6,7,],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:39},];
static OPERANDS_167:&[Operand]=&[Operand{name:"fs",kind:"register",class:"FGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"base",kind:"register",class:"PtrRC",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"index",kind:"register",class:"PtrRC",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_168:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPRMM16OpndZero",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:1,width:2},BitSlice{instruction:15,value:0,width:1},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[("$0",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:15,comma_names:15,encoded_width:3,domain_index:1},Operand{name:"addr_offset",kind:"displacement",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:4,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:4},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:4,domain_index:32},Operand{name:"addr_base",kind:"register",class:"GPRMM16Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[("$16",0),("$17",1),("$2",2),("$3",3),("$4",4),("$5",5),("$6",6),("$7",7),],name_index:3,comma_names:3,encoded_width:3,domain_index:1},];
static OPERANDS_169:&[Operand]=&[Operand{name:"fs",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"base",kind:"register",class:"PtrRC",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"index",kind:"register",class:"PtrRC",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_170:&[Operand]=&[Operand{name:"addr_offset",kind:"displacement",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:8},Operand{name:"addr_base",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_171:&[Operand]=&[Operand{name:"stype",kind:"immediate",class:"uimm5",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:5},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:0},];
static OPERANDS_172:&[Operand]=&[Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"imm16",kind:"immediate",class:"simm16",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:8},];
static OPERANDS_173:&[Operand]=&[Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"code_",kind:"immediate",class:"uimm4",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:20,value:0,width:4},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:4,domain_index:18},];
static OPERANDS_174:&[Operand]=&[Operand{name:"ft",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"fs",kind:"register",class:"FGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},];
static OPERANDS_175:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_176:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_177:&[Operand]=&[Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_178:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_179:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:8,value:0,width:5},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"shamt",kind:"immediate",class:"uimm5",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:19,value:0,width:5},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:0},];
static OPERANDS_180:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:8,value:0,width:5},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"imm",kind:"immediate",class:"uimm5",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:19,value:0,width:5},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:0},];
static OPERANDS_181:&[Operand]=&[Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"imm",kind:"immediate",class:"simm16",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:8},];
static OPERANDS_182:&[Operand]=&[Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:8,value:0,width:5},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"imm",kind:"immediate",class:"simm16",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:8},];
static OPERANDS_183:&[Operand]=&[Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"imm",kind:"immediate",class:"uimm16",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:11},];
static OPERANDS_184:&[Operand]=&[Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:8,value:0,width:5},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"imm",kind:"immediate",class:"uimm16",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:11},];
static OPERANDS_185:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rs",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_186:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_187:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:8,value:0,width:5},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_188:&[Operand]=&[Operand{name:"imm",kind:"immediate",class:"uimm10",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:8,width:2},BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:10,domain_index:19},];
static OPERANDS_189:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rs",kind:"register",class:"HWRegsOpnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_13,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:14,comma_names:14,encoded_width:5,domain_index:0},];
static OPERANDS_190:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"rs",kind:"register",class:"COP0Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:6,comma_names:6,encoded_width:5,domain_index:0},];
static OPERANDS_191:&[Operand]=&[Operand{name:"rs",kind:"register",class:"COP0Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_192:&[Operand]=&[Operand{name:"fs",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"ft",kind:"register",class:"FGR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},];
static OPERANDS_193:&[Operand]=&[Operand{name:"fs",kind:"register",class:"AFGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_6,lookup:&[],aliases:&[("$0",0),("$10",10),("$12",12),("$14",14),("$16",16),("$18",18),("$2",2),("$20",20),("$22",22),("$24",24),("$26",26),("$28",28),("$30",30),("$4",4),("$6",6),("$8",8),],name_index:7,comma_names:7,encoded_width:5,domain_index:22},Operand{name:"ft",kind:"register",class:"AFGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_6,lookup:&[],aliases:&[("$0",0),("$10",10),("$12",12),("$14",14),("$16",16),("$18",18),("$2",2),("$20",20),("$22",22),("$24",24),("$26",26),("$28",28),("$30",30),("$4",4),("$6",6),("$8",8),],name_index:7,comma_names:7,encoded_width:5,domain_index:22},];
static OPERANDS_194:&[Operand]=&[Operand{name:"fs",kind:"register",class:"FGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},Operand{name:"ft",kind:"register",class:"FGR64Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),],name_index:4,comma_names:4,encoded_width:5,domain_index:0},];
static OPERANDS_195:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},Operand{name:"imm",kind:"immediate",class:"simm19_lsl2",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:4,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:16,width:3},BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:19,domain_index:3},];
static OPERANDS_196:&[Operand]=&[Operand{name:"rt",kind:"register",class:"GPR32Opnd",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[("$0",0),("$1",1),("$10",10),("$11",11),("$12",12),("$13",13),("$14",14),("$15",15),("$16",16),("$17",17),("$18",18),("$19",19),("$2",2),("$20",20),("$21",21),("$22",22),("$23",23),("$24",24),("$25",25),("$26",26),("$27",27),("$28",28),("$29",29),("$3",3),("$30",30),("$31",31),("$4",4),("$5",5),("$6",6),("$7",7),("$8",8),("$9",9),("$s8",30),],name_index:2,comma_names:2,encoded_width:5,domain_index:0},];
static OPERANDS_197:&[Operand]=&[Operand{name:"op1",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op2",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},];
static OPERANDS_198:&[Operand]=&[Operand{name:"op1",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op2",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op3",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},];
static OPERANDS_199:&[Operand]=&[Operand{name:"op1",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op2",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op3",kind:"immediate",class:"immediate",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:2,width:8},BitSlice{instruction:30,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:10,domain_index:36},];
static OPERANDS_200:&[Operand]=&[Operand{name:"op1",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op2",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op3",kind:"immediate",class:"immediate",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:8},];
static OPERANDS_201:&[Operand]=&[Operand{name:"op1",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op2",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},];
static OPERANDS_202:&[Operand]=&[Operand{name:"op1",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op2",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op3",kind:"immediate",class:"position",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:2,width:3},BitSlice{instruction:30,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:0},Operand{name:"op4",kind:"immediate",class:"size",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:1,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:19,value:0,width:5},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:23},];
static OPERANDS_203:&[Operand]=&[Operand{name:"op1",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op2",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op3",kind:"immediate",class:"position",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:2,width:3},BitSlice{instruction:30,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:0},Operand{name:"op4",kind:"immediate",class:"size",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:33,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:19,value:0,width:5},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:40},];
static OPERANDS_204:&[Operand]=&[Operand{name:"op1",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op2",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op3",kind:"immediate",class:"position",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:32,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:2,width:3},BitSlice{instruction:30,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:41},Operand{name:"op4",kind:"immediate",class:"size",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:1,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:19,value:0,width:5},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:23},];
static OPERANDS_205:&[Operand]=&[Operand{name:"op2",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op3",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},];
static OPERANDS_206:&[Operand]=&[Operand{name:"op2",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},];
static OPERANDS_207:&[Operand]=&[Operand{name:"op1",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op2",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op3",kind:"immediate",class:"position",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:2,width:3},BitSlice{instruction:30,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:0},Operand{name:"op4",kind:"immediate",class:"size",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:1,bias_operand:"op3",bias_scale:-1,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:19,value:0,width:5},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:24},];
static OPERANDS_208:&[Operand]=&[Operand{name:"op1",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op2",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op3",kind:"immediate",class:"position",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:2,width:3},BitSlice{instruction:30,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:0},Operand{name:"op4",kind:"immediate",class:"size",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:33,bias_operand:"op3",bias_scale:-1,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:19,value:0,width:5},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:24},];
static OPERANDS_209:&[Operand]=&[Operand{name:"op1",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op2",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op3",kind:"immediate",class:"position",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:32,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:2,width:3},BitSlice{instruction:30,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:41},Operand{name:"op4",kind:"immediate",class:"size",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:33,bias_operand:"op3",bias_scale:-1,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:19,value:0,width:5},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:24},];
static OPERANDS_210:&[Operand]=&[Operand{name:"op1",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op2",kind:"immediate",class:"immediate",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:8},];
static OPERANDS_211:&[Operand]=&[Operand{name:"op1",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op2",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:11},];
static OPERANDS_212:&[Operand]=&[Operand{name:"op1",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op2",kind:"register",class:"copro",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},];
static OPERANDS_213:&[Operand]=&[Operand{name:"op1",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op2",kind:"register",class:"copro",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op3",kind:"immediate",class:"select",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:19,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:1},];
static OPERANDS_214:&[Operand]=&[Operand{name:"op1",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op2",kind:"register",class:"fpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[],name_index:16,comma_names:4,encoded_width:5,domain_index:0},];
static OPERANDS_215:&[Operand]=&[Operand{name:"op1",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op2",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},];
static OPERANDS_216:&[Operand]=&[Operand{name:"op1",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op2",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},];
static OPERANDS_217:&[Operand]=&[Operand{name:"op1",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op2",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op3",kind:"immediate",class:"shift",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:19,value:0,width:5},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:0},];
static OPERANDS_218:&[Operand]=&[Operand{name:"op1",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op2",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op3",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},];
static OPERANDS_219:&[Operand]=&[Operand{name:"op1",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op2",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op3",kind:"immediate",class:"shift",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:32,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:19,value:0,width:5},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:41},];
static OPERANDS_220:&[Operand]=&[Operand{name:"op1",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op2",kind:"immediate",class:"offset",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:8},Operand{name:"op3",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},];
static OPERANDS_221:&[Operand]=&[Operand{name:"op1",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op2",kind:"immediate",class:"offset",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:4},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:12,domain_index:21},Operand{name:"op3",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},];
static OPERANDS_222:&[Operand]=&[Operand{name:"op1",kind:"immediate",class:"reglist",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[("$16",1),("$16,$31",17),("$16-$17",2),("$16-$17,$31",18),("$16-$18",3),("$16-$18,$31",19),("$16-$19",4),("$16-$19,$31",20),("$16-$20",5),("$16-$20,$31",21),("$16-$21",6),("$16-$21,$31",22),("$16-$22",7),("$16-$22,$31",23),("$16-$23",8),("$16-$23,$30",9),("$16-$23,$30,$31",25),("$16-$23,$31",24),("$31",16),],name_index:17,comma_names:11,encoded_width:5,domain_index:34},Operand{name:"op2",kind:"immediate",class:"offset",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:4},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:12,domain_index:21},Operand{name:"op3",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},];
static OPERANDS_223:&[Operand]=&[Operand{name:"op1",kind:"register",class:"msa",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:16,value:2,width:3},BitSlice{instruction:30,value:0,width:2},],names:REGISTER_NAMES_15,lookup:&[],aliases:&[],name_index:18,comma_names:16,encoded_width:5,domain_index:0},Operand{name:"op2",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},];
static OPERANDS_224:&[Operand]=&[Operand{name:"op1",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:16,value:2,width:3},BitSlice{instruction:30,value:0,width:2},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op2",kind:"register",class:"msa",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_15,lookup:&[],aliases:&[],name_index:18,comma_names:16,encoded_width:5,domain_index:0},Operand{name:"op3",kind:"immediate",class:"lane",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:1},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:1,domain_index:42},];
static OPERANDS_225:&[Operand]=&[Operand{name:"op1",kind:"register",class:"msa",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:16,value:2,width:3},BitSlice{instruction:30,value:0,width:2},],names:REGISTER_NAMES_15,lookup:&[],aliases:&[],name_index:18,comma_names:16,encoded_width:5,domain_index:0},Operand{name:"op2",kind:"immediate",class:"lane",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:1},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:1,domain_index:42},Operand{name:"op3",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},];
static OPERANDS_226:&[Operand]=&[Operand{name:"op1",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:19,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op2",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:5},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op3",kind:"register",class:"gpr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"$",identity_names:true,bits:&[BitSlice{instruction:0,value:3,width:2},BitSlice{instruction:13,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:5,domain_index:0},Operand{name:"op4",kind:"immediate",class:"shift",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:1,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:30,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:31},];
static CONSTRAINTS_0:&[Constraint]=&[Constraint{kind:"ne",left:"rs",right:"",unless_zero:"",limit:0,left_when_mask:0,right_when_mask:0,equal_mask:0,left_span:0,right_span:0,operands:&[],allowed:&[]},Constraint{kind:"ne",left:"rt",right:"rs",unless_zero:"",limit:0,left_when_mask:0,right_when_mask:0,equal_mask:0,left_span:0,right_span:0,operands:&[],allowed:&[]},Constraint{kind:"ge",left:"rt",right:"rs",unless_zero:"",limit:0,left_when_mask:0,right_when_mask:0,equal_mask:0,left_span:0,right_span:0,operands:&[],allowed:&[]},];
static CONSTRAINTS_1:&[Constraint]=&[Constraint{kind:"ne",left:"rt",right:"",unless_zero:"",limit:0,left_when_mask:0,right_when_mask:0,equal_mask:0,left_span:0,right_span:0,operands:&[],allowed:&[]},];
static CONSTRAINTS_2:&[Constraint]=&[Constraint{kind:"ne",left:"rs",right:"",unless_zero:"",limit:0,left_when_mask:0,right_when_mask:0,equal_mask:0,left_span:0,right_span:0,operands:&[],allowed:&[]},Constraint{kind:"ne",left:"rt",right:"",unless_zero:"",limit:0,left_when_mask:0,right_when_mask:0,equal_mask:0,left_span:0,right_span:0,operands:&[],allowed:&[]},Constraint{kind:"ne",left:"rs",right:"rt",unless_zero:"",limit:0,left_when_mask:0,right_when_mask:0,equal_mask:0,left_span:0,right_span:0,operands:&[],allowed:&[]},];
static CONSTRAINTS_3:&[Constraint]=&[Constraint{kind:"ge",left:"rs",right:"rt",unless_zero:"",limit:0,left_when_mask:0,right_when_mask:0,equal_mask:0,left_span:0,right_span:0,operands:&[],allowed:&[]},];
static CONSTRAINTS_4:&[Constraint]=&[Constraint{kind:"ne",left:"size",right:"",unless_zero:"",limit:0,left_when_mask:0,right_when_mask:0,equal_mask:0,left_span:0,right_span:0,operands:&[],allowed:&[]},Constraint{kind:"ge",left:"size",right:"",unless_zero:"",limit:0,left_when_mask:0,right_when_mask:0,equal_mask:0,left_span:0,right_span:0,operands:&[],allowed:&[]},];
static CONSTRAINTS_5:&[Constraint]=&[Constraint{kind:"ge",left:"op4",right:"",unless_zero:"",limit:0,left_when_mask:0,right_when_mask:0,equal_mask:0,left_span:0,right_span:0,operands:&[],allowed:&[]},Constraint{kind:"ne",left:"op4",right:"",unless_zero:"",limit:0,left_when_mask:0,right_when_mask:0,equal_mask:0,left_span:0,right_span:0,operands:&[],allowed:&[]},Constraint{kind:"sum_le",left:"op3",right:"op4",unless_zero:"",limit:64,left_when_mask:0,right_when_mask:0,equal_mask:0,left_span:0,right_span:0,operands:&[],allowed:&[]},];
static CONSTRAINTS_6:&[Constraint]=&[Constraint{kind:"ge",left:"op4",right:"",unless_zero:"",limit:0,left_when_mask:0,right_when_mask:0,equal_mask:0,left_span:0,right_span:0,operands:&[],allowed:&[]},Constraint{kind:"ne",left:"op4",right:"",unless_zero:"",limit:0,left_when_mask:0,right_when_mask:0,equal_mask:0,left_span:0,right_span:0,operands:&[],allowed:&[]},Constraint{kind:"sum_le",left:"op3",right:"op4",unless_zero:"",limit:32,left_when_mask:0,right_when_mask:0,equal_mask:0,left_span:0,right_span:0,operands:&[],allowed:&[]},];
pub const ARCHITECTURE: &str = "micromips64";
pub static ENCODINGS: &[Encoding] = &[
Encoding{id:"ABSQ_S_PH_MM",mnemonic:"absq_s.ph",syntax:"absq_s.ph {rt}, {rs}",mask:&[252,0,255,255],value:&[0,0,17,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"ABSQ_S_QB_MMR2",mnemonic:"absq_s.qb",syntax:"absq_s.qb {rt}, {rs}",mask:&[252,0,255,255],value:&[0,0,1,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"ABSQ_S_W_MM",mnemonic:"absq_s.w",syntax:"absq_s.w {rt}, {rs}",mask:&[252,0,255,255],value:&[0,0,33,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"ADDIUPC_MM",mnemonic:"addiupc",syntax:"addiupc {rs}, {imm}",mask:&[252,0,0,0],value:&[120,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"ADDIUPC_MMR6",mnemonic:"addiupc",syntax:"addiupc {rt}, {imm}",mask:&[252,24,0,0],value:&[120,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"ADDIUR1SP_MM",mnemonic:"addiur1sp",syntax:"addiur1sp {rd}, {imm}",mask:&[252,1],value:&[108,1],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"ADDIUR2_MM",mnemonic:"addiur2",syntax:"addiur2 {rd}, {rs}, {imm}",mask:&[252,1],value:&[108,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"ADDIUS5_MM",mnemonic:"addius5",syntax:"addius5 {rd}, {imm}",mask:&[252,1],value:&[76,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"ADDIUSP_MM",mnemonic:"addiusp",syntax:"addiusp {imm}",mask:&[252,1],value:&[76,1],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"ADDIU_MMR6",mnemonic:"addiu",syntax:"addiu {rt}, {rs}, {imm16}",mask:&[252,0,0,0],value:&[48,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"ADDQH_PH_MMR2",mnemonic:"addqh.ph",syntax:"addqh.ph {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,0,77],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"ADDQH_R_PH_MMR2",mnemonic:"addqh_r.ph",syntax:"addqh_r.ph {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,4,77],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"ADDQH_R_W_MMR2",mnemonic:"addqh_r.w",syntax:"addqh_r.w {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,4,141],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"ADDQH_W_MMR2",mnemonic:"addqh.w",syntax:"addqh.w {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,0,141],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"ADDQ_PH_MM",mnemonic:"addq.ph",syntax:"addq.ph {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,0,13],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"ADDQ_S_PH_MM",mnemonic:"addq_s.ph",syntax:"addq_s.ph {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,4,13],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"ADDQ_S_W_MM",mnemonic:"addq_s.w",syntax:"addq_s.w {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,3,5],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"ADDSC_MM",mnemonic:"addsc",syntax:"addsc {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,3,133],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"ADDU16_MM",mnemonic:"addu16",syntax:"addu16 {rd}, {rs}, {rt}",mask:&[252,1],value:&[4,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_11,constraints:&[],},
Encoding{id:"ADDU16_MMR6",mnemonic:"addu16",syntax:"addu16 {rd}, {rs}, {rt}",mask:&[252,1],value:&[4,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_12,constraints:&[],},
Encoding{id:"ADDUH_QB_MMR2",mnemonic:"adduh.qb",syntax:"adduh.qb {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,1,77],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"ADDUH_R_QB_MMR2",mnemonic:"adduh_r.qb",syntax:"adduh_r.qb {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,5,77],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"ADDU_MMR6",mnemonic:"addu",syntax:"addu {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,1,80],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"ADDU_PH_MMR2",mnemonic:"addu.ph",syntax:"addu.ph {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,1,13],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"ADDU_QB_MM",mnemonic:"addu.qb",syntax:"addu.qb {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,0,205],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"ADDU_S_PH_MMR2",mnemonic:"addu_s.ph",syntax:"addu_s.ph {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,5,13],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"ADDU_S_QB_MM",mnemonic:"addu_s.qb",syntax:"addu_s.qb {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,4,205],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"ADDWC_MM",mnemonic:"addwc",syntax:"addwc {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,3,197],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"ADD_MM",mnemonic:"add",syntax:"add {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,1,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"ADD_MMR6",mnemonic:"add",syntax:"add {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,1,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"ADDi_MM",mnemonic:"addi",syntax:"addi {rt}, {rs}, {imm16}",mask:&[252,0,0,0],value:&[16,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"ADDiu_MM",mnemonic:"addiu",syntax:"addiu {rt}, {rs}, {imm16}",mask:&[252,0,0,0],value:&[48,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"ADDu_MM",mnemonic:"addu",syntax:"addu {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,1,80],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"ALIGN_MMR6",mnemonic:"align",syntax:"align {rd}, {rs}, {rt}, {bp}",mask:&[252,0,1,255],value:&[0,0,0,31],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_13,constraints:&[],},
Encoding{id:"ALUIPC_MMR6",mnemonic:"aluipc",syntax:"aluipc {rt}, {imm}",mask:&[252,31,0,0],value:&[120,31,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"AND16_MM",mnemonic:"and16",syntax:"and16 {rt}, {rs}",mask:&[255,192],value:&[68,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"AND16_MMR6",mnemonic:"and16",syntax:"and16 {rt}, {rs}",mask:&[252,15],value:&[68,1],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_16,constraints:&[],},
Encoding{id:"ANDI16_MM",mnemonic:"andi16",syntax:"andi16 {rd}, {rs}, {imm}",mask:&[252,0],value:&[44,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_17,constraints:&[],},
Encoding{id:"ANDI16_MMR6",mnemonic:"andi16",syntax:"andi16 {rd}, {rs}, {imm}",mask:&[252,0],value:&[44,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_17,constraints:&[],},
Encoding{id:"ANDI_MMR6",mnemonic:"andi",syntax:"andi {rt}, {rs}, {imm16}",mask:&[252,0,0,0],value:&[208,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_18,constraints:&[],},
Encoding{id:"AND_MM",mnemonic:"and",syntax:"and {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,2,80],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"AND_MMR6",mnemonic:"and",syntax:"and {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,2,80],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"ANDi_MM",mnemonic:"andi",syntax:"andi {rt}, {rs}, {imm16}",mask:&[252,0,0,0],value:&[208,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_18,constraints:&[],},
Encoding{id:"APPEND_MMR2",mnemonic:"append",syntax:"append {rt}, {rs}, {sa}",mask:&[252,0,7,255],value:&[0,0,2,21],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_19,constraints:&[],},
Encoding{id:"AUIPC_MMR6",mnemonic:"auipc",syntax:"auipc {rt}, {imm}",mask:&[252,31,0,0],value:&[120,30,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"AUI_MMR6",mnemonic:"aui",syntax:"aui {rt}, {rs}, {imm}",mask:&[252,0,0,0],value:&[16,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_20,constraints:&[],},
Encoding{id:"B16_MM",mnemonic:"b16",syntax:"b16 {offset}",mask:&[252,0],value:&[204,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:1,features:FEATURES_5,operands:OPERANDS_21,constraints:&[],},
Encoding{id:"BALC_MMR6",mnemonic:"balc",syntax:"balc {offset}",mask:&[252,0,0,0],value:&[180,0,0,0],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_22,constraints:&[],},
Encoding{id:"BALIGN_MMR2",mnemonic:"balign",syntax:"balign {rt}, {rs}, {bp}",mask:&[252,0,63,255],value:&[0,0,8,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_23,constraints:&[],},
Encoding{id:"BC16_MMR6",mnemonic:"bc16",syntax:"bc16 {offset}",mask:&[252,0],value:&[204,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_6,operands:OPERANDS_21,constraints:&[],},
Encoding{id:"BC1EQZC_MMR6",mnemonic:"bc1eqzc",syntax:"bc1eqzc {rt}, {offset}",mask:&[255,224,0,0],value:&[65,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_24,constraints:&[],},
Encoding{id:"BC1F_MM",mnemonic:"bc1f",syntax:"bc1f {fcc}, {offset}",mask:&[255,227,0,0],value:&[67,128,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:1,features:FEATURES_8,operands:OPERANDS_25,constraints:&[],},
Encoding{id:"BC1NEZC_MMR6",mnemonic:"bc1nezc",syntax:"bc1nezc {rt}, {offset}",mask:&[255,224,0,0],value:&[65,32,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_24,constraints:&[],},
Encoding{id:"BC1T_MM",mnemonic:"bc1t",syntax:"bc1t {fcc}, {offset}",mask:&[255,227,0,0],value:&[67,160,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:1,features:FEATURES_8,operands:OPERANDS_25,constraints:&[],},
Encoding{id:"BC2EQZC_MMR6",mnemonic:"bc2eqzc",syntax:"bc2eqzc {rt}, {offset}",mask:&[255,224,0,0],value:&[65,64,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_26,constraints:&[],},
Encoding{id:"BC2NEZC_MMR6",mnemonic:"bc2nezc",syntax:"bc2nezc {rt}, {offset}",mask:&[255,224,0,0],value:&[65,96,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_26,constraints:&[],},
Encoding{id:"BC_MMR6",mnemonic:"bc",syntax:"bc {offset}",mask:&[252,0,0,0],value:&[148,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_22,constraints:&[],},
Encoding{id:"BEQC_MMR6",mnemonic:"beqc",syntax:"beqc {rs}, {rt}, {offset}",mask:&[252,0,0,0],value:&[116,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_27,constraints:CONSTRAINTS_0,},
Encoding{id:"BEQC_MMR6_commuted",mnemonic:"beqc",syntax:"beqc {rt}, {rs}, {offset}",mask:&[252,0,0,0],value:&[116,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:true,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_27,constraints:CONSTRAINTS_0,},
Encoding{id:"BEQZ16_MM",mnemonic:"beqz16",syntax:"beqz16 {rs}, {offset}",mask:&[252,0],value:&[140,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:1,features:FEATURES_2,operands:OPERANDS_28,constraints:&[],},
Encoding{id:"BEQZALC_MMR6",mnemonic:"beqzalc",syntax:"beqzalc {rt}, {offset}",mask:&[252,31,0,0],value:&[116,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_29,constraints:CONSTRAINTS_1,},
Encoding{id:"BEQZC16_MMR6",mnemonic:"beqzc16",syntax:"beqzc16 {rs}, {offset}",mask:&[252,0],value:&[140,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_28,constraints:&[],},
Encoding{id:"BEQZC_MM",mnemonic:"beqzc",syntax:"beqzc {rs}, {offset}",mask:&[255,224,0,0],value:&[64,224,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_30,constraints:&[],},
Encoding{id:"BEQZC_MMR6",mnemonic:"beqzc",syntax:"beqzc {rs}, {offset}",mask:&[252,0,0,0],value:&[128,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_31,constraints:&[],},
Encoding{id:"BEQ_MM",mnemonic:"beq",syntax:"beq {rs}, {rt}, {offset}",mask:&[252,0,0,0],value:&[148,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:1,features:FEATURES_2,operands:OPERANDS_32,constraints:&[],},
Encoding{id:"BGEC_MMR6",mnemonic:"bgec",syntax:"bgec {rs}, {rt}, {offset}",mask:&[252,0,0,0],value:&[244,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_27,constraints:CONSTRAINTS_2,},
Encoding{id:"BGEUC_MMR6",mnemonic:"bgeuc",syntax:"bgeuc {rs}, {rt}, {offset}",mask:&[252,0,0,0],value:&[192,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_27,constraints:CONSTRAINTS_2,},
Encoding{id:"BGEZALC_MMR6",mnemonic:"bgezalc",syntax:"bgezalc {rt}, {offset}",mask:&[252,0,0,0],value:&[192,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_33,constraints:CONSTRAINTS_1,},
Encoding{id:"BGEZALS_MM",mnemonic:"bgezals",syntax:"bgezals {rs}, {offset}",mask:&[255,224,0,0],value:&[66,96,0,0],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:1,features:FEATURES_2,operands:OPERANDS_30,constraints:&[],},
Encoding{id:"BGEZAL_MM",mnemonic:"bgezal",syntax:"bgezal {rs}, {offset}",mask:&[255,224,0,0],value:&[64,96,0,0],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:1,features:FEATURES_2,operands:OPERANDS_30,constraints:&[],},
Encoding{id:"BGEZC_MMR6",mnemonic:"bgezc",syntax:"bgezc {rt}, {offset}",mask:&[252,0,0,0],value:&[244,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_34,constraints:CONSTRAINTS_1,},
Encoding{id:"BGEZ_MM",mnemonic:"bgez",syntax:"bgez {rs}, {offset}",mask:&[255,224,0,0],value:&[64,64,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:1,features:FEATURES_2,operands:OPERANDS_30,constraints:&[],},
Encoding{id:"BGTZALC_MMR6",mnemonic:"bgtzalc",syntax:"bgtzalc {rt}, {offset}",mask:&[252,31,0,0],value:&[224,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_29,constraints:CONSTRAINTS_1,},
Encoding{id:"BGTZC_MMR6",mnemonic:"bgtzc",syntax:"bgtzc {rt}, {offset}",mask:&[252,31,0,0],value:&[212,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_35,constraints:CONSTRAINTS_1,},
Encoding{id:"BGTZ_MM",mnemonic:"bgtz",syntax:"bgtz {rs}, {offset}",mask:&[255,224,0,0],value:&[64,192,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:1,features:FEATURES_2,operands:OPERANDS_30,constraints:&[],},
Encoding{id:"BITREV_MM",mnemonic:"bitrev",syntax:"bitrev {rt}, {rs}",mask:&[252,0,255,255],value:&[0,0,49,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"BITSWAP_MMR6",mnemonic:"bitswap",syntax:"bitswap {rd}, {rt}",mask:&[252,0,255,255],value:&[0,0,11,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_36,constraints:&[],},
Encoding{id:"BLEZALC_MMR6",mnemonic:"blezalc",syntax:"blezalc {rt}, {offset}",mask:&[252,31,0,0],value:&[192,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_29,constraints:CONSTRAINTS_1,},
Encoding{id:"BLEZC_MMR6",mnemonic:"blezc",syntax:"blezc {rt}, {offset}",mask:&[252,31,0,0],value:&[244,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_35,constraints:CONSTRAINTS_1,},
Encoding{id:"BLEZ_MM",mnemonic:"blez",syntax:"blez {rs}, {offset}",mask:&[255,224,0,0],value:&[64,128,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:1,features:FEATURES_2,operands:OPERANDS_30,constraints:&[],},
Encoding{id:"BLTC_MMR6",mnemonic:"bltc",syntax:"bltc {rs}, {rt}, {offset}",mask:&[252,0,0,0],value:&[212,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_27,constraints:CONSTRAINTS_2,},
Encoding{id:"BLTUC_MMR6",mnemonic:"bltuc",syntax:"bltuc {rs}, {rt}, {offset}",mask:&[252,0,0,0],value:&[224,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_27,constraints:CONSTRAINTS_2,},
Encoding{id:"BLTZALC_MMR6",mnemonic:"bltzalc",syntax:"bltzalc {rt}, {offset}",mask:&[252,0,0,0],value:&[224,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_33,constraints:CONSTRAINTS_1,},
Encoding{id:"BLTZALS_MM",mnemonic:"bltzals",syntax:"bltzals {rs}, {offset}",mask:&[255,224,0,0],value:&[66,32,0,0],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:1,features:FEATURES_2,operands:OPERANDS_30,constraints:&[],},
Encoding{id:"BLTZAL_MM",mnemonic:"bltzal",syntax:"bltzal {rs}, {offset}",mask:&[255,224,0,0],value:&[64,32,0,0],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:1,features:FEATURES_2,operands:OPERANDS_30,constraints:&[],},
Encoding{id:"BLTZC_MMR6",mnemonic:"bltzc",syntax:"bltzc {rt}, {offset}",mask:&[252,0,0,0],value:&[212,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_34,constraints:CONSTRAINTS_1,},
Encoding{id:"BLTZ_MM",mnemonic:"bltz",syntax:"bltz {rs}, {offset}",mask:&[255,224,0,0],value:&[64,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:1,features:FEATURES_2,operands:OPERANDS_30,constraints:&[],},
Encoding{id:"BNEC_MMR6",mnemonic:"bnec",syntax:"bnec {rs}, {rt}, {offset}",mask:&[252,0,0,0],value:&[124,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_27,constraints:CONSTRAINTS_0,},
Encoding{id:"BNEC_MMR6_commuted",mnemonic:"bnec",syntax:"bnec {rt}, {rs}, {offset}",mask:&[252,0,0,0],value:&[124,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:true,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_27,constraints:CONSTRAINTS_0,},
Encoding{id:"BNEZ16_MM",mnemonic:"bnez16",syntax:"bnez16 {rs}, {offset}",mask:&[252,0],value:&[172,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:1,features:FEATURES_2,operands:OPERANDS_28,constraints:&[],},
Encoding{id:"BNEZALC_MMR6",mnemonic:"bnezalc",syntax:"bnezalc {rt}, {offset}",mask:&[252,31,0,0],value:&[124,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_29,constraints:CONSTRAINTS_1,},
Encoding{id:"BNEZC16_MMR6",mnemonic:"bnezc16",syntax:"bnezc16 {rs}, {offset}",mask:&[252,0],value:&[172,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_28,constraints:&[],},
Encoding{id:"BNEZC_MM",mnemonic:"bnezc",syntax:"bnezc {rs}, {offset}",mask:&[255,224,0,0],value:&[64,160,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_30,constraints:&[],},
Encoding{id:"BNEZC_MMR6",mnemonic:"bnezc",syntax:"bnezc {rs}, {offset}",mask:&[252,0,0,0],value:&[160,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_31,constraints:&[],},
Encoding{id:"BNE_MM",mnemonic:"bne",syntax:"bne {rs}, {rt}, {offset}",mask:&[252,0,0,0],value:&[180,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:1,features:FEATURES_2,operands:OPERANDS_32,constraints:&[],},
Encoding{id:"BNVC_MMR6",mnemonic:"bnvc",syntax:"bnvc {rt}, {rs}, {offset}",mask:&[252,0,0,0],value:&[124,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_37,constraints:CONSTRAINTS_3,},
Encoding{id:"BNVC_MMR6_commuted",mnemonic:"bnvc",syntax:"bnvc {rs}, {rt}, {offset}",mask:&[252,0,0,0],value:&[124,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:true,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_37,constraints:CONSTRAINTS_3,},
Encoding{id:"BOVC_MMR6",mnemonic:"bovc",syntax:"bovc {rt}, {rs}, {offset}",mask:&[252,0,0,0],value:&[116,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_37,constraints:CONSTRAINTS_3,},
Encoding{id:"BOVC_MMR6_commuted",mnemonic:"bovc",syntax:"bovc {rs}, {rt}, {offset}",mask:&[252,0,0,0],value:&[116,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:true,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_37,constraints:CONSTRAINTS_3,},
Encoding{id:"BPOSGE32C_MMR3",mnemonic:"bposge32c",syntax:"bposge32c {offset}",mask:&[255,255,0,0],value:&[67,32,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_9,operands:OPERANDS_38,constraints:&[],},
Encoding{id:"BPOSGE32_MM",mnemonic:"bposge32",syntax:"bposge32 {offset}",mask:&[255,255,0,0],value:&[67,96,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:1,features:FEATURES_10,operands:OPERANDS_39,constraints:&[],},
Encoding{id:"BREAK16_MM",mnemonic:"break16",syntax:"break16 {code_}",mask:&[255,240],value:&[70,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_40,constraints:&[],},
Encoding{id:"BREAK16_MMR6",mnemonic:"break16",syntax:"break16 {code_}",mask:&[252,63],value:&[68,27],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_41,constraints:&[],},
Encoding{id:"BREAK_MM",mnemonic:"break",syntax:"break {code_1}, {code_2}",mask:&[252,0,0,63],value:&[0,0,0,7],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_42,constraints:&[],},
Encoding{id:"BREAK_MMR6",mnemonic:"break",syntax:"break {code_1}, {code_2}",mask:&[252,0,0,63],value:&[0,0,0,7],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_42,constraints:&[],},
Encoding{id:"CACHEE_MM",mnemonic:"cachee",syntax:"cachee {hint}, {addr_offset}({addr_base})",mask:&[252,0,254,0],value:&[96,0,166,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_11,operands:OPERANDS_43,constraints:&[],},
Encoding{id:"CACHE_MM",mnemonic:"cache",syntax:"cache {hint}, {addr_offset}({addr_base})",mask:&[252,0,240,0],value:&[32,0,96,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_44,constraints:&[],},
Encoding{id:"CACHE_MMR6",mnemonic:"cache",syntax:"cache {hint}, {addr_offset}({addr_base})",mask:&[252,0,240,0],value:&[32,0,96,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_44,constraints:&[],},
Encoding{id:"CEIL_L_D_MMR6",mnemonic:"ceil.l.d",syntax:"ceil.l.d {ft}, {fs}",mask:&[252,0,255,255],value:&[84,0,83,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_45,constraints:&[],},
Encoding{id:"CEIL_L_S_MMR6",mnemonic:"ceil.l.s",syntax:"ceil.l.s {ft}, {fs}",mask:&[252,0,255,255],value:&[84,0,19,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_46,constraints:&[],},
Encoding{id:"CEIL_W_D_MMR6",mnemonic:"ceil.w.d",syntax:"ceil.w.d {ft}, {fs}",mask:&[252,0,255,255],value:&[84,0,91,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_47,constraints:&[],},
Encoding{id:"CEIL_W_MM",mnemonic:"ceil.w.d",syntax:"ceil.w.d {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,91,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_12,operands:OPERANDS_48,constraints:&[],},
Encoding{id:"CEIL_W_S_MM",mnemonic:"ceil.w.s",syntax:"ceil.w.s {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,27,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_13,operands:OPERANDS_49,constraints:&[],},
Encoding{id:"CEIL_W_S_MMR6",mnemonic:"ceil.w.s",syntax:"ceil.w.s {ft}, {fs}",mask:&[252,0,255,255],value:&[84,0,27,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_50,constraints:&[],},
Encoding{id:"CFC1_MM",mnemonic:"cfc1",syntax:"cfc1 {rt}, {fs}",mask:&[252,0,255,255],value:&[84,0,16,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_13,operands:OPERANDS_51,constraints:&[],},
Encoding{id:"CFC2_MM",mnemonic:"cfc2",syntax:"cfc2 {rt}, {impl}",mask:&[252,0,255,255],value:&[0,0,205,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_52,constraints:&[],},
Encoding{id:"CLASS_D_MMR6",mnemonic:"class.d",syntax:"class.d {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,2,96],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_53,constraints:&[],},
Encoding{id:"CLASS_S_MMR6",mnemonic:"class.s",syntax:"class.s {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,0,96],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_54,constraints:&[],},
Encoding{id:"CLO_MM",mnemonic:"clo",syntax:"clo {rd}, {rs}",mask:&[252,0,255,255],value:&[0,0,75,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_55,constraints:&[],},
Encoding{id:"CLO_MMR6",mnemonic:"clo",syntax:"clo {rt}, {rs}",mask:&[252,0,255,255],value:&[0,0,75,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"CLZ_MM",mnemonic:"clz",syntax:"clz {rd}, {rs}",mask:&[252,0,255,255],value:&[0,0,91,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_55,constraints:&[],},
Encoding{id:"CLZ_MMR6",mnemonic:"clz",syntax:"clz {rt}, {rs}",mask:&[252,31,7,255],value:&[0,0,0,80],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_56,constraints:&[],},
Encoding{id:"CMPGDU_EQ_QB_MMR2",mnemonic:"cmpgdu.eq.qb",syntax:"cmpgdu.eq.qb {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,1,133],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_57,constraints:&[],},
Encoding{id:"CMPGDU_LE_QB_MMR2",mnemonic:"cmpgdu.le.qb",syntax:"cmpgdu.le.qb {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,2,5],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_57,constraints:&[],},
Encoding{id:"CMPGDU_LT_QB_MMR2",mnemonic:"cmpgdu.lt.qb",syntax:"cmpgdu.lt.qb {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,1,197],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_57,constraints:&[],},
Encoding{id:"CMPGU_EQ_QB_MM",mnemonic:"cmpgu.eq.qb",syntax:"cmpgu.eq.qb {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,0,197],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_57,constraints:&[],},
Encoding{id:"CMPGU_LE_QB_MM",mnemonic:"cmpgu.le.qb",syntax:"cmpgu.le.qb {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,1,69],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_57,constraints:&[],},
Encoding{id:"CMPGU_LT_QB_MM",mnemonic:"cmpgu.lt.qb",syntax:"cmpgu.lt.qb {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,1,5],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_57,constraints:&[],},
Encoding{id:"CMPU_EQ_QB_MM",mnemonic:"cmpu.eq.qb",syntax:"cmpu.eq.qb {rs}, {rt}",mask:&[252,0,255,255],value:&[0,0,2,69],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_58,constraints:&[],},
Encoding{id:"CMPU_LE_QB_MM",mnemonic:"cmpu.le.qb",syntax:"cmpu.le.qb {rs}, {rt}",mask:&[252,0,255,255],value:&[0,0,2,197],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_58,constraints:&[],},
Encoding{id:"CMPU_LT_QB_MM",mnemonic:"cmpu.lt.qb",syntax:"cmpu.lt.qb {rs}, {rt}",mask:&[252,0,255,255],value:&[0,0,2,133],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_58,constraints:&[],},
Encoding{id:"CMP_AF_D_MMR6",mnemonic:"cmp.af.d",syntax:"cmp.af.d {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,0,21],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_59,constraints:&[],},
Encoding{id:"CMP_AF_S_MMR6",mnemonic:"cmp.af.s",syntax:"cmp.af.s {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,0,5],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_60,constraints:&[],},
Encoding{id:"CMP_EQ_D_MMR6",mnemonic:"cmp.eq.d",syntax:"cmp.eq.d {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,0,149],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_59,constraints:&[],},
Encoding{id:"CMP_EQ_PH_MM",mnemonic:"cmp.eq.ph",syntax:"cmp.eq.ph {rs}, {rt}",mask:&[252,0,255,255],value:&[0,0,0,5],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_58,constraints:&[],},
Encoding{id:"CMP_EQ_S_MMR6",mnemonic:"cmp.eq.s",syntax:"cmp.eq.s {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,0,133],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_60,constraints:&[],},
Encoding{id:"CMP_LE_D_MMR6",mnemonic:"cmp.le.d",syntax:"cmp.le.d {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,1,149],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_59,constraints:&[],},
Encoding{id:"CMP_LE_PH_MM",mnemonic:"cmp.le.ph",syntax:"cmp.le.ph {rs}, {rt}",mask:&[252,0,255,255],value:&[0,0,0,133],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_58,constraints:&[],},
Encoding{id:"CMP_LE_S_MMR6",mnemonic:"cmp.le.s",syntax:"cmp.le.s {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,1,133],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_60,constraints:&[],},
Encoding{id:"CMP_LT_D_MMR6",mnemonic:"cmp.lt.d",syntax:"cmp.lt.d {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,1,21],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_59,constraints:&[],},
Encoding{id:"CMP_LT_PH_MM",mnemonic:"cmp.lt.ph",syntax:"cmp.lt.ph {rs}, {rt}",mask:&[252,0,255,255],value:&[0,0,0,69],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_58,constraints:&[],},
Encoding{id:"CMP_LT_S_MMR6",mnemonic:"cmp.lt.s",syntax:"cmp.lt.s {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,1,5],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_60,constraints:&[],},
Encoding{id:"CMP_SAF_D_MMR6",mnemonic:"cmp.saf.d",syntax:"cmp.saf.d {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,2,21],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_59,constraints:&[],},
Encoding{id:"CMP_SAF_S_MMR6",mnemonic:"cmp.saf.s",syntax:"cmp.saf.s {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,2,5],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_60,constraints:&[],},
Encoding{id:"CMP_SEQ_D_MMR6",mnemonic:"cmp.seq.d",syntax:"cmp.seq.d {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,2,149],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_59,constraints:&[],},
Encoding{id:"CMP_SEQ_S_MMR6",mnemonic:"cmp.seq.s",syntax:"cmp.seq.s {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,2,133],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_60,constraints:&[],},
Encoding{id:"CMP_SLE_D_MMR6",mnemonic:"cmp.sle.d",syntax:"cmp.sle.d {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,3,149],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_59,constraints:&[],},
Encoding{id:"CMP_SLE_S_MMR6",mnemonic:"cmp.sle.s",syntax:"cmp.sle.s {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,3,133],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_60,constraints:&[],},
Encoding{id:"CMP_SLT_D_MMR6",mnemonic:"cmp.slt.d",syntax:"cmp.slt.d {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,3,21],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_59,constraints:&[],},
Encoding{id:"CMP_SLT_S_MMR6",mnemonic:"cmp.slt.s",syntax:"cmp.slt.s {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,3,5],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_60,constraints:&[],},
Encoding{id:"CMP_SUEQ_D_MMR6",mnemonic:"cmp.sueq.d",syntax:"cmp.sueq.d {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,2,213],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_59,constraints:&[],},
Encoding{id:"CMP_SUEQ_S_MMR6",mnemonic:"cmp.sueq.s",syntax:"cmp.sueq.s {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,2,197],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_60,constraints:&[],},
Encoding{id:"CMP_SULE_D_MMR6",mnemonic:"cmp.sule.d",syntax:"cmp.sule.d {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,3,213],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_59,constraints:&[],},
Encoding{id:"CMP_SULE_S_MMR6",mnemonic:"cmp.sule.s",syntax:"cmp.sule.s {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,3,197],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_60,constraints:&[],},
Encoding{id:"CMP_SULT_D_MMR6",mnemonic:"cmp.sult.d",syntax:"cmp.sult.d {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,3,85],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_59,constraints:&[],},
Encoding{id:"CMP_SULT_S_MMR6",mnemonic:"cmp.sult.s",syntax:"cmp.sult.s {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,3,69],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_60,constraints:&[],},
Encoding{id:"CMP_SUN_D_MMR6",mnemonic:"cmp.sun.d",syntax:"cmp.sun.d {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,2,85],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_59,constraints:&[],},
Encoding{id:"CMP_SUN_S_MMR6",mnemonic:"cmp.sun.s",syntax:"cmp.sun.s {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,2,69],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_60,constraints:&[],},
Encoding{id:"CMP_UEQ_D_MMR6",mnemonic:"cmp.ueq.d",syntax:"cmp.ueq.d {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,0,213],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_59,constraints:&[],},
Encoding{id:"CMP_UEQ_S_MMR6",mnemonic:"cmp.ueq.s",syntax:"cmp.ueq.s {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,0,197],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_60,constraints:&[],},
Encoding{id:"CMP_ULE_D_MMR6",mnemonic:"cmp.ule.d",syntax:"cmp.ule.d {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,1,213],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_59,constraints:&[],},
Encoding{id:"CMP_ULE_S_MMR6",mnemonic:"cmp.ule.s",syntax:"cmp.ule.s {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,1,197],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_60,constraints:&[],},
Encoding{id:"CMP_ULT_D_MMR6",mnemonic:"cmp.ult.d",syntax:"cmp.ult.d {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,1,85],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_59,constraints:&[],},
Encoding{id:"CMP_ULT_S_MMR6",mnemonic:"cmp.ult.s",syntax:"cmp.ult.s {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,1,69],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_60,constraints:&[],},
Encoding{id:"CMP_UN_D_MMR6",mnemonic:"cmp.un.d",syntax:"cmp.un.d {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,0,85],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_59,constraints:&[],},
Encoding{id:"CMP_UN_S_MMR6",mnemonic:"cmp.un.s",syntax:"cmp.un.s {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,0,69],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_60,constraints:&[],},
Encoding{id:"CTC1_MM",mnemonic:"ctc1",syntax:"ctc1 {rt}, {fs}",mask:&[252,0,255,255],value:&[84,0,24,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_13,operands:OPERANDS_61,constraints:&[],},
Encoding{id:"CTC2_MM",mnemonic:"ctc2",syntax:"ctc2 {rt}, {impl}",mask:&[252,0,255,255],value:&[0,0,221,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_62,constraints:&[],},
Encoding{id:"CVT_D32_S_MM",mnemonic:"cvt.d.s",syntax:"cvt.d.s {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,19,123],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_12,operands:OPERANDS_63,constraints:&[],},
Encoding{id:"CVT_D32_W_MM",mnemonic:"cvt.d.w",syntax:"cvt.d.w {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,51,123],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_12,operands:OPERANDS_63,constraints:&[],},
Encoding{id:"CVT_D64_S_MM",mnemonic:"cvt.d.s",syntax:"cvt.d.s {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,19,123],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_64,constraints:&[],},
Encoding{id:"CVT_D64_W_MM",mnemonic:"cvt.d.w",syntax:"cvt.d.w {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,51,123],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_64,constraints:&[],},
Encoding{id:"CVT_D_L_MMR6",mnemonic:"cvt.d.l",syntax:"cvt.d.l {ft}, {fs}",mask:&[252,0,255,255],value:&[84,0,83,123],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_15,operands:OPERANDS_45,constraints:&[],},
Encoding{id:"CVT_L_D64_MM",mnemonic:"cvt.l.d",syntax:"cvt.l.d {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,65,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_65,constraints:&[],},
Encoding{id:"CVT_L_D_MMR6",mnemonic:"cvt.l.d",syntax:"cvt.l.d {ft}, {fs}",mask:&[252,0,255,255],value:&[84,0,65,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_45,constraints:&[],},
Encoding{id:"CVT_L_S_MM",mnemonic:"cvt.l.s",syntax:"cvt.l.s {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,1,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_64,constraints:&[],},
Encoding{id:"CVT_L_S_MMR6",mnemonic:"cvt.l.s",syntax:"cvt.l.s {ft}, {fs}",mask:&[252,0,255,255],value:&[84,0,1,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_46,constraints:&[],},
Encoding{id:"CVT_S_D32_MM",mnemonic:"cvt.s.d",syntax:"cvt.s.d {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,27,123],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_12,operands:OPERANDS_48,constraints:&[],},
Encoding{id:"CVT_S_D64_MM",mnemonic:"cvt.s.d",syntax:"cvt.s.d {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,27,123],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_66,constraints:&[],},
Encoding{id:"CVT_S_L_MMR6",mnemonic:"cvt.s.l",syntax:"cvt.s.l {ft}, {fs}",mask:&[252,0,255,255],value:&[84,0,91,123],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_15,operands:OPERANDS_46,constraints:&[],},
Encoding{id:"CVT_S_W_MM",mnemonic:"cvt.s.w",syntax:"cvt.s.w {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,59,123],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_13,operands:OPERANDS_49,constraints:&[],},
Encoding{id:"CVT_S_W_MMR6",mnemonic:"cvt.s.w",syntax:"cvt.s.w {ft}, {fs}",mask:&[252,0,255,255],value:&[84,0,59,123],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_50,constraints:&[],},
Encoding{id:"CVT_W_D32_MM",mnemonic:"cvt.w.d",syntax:"cvt.w.d {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,73,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_12,operands:OPERANDS_48,constraints:&[],},
Encoding{id:"CVT_W_D64_MM",mnemonic:"cvt.w.d",syntax:"cvt.w.d {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,73,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_66,constraints:&[],},
Encoding{id:"CVT_W_S_MM",mnemonic:"cvt.w.s",syntax:"cvt.w.s {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,9,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_13,operands:OPERANDS_49,constraints:&[],},
Encoding{id:"CVT_W_S_MMR6",mnemonic:"cvt.w.s",syntax:"cvt.w.s {ft}, {fs}",mask:&[252,0,255,255],value:&[84,0,9,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_50,constraints:&[],},
Encoding{id:"C_EQ_D32_MM",mnemonic:"c.eq.d",syntax:"c.eq.d {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,4,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_16,operands:OPERANDS_67,constraints:&[],},
Encoding{id:"C_EQ_D64_MM",mnemonic:"c.eq.d",syntax:"c.eq.d {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,4,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_17,operands:OPERANDS_68,constraints:&[],},
Encoding{id:"C_EQ_S_MM",mnemonic:"c.eq.s",syntax:"c.eq.s {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,0,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_8,operands:OPERANDS_69,constraints:&[],},
Encoding{id:"C_F_D32_MM",mnemonic:"c.f.d",syntax:"c.f.d {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,4,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_16,operands:OPERANDS_67,constraints:&[],},
Encoding{id:"C_F_D64_MM",mnemonic:"c.f.d",syntax:"c.f.d {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,4,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_17,operands:OPERANDS_68,constraints:&[],},
Encoding{id:"C_F_S_MM",mnemonic:"c.f.s",syntax:"c.f.s {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,0,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_8,operands:OPERANDS_69,constraints:&[],},
Encoding{id:"C_LE_D32_MM",mnemonic:"c.le.d",syntax:"c.le.d {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,7,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_16,operands:OPERANDS_67,constraints:&[],},
Encoding{id:"C_LE_D64_MM",mnemonic:"c.le.d",syntax:"c.le.d {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,7,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_17,operands:OPERANDS_68,constraints:&[],},
Encoding{id:"C_LE_S_MM",mnemonic:"c.le.s",syntax:"c.le.s {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,3,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_8,operands:OPERANDS_69,constraints:&[],},
Encoding{id:"C_LT_D32_MM",mnemonic:"c.lt.d",syntax:"c.lt.d {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,7,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_16,operands:OPERANDS_67,constraints:&[],},
Encoding{id:"C_LT_D64_MM",mnemonic:"c.lt.d",syntax:"c.lt.d {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,7,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_17,operands:OPERANDS_68,constraints:&[],},
Encoding{id:"C_LT_S_MM",mnemonic:"c.lt.s",syntax:"c.lt.s {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,3,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_8,operands:OPERANDS_69,constraints:&[],},
Encoding{id:"C_NGE_D32_MM",mnemonic:"c.nge.d",syntax:"c.nge.d {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,7,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_16,operands:OPERANDS_67,constraints:&[],},
Encoding{id:"C_NGE_D64_MM",mnemonic:"c.nge.d",syntax:"c.nge.d {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,7,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_17,operands:OPERANDS_68,constraints:&[],},
Encoding{id:"C_NGE_S_MM",mnemonic:"c.nge.s",syntax:"c.nge.s {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,3,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_8,operands:OPERANDS_69,constraints:&[],},
Encoding{id:"C_NGLE_D32_MM",mnemonic:"c.ngle.d",syntax:"c.ngle.d {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,6,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_16,operands:OPERANDS_67,constraints:&[],},
Encoding{id:"C_NGLE_D64_MM",mnemonic:"c.ngle.d",syntax:"c.ngle.d {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,6,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_17,operands:OPERANDS_68,constraints:&[],},
Encoding{id:"C_NGLE_S_MM",mnemonic:"c.ngle.s",syntax:"c.ngle.s {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,2,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_8,operands:OPERANDS_69,constraints:&[],},
Encoding{id:"C_NGL_D32_MM",mnemonic:"c.ngl.d",syntax:"c.ngl.d {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,6,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_16,operands:OPERANDS_67,constraints:&[],},
Encoding{id:"C_NGL_D64_MM",mnemonic:"c.ngl.d",syntax:"c.ngl.d {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,6,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_17,operands:OPERANDS_68,constraints:&[],},
Encoding{id:"C_NGL_S_MM",mnemonic:"c.ngl.s",syntax:"c.ngl.s {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,2,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_8,operands:OPERANDS_69,constraints:&[],},
Encoding{id:"C_NGT_D32_MM",mnemonic:"c.ngt.d",syntax:"c.ngt.d {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,7,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_16,operands:OPERANDS_67,constraints:&[],},
Encoding{id:"C_NGT_D64_MM",mnemonic:"c.ngt.d",syntax:"c.ngt.d {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,7,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_17,operands:OPERANDS_68,constraints:&[],},
Encoding{id:"C_NGT_S_MM",mnemonic:"c.ngt.s",syntax:"c.ngt.s {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,3,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_8,operands:OPERANDS_69,constraints:&[],},
Encoding{id:"C_OLE_D32_MM",mnemonic:"c.ole.d",syntax:"c.ole.d {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,5,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_16,operands:OPERANDS_67,constraints:&[],},
Encoding{id:"C_OLE_D64_MM",mnemonic:"c.ole.d",syntax:"c.ole.d {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,5,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_17,operands:OPERANDS_68,constraints:&[],},
Encoding{id:"C_OLE_S_MM",mnemonic:"c.ole.s",syntax:"c.ole.s {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,1,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_8,operands:OPERANDS_69,constraints:&[],},
Encoding{id:"C_OLT_D32_MM",mnemonic:"c.olt.d",syntax:"c.olt.d {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,5,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_16,operands:OPERANDS_67,constraints:&[],},
Encoding{id:"C_OLT_D64_MM",mnemonic:"c.olt.d",syntax:"c.olt.d {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,5,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_17,operands:OPERANDS_68,constraints:&[],},
Encoding{id:"C_OLT_S_MM",mnemonic:"c.olt.s",syntax:"c.olt.s {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,1,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_8,operands:OPERANDS_69,constraints:&[],},
Encoding{id:"C_SEQ_D32_MM",mnemonic:"c.seq.d",syntax:"c.seq.d {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,6,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_16,operands:OPERANDS_67,constraints:&[],},
Encoding{id:"C_SEQ_D64_MM",mnemonic:"c.seq.d",syntax:"c.seq.d {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,6,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_17,operands:OPERANDS_68,constraints:&[],},
Encoding{id:"C_SEQ_S_MM",mnemonic:"c.seq.s",syntax:"c.seq.s {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,2,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_8,operands:OPERANDS_69,constraints:&[],},
Encoding{id:"C_SF_D32_MM",mnemonic:"c.sf.d",syntax:"c.sf.d {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,6,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_16,operands:OPERANDS_67,constraints:&[],},
Encoding{id:"C_SF_D64_MM",mnemonic:"c.sf.d",syntax:"c.sf.d {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,6,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_17,operands:OPERANDS_68,constraints:&[],},
Encoding{id:"C_SF_S_MM",mnemonic:"c.sf.s",syntax:"c.sf.s {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,2,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_8,operands:OPERANDS_69,constraints:&[],},
Encoding{id:"C_UEQ_D32_MM",mnemonic:"c.ueq.d",syntax:"c.ueq.d {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,4,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_16,operands:OPERANDS_67,constraints:&[],},
Encoding{id:"C_UEQ_D64_MM",mnemonic:"c.ueq.d",syntax:"c.ueq.d {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,4,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_17,operands:OPERANDS_68,constraints:&[],},
Encoding{id:"C_UEQ_S_MM",mnemonic:"c.ueq.s",syntax:"c.ueq.s {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,0,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_8,operands:OPERANDS_69,constraints:&[],},
Encoding{id:"C_ULE_D32_MM",mnemonic:"c.ule.d",syntax:"c.ule.d {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,5,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_16,operands:OPERANDS_67,constraints:&[],},
Encoding{id:"C_ULE_D64_MM",mnemonic:"c.ule.d",syntax:"c.ule.d {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,5,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_17,operands:OPERANDS_68,constraints:&[],},
Encoding{id:"C_ULE_S_MM",mnemonic:"c.ule.s",syntax:"c.ule.s {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,1,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_8,operands:OPERANDS_69,constraints:&[],},
Encoding{id:"C_ULT_D32_MM",mnemonic:"c.ult.d",syntax:"c.ult.d {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,5,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_16,operands:OPERANDS_67,constraints:&[],},
Encoding{id:"C_ULT_D64_MM",mnemonic:"c.ult.d",syntax:"c.ult.d {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,5,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_17,operands:OPERANDS_68,constraints:&[],},
Encoding{id:"C_ULT_S_MM",mnemonic:"c.ult.s",syntax:"c.ult.s {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,1,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_8,operands:OPERANDS_69,constraints:&[],},
Encoding{id:"C_UN_D32_MM",mnemonic:"c.un.d",syntax:"c.un.d {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,4,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_16,operands:OPERANDS_67,constraints:&[],},
Encoding{id:"C_UN_D64_MM",mnemonic:"c.un.d",syntax:"c.un.d {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,4,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_17,operands:OPERANDS_68,constraints:&[],},
Encoding{id:"C_UN_S_MM",mnemonic:"c.un.s",syntax:"c.un.s {fcc}, {fs}, {ft}",mask:&[252,0,31,255],value:&[84,0,0,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_8,operands:OPERANDS_69,constraints:&[],},
Encoding{id:"DERET_MM",mnemonic:"deret",syntax:"deret",mask:&[255,255,255,255],value:&[0,0,227,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:&[],constraints:&[],},
Encoding{id:"DERET_MMR6",mnemonic:"deret",syntax:"deret",mask:&[255,255,255,255],value:&[0,0,227,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:&[],constraints:&[],},
Encoding{id:"DIVU_MMR6",mnemonic:"divu",syntax:"divu {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,1,152],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"DIV_MMR6",mnemonic:"div",syntax:"div {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,1,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"DI_MM",mnemonic:"di",syntax:"di {rt}",mask:&[255,224,255,255],value:&[0,0,71,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_70,constraints:&[],},
Encoding{id:"DI_MMR6",mnemonic:"di",syntax:"di {rt}",mask:&[255,224,255,255],value:&[0,0,71,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_70,constraints:&[],},
Encoding{id:"DPAQX_SA_W_PH_MMR2",mnemonic:"dpaqx_sa.w.ph",syntax:"dpaqx_sa.w.ph {ac}, {rs}, {rt}",mask:&[252,0,63,255],value:&[0,0,50,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_71,constraints:&[],},
Encoding{id:"DPAQX_S_W_PH_MMR2",mnemonic:"dpaqx_s.w.ph",syntax:"dpaqx_s.w.ph {ac}, {rs}, {rt}",mask:&[252,0,63,255],value:&[0,0,34,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_71,constraints:&[],},
Encoding{id:"DPAQ_SA_L_W_MM",mnemonic:"dpaq_sa.l.w",syntax:"dpaq_sa.l.w {ac}, {rs}, {rt}",mask:&[252,0,63,255],value:&[0,0,18,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_71,constraints:&[],},
Encoding{id:"DPAQ_S_W_PH_MM",mnemonic:"dpaq_s.w.ph",syntax:"dpaq_s.w.ph {ac}, {rs}, {rt}",mask:&[252,0,63,255],value:&[0,0,2,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_71,constraints:&[],},
Encoding{id:"DPAU_H_QBL_MM",mnemonic:"dpau.h.qbl",syntax:"dpau.h.qbl {ac}, {rs}, {rt}",mask:&[252,0,63,255],value:&[0,0,32,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_71,constraints:&[],},
Encoding{id:"DPAU_H_QBR_MM",mnemonic:"dpau.h.qbr",syntax:"dpau.h.qbr {ac}, {rs}, {rt}",mask:&[252,0,63,255],value:&[0,0,48,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_71,constraints:&[],},
Encoding{id:"DPAX_W_PH_MMR2",mnemonic:"dpax.w.ph",syntax:"dpax.w.ph {ac}, {rs}, {rt}",mask:&[252,0,63,255],value:&[0,0,16,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_71,constraints:&[],},
Encoding{id:"DPA_W_PH_MMR2",mnemonic:"dpa.w.ph",syntax:"dpa.w.ph {ac}, {rs}, {rt}",mask:&[252,0,63,255],value:&[0,0,0,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_71,constraints:&[],},
Encoding{id:"DPSQX_SA_W_PH_MMR2",mnemonic:"dpsqx_sa.w.ph",syntax:"dpsqx_sa.w.ph {ac}, {rs}, {rt}",mask:&[252,0,63,255],value:&[0,0,54,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_71,constraints:&[],},
Encoding{id:"DPSQX_S_W_PH_MMR2",mnemonic:"dpsqx_s.w.ph",syntax:"dpsqx_s.w.ph {ac}, {rs}, {rt}",mask:&[252,0,63,255],value:&[0,0,38,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_71,constraints:&[],},
Encoding{id:"DPSQ_SA_L_W_MM",mnemonic:"dpsq_sa.l.w",syntax:"dpsq_sa.l.w {ac}, {rs}, {rt}",mask:&[252,0,63,255],value:&[0,0,22,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_71,constraints:&[],},
Encoding{id:"DPSQ_S_W_PH_MM",mnemonic:"dpsq_s.w.ph",syntax:"dpsq_s.w.ph {ac}, {rs}, {rt}",mask:&[252,0,63,255],value:&[0,0,6,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_71,constraints:&[],},
Encoding{id:"DPSU_H_QBL_MM",mnemonic:"dpsu.h.qbl",syntax:"dpsu.h.qbl {ac}, {rs}, {rt}",mask:&[252,0,63,255],value:&[0,0,36,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_71,constraints:&[],},
Encoding{id:"DPSU_H_QBR_MM",mnemonic:"dpsu.h.qbr",syntax:"dpsu.h.qbr {ac}, {rs}, {rt}",mask:&[252,0,63,255],value:&[0,0,52,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_71,constraints:&[],},
Encoding{id:"DPSX_W_PH_MMR2",mnemonic:"dpsx.w.ph",syntax:"dpsx.w.ph {ac}, {rs}, {rt}",mask:&[252,0,63,255],value:&[0,0,20,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_71,constraints:&[],},
Encoding{id:"DPS_W_PH_MMR2",mnemonic:"dps.w.ph",syntax:"dps.w.ph {ac}, {rs}, {rt}",mask:&[252,0,63,255],value:&[0,0,4,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_71,constraints:&[],},
Encoding{id:"DVP_MMR6",mnemonic:"dvp",syntax:"dvp {rs}",mask:&[255,224,255,255],value:&[0,0,25,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_72,constraints:&[],},
Encoding{id:"EHB_MM",mnemonic:"ehb",syntax:"ehb",mask:&[255,255,255,255],value:&[0,0,24,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:&[],constraints:&[],},
Encoding{id:"EHB_MMR6",mnemonic:"ehb",syntax:"ehb",mask:&[255,255,255,255],value:&[0,0,24,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:&[],constraints:&[],},
Encoding{id:"EI_MM",mnemonic:"ei",syntax:"ei {rt}",mask:&[255,224,255,255],value:&[0,0,87,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_70,constraints:&[],},
Encoding{id:"EI_MMR6",mnemonic:"ei",syntax:"ei {rt}",mask:&[255,224,255,255],value:&[0,0,87,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_70,constraints:&[],},
Encoding{id:"ERETNC_MMR6",mnemonic:"eretnc",syntax:"eretnc",mask:&[255,255,255,255],value:&[0,1,243,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:&[],constraints:&[],},
Encoding{id:"ERET_MM",mnemonic:"eret",syntax:"eret",mask:&[255,255,255,255],value:&[0,0,243,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:&[],constraints:&[],},
Encoding{id:"ERET_MMR6",mnemonic:"eret",syntax:"eret",mask:&[255,255,255,255],value:&[0,0,243,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:&[],constraints:&[],},
Encoding{id:"EVP_MMR6",mnemonic:"evp",syntax:"evp {rs}",mask:&[255,224,255,255],value:&[0,0,57,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_72,constraints:&[],},
Encoding{id:"EXTPDPV_MM",mnemonic:"extpdpv",syntax:"extpdpv {rt}, {ac}, {rs}",mask:&[252,0,63,255],value:&[0,0,56,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_73,constraints:&[],},
Encoding{id:"EXTPDP_MM",mnemonic:"extpdp",syntax:"extpdp {rt}, {ac}, {imm}",mask:&[252,0,63,255],value:&[0,0,54,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_74,constraints:&[],},
Encoding{id:"EXTPV_MM",mnemonic:"extpv",syntax:"extpv {rt}, {ac}, {rs}",mask:&[252,0,63,255],value:&[0,0,40,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_73,constraints:&[],},
Encoding{id:"EXTP_MM",mnemonic:"extp",syntax:"extp {rt}, {ac}, {imm}",mask:&[252,0,63,255],value:&[0,0,38,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_74,constraints:&[],},
Encoding{id:"EXTRV_RS_W_MM",mnemonic:"extrv_rs.w",syntax:"extrv_rs.w {rt}, {ac}, {rs}",mask:&[252,0,63,255],value:&[0,0,46,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_73,constraints:&[],},
Encoding{id:"EXTRV_R_W_MM",mnemonic:"extrv_r.w",syntax:"extrv_r.w {rt}, {ac}, {rs}",mask:&[252,0,63,255],value:&[0,0,30,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_73,constraints:&[],},
Encoding{id:"EXTRV_S_H_MM",mnemonic:"extrv_s.h",syntax:"extrv_s.h {rt}, {ac}, {rs}",mask:&[252,0,63,255],value:&[0,0,62,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_73,constraints:&[],},
Encoding{id:"EXTRV_W_MM",mnemonic:"extrv.w",syntax:"extrv.w {rt}, {ac}, {rs}",mask:&[252,0,63,255],value:&[0,0,14,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_73,constraints:&[],},
Encoding{id:"EXTR_RS_W_MM",mnemonic:"extr_rs.w",syntax:"extr_rs.w {rt}, {ac}, {imm}",mask:&[252,0,63,255],value:&[0,0,46,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_74,constraints:&[],},
Encoding{id:"EXTR_R_W_MM",mnemonic:"extr_r.w",syntax:"extr_r.w {rt}, {ac}, {imm}",mask:&[252,0,63,255],value:&[0,0,30,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_74,constraints:&[],},
Encoding{id:"EXTR_S_H_MM",mnemonic:"extr_s.h",syntax:"extr_s.h {rt}, {ac}, {imm}",mask:&[252,0,63,255],value:&[0,0,62,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_74,constraints:&[],},
Encoding{id:"EXTR_W_MM",mnemonic:"extr.w",syntax:"extr.w {rt}, {ac}, {imm}",mask:&[252,0,63,255],value:&[0,0,14,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_74,constraints:&[],},
Encoding{id:"EXT_MM",mnemonic:"ext",syntax:"ext {rt}, {rs}, {pos}, {size}",mask:&[252,0,0,63],value:&[0,0,0,44],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_75,constraints:&[],},
Encoding{id:"EXT_MMR6",mnemonic:"ext",syntax:"ext {rt}, {rs}, {pos}, {size}",mask:&[252,0,0,63],value:&[0,0,0,44],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_75,constraints:&[],},
Encoding{id:"FABS_D32_MM",mnemonic:"abs.d",syntax:"abs.d {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,35,123],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_12,operands:OPERANDS_76,constraints:&[],},
Encoding{id:"FABS_D64_MM",mnemonic:"abs.d",syntax:"abs.d {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,35,123],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_65,constraints:&[],},
Encoding{id:"FABS_S_MM",mnemonic:"abs.s",syntax:"abs.s {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,3,123],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_18,operands:OPERANDS_49,constraints:&[],},
Encoding{id:"FADD_D32_MM",mnemonic:"add.d",syntax:"add.d {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,1,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_12,operands:OPERANDS_77,constraints:&[],},
Encoding{id:"FADD_D64_MM",mnemonic:"add.d",syntax:"add.d {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,1,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_78,constraints:&[],},
Encoding{id:"FADD_S_MM",mnemonic:"add.s",syntax:"add.s {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,0,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_13,operands:OPERANDS_79,constraints:&[],},
Encoding{id:"FADD_S_MMR6",mnemonic:"add.s",syntax:"add.s {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,0,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_80,constraints:&[],},
Encoding{id:"FCMP_D32_MM",mnemonic:"c.{cond}.d",syntax:"c.{cond}.d {fs}, {ft}",mask:&[252,0,252,63],value:&[84,0,4,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_8,operands:OPERANDS_81,constraints:&[],},
Encoding{id:"FCMP_S32_MM",mnemonic:"c.{cond}.s",syntax:"c.{cond}.s {fs}, {ft}",mask:&[252,0,252,63],value:&[84,0,0,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_8,operands:OPERANDS_82,constraints:&[],},
Encoding{id:"FDIV_D32_MM",mnemonic:"div.d",syntax:"div.d {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,1,240],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_12,operands:OPERANDS_77,constraints:&[],},
Encoding{id:"FDIV_D64_MM",mnemonic:"div.d",syntax:"div.d {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,1,240],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_78,constraints:&[],},
Encoding{id:"FDIV_S_MM",mnemonic:"div.s",syntax:"div.s {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,0,240],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_13,operands:OPERANDS_79,constraints:&[],},
Encoding{id:"FDIV_S_MMR6",mnemonic:"div.s",syntax:"div.s {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,0,240],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_80,constraints:&[],},
Encoding{id:"FLOOR_L_D_MMR6",mnemonic:"floor.l.d",syntax:"floor.l.d {ft}, {fs}",mask:&[252,0,255,255],value:&[84,0,67,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_45,constraints:&[],},
Encoding{id:"FLOOR_L_S_MMR6",mnemonic:"floor.l.s",syntax:"floor.l.s {ft}, {fs}",mask:&[252,0,255,255],value:&[84,0,3,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_46,constraints:&[],},
Encoding{id:"FLOOR_W_D_MMR6",mnemonic:"floor.w.d",syntax:"floor.w.d {ft}, {fs}",mask:&[252,0,255,255],value:&[84,0,75,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_47,constraints:&[],},
Encoding{id:"FLOOR_W_MM",mnemonic:"floor.w.d",syntax:"floor.w.d {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,75,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_12,operands:OPERANDS_48,constraints:&[],},
Encoding{id:"FLOOR_W_S_MM",mnemonic:"floor.w.s",syntax:"floor.w.s {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,11,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_13,operands:OPERANDS_49,constraints:&[],},
Encoding{id:"FLOOR_W_S_MMR6",mnemonic:"floor.w.s",syntax:"floor.w.s {ft}, {fs}",mask:&[252,0,255,255],value:&[84,0,11,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_50,constraints:&[],},
Encoding{id:"FMOV_D32_MM",mnemonic:"mov.d",syntax:"mov.d {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,32,123],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_12,operands:OPERANDS_76,constraints:&[],},
Encoding{id:"FMOV_D64_MM",mnemonic:"mov.d",syntax:"mov.d {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,32,123],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_65,constraints:&[],},
Encoding{id:"FMOV_D_MMR6",mnemonic:"mov.d",syntax:"mov.d {ft}, {fs}",mask:&[252,0,255,255],value:&[84,0,32,123],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_45,constraints:&[],},
Encoding{id:"FMOV_S_MM",mnemonic:"mov.s",syntax:"mov.s {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,0,123],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_13,operands:OPERANDS_49,constraints:&[],},
Encoding{id:"FMOV_S_MMR6",mnemonic:"mov.s",syntax:"mov.s {ft}, {fs}",mask:&[252,0,255,255],value:&[84,0,0,123],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_50,constraints:&[],},
Encoding{id:"FMUL_D32_MM",mnemonic:"mul.d",syntax:"mul.d {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,1,176],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_12,operands:OPERANDS_77,constraints:&[],},
Encoding{id:"FMUL_D64_MM",mnemonic:"mul.d",syntax:"mul.d {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,1,176],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_78,constraints:&[],},
Encoding{id:"FMUL_S_MM",mnemonic:"mul.s",syntax:"mul.s {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,0,176],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_13,operands:OPERANDS_79,constraints:&[],},
Encoding{id:"FMUL_S_MMR6",mnemonic:"mul.s",syntax:"mul.s {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,0,176],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_80,constraints:&[],},
Encoding{id:"FNEG_D32_MM",mnemonic:"neg.d",syntax:"neg.d {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,43,123],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_12,operands:OPERANDS_76,constraints:&[],},
Encoding{id:"FNEG_D64_MM",mnemonic:"neg.d",syntax:"neg.d {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,43,123],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_65,constraints:&[],},
Encoding{id:"FNEG_S_MM",mnemonic:"neg.s",syntax:"neg.s {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,11,123],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_13,operands:OPERANDS_49,constraints:&[],},
Encoding{id:"FNEG_S_MMR6",mnemonic:"neg.s",syntax:"neg.s {ft}, {fs}",mask:&[252,0,255,255],value:&[84,0,11,123],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_50,constraints:&[],},
Encoding{id:"FSQRT_D32_MM",mnemonic:"sqrt.d",syntax:"sqrt.d {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,74,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_12,operands:OPERANDS_76,constraints:&[],},
Encoding{id:"FSQRT_D64_MM",mnemonic:"sqrt.d",syntax:"sqrt.d {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,74,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_65,constraints:&[],},
Encoding{id:"FSQRT_S_MM",mnemonic:"sqrt.s",syntax:"sqrt.s {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,10,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_13,operands:OPERANDS_49,constraints:&[],},
Encoding{id:"FSUB_D32_MM",mnemonic:"sub.d",syntax:"sub.d {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,1,112],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_12,operands:OPERANDS_77,constraints:&[],},
Encoding{id:"FSUB_D64_MM",mnemonic:"sub.d",syntax:"sub.d {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,1,112],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_78,constraints:&[],},
Encoding{id:"FSUB_S_MM",mnemonic:"sub.s",syntax:"sub.s {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,0,112],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_13,operands:OPERANDS_79,constraints:&[],},
Encoding{id:"FSUB_S_MMR6",mnemonic:"sub.s",syntax:"sub.s {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,0,112],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_80,constraints:&[],},
Encoding{id:"GINVI_MMR6",mnemonic:"ginvi",syntax:"ginvi {rs}",mask:&[255,224,255,255],value:&[0,0,97,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_19,operands:OPERANDS_72,constraints:&[],},
Encoding{id:"GINVT_MMR6",mnemonic:"ginvt",syntax:"ginvt {rs}, {type}",mask:&[255,224,249,255],value:&[0,0,113,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_19,operands:OPERANDS_83,constraints:&[],},
Encoding{id:"HYPCALL_MM",mnemonic:"hypcall",syntax:"hypcall {code_}",mask:&[252,0,255,255],value:&[0,0,195,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_20,operands:OPERANDS_84,constraints:&[],},
Encoding{id:"INSV_MM",mnemonic:"insv",syntax:"insv {rt}, {rs}",mask:&[252,0,255,255],value:&[0,0,65,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"INS_MM",mnemonic:"ins",syntax:"ins {rt}, {rs}, {pos}, {size}",mask:&[252,0,0,63],value:&[0,0,0,12],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:1,delay_slots:0,features:FEATURES_2,operands:OPERANDS_85,constraints:CONSTRAINTS_4,},
Encoding{id:"INS_MMR6",mnemonic:"ins",syntax:"ins {rt}, {rs}, {pos}, {size}",mask:&[252,0,0,63],value:&[0,0,0,12],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:1,delay_slots:0,features:FEATURES_3,operands:OPERANDS_85,constraints:CONSTRAINTS_4,},
Encoding{id:"JALR16_MM",mnemonic:"jalr",syntax:"jalr {rs}",mask:&[255,224],value:&[69,192],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:1,features:FEATURES_2,operands:OPERANDS_72,constraints:&[],},
Encoding{id:"JALRC16_MMR6",mnemonic:"jalr",syntax:"jalr {rs}",mask:&[252,31],value:&[68,11],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_86,constraints:&[],},
Encoding{id:"JALRC_HB_MMR6",mnemonic:"jalrc.hb",syntax:"jalrc.hb {rt}, {rs}",mask:&[252,0,255,255],value:&[0,0,31,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"JALRC_MMR6",mnemonic:"jalrc",syntax:"jalrc {rt}, {rs}",mask:&[252,0,255,255],value:&[0,0,15,60],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"JALRS16_MM",mnemonic:"jalrs16",syntax:"jalrs16 {rs}",mask:&[255,224],value:&[69,224],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:1,features:FEATURES_2,operands:OPERANDS_72,constraints:&[],},
Encoding{id:"JALRS_MM",mnemonic:"jalrs",syntax:"jalrs {rd}, {rs}",mask:&[252,0,255,255],value:&[0,0,79,60],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:1,features:FEATURES_2,operands:OPERANDS_55,constraints:&[],},
Encoding{id:"JALR_MM",mnemonic:"jalr",syntax:"jalr {rd}, {rs}",mask:&[252,0,255,255],value:&[0,0,15,60],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:1,features:FEATURES_2,operands:OPERANDS_55,constraints:&[],},
Encoding{id:"JALS_MM",mnemonic:"jals",syntax:"jals {target}",mask:&[252,0,0,0],value:&[116,0,0,0],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:1,features:FEATURES_2,operands:OPERANDS_87,constraints:&[],},
Encoding{id:"JALX_MM",mnemonic:"jalx",syntax:"jalx {target}",mask:&[252,0,0,0],value:&[240,0,0,0],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:1,features:FEATURES_2,operands:OPERANDS_88,constraints:&[],},
Encoding{id:"JAL_MM",mnemonic:"jal",syntax:"jal {target}",mask:&[252,0,0,0],value:&[244,0,0,0],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:1,features:FEATURES_2,operands:OPERANDS_87,constraints:&[],},
Encoding{id:"JIALC_MMR6",mnemonic:"jialc",syntax:"jialc {rt}, {offset}",mask:&[255,224,0,0],value:&[128,0,0,0],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_89,constraints:&[],},
Encoding{id:"JIC_MMR6",mnemonic:"jic",syntax:"jic {rt}, {offset}",mask:&[255,224,0,0],value:&[160,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_90,constraints:&[],},
Encoding{id:"JR16_MM",mnemonic:"jr16",syntax:"jr16 {rs}",mask:&[255,224],value:&[69,128],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:1,features:FEATURES_2,operands:OPERANDS_72,constraints:&[],},
Encoding{id:"JRADDIUSP",mnemonic:"jraddiusp",syntax:"jraddiusp {imm}",mask:&[255,224],value:&[71,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_91,constraints:&[],},
Encoding{id:"JRC16_MM",mnemonic:"jrc",syntax:"jrc {rs}",mask:&[255,224],value:&[69,160],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_72,constraints:&[],},
Encoding{id:"JRC16_MMR6",mnemonic:"jrc16",syntax:"jrc16 {rs}",mask:&[252,31],value:&[68,3],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_86,constraints:&[],},
Encoding{id:"JRCADDIUSP_MMR6",mnemonic:"jrcaddiusp",syntax:"jrcaddiusp {imm}",mask:&[252,31],value:&[68,19],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_92,constraints:&[],},
Encoding{id:"JR_MM",mnemonic:"jr",syntax:"jr {rs}",mask:&[255,224,255,255],value:&[0,0,15,60],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:1,features:FEATURES_2,operands:OPERANDS_72,constraints:&[],},
Encoding{id:"J_MM",mnemonic:"j",syntax:"j {target}",mask:&[252,0,0,0],value:&[212,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:1,features:FEATURES_21,operands:OPERANDS_93,constraints:&[],},
Encoding{id:"LBE_MM",mnemonic:"lbe",syntax:"lbe {rt}, {addr_offset}({addr_base})",mask:&[252,0,254,0],value:&[96,0,104,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_11,operands:OPERANDS_94,constraints:&[],},
Encoding{id:"LBU16_MM",mnemonic:"lbu16",syntax:"lbu16 {rt}, {addr_offset}({addr_base})",mask:&[252,0],value:&[8,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_95,constraints:&[],},
Encoding{id:"LBU16_MM_generic_spelling",mnemonic:"lbu",syntax:"lbu {rt}, {addr_offset}({addr_base})",mask:&[252,0],value:&[8,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_95,constraints:&[],},
Encoding{id:"LBUX_MM",mnemonic:"lbux",syntax:"lbux {rd}, {index}({base})",mask:&[252,0,7,255],value:&[0,0,2,37],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_96,constraints:&[],},
Encoding{id:"LBU_MMR6",mnemonic:"lbu",syntax:"lbu {rt}, {addr_offset}({addr_base})",mask:&[252,0,0,0],value:&[20,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_97,constraints:&[],},
Encoding{id:"LB_MM",mnemonic:"lb",syntax:"lb {rt}, {addr_offset}({addr_base})",mask:&[252,0,0,0],value:&[28,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_97,constraints:&[],},
Encoding{id:"LB_MMR6",mnemonic:"lb",syntax:"lb {rt}, {addr_offset}({addr_base})",mask:&[252,0,0,0],value:&[28,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_97,constraints:&[],},
Encoding{id:"LBuE_MM",mnemonic:"lbue",syntax:"lbue {rt}, {addr_offset}({addr_base})",mask:&[252,0,254,0],value:&[96,0,96,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_11,operands:OPERANDS_94,constraints:&[],},
Encoding{id:"LBu_MM",mnemonic:"lbu",syntax:"lbu {rt}, {addr_offset}({addr_base})",mask:&[252,0,0,0],value:&[20,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_97,constraints:&[],},
Encoding{id:"LDC1_D64_MMR6",mnemonic:"ldc1",syntax:"ldc1 {ft}, {addr_offset}({addr_base})",mask:&[252,0,0,0],value:&[188,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_15,operands:OPERANDS_98,constraints:&[],},
Encoding{id:"LDC1_MM_D32",mnemonic:"ldc1",syntax:"ldc1 {rt}, {addr_offset}({addr_base})",mask:&[252,0,0,0],value:&[188,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_12,operands:OPERANDS_99,constraints:&[],},
Encoding{id:"LDC1_MM_D64",mnemonic:"ldc1",syntax:"ldc1 {rt}, {addr_offset}({addr_base})",mask:&[252,0,0,0],value:&[188,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_100,constraints:&[],},
Encoding{id:"LDC2_MMR6",mnemonic:"ldc2",syntax:"ldc2 {rt}, {addr_offset}({addr_base})",mask:&[252,0,248,0],value:&[32,0,32,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_101,constraints:&[],},
Encoding{id:"LEA_ADDiu_MM",mnemonic:"addiu",syntax:"addiu {rt}, {addr_base}, {addr_offset}",mask:&[252,0,0,0],value:&[48,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_97,constraints:&[],},
Encoding{id:"LHE_MM",mnemonic:"lhe",syntax:"lhe {rt}, {addr_offset}({addr_base})",mask:&[252,0,254,0],value:&[96,0,106,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_11,operands:OPERANDS_94,constraints:&[],},
Encoding{id:"LHU16_MM",mnemonic:"lhu16",syntax:"lhu16 {rt}, {addr_offset}({addr_base})",mask:&[252,0],value:&[40,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_102,constraints:&[],},
Encoding{id:"LHU16_MM_generic_spelling",mnemonic:"lhu",syntax:"lhu {rt}, {addr_offset}({addr_base})",mask:&[252,0],value:&[40,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_102,constraints:&[],},
Encoding{id:"LHX_MM",mnemonic:"lhx",syntax:"lhx {rd}, {index}({base})",mask:&[252,0,7,255],value:&[0,0,1,101],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_96,constraints:&[],},
Encoding{id:"LH_MM",mnemonic:"lh",syntax:"lh {rt}, {addr_offset}({addr_base})",mask:&[252,0,0,0],value:&[60,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_97,constraints:&[],},
Encoding{id:"LHuE_MM",mnemonic:"lhue",syntax:"lhue {rt}, {addr_offset}({addr_base})",mask:&[252,0,254,0],value:&[96,0,98,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_11,operands:OPERANDS_94,constraints:&[],},
Encoding{id:"LHu_MM",mnemonic:"lhu",syntax:"lhu {rt}, {addr_offset}({addr_base})",mask:&[252,0,0,0],value:&[52,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_97,constraints:&[],},
Encoding{id:"LI16_MM",mnemonic:"li16",syntax:"li16 {rd}, {imm}",mask:&[252,0],value:&[236,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_103,constraints:&[],},
Encoding{id:"LI16_MMR6",mnemonic:"li16",syntax:"li16 {rd}, {imm}",mask:&[252,0],value:&[236,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_103,constraints:&[],},
Encoding{id:"LLE_MM",mnemonic:"lle",syntax:"lle {rt}, {addr_offset}({addr_base})",mask:&[252,0,254,0],value:&[96,0,108,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_11,operands:OPERANDS_94,constraints:&[],},
Encoding{id:"LL_MM",mnemonic:"ll",syntax:"ll {rt}, {addr_offset}({addr_base})",mask:&[252,0,240,0],value:&[96,0,48,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_104,constraints:&[],},
Encoding{id:"LL_MMR6",mnemonic:"ll",syntax:"ll {rt}, {addr_offset}({addr_base})",mask:&[252,0,254,0],value:&[96,0,48,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_94,constraints:&[],},
Encoding{id:"LSA_MMR6",mnemonic:"lsa",syntax:"lsa {rt}, {rs}, {rd}, {imm2}",mask:&[252,0,1,255],value:&[0,0,0,15],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_105,constraints:&[],},
Encoding{id:"LUI_MMR6",mnemonic:"lui",syntax:"lui {rt}, {imm16}",mask:&[252,31,0,0],value:&[16,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_106,constraints:&[],},
Encoding{id:"LUXC1_MM",mnemonic:"luxc1",syntax:"luxc1 {fd}, {index}({base})",mask:&[252,0,7,255],value:&[84,0,1,72],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_17,operands:OPERANDS_107,constraints:&[],},
Encoding{id:"LUi_MM",mnemonic:"lui",syntax:"lui {rt}, {imm16}",mask:&[255,224,0,0],value:&[65,160,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_108,constraints:&[],},
Encoding{id:"LW16_MM",mnemonic:"lw16",syntax:"lw16 {rt}, {addr_offset}({addr_base})",mask:&[252,0],value:&[104,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_109,constraints:&[],},
Encoding{id:"LW16_MM_generic_spelling",mnemonic:"lw",syntax:"lw {rt}, {addr_offset}({addr_base})",mask:&[252,0],value:&[104,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_109,constraints:&[],},
Encoding{id:"LWC1_MM",mnemonic:"lwc1",syntax:"lwc1 {rt}, {addr_offset}({addr_base})",mask:&[252,0,0,0],value:&[156,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_13,operands:OPERANDS_110,constraints:&[],},
Encoding{id:"LWC2_MMR6",mnemonic:"lwc2",syntax:"lwc2 {rt}, {addr_offset}({addr_base})",mask:&[252,0,248,0],value:&[32,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_101,constraints:&[],},
Encoding{id:"LWDSP_MM",mnemonic:"lw",syntax:"lw {rt}, {addr_offset}({addr_base})",mask:&[252,0,0,0],value:&[252,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_111,constraints:&[],},
Encoding{id:"LWE_MM",mnemonic:"lwe",syntax:"lwe {rt}, {addr_offset}({addr_base})",mask:&[252,0,254,0],value:&[96,0,110,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_11,operands:OPERANDS_94,constraints:&[],},
Encoding{id:"LWGP_MM",mnemonic:"lw",syntax:"lw {rt}, {offset_offset}($gp)",mask:&[252,0],value:&[100,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_112,constraints:&[],},
Encoding{id:"LWLE_MM",mnemonic:"lwle",syntax:"lwle {rt}, {addr_offset}({addr_base})",mask:&[252,0,254,0],value:&[96,0,100,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_22,operands:OPERANDS_94,constraints:&[],},
Encoding{id:"LWL_MM",mnemonic:"lwl",syntax:"lwl {rt}, {addr_offset}({addr_base})",mask:&[252,0,240,0],value:&[96,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_104,constraints:&[],},
Encoding{id:"LWM16_MM",mnemonic:"lwm16",syntax:"lwm16 {rt}, {addr_offset}($sp)",mask:&[255,192],value:&[69,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_113,constraints:&[],},
Encoding{id:"LWM16_MMR6",mnemonic:"lwm16",syntax:"lwm16 {rt}, {addr_offset}($sp)",mask:&[252,15],value:&[68,2],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_114,constraints:&[],},
Encoding{id:"LWM32_MM",mnemonic:"lwm32",syntax:"lwm32 {rt}, {addr_offset}({addr_base})",mask:&[252,0,240,0],value:&[32,0,80,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_115,constraints:&[],},
Encoding{id:"LWPC_MMR6",mnemonic:"lwpc",syntax:"lwpc {rt}, {imm}",mask:&[252,24,0,0],value:&[120,8,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"LWP_MM",mnemonic:"lwp",syntax:"lwp {rt}, {addr_offset}({addr_base})",mask:&[252,0,240,0],value:&[32,0,16,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_104,constraints:&[],},
Encoding{id:"LWRE_MM",mnemonic:"lwre",syntax:"lwre {rt}, {addr_offset}({addr_base})",mask:&[252,0,254,0],value:&[96,0,102,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_22,operands:OPERANDS_94,constraints:&[],},
Encoding{id:"LWR_MM",mnemonic:"lwr",syntax:"lwr {rt}, {addr_offset}({addr_base})",mask:&[252,0,240,0],value:&[96,0,16,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_104,constraints:&[],},
Encoding{id:"LWSP_MM",mnemonic:"lw",syntax:"lw {rt}, {offset_offset}($sp)",mask:&[252,0],value:&[72,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_116,constraints:&[],},
Encoding{id:"LWU_MM",mnemonic:"lwu",syntax:"lwu {rt}, {addr_offset}({addr_base})",mask:&[252,0,240,0],value:&[96,0,224,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_104,constraints:&[],},
Encoding{id:"LWXC1_MM",mnemonic:"lwxc1",syntax:"lwxc1 {fd}, {index}({base})",mask:&[252,0,7,255],value:&[84,0,0,72],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_8,operands:OPERANDS_117,constraints:&[],},
Encoding{id:"LWXS_MM",mnemonic:"lwxs",syntax:"lwxs {rd}, {index}({base})",mask:&[252,0,7,255],value:&[0,0,1,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_96,constraints:&[],},
Encoding{id:"LWX_MM",mnemonic:"lwx",syntax:"lwx {rd}, {index}({base})",mask:&[252,0,7,255],value:&[0,0,1,165],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_96,constraints:&[],},
Encoding{id:"LW_MM",mnemonic:"lw",syntax:"lw {rt}, {addr_offset}({addr_base})",mask:&[252,0,0,0],value:&[252,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_97,constraints:&[],},
Encoding{id:"LW_MMR6",mnemonic:"lw",syntax:"lw {rt}, {addr_offset}({addr_base})",mask:&[252,0,0,0],value:&[252,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_97,constraints:&[],},
Encoding{id:"MADDF_D_MMR6",mnemonic:"maddf.d",syntax:"maddf.d {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,3,184],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_78,constraints:&[],},
Encoding{id:"MADDF_S_MMR6",mnemonic:"maddf.s",syntax:"maddf.s {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,1,184],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_79,constraints:&[],},
Encoding{id:"MADDU_DSP_MM",mnemonic:"maddu",syntax:"maddu {ac}, {rs}, {rt}",mask:&[252,0,63,255],value:&[0,0,26,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_118,constraints:&[],},
Encoding{id:"MADDU_MM",mnemonic:"maddu",syntax:"maddu {rs}, {rt}",mask:&[252,0,255,255],value:&[0,0,219,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_119,constraints:&[],},
Encoding{id:"MADD_D32_MM",mnemonic:"madd.d",syntax:"madd.d {fd}, {fr}, {fs}, {ft}",mask:&[252,0,0,63],value:&[84,0,0,9],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_23,operands:OPERANDS_120,constraints:&[],},
Encoding{id:"MADD_DSP_MM",mnemonic:"madd",syntax:"madd {ac}, {rs}, {rt}",mask:&[252,0,63,255],value:&[0,0,10,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_118,constraints:&[],},
Encoding{id:"MADD_MM",mnemonic:"madd",syntax:"madd {rs}, {rt}",mask:&[252,0,255,255],value:&[0,0,203,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_119,constraints:&[],},
Encoding{id:"MADD_S_MM",mnemonic:"madd.s",syntax:"madd.s {fd}, {fr}, {fs}, {ft}",mask:&[252,0,0,63],value:&[84,0,0,1],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_24,operands:OPERANDS_121,constraints:&[],},
Encoding{id:"MAQ_SA_W_PHL_MM",mnemonic:"maq_sa.w.phl",syntax:"maq_sa.w.phl {ac}, {rs}, {rt}",mask:&[252,0,63,255],value:&[0,0,58,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_71,constraints:&[],},
Encoding{id:"MAQ_SA_W_PHR_MM",mnemonic:"maq_sa.w.phr",syntax:"maq_sa.w.phr {ac}, {rs}, {rt}",mask:&[252,0,63,255],value:&[0,0,42,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_71,constraints:&[],},
Encoding{id:"MAQ_S_W_PHL_MM",mnemonic:"maq_s.w.phl",syntax:"maq_s.w.phl {ac}, {rs}, {rt}",mask:&[252,0,63,255],value:&[0,0,26,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_71,constraints:&[],},
Encoding{id:"MAQ_S_W_PHR_MM",mnemonic:"maq_s.w.phr",syntax:"maq_s.w.phr {ac}, {rs}, {rt}",mask:&[252,0,63,255],value:&[0,0,10,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_71,constraints:&[],},
Encoding{id:"MAXA_D_MMR6",mnemonic:"maxa.d",syntax:"maxa.d {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,2,43],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_78,constraints:&[],},
Encoding{id:"MAXA_S_MMR6",mnemonic:"maxa.s",syntax:"maxa.s {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,0,43],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_79,constraints:&[],},
Encoding{id:"MAX_D_MMR6",mnemonic:"max.d",syntax:"max.d {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,2,11],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_78,constraints:&[],},
Encoding{id:"MAX_S_MMR6",mnemonic:"max.s",syntax:"max.s {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,0,11],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_79,constraints:&[],},
Encoding{id:"MFC0_MMR6",mnemonic:"mfc0",syntax:"mfc0 {rt}, {rs}, {sel}",mask:&[252,0,199,255],value:&[0,0,0,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_122,constraints:&[],},
Encoding{id:"MFC1_MM",mnemonic:"mfc1",syntax:"mfc1 {rt}, {fs}",mask:&[252,0,255,255],value:&[84,0,32,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_13,operands:OPERANDS_123,constraints:&[],},
Encoding{id:"MFC1_MMR6",mnemonic:"mfc1",syntax:"mfc1 {rt}, {fs}",mask:&[252,0,255,255],value:&[84,0,32,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_123,constraints:&[],},
Encoding{id:"MFC2_MMR6",mnemonic:"mfc2",syntax:"mfc2 {rt}, {impl}",mask:&[252,0,255,255],value:&[0,0,77,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_52,constraints:&[],},
Encoding{id:"MFGC0_MM",mnemonic:"mfgc0",syntax:"mfgc0 {rt}, {rs}, {sel}",mask:&[252,0,199,255],value:&[0,0,4,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_20,operands:OPERANDS_122,constraints:&[],},
Encoding{id:"MFHC0_MMR6",mnemonic:"mfhc0",syntax:"mfhc0 {rt}, {rs}, {sel}",mask:&[252,0,199,255],value:&[0,0,0,244],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_122,constraints:&[],},
Encoding{id:"MFHC1_D32_MM",mnemonic:"mfhc1",syntax:"mfhc1 {rt}, {fs}",mask:&[252,0,255,255],value:&[84,0,48,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_12,operands:OPERANDS_124,constraints:&[],},
Encoding{id:"MFHC1_D64_MM",mnemonic:"mfhc1",syntax:"mfhc1 {rt}, {fs}",mask:&[252,0,255,255],value:&[84,0,48,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_125,constraints:&[],},
Encoding{id:"MFHC2_MMR6",mnemonic:"mfhc2",syntax:"mfhc2 {rt}, {impl}",mask:&[252,0,255,255],value:&[0,0,141,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_52,constraints:&[],},
Encoding{id:"MFHGC0_MM",mnemonic:"mfhgc0",syntax:"mfhgc0 {rt}, {rs}, {sel}",mask:&[252,0,199,255],value:&[0,0,4,244],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_20,operands:OPERANDS_122,constraints:&[],},
Encoding{id:"MFHI16_MM",mnemonic:"mfhi16",syntax:"mfhi16 {rd}",mask:&[255,224],value:&[70,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_126,constraints:&[],},
Encoding{id:"MFHI_DSP_MM",mnemonic:"mfhi",syntax:"mfhi {rs}, {ac}",mask:&[255,224,63,255],value:&[0,0,0,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_127,constraints:&[],},
Encoding{id:"MFHI_MM",mnemonic:"mfhi",syntax:"mfhi {rd}",mask:&[255,224,255,255],value:&[0,0,13,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_126,constraints:&[],},
Encoding{id:"MFLO16_MM",mnemonic:"mflo16",syntax:"mflo16 {rd}",mask:&[255,224],value:&[70,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_126,constraints:&[],},
Encoding{id:"MFLO_DSP_MM",mnemonic:"mflo",syntax:"mflo {rs}, {ac}",mask:&[255,224,63,255],value:&[0,0,16,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_127,constraints:&[],},
Encoding{id:"MFLO_MM",mnemonic:"mflo",syntax:"mflo {rd}",mask:&[255,224,255,255],value:&[0,0,29,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_126,constraints:&[],},
Encoding{id:"MINA_D_MMR6",mnemonic:"mina.d",syntax:"mina.d {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,2,35],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_78,constraints:&[],},
Encoding{id:"MINA_S_MMR6",mnemonic:"mina.s",syntax:"mina.s {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,0,35],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_79,constraints:&[],},
Encoding{id:"MIN_D_MMR6",mnemonic:"min.d",syntax:"min.d {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,2,3],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_78,constraints:&[],},
Encoding{id:"MIN_S_MMR6",mnemonic:"min.s",syntax:"min.s {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,0,3],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_79,constraints:&[],},
Encoding{id:"MODSUB_MM",mnemonic:"modsub",syntax:"modsub {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,2,149],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"MODU_MMR6",mnemonic:"modu",syntax:"modu {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,1,216],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"MOD_MMR6",mnemonic:"mod",syntax:"mod {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,1,88],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"MOVE16_MM",mnemonic:"move",syntax:"move {rd}, {rs}",mask:&[252,0],value:&[12,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_55,constraints:&[],},
Encoding{id:"MOVE16_MMR6",mnemonic:"move16",syntax:"move16 {rd}, {rs}",mask:&[252,0],value:&[12,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_55,constraints:&[],},
Encoding{id:"MOVEP_MM",mnemonic:"movep",syntax:"movep {rdpair}, {rs}, {rt}",mask:&[252,1],value:&[132,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_128,constraints:&[],},
Encoding{id:"MOVEP_MMR6",mnemonic:"movep",syntax:"movep {rdpair}, {rs}, {rt}",mask:&[252,4],value:&[68,4],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_129,constraints:&[],},
Encoding{id:"MOVF_D32_MM",mnemonic:"movf.d",syntax:"movf.d {fd}, {fs}, {fcc}",mask:&[252,0,31,255],value:&[84,0,2,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_16,operands:OPERANDS_130,constraints:&[],},
Encoding{id:"MOVF_I_MM",mnemonic:"movf",syntax:"movf {rd}, {rs}, {fcc}",mask:&[252,0,31,255],value:&[84,0,1,123],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_8,operands:OPERANDS_131,constraints:&[],},
Encoding{id:"MOVF_S_MM",mnemonic:"movf.s",syntax:"movf.s {fd}, {fs}, {fcc}",mask:&[252,0,31,255],value:&[84,0,0,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_8,operands:OPERANDS_132,constraints:&[],},
Encoding{id:"MOVN_I_D32_MM",mnemonic:"movn.d",syntax:"movn.d {fd}, {fs}, {rt}",mask:&[252,0,7,255],value:&[84,0,1,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_16,operands:OPERANDS_133,constraints:&[],},
Encoding{id:"MOVN_I_MM",mnemonic:"movn",syntax:"movn {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,0,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"MOVN_I_S_MM",mnemonic:"movn.s",syntax:"movn.s {fd}, {fs}, {rt}",mask:&[252,0,7,255],value:&[84,0,0,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_8,operands:OPERANDS_134,constraints:&[],},
Encoding{id:"MOVT_D32_MM",mnemonic:"movt.d",syntax:"movt.d {fd}, {fs}, {fcc}",mask:&[252,0,31,255],value:&[84,0,2,96],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_16,operands:OPERANDS_130,constraints:&[],},
Encoding{id:"MOVT_I_MM",mnemonic:"movt",syntax:"movt {rd}, {rs}, {fcc}",mask:&[252,0,31,255],value:&[84,0,9,123],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_8,operands:OPERANDS_131,constraints:&[],},
Encoding{id:"MOVT_S_MM",mnemonic:"movt.s",syntax:"movt.s {fd}, {fs}, {fcc}",mask:&[252,0,31,255],value:&[84,0,0,96],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_8,operands:OPERANDS_132,constraints:&[],},
Encoding{id:"MOVZ_I_D32_MM",mnemonic:"movz.d",syntax:"movz.d {fd}, {fs}, {rt}",mask:&[252,0,7,255],value:&[84,0,1,120],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_16,operands:OPERANDS_133,constraints:&[],},
Encoding{id:"MOVZ_I_MM",mnemonic:"movz",syntax:"movz {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,0,88],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"MOVZ_I_S_MM",mnemonic:"movz.s",syntax:"movz.s {fd}, {fs}, {rt}",mask:&[252,0,7,255],value:&[84,0,0,120],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_8,operands:OPERANDS_134,constraints:&[],},
Encoding{id:"MSUBF_D_MMR6",mnemonic:"msubf.d",syntax:"msubf.d {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,3,248],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_78,constraints:&[],},
Encoding{id:"MSUBF_S_MMR6",mnemonic:"msubf.s",syntax:"msubf.s {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,1,248],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_79,constraints:&[],},
Encoding{id:"MSUBU_DSP_MM",mnemonic:"msubu",syntax:"msubu {ac}, {rs}, {rt}",mask:&[252,0,63,255],value:&[0,0,58,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_118,constraints:&[],},
Encoding{id:"MSUBU_MM",mnemonic:"msubu",syntax:"msubu {rs}, {rt}",mask:&[252,0,255,255],value:&[0,0,251,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_119,constraints:&[],},
Encoding{id:"MSUB_D32_MM",mnemonic:"msub.d",syntax:"msub.d {fd}, {fr}, {fs}, {ft}",mask:&[252,0,0,63],value:&[84,0,0,41],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_23,operands:OPERANDS_120,constraints:&[],},
Encoding{id:"MSUB_DSP_MM",mnemonic:"msub",syntax:"msub {ac}, {rs}, {rt}",mask:&[252,0,63,255],value:&[0,0,42,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_118,constraints:&[],},
Encoding{id:"MSUB_MM",mnemonic:"msub",syntax:"msub {rs}, {rt}",mask:&[252,0,255,255],value:&[0,0,235,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_119,constraints:&[],},
Encoding{id:"MSUB_S_MM",mnemonic:"msub.s",syntax:"msub.s {fd}, {fr}, {fs}, {ft}",mask:&[252,0,0,63],value:&[84,0,0,33],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_24,operands:OPERANDS_121,constraints:&[],},
Encoding{id:"MTC0_MMR6",mnemonic:"mtc0",syntax:"mtc0 {rt}, {rs}, {sel}",mask:&[252,0,199,255],value:&[0,0,2,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_135,constraints:&[],},
Encoding{id:"MTC1_D64_MM",mnemonic:"mtc1",syntax:"mtc1 {rt}, {fs}",mask:&[252,0,255,255],value:&[84,0,40,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_136,constraints:&[],},
Encoding{id:"MTC1_MM",mnemonic:"mtc1",syntax:"mtc1 {rt}, {fs}",mask:&[252,0,255,255],value:&[84,0,40,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_13,operands:OPERANDS_137,constraints:&[],},
Encoding{id:"MTC1_MMR6",mnemonic:"mtc1",syntax:"mtc1 {rt}, {fs}",mask:&[252,0,255,255],value:&[84,0,40,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_137,constraints:&[],},
Encoding{id:"MTC2_MMR6",mnemonic:"mtc2",syntax:"mtc2 {rt}, {impl}",mask:&[252,0,255,255],value:&[0,0,93,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_62,constraints:&[],},
Encoding{id:"MTGC0_MM",mnemonic:"mtgc0",syntax:"mtgc0 {rt}, {rs}, {sel}",mask:&[252,0,199,255],value:&[0,0,6,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_20,operands:OPERANDS_135,constraints:&[],},
Encoding{id:"MTHC0_MMR6",mnemonic:"mthc0",syntax:"mthc0 {rt}, {rs}, {sel}",mask:&[252,0,199,255],value:&[0,0,2,244],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_135,constraints:&[],},
Encoding{id:"MTHC1_D32_MM",mnemonic:"mthc1",syntax:"mthc1 {rt}, {fs}",mask:&[252,0,255,255],value:&[84,0,56,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_12,operands:OPERANDS_138,constraints:&[],},
Encoding{id:"MTHC1_D64_MM",mnemonic:"mthc1",syntax:"mthc1 {rt}, {fs}",mask:&[252,0,255,255],value:&[84,0,56,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_136,constraints:&[],},
Encoding{id:"MTHC2_MMR6",mnemonic:"mthc2",syntax:"mthc2 {rt}, {impl}",mask:&[252,0,255,255],value:&[0,0,157,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_62,constraints:&[],},
Encoding{id:"MTHGC0_MM",mnemonic:"mthgc0",syntax:"mthgc0 {rt}, {rs}, {sel}",mask:&[252,0,199,255],value:&[0,0,6,244],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_20,operands:OPERANDS_135,constraints:&[],},
Encoding{id:"MTHI_DSP_MM",mnemonic:"mthi",syntax:"mthi {rs}, {ac}",mask:&[255,224,63,255],value:&[0,0,32,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_139,constraints:&[],},
Encoding{id:"MTHI_MM",mnemonic:"mthi",syntax:"mthi {rs}",mask:&[255,224,255,255],value:&[0,0,45,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_72,constraints:&[],},
Encoding{id:"MTHLIP_MM",mnemonic:"mthlip",syntax:"mthlip {rs}, {ac}",mask:&[255,224,63,255],value:&[0,0,2,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_140,constraints:&[],},
Encoding{id:"MTLO_DSP_MM",mnemonic:"mtlo",syntax:"mtlo {rs}, {ac}",mask:&[255,224,63,255],value:&[0,0,48,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_141,constraints:&[],},
Encoding{id:"MTLO_MM",mnemonic:"mtlo",syntax:"mtlo {rs}",mask:&[255,224,255,255],value:&[0,0,61,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_72,constraints:&[],},
Encoding{id:"MUHU_MMR6",mnemonic:"muhu",syntax:"muhu {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,0,216],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"MUH_MMR6",mnemonic:"muh",syntax:"muh {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,0,88],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"MULEQ_S_W_PHL_MM",mnemonic:"muleq_s.w.phl",syntax:"muleq_s.w.phl {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,0,37],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_57,constraints:&[],},
Encoding{id:"MULEQ_S_W_PHR_MM",mnemonic:"muleq_s.w.phr",syntax:"muleq_s.w.phr {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,0,101],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_57,constraints:&[],},
Encoding{id:"MULEU_S_PH_QBL_MM",mnemonic:"muleu_s.ph.qbl",syntax:"muleu_s.ph.qbl {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,0,149],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"MULEU_S_PH_QBR_MM",mnemonic:"muleu_s.ph.qbr",syntax:"muleu_s.ph.qbr {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,0,213],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"MULQ_RS_PH_MM",mnemonic:"mulq_rs.ph",syntax:"mulq_rs.ph {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,1,21],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"MULQ_RS_W_MMR2",mnemonic:"mulq_rs.w",syntax:"mulq_rs.w {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,1,149],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"MULQ_S_PH_MMR2",mnemonic:"mulq_s.ph",syntax:"mulq_s.ph {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,1,85],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"MULQ_S_W_MMR2",mnemonic:"mulq_s.w",syntax:"mulq_s.w {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,1,213],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"MULSAQ_S_W_PH_MM",mnemonic:"mulsaq_s.w.ph",syntax:"mulsaq_s.w.ph {ac}, {rs}, {rt}",mask:&[252,0,63,255],value:&[0,0,60,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_71,constraints:&[],},
Encoding{id:"MULSA_W_PH_MMR2",mnemonic:"mulsa.w.ph",syntax:"mulsa.w.ph {ac}, {rs}, {rt}",mask:&[252,0,63,255],value:&[0,0,44,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_71,constraints:&[],},
Encoding{id:"MULTU_DSP_MM",mnemonic:"multu",syntax:"multu {ac}, {rs}, {rt}",mask:&[252,0,63,255],value:&[0,0,28,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_118,constraints:&[],},
Encoding{id:"MULT_DSP_MM",mnemonic:"mult",syntax:"mult {ac}, {rs}, {rt}",mask:&[252,0,63,255],value:&[0,0,12,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_118,constraints:&[],},
Encoding{id:"MULT_MM",mnemonic:"mult",syntax:"mult {rs}, {rt}",mask:&[252,0,255,255],value:&[0,0,139,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_119,constraints:&[],},
Encoding{id:"MULTu_MM",mnemonic:"multu",syntax:"multu {rs}, {rt}",mask:&[252,0,255,255],value:&[0,0,155,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_119,constraints:&[],},
Encoding{id:"MULU_MMR6",mnemonic:"mulu",syntax:"mulu {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,0,152],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"MUL_MM",mnemonic:"mul",syntax:"mul {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,2,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"MUL_MMR6",mnemonic:"mul",syntax:"mul {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,0,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"MUL_PH_MMR2",mnemonic:"mul.ph",syntax:"mul.ph {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,0,45],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"MUL_S_PH_MMR2",mnemonic:"mul_s.ph",syntax:"mul_s.ph {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,4,45],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"NMADD_D32_MM",mnemonic:"nmadd.d",syntax:"nmadd.d {fd}, {fr}, {fs}, {ft}",mask:&[252,0,0,63],value:&[84,0,0,10],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_25,operands:OPERANDS_120,constraints:&[],},
Encoding{id:"NMADD_S_MM",mnemonic:"nmadd.s",syntax:"nmadd.s {fd}, {fr}, {fs}, {ft}",mask:&[252,0,0,63],value:&[84,0,0,2],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_26,operands:OPERANDS_121,constraints:&[],},
Encoding{id:"NMSUB_D32_MM",mnemonic:"nmsub.d",syntax:"nmsub.d {fd}, {fr}, {fs}, {ft}",mask:&[252,0,0,63],value:&[84,0,0,42],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_25,operands:OPERANDS_120,constraints:&[],},
Encoding{id:"NMSUB_S_MM",mnemonic:"nmsub.s",syntax:"nmsub.s {fd}, {fr}, {fs}, {ft}",mask:&[252,0,0,63],value:&[84,0,0,34],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_26,operands:OPERANDS_121,constraints:&[],},
Encoding{id:"NOR_MM",mnemonic:"nor",syntax:"nor {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,2,208],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"NOR_MMR6",mnemonic:"nor",syntax:"nor {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,2,208],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"NOT16_MM",mnemonic:"not16",syntax:"not16 {rt}, {rs}",mask:&[255,192],value:&[68,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_142,constraints:&[],},
Encoding{id:"NOT16_MMR6",mnemonic:"not16",syntax:"not16 {rt}, {rs}",mask:&[252,15],value:&[68,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_143,constraints:&[],},
Encoding{id:"OR16_MM",mnemonic:"or16",syntax:"or16 {rt}, {rs}",mask:&[255,192],value:&[68,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"OR16_MMR6",mnemonic:"or16",syntax:"or16 {rt}, {rs}",mask:&[252,15],value:&[68,9],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_16,constraints:&[],},
Encoding{id:"ORI_MMR6",mnemonic:"ori",syntax:"ori {rt}, {rs}, {imm16}",mask:&[252,0,0,0],value:&[80,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_18,constraints:&[],},
Encoding{id:"OR_MM",mnemonic:"or",syntax:"or {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,2,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"OR_MMR6",mnemonic:"or",syntax:"or {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,2,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"ORi_MM",mnemonic:"ori",syntax:"ori {rt}, {rs}, {imm16}",mask:&[252,0,0,0],value:&[80,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_18,constraints:&[],},
Encoding{id:"PACKRL_PH_MM",mnemonic:"packrl.ph",syntax:"packrl.ph {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,1,173],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"PAUSE_MM",mnemonic:"pause",syntax:"pause",mask:&[255,255,255,255],value:&[0,0,40,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:&[],constraints:&[],},
Encoding{id:"PAUSE_MMR6",mnemonic:"pause",syntax:"pause",mask:&[255,255,255,255],value:&[0,0,40,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:&[],constraints:&[],},
Encoding{id:"PICK_PH_MM",mnemonic:"pick.ph",syntax:"pick.ph {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,2,45],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"PICK_QB_MM",mnemonic:"pick.qb",syntax:"pick.qb {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,1,237],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"PRECEQU_PH_QBLA_MM",mnemonic:"precequ.ph.qbla",syntax:"precequ.ph.qbla {rt}, {rs}",mask:&[252,0,255,255],value:&[0,0,115,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"PRECEQU_PH_QBL_MM",mnemonic:"precequ.ph.qbl",syntax:"precequ.ph.qbl {rt}, {rs}",mask:&[252,0,255,255],value:&[0,0,113,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"PRECEQU_PH_QBRA_MM",mnemonic:"precequ.ph.qbra",syntax:"precequ.ph.qbra {rt}, {rs}",mask:&[252,0,255,255],value:&[0,0,147,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"PRECEQU_PH_QBR_MM",mnemonic:"precequ.ph.qbr",syntax:"precequ.ph.qbr {rt}, {rs}",mask:&[252,0,255,255],value:&[0,0,145,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"PRECEQ_W_PHL_MM",mnemonic:"preceq.w.phl",syntax:"preceq.w.phl {rt}, {rs}",mask:&[252,0,255,255],value:&[0,0,81,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_144,constraints:&[],},
Encoding{id:"PRECEQ_W_PHR_MM",mnemonic:"preceq.w.phr",syntax:"preceq.w.phr {rt}, {rs}",mask:&[252,0,255,255],value:&[0,0,97,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_144,constraints:&[],},
Encoding{id:"PRECEU_PH_QBLA_MM",mnemonic:"preceu.ph.qbla",syntax:"preceu.ph.qbla {rt}, {rs}",mask:&[252,0,255,255],value:&[0,0,179,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"PRECEU_PH_QBL_MM",mnemonic:"preceu.ph.qbl",syntax:"preceu.ph.qbl {rt}, {rs}",mask:&[252,0,255,255],value:&[0,0,177,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"PRECEU_PH_QBRA_MM",mnemonic:"preceu.ph.qbra",syntax:"preceu.ph.qbra {rt}, {rs}",mask:&[252,0,255,255],value:&[0,0,211,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"PRECEU_PH_QBR_MM",mnemonic:"preceu.ph.qbr",syntax:"preceu.ph.qbr {rt}, {rs}",mask:&[252,0,255,255],value:&[0,0,209,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"PRECRQU_S_QB_PH_MM",mnemonic:"precrqu_s.qb.ph",syntax:"precrqu_s.qb.ph {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,1,109],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"PRECRQ_PH_W_MM",mnemonic:"precrq.ph.w",syntax:"precrq.ph.w {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,0,237],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_145,constraints:&[],},
Encoding{id:"PRECRQ_QB_PH_MM",mnemonic:"precrq.qb.ph",syntax:"precrq.qb.ph {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,0,173],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"PRECRQ_RS_PH_W_MM",mnemonic:"precrq_rs.ph.w",syntax:"precrq_rs.ph.w {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,1,45],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_145,constraints:&[],},
Encoding{id:"PRECR_QB_PH_MMR2",mnemonic:"precr.qb.ph",syntax:"precr.qb.ph {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,0,109],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"PRECR_SRA_PH_W_MMR2",mnemonic:"precr_sra.ph.w",syntax:"precr_sra.ph.w {rt}, {rs}, {sa}",mask:&[252,0,7,255],value:&[0,0,3,205],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_146,constraints:&[],},
Encoding{id:"PRECR_SRA_R_PH_W_MMR2",mnemonic:"precr_sra_r.ph.w",syntax:"precr_sra_r.ph.w {rt}, {rs}, {sa}",mask:&[252,0,7,255],value:&[0,0,7,205],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_146,constraints:&[],},
Encoding{id:"PREFE_MM",mnemonic:"prefe",syntax:"prefe {hint}, {addr_offset}({addr_base})",mask:&[252,0,254,0],value:&[96,0,164,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_11,operands:OPERANDS_43,constraints:&[],},
Encoding{id:"PREFX_MM",mnemonic:"prefx",syntax:"prefx {hint}, {index}({base})",mask:&[252,0,7,255],value:&[84,0,1,160],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_147,constraints:&[],},
Encoding{id:"PREF_MM",mnemonic:"pref",syntax:"pref {hint}, {addr_offset}({addr_base})",mask:&[252,0,240,0],value:&[96,0,32,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_44,constraints:&[],},
Encoding{id:"PREF_MMR6",mnemonic:"pref",syntax:"pref {hint}, {addr_offset}({addr_base})",mask:&[252,0,240,0],value:&[96,0,32,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_44,constraints:&[],},
Encoding{id:"PREPEND_MMR2",mnemonic:"prepend",syntax:"prepend {rt}, {rs}, {sa}",mask:&[252,0,7,255],value:&[0,0,2,85],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_19,constraints:&[],},
Encoding{id:"RADDU_W_QB_MM",mnemonic:"raddu.w.qb",syntax:"raddu.w.qb {rt}, {rs}",mask:&[252,0,255,255],value:&[0,0,241,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_144,constraints:&[],},
Encoding{id:"RDDSP_MM",mnemonic:"rddsp",syntax:"rddsp {rt}, {mask}",mask:&[252,0,63,255],value:&[0,0,6,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_148,constraints:&[],},
Encoding{id:"RDHWR_MM",mnemonic:"rdhwr",syntax:"rdhwr {rt}, {rd}, 0",mask:&[252,0,255,255],value:&[0,0,107,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_149,constraints:&[],},
Encoding{id:"RDHWR_MMR6",mnemonic:"rdhwr",syntax:"rdhwr {rt}, {rs}, {sel}",mask:&[252,0,199,255],value:&[0,0,1,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_150,constraints:&[],},
Encoding{id:"RDPGPR_MMR6",mnemonic:"rdpgpr",syntax:"rdpgpr {rt}, {rd}",mask:&[252,0,255,255],value:&[0,0,225,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_151,constraints:&[],},
Encoding{id:"RECIP_D32_MM",mnemonic:"recip.d",syntax:"recip.d {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,82,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_12,operands:OPERANDS_76,constraints:&[],},
Encoding{id:"RECIP_D64_MM",mnemonic:"recip.d",syntax:"recip.d {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,82,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_65,constraints:&[],},
Encoding{id:"RECIP_S_MM",mnemonic:"recip.s",syntax:"recip.s {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,18,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_13,operands:OPERANDS_49,constraints:&[],},
Encoding{id:"REPLV_PH_MM",mnemonic:"replv.ph",syntax:"replv.ph {rt}, {rs}",mask:&[252,0,255,255],value:&[0,0,3,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_152,constraints:&[],},
Encoding{id:"REPLV_QB_MM",mnemonic:"replv.qb",syntax:"replv.qb {rt}, {rs}",mask:&[252,0,255,255],value:&[0,0,19,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_152,constraints:&[],},
Encoding{id:"REPL_PH_MM",mnemonic:"repl.ph",syntax:"repl.ph {rd}, {imm}",mask:&[252,0,7,255],value:&[0,0,0,61],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_153,constraints:&[],},
Encoding{id:"REPL_QB_MM",mnemonic:"repl.qb",syntax:"repl.qb {rt}, {imm}",mask:&[252,0,31,255],value:&[0,0,5,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_154,constraints:&[],},
Encoding{id:"RINT_D_MMR6",mnemonic:"rint.d",syntax:"rint.d {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,2,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_53,constraints:&[],},
Encoding{id:"RINT_S_MMR6",mnemonic:"rint.s",syntax:"rint.s {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,0,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_54,constraints:&[],},
Encoding{id:"ROTRV_MM",mnemonic:"rotrv",syntax:"rotrv {rd}, {rt}, {rs}",mask:&[252,0,7,255],value:&[0,0,0,208],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_155,constraints:&[],},
Encoding{id:"ROTR_MM",mnemonic:"rotr",syntax:"rotr {rd}, {rt}, {shamt}",mask:&[252,0,7,255],value:&[0,0,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_156,constraints:&[],},
Encoding{id:"ROUND_L_D_MMR6",mnemonic:"round.l.d",syntax:"round.l.d {ft}, {fs}",mask:&[252,0,255,255],value:&[84,0,115,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_45,constraints:&[],},
Encoding{id:"ROUND_L_S_MMR6",mnemonic:"round.l.s",syntax:"round.l.s {ft}, {fs}",mask:&[252,0,255,255],value:&[84,0,51,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_46,constraints:&[],},
Encoding{id:"ROUND_W_D_MMR6",mnemonic:"round.w.d",syntax:"round.w.d {ft}, {fs}",mask:&[252,0,255,255],value:&[84,0,123,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_45,constraints:&[],},
Encoding{id:"ROUND_W_MM",mnemonic:"round.w.d",syntax:"round.w.d {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,123,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_12,operands:OPERANDS_48,constraints:&[],},
Encoding{id:"ROUND_W_S_MM",mnemonic:"round.w.s",syntax:"round.w.s {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,59,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_13,operands:OPERANDS_49,constraints:&[],},
Encoding{id:"ROUND_W_S_MMR6",mnemonic:"round.w.s",syntax:"round.w.s {ft}, {fs}",mask:&[252,0,255,255],value:&[84,0,59,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_50,constraints:&[],},
Encoding{id:"RSQRT_D32_MM",mnemonic:"rsqrt.d",syntax:"rsqrt.d {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,66,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_12,operands:OPERANDS_76,constraints:&[],},
Encoding{id:"RSQRT_D64_MM",mnemonic:"rsqrt.d",syntax:"rsqrt.d {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,66,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_65,constraints:&[],},
Encoding{id:"RSQRT_S_MM",mnemonic:"rsqrt.s",syntax:"rsqrt.s {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,2,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_13,operands:OPERANDS_49,constraints:&[],},
Encoding{id:"SB16_MM",mnemonic:"sb16",syntax:"sb16 {rt}, {addr_offset}({addr_base})",mask:&[252,0],value:&[136,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_157,constraints:&[],},
Encoding{id:"SB16_MM_generic_spelling",mnemonic:"sb",syntax:"sb {rt}, {addr_offset}({addr_base})",mask:&[252,0],value:&[136,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_157,constraints:&[],},
Encoding{id:"SB16_MMR6",mnemonic:"sb16",syntax:"sb16 {rt}, {addr_offset}({addr_base})",mask:&[252,0],value:&[136,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_157,constraints:&[],},
Encoding{id:"SBE_MM",mnemonic:"sbe",syntax:"sbe {rt}, {addr_offset}({addr_base})",mask:&[252,0,254,0],value:&[96,0,168,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_11,operands:OPERANDS_94,constraints:&[],},
Encoding{id:"SB_MM",mnemonic:"sb",syntax:"sb {rt}, {addr_offset}({addr_base})",mask:&[252,0,0,0],value:&[24,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_97,constraints:&[],},
Encoding{id:"SB_MMR6",mnemonic:"sb",syntax:"sb {rt}, {addr_offset}({addr_base})",mask:&[252,0,0,0],value:&[24,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_97,constraints:&[],},
Encoding{id:"SCE_MM",mnemonic:"sce",syntax:"sce {rt}, {addr_offset}({addr_base})",mask:&[252,0,254,0],value:&[96,0,172,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_11,operands:OPERANDS_94,constraints:&[],},
Encoding{id:"SC_MM",mnemonic:"sc",syntax:"sc {rt}, {addr_offset}({addr_base})",mask:&[252,0,240,0],value:&[96,0,176,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_104,constraints:&[],},
Encoding{id:"SC_MMR6",mnemonic:"sc",syntax:"sc {rt}, {addr_offset}({addr_base})",mask:&[252,0,254,0],value:&[96,0,176,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_94,constraints:&[],},
Encoding{id:"SDBBP16_MM",mnemonic:"sdbbp16",syntax:"sdbbp16 {code_}",mask:&[255,240],value:&[70,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_40,constraints:&[],},
Encoding{id:"SDBBP16_MMR6",mnemonic:"sdbbp16",syntax:"sdbbp16 {code_}",mask:&[252,63],value:&[68,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_41,constraints:&[],},
Encoding{id:"SDBBP_MM",mnemonic:"sdbbp",syntax:"sdbbp {code_}",mask:&[252,0,255,255],value:&[0,0,219,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_84,constraints:&[],},
Encoding{id:"SDBBP_MMR6",mnemonic:"sdbbp",syntax:"sdbbp {code_}",mask:&[252,0,255,255],value:&[0,0,219,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_158,constraints:&[],},
Encoding{id:"SDC1_D64_MMR6",mnemonic:"sdc1",syntax:"sdc1 {ft}, {addr_offset}({addr_base})",mask:&[252,0,0,0],value:&[184,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_15,operands:OPERANDS_98,constraints:&[],},
Encoding{id:"SDC1_MM_D32",mnemonic:"sdc1",syntax:"sdc1 {rt}, {addr_offset}({addr_base})",mask:&[252,0,0,0],value:&[184,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_12,operands:OPERANDS_99,constraints:&[],},
Encoding{id:"SDC1_MM_D64",mnemonic:"sdc1",syntax:"sdc1 {rt}, {addr_offset}({addr_base})",mask:&[252,0,0,0],value:&[184,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_100,constraints:&[],},
Encoding{id:"SDC2_MMR6",mnemonic:"sdc2",syntax:"sdc2 {rt}, {addr_offset}({addr_base})",mask:&[252,0,248,0],value:&[32,0,160,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_101,constraints:&[],},
Encoding{id:"SDIV_MM",mnemonic:"div",syntax:"div $zero, {rs}, {rt}",mask:&[252,0,255,255],value:&[0,0,171,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_119,constraints:&[],},
Encoding{id:"SEB_MM",mnemonic:"seb",syntax:"seb {rd}, {rt}",mask:&[252,0,255,255],value:&[0,0,43,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_159,constraints:&[],},
Encoding{id:"SEH_MM",mnemonic:"seh",syntax:"seh {rd}, {rt}",mask:&[252,0,255,255],value:&[0,0,59,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_159,constraints:&[],},
Encoding{id:"SELEQZ_D_MMR6",mnemonic:"seleqz.d",syntax:"seleqz.d {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,2,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_78,constraints:&[],},
Encoding{id:"SELEQZ_MMR6",mnemonic:"seleqz",syntax:"seleqz {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,1,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"SELEQZ_S_MMR6",mnemonic:"seleqz.s",syntax:"seleqz.s {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,0,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_79,constraints:&[],},
Encoding{id:"SELNEZ_D_MMR6",mnemonic:"selnez.d",syntax:"selnez.d {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,2,120],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_78,constraints:&[],},
Encoding{id:"SELNEZ_MMR6",mnemonic:"selnez",syntax:"selnez {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,1,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"SELNEZ_S_MMR6",mnemonic:"selnez.s",syntax:"selnez.s {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,0,120],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_79,constraints:&[],},
Encoding{id:"SEL_D_MMR6",mnemonic:"sel.d",syntax:"sel.d {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,2,184],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_78,constraints:&[],},
Encoding{id:"SEL_S_MMR6",mnemonic:"sel.s",syntax:"sel.s {fd}, {fs}, {ft}",mask:&[252,0,7,255],value:&[84,0,0,184],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_79,constraints:&[],},
Encoding{id:"SH16_MM",mnemonic:"sh16",syntax:"sh16 {rt}, {addr_offset}({addr_base})",mask:&[252,0],value:&[168,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_160,constraints:&[],},
Encoding{id:"SH16_MM_generic_spelling",mnemonic:"sh",syntax:"sh {rt}, {addr_offset}({addr_base})",mask:&[252,0],value:&[168,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_160,constraints:&[],},
Encoding{id:"SH16_MMR6",mnemonic:"sh16",syntax:"sh16 {rt}, {addr_offset}({addr_base})",mask:&[252,0],value:&[168,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_160,constraints:&[],},
Encoding{id:"SHE_MM",mnemonic:"she",syntax:"she {rt}, {addr_offset}({addr_base})",mask:&[252,0,254,0],value:&[96,0,170,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_11,operands:OPERANDS_94,constraints:&[],},
Encoding{id:"SHILOV_MM",mnemonic:"shilov",syntax:"shilov {ac}, {rs}",mask:&[255,224,63,255],value:&[0,0,18,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_140,constraints:&[],},
Encoding{id:"SHILO_MM",mnemonic:"shilo",syntax:"shilo {ac}, {shift}",mask:&[255,192,63,255],value:&[0,0,0,29],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_161,constraints:&[],},
Encoding{id:"SHLLV_PH_MM",mnemonic:"shllv.ph",syntax:"shllv.ph {rd}, {rt}, {rs}",mask:&[252,0,7,255],value:&[0,0,3,141],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_162,constraints:&[],},
Encoding{id:"SHLLV_QB_MM",mnemonic:"shllv.qb",syntax:"shllv.qb {rd}, {rt}, {rs}",mask:&[252,0,7,255],value:&[0,0,3,149],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_162,constraints:&[],},
Encoding{id:"SHLLV_S_PH_MM",mnemonic:"shllv_s.ph",syntax:"shllv_s.ph {rd}, {rt}, {rs}",mask:&[252,0,7,255],value:&[0,0,7,141],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_162,constraints:&[],},
Encoding{id:"SHLLV_S_W_MM",mnemonic:"shllv_s.w",syntax:"shllv_s.w {rd}, {rt}, {rs}",mask:&[252,0,7,255],value:&[0,0,3,213],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_155,constraints:&[],},
Encoding{id:"SHLL_PH_MM",mnemonic:"shll.ph",syntax:"shll.ph {rt}, {rs}, {sa}",mask:&[252,0,15,255],value:&[0,0,3,181],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_163,constraints:&[],},
Encoding{id:"SHLL_QB_MM",mnemonic:"shll.qb",syntax:"shll.qb {rt}, {rs}, {sa}",mask:&[252,0,31,255],value:&[0,0,8,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_164,constraints:&[],},
Encoding{id:"SHLL_S_PH_MM",mnemonic:"shll_s.ph",syntax:"shll_s.ph {rt}, {rs}, {sa}",mask:&[252,0,15,255],value:&[0,0,11,181],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_163,constraints:&[],},
Encoding{id:"SHLL_S_W_MM",mnemonic:"shll_s.w",syntax:"shll_s.w {rt}, {rs}, {sa}",mask:&[252,0,7,255],value:&[0,0,3,245],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_19,constraints:&[],},
Encoding{id:"SHRAV_PH_MM",mnemonic:"shrav.ph",syntax:"shrav.ph {rd}, {rt}, {rs}",mask:&[252,0,7,255],value:&[0,0,1,141],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_162,constraints:&[],},
Encoding{id:"SHRAV_QB_MMR2",mnemonic:"shrav.qb",syntax:"shrav.qb {rd}, {rt}, {rs}",mask:&[252,0,7,255],value:&[0,0,1,205],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_162,constraints:&[],},
Encoding{id:"SHRAV_R_PH_MM",mnemonic:"shrav_r.ph",syntax:"shrav_r.ph {rd}, {rt}, {rs}",mask:&[252,0,7,255],value:&[0,0,5,141],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_162,constraints:&[],},
Encoding{id:"SHRAV_R_QB_MMR2",mnemonic:"shrav_r.qb",syntax:"shrav_r.qb {rd}, {rt}, {rs}",mask:&[252,0,7,255],value:&[0,0,5,205],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_162,constraints:&[],},
Encoding{id:"SHRAV_R_W_MM",mnemonic:"shrav_r.w",syntax:"shrav_r.w {rd}, {rt}, {rs}",mask:&[252,0,7,255],value:&[0,0,2,213],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_155,constraints:&[],},
Encoding{id:"SHRA_PH_MM",mnemonic:"shra.ph",syntax:"shra.ph {rt}, {rs}, {sa}",mask:&[252,0,15,255],value:&[0,0,3,53],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_163,constraints:&[],},
Encoding{id:"SHRA_QB_MMR2",mnemonic:"shra.qb",syntax:"shra.qb {rt}, {rs}, {sa}",mask:&[252,0,31,255],value:&[0,0,1,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_164,constraints:&[],},
Encoding{id:"SHRA_R_PH_MM",mnemonic:"shra_r.ph",syntax:"shra_r.ph {rt}, {rs}, {sa}",mask:&[252,0,15,255],value:&[0,0,7,53],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_163,constraints:&[],},
Encoding{id:"SHRA_R_QB_MMR2",mnemonic:"shra_r.qb",syntax:"shra_r.qb {rt}, {rs}, {sa}",mask:&[252,0,31,255],value:&[0,0,17,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_164,constraints:&[],},
Encoding{id:"SHRA_R_W_MM",mnemonic:"shra_r.w",syntax:"shra_r.w {rt}, {rs}, {sa}",mask:&[252,0,7,255],value:&[0,0,2,245],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_19,constraints:&[],},
Encoding{id:"SHRLV_PH_MMR2",mnemonic:"shrlv.ph",syntax:"shrlv.ph {rd}, {rt}, {rs}",mask:&[252,0,7,255],value:&[0,0,3,21],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_162,constraints:&[],},
Encoding{id:"SHRLV_QB_MM",mnemonic:"shrlv.qb",syntax:"shrlv.qb {rd}, {rt}, {rs}",mask:&[252,0,7,255],value:&[0,0,3,85],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_162,constraints:&[],},
Encoding{id:"SHRL_PH_MMR2",mnemonic:"shrl.ph",syntax:"shrl.ph {rt}, {rs}, {sa}",mask:&[252,0,15,255],value:&[0,0,3,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_163,constraints:&[],},
Encoding{id:"SHRL_QB_MM",mnemonic:"shrl.qb",syntax:"shrl.qb {rt}, {rs}, {sa}",mask:&[252,0,31,255],value:&[0,0,24,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_164,constraints:&[],},
Encoding{id:"SH_MM",mnemonic:"sh",syntax:"sh {rt}, {addr_offset}({addr_base})",mask:&[252,0,0,0],value:&[56,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_97,constraints:&[],},
Encoding{id:"SH_MMR6",mnemonic:"sh",syntax:"sh {rt}, {addr_offset}({addr_base})",mask:&[252,0,0,0],value:&[56,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_97,constraints:&[],},
Encoding{id:"SIGRIE_MMR6",mnemonic:"sigrie",syntax:"sigrie {code_}",mask:&[255,192,0,63],value:&[0,0,0,63],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_165,constraints:&[],},
Encoding{id:"SLL16_MM",mnemonic:"sll16",syntax:"sll16 {rd}, {rt}, {shamt}",mask:&[252,1],value:&[36,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_166,constraints:&[],},
Encoding{id:"SLL16_MMR6",mnemonic:"sll16",syntax:"sll16 {rd}, {rt}, {shamt}",mask:&[252,1],value:&[36,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_166,constraints:&[],},
Encoding{id:"SLLV_MM",mnemonic:"sllv",syntax:"sllv {rd}, {rt}, {rs}",mask:&[252,0,7,255],value:&[0,0,0,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_155,constraints:&[],},
Encoding{id:"SLL_MM",mnemonic:"sll",syntax:"sll {rd}, {rt}, {shamt}",mask:&[252,0,7,255],value:&[0,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_156,constraints:&[],},
Encoding{id:"SLL_MMR6",mnemonic:"sll",syntax:"sll {rd}, {rt}, {shamt}",mask:&[252,0,7,255],value:&[0,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_156,constraints:&[],},
Encoding{id:"SLT_MM",mnemonic:"slt",syntax:"slt {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,3,80],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"SLTi_MM",mnemonic:"slti",syntax:"slti {rt}, {rs}, {imm16}",mask:&[252,0,0,0],value:&[144,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"SLTiu_MM",mnemonic:"sltiu",syntax:"sltiu {rt}, {rs}, {imm16}",mask:&[252,0,0,0],value:&[176,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"SLTu_MM",mnemonic:"sltu",syntax:"sltu {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,3,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"SRAV_MM",mnemonic:"srav",syntax:"srav {rd}, {rt}, {rs}",mask:&[252,0,7,255],value:&[0,0,0,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_155,constraints:&[],},
Encoding{id:"SRA_MM",mnemonic:"sra",syntax:"sra {rd}, {rt}, {shamt}",mask:&[252,0,7,255],value:&[0,0,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_156,constraints:&[],},
Encoding{id:"SRL16_MM",mnemonic:"srl16",syntax:"srl16 {rd}, {rt}, {shamt}",mask:&[252,1],value:&[36,1],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_166,constraints:&[],},
Encoding{id:"SRL16_MMR6",mnemonic:"srl16",syntax:"srl16 {rd}, {rt}, {shamt}",mask:&[252,1],value:&[36,1],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_166,constraints:&[],},
Encoding{id:"SRLV_MM",mnemonic:"srlv",syntax:"srlv {rd}, {rt}, {rs}",mask:&[252,0,7,255],value:&[0,0,0,80],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_155,constraints:&[],},
Encoding{id:"SRL_MM",mnemonic:"srl",syntax:"srl {rd}, {rt}, {shamt}",mask:&[252,0,7,255],value:&[0,0,0,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_156,constraints:&[],},
Encoding{id:"SSNOP_MM",mnemonic:"ssnop",syntax:"ssnop",mask:&[255,255,255,255],value:&[0,0,8,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:&[],constraints:&[],},
Encoding{id:"SSNOP_MMR6",mnemonic:"ssnop",syntax:"ssnop",mask:&[255,255,255,255],value:&[0,0,8,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:&[],constraints:&[],},
Encoding{id:"SUBQH_PH_MMR2",mnemonic:"subqh.ph",syntax:"subqh.ph {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,2,77],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"SUBQH_R_PH_MMR2",mnemonic:"subqh_r.ph",syntax:"subqh_r.ph {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,6,77],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"SUBQH_R_W_MMR2",mnemonic:"subqh_r.w",syntax:"subqh_r.w {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,6,141],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"SUBQH_W_MMR2",mnemonic:"subqh.w",syntax:"subqh.w {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,2,141],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"SUBQ_PH_MM",mnemonic:"subq.ph",syntax:"subq.ph {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,2,13],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"SUBQ_S_PH_MM",mnemonic:"subq_s.ph",syntax:"subq_s.ph {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,6,13],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"SUBQ_S_W_MM",mnemonic:"subq_s.w",syntax:"subq_s.w {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,3,69],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"SUBU16_MM",mnemonic:"subu16",syntax:"subu16 {rd}, {rs}, {rt}",mask:&[252,1],value:&[4,1],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_11,constraints:&[],},
Encoding{id:"SUBU16_MMR6",mnemonic:"subu16",syntax:"subu16 {rd}, {rs}, {rt}",mask:&[252,1],value:&[4,1],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_12,constraints:&[],},
Encoding{id:"SUBUH_QB_MMR2",mnemonic:"subuh.qb",syntax:"subuh.qb {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,3,77],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"SUBUH_R_QB_MMR2",mnemonic:"subuh_r.qb",syntax:"subuh_r.qb {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,7,77],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"SUBU_MMR6",mnemonic:"subu",syntax:"subu {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,1,208],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"SUBU_PH_MMR2",mnemonic:"subu.ph",syntax:"subu.ph {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,3,13],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"SUBU_QB_MM",mnemonic:"subu.qb",syntax:"subu.qb {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,2,205],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"SUBU_S_PH_MMR2",mnemonic:"subu_s.ph",syntax:"subu_s.ph {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,7,13],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"SUBU_S_QB_MM",mnemonic:"subu_s.qb",syntax:"subu_s.qb {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,6,205],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"SUB_MM",mnemonic:"sub",syntax:"sub {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,1,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"SUB_MMR6",mnemonic:"sub",syntax:"sub {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,1,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"SUBu_MM",mnemonic:"subu",syntax:"subu {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,1,208],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"SUXC1_MM",mnemonic:"suxc1",syntax:"suxc1 {fs}, {index}({base})",mask:&[252,0,7,255],value:&[84,0,1,136],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_17,operands:OPERANDS_167,constraints:&[],},
Encoding{id:"SW16_MM",mnemonic:"sw16",syntax:"sw16 {rt}, {addr_offset}({addr_base})",mask:&[252,0],value:&[232,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_168,constraints:&[],},
Encoding{id:"SW16_MM_generic_spelling",mnemonic:"sw",syntax:"sw {rt}, {addr_offset}({addr_base})",mask:&[252,0],value:&[232,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_168,constraints:&[],},
Encoding{id:"SW16_MMR6",mnemonic:"sw16",syntax:"sw16 {rt}, {addr_offset}({addr_base})",mask:&[252,0],value:&[232,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_168,constraints:&[],},
Encoding{id:"SWC1_MM",mnemonic:"swc1",syntax:"swc1 {rt}, {addr_offset}({addr_base})",mask:&[252,0,0,0],value:&[152,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_13,operands:OPERANDS_110,constraints:&[],},
Encoding{id:"SWC2_MMR6",mnemonic:"swc2",syntax:"swc2 {rt}, {addr_offset}({addr_base})",mask:&[252,0,248,0],value:&[32,0,128,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_101,constraints:&[],},
Encoding{id:"SWDSP_MM",mnemonic:"sw",syntax:"sw {rt}, {addr_offset}({addr_base})",mask:&[252,0,0,0],value:&[248,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_111,constraints:&[],},
Encoding{id:"SWE_MM",mnemonic:"swe",syntax:"swe {rt}, {addr_offset}({addr_base})",mask:&[252,0,254,0],value:&[96,0,174,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_11,operands:OPERANDS_94,constraints:&[],},
Encoding{id:"SWLE_MM",mnemonic:"swle",syntax:"swle {rt}, {addr_offset}({addr_base})",mask:&[252,0,254,0],value:&[96,0,160,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_22,operands:OPERANDS_94,constraints:&[],},
Encoding{id:"SWL_MM",mnemonic:"swl",syntax:"swl {rt}, {addr_offset}({addr_base})",mask:&[252,0,240,0],value:&[96,0,128,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_104,constraints:&[],},
Encoding{id:"SWM16_MM",mnemonic:"swm16",syntax:"swm16 {rt}, {addr_offset}($sp)",mask:&[255,192],value:&[69,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_113,constraints:&[],},
Encoding{id:"SWM16_MMR6",mnemonic:"swm16",syntax:"swm16 {rt}, {addr_offset}($sp)",mask:&[252,15],value:&[68,10],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_114,constraints:&[],},
Encoding{id:"SWM32_MM",mnemonic:"swm32",syntax:"swm32 {rt}, {addr_offset}({addr_base})",mask:&[252,0,240,0],value:&[32,0,208,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_115,constraints:&[],},
Encoding{id:"SWP_MM",mnemonic:"swp",syntax:"swp {rt}, {addr_offset}({addr_base})",mask:&[252,0,240,0],value:&[32,0,144,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_104,constraints:&[],},
Encoding{id:"SWRE_MM",mnemonic:"swre",syntax:"swre {rt}, {addr_offset}({addr_base})",mask:&[252,0,254,0],value:&[96,0,162,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_22,operands:OPERANDS_94,constraints:&[],},
Encoding{id:"SWR_MM",mnemonic:"swr",syntax:"swr {rt}, {addr_offset}({addr_base})",mask:&[252,0,240,0],value:&[96,0,144,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_104,constraints:&[],},
Encoding{id:"SWSP_MM",mnemonic:"swsp",syntax:"swsp {rt}, {offset_offset}($sp)",mask:&[252,0],value:&[200,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_116,constraints:&[],},
Encoding{id:"SWSP_MMR6",mnemonic:"sw",syntax:"sw {rt}, {offset_offset}($sp)",mask:&[252,0],value:&[200,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_116,constraints:&[],},
Encoding{id:"SWXC1_MM",mnemonic:"swxc1",syntax:"swxc1 {fs}, {index}({base})",mask:&[252,0,7,255],value:&[84,0,0,136],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_8,operands:OPERANDS_169,constraints:&[],},
Encoding{id:"SW_MM",mnemonic:"sw",syntax:"sw {rt}, {addr_offset}({addr_base})",mask:&[252,0,0,0],value:&[248,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_97,constraints:&[],},
Encoding{id:"SW_MMR6",mnemonic:"sw",syntax:"sw {rt}, {addr_offset}({addr_base})",mask:&[252,0,0,0],value:&[248,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_97,constraints:&[],},
Encoding{id:"SYNCI_MM",mnemonic:"synci",syntax:"synci {addr_offset}({addr_base})",mask:&[255,224,0,0],value:&[66,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_170,constraints:&[],},
Encoding{id:"SYNCI_MMR6",mnemonic:"synci",syntax:"synci {addr_offset}({addr_base})",mask:&[255,224,0,0],value:&[65,128,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_170,constraints:&[],},
Encoding{id:"SYNC_MM",mnemonic:"sync",syntax:"sync {stype}",mask:&[255,224,255,255],value:&[0,0,107,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_171,constraints:&[],},
Encoding{id:"SYNC_MMR6",mnemonic:"sync",syntax:"sync {stype}",mask:&[255,224,255,255],value:&[0,0,107,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_171,constraints:&[],},
Encoding{id:"SYSCALL_MM",mnemonic:"syscall",syntax:"syscall {code_}",mask:&[252,0,255,255],value:&[0,0,139,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_84,constraints:&[],},
Encoding{id:"TEQI_MM",mnemonic:"teqi",syntax:"teqi {rs}, {imm16}",mask:&[255,224,0,0],value:&[65,192,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_172,constraints:&[],},
Encoding{id:"TEQ_MM",mnemonic:"teq",syntax:"teq {rs}, {rt}, {code_}",mask:&[252,0,15,255],value:&[0,0,0,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_173,constraints:&[],},
Encoding{id:"TGEIU_MM",mnemonic:"tgeiu",syntax:"tgeiu {rs}, {imm16}",mask:&[255,224,0,0],value:&[65,96,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_172,constraints:&[],},
Encoding{id:"TGEI_MM",mnemonic:"tgei",syntax:"tgei {rs}, {imm16}",mask:&[255,224,0,0],value:&[65,32,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_172,constraints:&[],},
Encoding{id:"TGEU_MM",mnemonic:"tgeu",syntax:"tgeu {rs}, {rt}, {code_}",mask:&[252,0,15,255],value:&[0,0,4,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_173,constraints:&[],},
Encoding{id:"TGE_MM",mnemonic:"tge",syntax:"tge {rs}, {rt}, {code_}",mask:&[252,0,15,255],value:&[0,0,2,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_173,constraints:&[],},
Encoding{id:"TLBGINVF_MM",mnemonic:"tlbginvf",syntax:"tlbginvf",mask:&[255,255,255,255],value:&[0,0,81,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_20,operands:&[],constraints:&[],},
Encoding{id:"TLBGINV_MM",mnemonic:"tlbginv",syntax:"tlbginv",mask:&[255,255,255,255],value:&[0,0,65,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_20,operands:&[],constraints:&[],},
Encoding{id:"TLBGP_MM",mnemonic:"tlbgp",syntax:"tlbgp",mask:&[255,255,255,255],value:&[0,0,1,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_20,operands:&[],constraints:&[],},
Encoding{id:"TLBGR_MM",mnemonic:"tlbgr",syntax:"tlbgr",mask:&[255,255,255,255],value:&[0,0,17,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_20,operands:&[],constraints:&[],},
Encoding{id:"TLBGWI_MM",mnemonic:"tlbgwi",syntax:"tlbgwi",mask:&[255,255,255,255],value:&[0,0,33,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_20,operands:&[],constraints:&[],},
Encoding{id:"TLBGWR_MM",mnemonic:"tlbgwr",syntax:"tlbgwr",mask:&[255,255,255,255],value:&[0,0,49,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_20,operands:&[],constraints:&[],},
Encoding{id:"TLBINVF_MMR6",mnemonic:"tlbinvf",syntax:"tlbinvf",mask:&[255,255,255,255],value:&[0,0,83,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:&[],constraints:&[],},
Encoding{id:"TLBINV_MMR6",mnemonic:"tlbinv",syntax:"tlbinv",mask:&[255,255,255,255],value:&[0,0,67,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:&[],constraints:&[],},
Encoding{id:"TLBP_MM",mnemonic:"tlbp",syntax:"tlbp",mask:&[255,255,255,255],value:&[0,0,3,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:&[],constraints:&[],},
Encoding{id:"TLBR_MM",mnemonic:"tlbr",syntax:"tlbr",mask:&[255,255,255,255],value:&[0,0,19,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:&[],constraints:&[],},
Encoding{id:"TLBWI_MM",mnemonic:"tlbwi",syntax:"tlbwi",mask:&[255,255,255,255],value:&[0,0,35,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:&[],constraints:&[],},
Encoding{id:"TLBWR_MM",mnemonic:"tlbwr",syntax:"tlbwr",mask:&[255,255,255,255],value:&[0,0,51,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:&[],constraints:&[],},
Encoding{id:"TLTIU_MM",mnemonic:"tltiu",syntax:"tltiu {rs}, {imm16}",mask:&[255,224,0,0],value:&[65,64,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_172,constraints:&[],},
Encoding{id:"TLTI_MM",mnemonic:"tlti",syntax:"tlti {rs}, {imm16}",mask:&[255,224,0,0],value:&[65,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_172,constraints:&[],},
Encoding{id:"TLTU_MM",mnemonic:"tltu",syntax:"tltu {rs}, {rt}, {code_}",mask:&[252,0,15,255],value:&[0,0,10,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_173,constraints:&[],},
Encoding{id:"TLT_MM",mnemonic:"tlt",syntax:"tlt {rs}, {rt}, {code_}",mask:&[252,0,15,255],value:&[0,0,8,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_173,constraints:&[],},
Encoding{id:"TNEI_MM",mnemonic:"tnei",syntax:"tnei {rs}, {imm16}",mask:&[255,224,0,0],value:&[65,128,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_172,constraints:&[],},
Encoding{id:"TNE_MM",mnemonic:"tne",syntax:"tne {rs}, {rt}, {code_}",mask:&[252,0,15,255],value:&[0,0,12,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_173,constraints:&[],},
Encoding{id:"TRUNC_L_D_MMR6",mnemonic:"trunc.l.d",syntax:"trunc.l.d {ft}, {fs}",mask:&[252,0,255,255],value:&[84,0,99,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_45,constraints:&[],},
Encoding{id:"TRUNC_L_S_MMR6",mnemonic:"trunc.l.s",syntax:"trunc.l.s {ft}, {fs}",mask:&[252,0,255,255],value:&[84,0,35,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_46,constraints:&[],},
Encoding{id:"TRUNC_W_D_MMR6",mnemonic:"trunc.w.d",syntax:"trunc.w.d {ft}, {fs}",mask:&[252,0,255,255],value:&[84,0,107,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_174,constraints:&[],},
Encoding{id:"TRUNC_W_MM",mnemonic:"trunc.w.d",syntax:"trunc.w.d {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,107,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_12,operands:OPERANDS_48,constraints:&[],},
Encoding{id:"TRUNC_W_S_MM",mnemonic:"trunc.w.s",syntax:"trunc.w.s {fd}, {fs}",mask:&[252,0,255,255],value:&[84,0,43,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_13,operands:OPERANDS_49,constraints:&[],},
Encoding{id:"TRUNC_W_S_MMR6",mnemonic:"trunc.w.s",syntax:"trunc.w.s {ft}, {fs}",mask:&[252,0,255,255],value:&[84,0,43,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_50,constraints:&[],},
Encoding{id:"UDIV_MM",mnemonic:"divu",syntax:"divu $zero, {rs}, {rt}",mask:&[252,0,255,255],value:&[0,0,187,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_119,constraints:&[],},
Encoding{id:"WAIT_MM",mnemonic:"wait",syntax:"wait {code_}",mask:&[252,0,255,255],value:&[0,0,147,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_84,constraints:&[],},
Encoding{id:"WAIT_MMR6",mnemonic:"wait",syntax:"wait {code_}",mask:&[252,0,255,255],value:&[0,0,147,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_84,constraints:&[],},
Encoding{id:"WRDSP_MM",mnemonic:"wrdsp",syntax:"wrdsp {rt}, {mask}",mask:&[252,0,63,255],value:&[0,0,22,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_148,constraints:&[],},
Encoding{id:"WRPGPR_MMR6",mnemonic:"wrpgpr",syntax:"wrpgpr {rt}, {rs}",mask:&[252,0,255,255],value:&[0,0,241,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"WSBH_MM",mnemonic:"wsbh",syntax:"wsbh {rd}, {rt}",mask:&[252,0,255,255],value:&[0,0,123,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_159,constraints:&[],},
Encoding{id:"WSBH_MMR6",mnemonic:"wsbh",syntax:"wsbh {rt}, {rs}",mask:&[252,0,255,255],value:&[0,0,123,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"XOR16_MM",mnemonic:"xor16",syntax:"xor16 {rt}, {rs}",mask:&[255,192],value:&[68,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"XOR16_MMR6",mnemonic:"xor16",syntax:"xor16 {rt}, {rs}",mask:&[252,15],value:&[68,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_16,constraints:&[],},
Encoding{id:"XORI_MMR6",mnemonic:"xori",syntax:"xori {rt}, {rs}, {imm16}",mask:&[252,0,0,0],value:&[112,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_18,constraints:&[],},
Encoding{id:"XOR_MM",mnemonic:"xor",syntax:"xor {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,3,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"XOR_MMR6",mnemonic:"xor",syntax:"xor {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,3,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"XORi_MM",mnemonic:"xori",syntax:"xori {rt}, {rs}, {imm16}",mask:&[252,0,0,0],value:&[112,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_18,constraints:&[],},
Encoding{id:"anonymous_16086",mnemonic:"wait",syntax:"wait",mask:&[255,255,255,255],value:&[0,0,147,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_27,operands:&[],constraints:&[],},
Encoding{id:"anonymous_16087",mnemonic:"nop",syntax:"nop",mask:&[255,255,255,255],value:&[0,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_27,operands:&[],constraints:&[],},
Encoding{id:"anonymous_16088",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[12,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_28,operands:&[],constraints:&[],},
Encoding{id:"anonymous_16089",mnemonic:"ei",syntax:"ei",mask:&[255,255,255,255],value:&[0,0,87,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_27,operands:&[],constraints:&[],},
Encoding{id:"anonymous_16090",mnemonic:"di",syntax:"di",mask:&[255,255,255,255],value:&[0,0,71,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_27,operands:&[],constraints:&[],},
Encoding{id:"anonymous_16091",mnemonic:"neg",syntax:"neg {rt}, {rs}",mask:&[252,31,7,255],value:&[0,0,1,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_29,operands:OPERANDS_56,constraints:&[],},
Encoding{id:"anonymous_16092",mnemonic:"neg",syntax:"neg {rt}",mask:&[252,31,7,255],value:&[0,0,1,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_29,operands:OPERANDS_175,constraints:&[],},
Encoding{id:"anonymous_16093",mnemonic:"negu",syntax:"negu {rt}, {rs}",mask:&[252,31,7,255],value:&[0,0,1,208],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_29,operands:OPERANDS_56,constraints:&[],},
Encoding{id:"anonymous_16094",mnemonic:"negu",syntax:"negu {rt}",mask:&[252,31,7,255],value:&[0,0,1,208],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_29,operands:OPERANDS_175,constraints:&[],},
Encoding{id:"anonymous_16095",mnemonic:"teq",syntax:"teq {rs}, {rt}",mask:&[252,0,255,255],value:&[0,0,0,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_27,operands:OPERANDS_119,constraints:&[],},
Encoding{id:"anonymous_16096",mnemonic:"tge",syntax:"tge {rs}, {rt}",mask:&[252,0,255,255],value:&[0,0,2,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_27,operands:OPERANDS_119,constraints:&[],},
Encoding{id:"anonymous_16097",mnemonic:"tgeu",syntax:"tgeu {rs}, {rt}",mask:&[252,0,255,255],value:&[0,0,4,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_27,operands:OPERANDS_119,constraints:&[],},
Encoding{id:"anonymous_16098",mnemonic:"tlt",syntax:"tlt {rs}, {rt}",mask:&[252,0,255,255],value:&[0,0,8,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_27,operands:OPERANDS_119,constraints:&[],},
Encoding{id:"anonymous_16099",mnemonic:"tltu",syntax:"tltu {rs}, {rt}",mask:&[252,0,255,255],value:&[0,0,10,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_27,operands:OPERANDS_119,constraints:&[],},
Encoding{id:"anonymous_16100",mnemonic:"tne",syntax:"tne {rs}, {rt}",mask:&[252,0,255,255],value:&[0,0,12,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_27,operands:OPERANDS_119,constraints:&[],},
Encoding{id:"anonymous_16101",mnemonic:"sgt",syntax:"sgt {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,3,80],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_27,operands:OPERANDS_176,constraints:&[],},
Encoding{id:"anonymous_16102",mnemonic:"sgt",syntax:"sgt {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,3,80],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_27,operands:OPERANDS_177,constraints:&[],},
Encoding{id:"anonymous_16103",mnemonic:"sgtu",syntax:"sgtu {rd}, {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,3,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_27,operands:OPERANDS_176,constraints:&[],},
Encoding{id:"anonymous_16104",mnemonic:"sgtu",syntax:"sgtu {rs}, {rt}",mask:&[252,0,7,255],value:&[0,0,3,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_27,operands:OPERANDS_177,constraints:&[],},
Encoding{id:"anonymous_16105",mnemonic:"sll",syntax:"sll {rd}, {rt}, {rs}",mask:&[252,0,7,255],value:&[0,0,0,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_27,operands:OPERANDS_155,constraints:&[],},
Encoding{id:"anonymous_16106",mnemonic:"sra",syntax:"sra {rd}, {rt}, {rs}",mask:&[252,0,7,255],value:&[0,0,0,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_27,operands:OPERANDS_155,constraints:&[],},
Encoding{id:"anonymous_16107",mnemonic:"srl",syntax:"srl {rd}, {rt}, {rs}",mask:&[252,0,7,255],value:&[0,0,0,80],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_27,operands:OPERANDS_155,constraints:&[],},
Encoding{id:"anonymous_16108",mnemonic:"sll",syntax:"sll {rd}, {rt}",mask:&[252,0,7,255],value:&[0,0,0,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_27,operands:OPERANDS_178,constraints:&[],},
Encoding{id:"anonymous_16109",mnemonic:"sra",syntax:"sra {rd}, {rt}",mask:&[252,0,7,255],value:&[0,0,0,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_27,operands:OPERANDS_178,constraints:&[],},
Encoding{id:"anonymous_16110",mnemonic:"srl",syntax:"srl {rd}, {rt}",mask:&[252,0,7,255],value:&[0,0,0,80],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_27,operands:OPERANDS_178,constraints:&[],},
Encoding{id:"anonymous_16111",mnemonic:"sll",syntax:"sll {rd}, {shamt}",mask:&[252,0,7,255],value:&[0,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_27,operands:OPERANDS_179,constraints:&[],},
Encoding{id:"anonymous_16112",mnemonic:"sra",syntax:"sra {rd}, {shamt}",mask:&[252,0,7,255],value:&[0,0,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_27,operands:OPERANDS_179,constraints:&[],},
Encoding{id:"anonymous_16113",mnemonic:"srl",syntax:"srl {rd}, {shamt}",mask:&[252,0,7,255],value:&[0,0,0,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_27,operands:OPERANDS_179,constraints:&[],},
Encoding{id:"anonymous_16114",mnemonic:"rotr",syntax:"rotr {rt}, {imm}",mask:&[252,0,7,255],value:&[0,0,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_27,operands:OPERANDS_180,constraints:&[],},
Encoding{id:"anonymous_16115",mnemonic:"syscall",syntax:"syscall",mask:&[255,255,255,255],value:&[0,0,139,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_27,operands:&[],constraints:&[],},
Encoding{id:"anonymous_16116",mnemonic:"sync",syntax:"sync",mask:&[255,255,255,255],value:&[0,0,107,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_27,operands:&[],constraints:&[],},
Encoding{id:"anonymous_16118",mnemonic:"add",syntax:"add {rs}, {rt}, {imm}",mask:&[252,0,0,0],value:&[16,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_28,operands:OPERANDS_181,constraints:&[],},
Encoding{id:"anonymous_16119",mnemonic:"add",syntax:"add {rs}, {imm}",mask:&[252,0,0,0],value:&[16,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_28,operands:OPERANDS_182,constraints:&[],},
Encoding{id:"anonymous_16121",mnemonic:"addu",syntax:"addu {rs}, {rt}, {imm}",mask:&[252,0,0,0],value:&[48,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_28,operands:OPERANDS_181,constraints:&[],},
Encoding{id:"anonymous_16122",mnemonic:"addu",syntax:"addu {rs}, {imm}",mask:&[252,0,0,0],value:&[48,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_28,operands:OPERANDS_182,constraints:&[],},
Encoding{id:"anonymous_16124",mnemonic:"and",syntax:"and {rs}, {rt}, {imm}",mask:&[252,0,0,0],value:&[208,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_28,operands:OPERANDS_183,constraints:&[],},
Encoding{id:"anonymous_16125",mnemonic:"and",syntax:"and {rs}, {imm}",mask:&[252,0,0,0],value:&[208,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_28,operands:OPERANDS_184,constraints:&[],},
Encoding{id:"anonymous_16127",mnemonic:"or",syntax:"or {rs}, {rt}, {imm}",mask:&[252,0,0,0],value:&[80,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_28,operands:OPERANDS_183,constraints:&[],},
Encoding{id:"anonymous_16128",mnemonic:"or",syntax:"or {rs}, {imm}",mask:&[252,0,0,0],value:&[80,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_28,operands:OPERANDS_184,constraints:&[],},
Encoding{id:"anonymous_16130",mnemonic:"xor",syntax:"xor {rs}, {rt}, {imm}",mask:&[252,0,0,0],value:&[112,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_28,operands:OPERANDS_183,constraints:&[],},
Encoding{id:"anonymous_16131",mnemonic:"xor",syntax:"xor {rs}, {imm}",mask:&[252,0,0,0],value:&[112,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_28,operands:OPERANDS_184,constraints:&[],},
Encoding{id:"anonymous_16133",mnemonic:"slt",syntax:"slt {rs}, {rt}, {imm}",mask:&[252,0,0,0],value:&[144,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_27,operands:OPERANDS_181,constraints:&[],},
Encoding{id:"anonymous_16134",mnemonic:"slt",syntax:"slt {rs}, {imm}",mask:&[252,0,0,0],value:&[144,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_27,operands:OPERANDS_182,constraints:&[],},
Encoding{id:"anonymous_16136",mnemonic:"sltu",syntax:"sltu {rs}, {rt}, {imm}",mask:&[252,0,0,0],value:&[176,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_27,operands:OPERANDS_181,constraints:&[],},
Encoding{id:"anonymous_16137",mnemonic:"sltu",syntax:"sltu {rs}, {imm}",mask:&[252,0,0,0],value:&[176,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_27,operands:OPERANDS_182,constraints:&[],},
Encoding{id:"anonymous_16138",mnemonic:"not",syntax:"not {rt}, {rs}",mask:&[255,224,7,255],value:&[0,0,2,208],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_29,operands:OPERANDS_185,constraints:&[],},
Encoding{id:"anonymous_16139",mnemonic:"not",syntax:"not {rt}",mask:&[255,224,7,255],value:&[0,0,2,208],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_29,operands:OPERANDS_186,constraints:&[],},
Encoding{id:"anonymous_16140",mnemonic:"bnez",syntax:"bnez {rs},{offset}",mask:&[255,224,0,0],value:&[180,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:1,features:FEATURES_28,operands:OPERANDS_30,constraints:&[],},
Encoding{id:"anonymous_16141",mnemonic:"beqz",syntax:"beqz {rs},{offset}",mask:&[255,224,0,0],value:&[148,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:1,features:FEATURES_28,operands:OPERANDS_30,constraints:&[],},
Encoding{id:"anonymous_16142",mnemonic:"seh",syntax:"seh {rd}",mask:&[252,0,255,255],value:&[0,0,59,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_27,operands:OPERANDS_187,constraints:&[],},
Encoding{id:"anonymous_16143",mnemonic:"seb",syntax:"seb {rd}",mask:&[252,0,255,255],value:&[0,0,43,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_27,operands:OPERANDS_187,constraints:&[],},
Encoding{id:"anonymous_16144",mnemonic:"break",syntax:"break",mask:&[255,255,255,255],value:&[0,0,0,7],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_27,operands:&[],constraints:&[],},
Encoding{id:"anonymous_16145",mnemonic:"break",syntax:"break {imm}",mask:&[252,0,255,255],value:&[0,0,0,7],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_27,operands:OPERANDS_188,constraints:&[],},
Encoding{id:"anonymous_16146",mnemonic:"bal",syntax:"bal {offset}",mask:&[255,255,0,0],value:&[64,96,0,0],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:1,features:FEATURES_29,operands:OPERANDS_39,constraints:&[],},
Encoding{id:"anonymous_16147",mnemonic:"j",syntax:"j {rs}",mask:&[255,224,255,255],value:&[0,0,15,60],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:1,features:FEATURES_29,operands:OPERANDS_72,constraints:&[],},
Encoding{id:"anonymous_16148",mnemonic:"rdhwr",syntax:"rdhwr {rt}, {rs}",mask:&[252,0,255,255],value:&[0,0,107,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_29,operands:OPERANDS_189,constraints:&[],},
Encoding{id:"anonymous_16149",mnemonic:"hypcall",syntax:"hypcall",mask:&[255,255,255,255],value:&[0,0,195,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_30,operands:&[],constraints:&[],},
Encoding{id:"anonymous_16150",mnemonic:"mfgc0",syntax:"mfgc0 {rt}, {rs}",mask:&[252,0,255,255],value:&[0,0,4,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_30,operands:OPERANDS_190,constraints:&[],},
Encoding{id:"anonymous_16151",mnemonic:"mfhgc0",syntax:"mfhgc0 {rt}, {rs}",mask:&[252,0,255,255],value:&[0,0,4,244],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_30,operands:OPERANDS_190,constraints:&[],},
Encoding{id:"anonymous_16152",mnemonic:"mtgc0",syntax:"mtgc0 {rt}, {rs}",mask:&[252,0,255,255],value:&[0,0,6,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_30,operands:OPERANDS_191,constraints:&[],},
Encoding{id:"anonymous_16153",mnemonic:"mthgc0",syntax:"mthgc0 {rt}, {rs}",mask:&[252,0,255,255],value:&[0,0,6,244],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_30,operands:OPERANDS_191,constraints:&[],},
Encoding{id:"anonymous_16154",mnemonic:"sw",syntax:"sw {rt}, {offset_offset}($sp)",mask:&[252,0],value:&[200,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_28,operands:OPERANDS_116,constraints:&[],},
Encoding{id:"anonymous_16155",mnemonic:"c.f.s",syntax:"c.f.s {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,0,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_31,operands:OPERANDS_192,constraints:&[],},
Encoding{id:"anonymous_16156",mnemonic:"c.un.s",syntax:"c.un.s {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,0,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_31,operands:OPERANDS_192,constraints:&[],},
Encoding{id:"anonymous_16157",mnemonic:"c.eq.s",syntax:"c.eq.s {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,0,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_31,operands:OPERANDS_192,constraints:&[],},
Encoding{id:"anonymous_16158",mnemonic:"c.ueq.s",syntax:"c.ueq.s {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,0,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_31,operands:OPERANDS_192,constraints:&[],},
Encoding{id:"anonymous_16159",mnemonic:"c.olt.s",syntax:"c.olt.s {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,1,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_31,operands:OPERANDS_192,constraints:&[],},
Encoding{id:"anonymous_16160",mnemonic:"c.ult.s",syntax:"c.ult.s {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,1,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_31,operands:OPERANDS_192,constraints:&[],},
Encoding{id:"anonymous_16161",mnemonic:"c.ole.s",syntax:"c.ole.s {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,1,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_31,operands:OPERANDS_192,constraints:&[],},
Encoding{id:"anonymous_16162",mnemonic:"c.ule.s",syntax:"c.ule.s {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,1,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_31,operands:OPERANDS_192,constraints:&[],},
Encoding{id:"anonymous_16163",mnemonic:"c.sf.s",syntax:"c.sf.s {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,2,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_31,operands:OPERANDS_192,constraints:&[],},
Encoding{id:"anonymous_16164",mnemonic:"c.ngle.s",syntax:"c.ngle.s {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,2,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_31,operands:OPERANDS_192,constraints:&[],},
Encoding{id:"anonymous_16165",mnemonic:"c.seq.s",syntax:"c.seq.s {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,2,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_31,operands:OPERANDS_192,constraints:&[],},
Encoding{id:"anonymous_16166",mnemonic:"c.ngl.s",syntax:"c.ngl.s {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,2,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_31,operands:OPERANDS_192,constraints:&[],},
Encoding{id:"anonymous_16167",mnemonic:"c.lt.s",syntax:"c.lt.s {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,3,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_31,operands:OPERANDS_192,constraints:&[],},
Encoding{id:"anonymous_16168",mnemonic:"c.nge.s",syntax:"c.nge.s {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,3,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_31,operands:OPERANDS_192,constraints:&[],},
Encoding{id:"anonymous_16169",mnemonic:"c.le.s",syntax:"c.le.s {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,3,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_31,operands:OPERANDS_192,constraints:&[],},
Encoding{id:"anonymous_16170",mnemonic:"c.ngt.s",syntax:"c.ngt.s {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,3,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_31,operands:OPERANDS_192,constraints:&[],},
Encoding{id:"anonymous_16171",mnemonic:"c.f.d",syntax:"c.f.d {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,4,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_32,operands:OPERANDS_193,constraints:&[],},
Encoding{id:"anonymous_16172",mnemonic:"c.un.d",syntax:"c.un.d {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,4,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_32,operands:OPERANDS_193,constraints:&[],},
Encoding{id:"anonymous_16173",mnemonic:"c.eq.d",syntax:"c.eq.d {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,4,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_32,operands:OPERANDS_193,constraints:&[],},
Encoding{id:"anonymous_16174",mnemonic:"c.ueq.d",syntax:"c.ueq.d {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,4,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_32,operands:OPERANDS_193,constraints:&[],},
Encoding{id:"anonymous_16175",mnemonic:"c.olt.d",syntax:"c.olt.d {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,5,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_32,operands:OPERANDS_193,constraints:&[],},
Encoding{id:"anonymous_16176",mnemonic:"c.ult.d",syntax:"c.ult.d {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,5,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_32,operands:OPERANDS_193,constraints:&[],},
Encoding{id:"anonymous_16177",mnemonic:"c.ole.d",syntax:"c.ole.d {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,5,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_32,operands:OPERANDS_193,constraints:&[],},
Encoding{id:"anonymous_16178",mnemonic:"c.ule.d",syntax:"c.ule.d {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,5,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_32,operands:OPERANDS_193,constraints:&[],},
Encoding{id:"anonymous_16179",mnemonic:"c.sf.d",syntax:"c.sf.d {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,6,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_32,operands:OPERANDS_193,constraints:&[],},
Encoding{id:"anonymous_16180",mnemonic:"c.ngle.d",syntax:"c.ngle.d {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,6,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_32,operands:OPERANDS_193,constraints:&[],},
Encoding{id:"anonymous_16181",mnemonic:"c.seq.d",syntax:"c.seq.d {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,6,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_32,operands:OPERANDS_193,constraints:&[],},
Encoding{id:"anonymous_16182",mnemonic:"c.ngl.d",syntax:"c.ngl.d {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,6,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_32,operands:OPERANDS_193,constraints:&[],},
Encoding{id:"anonymous_16183",mnemonic:"c.lt.d",syntax:"c.lt.d {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,7,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_32,operands:OPERANDS_193,constraints:&[],},
Encoding{id:"anonymous_16184",mnemonic:"c.nge.d",syntax:"c.nge.d {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,7,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_32,operands:OPERANDS_193,constraints:&[],},
Encoding{id:"anonymous_16185",mnemonic:"c.le.d",syntax:"c.le.d {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,7,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_32,operands:OPERANDS_193,constraints:&[],},
Encoding{id:"anonymous_16186",mnemonic:"c.ngt.d",syntax:"c.ngt.d {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,7,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_32,operands:OPERANDS_193,constraints:&[],},
Encoding{id:"anonymous_16187",mnemonic:"c.f.d",syntax:"c.f.d {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,4,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_33,operands:OPERANDS_194,constraints:&[],},
Encoding{id:"anonymous_16188",mnemonic:"c.un.d",syntax:"c.un.d {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,4,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_33,operands:OPERANDS_194,constraints:&[],},
Encoding{id:"anonymous_16189",mnemonic:"c.eq.d",syntax:"c.eq.d {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,4,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_33,operands:OPERANDS_194,constraints:&[],},
Encoding{id:"anonymous_16190",mnemonic:"c.ueq.d",syntax:"c.ueq.d {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,4,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_33,operands:OPERANDS_194,constraints:&[],},
Encoding{id:"anonymous_16191",mnemonic:"c.olt.d",syntax:"c.olt.d {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,5,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_33,operands:OPERANDS_194,constraints:&[],},
Encoding{id:"anonymous_16192",mnemonic:"c.ult.d",syntax:"c.ult.d {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,5,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_33,operands:OPERANDS_194,constraints:&[],},
Encoding{id:"anonymous_16193",mnemonic:"c.ole.d",syntax:"c.ole.d {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,5,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_33,operands:OPERANDS_194,constraints:&[],},
Encoding{id:"anonymous_16194",mnemonic:"c.ule.d",syntax:"c.ule.d {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,5,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_33,operands:OPERANDS_194,constraints:&[],},
Encoding{id:"anonymous_16195",mnemonic:"c.sf.d",syntax:"c.sf.d {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,6,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_33,operands:OPERANDS_194,constraints:&[],},
Encoding{id:"anonymous_16196",mnemonic:"c.ngle.d",syntax:"c.ngle.d {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,6,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_33,operands:OPERANDS_194,constraints:&[],},
Encoding{id:"anonymous_16197",mnemonic:"c.seq.d",syntax:"c.seq.d {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,6,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_33,operands:OPERANDS_194,constraints:&[],},
Encoding{id:"anonymous_16198",mnemonic:"c.ngl.d",syntax:"c.ngl.d {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,6,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_33,operands:OPERANDS_194,constraints:&[],},
Encoding{id:"anonymous_16199",mnemonic:"c.lt.d",syntax:"c.lt.d {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,7,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_33,operands:OPERANDS_194,constraints:&[],},
Encoding{id:"anonymous_16200",mnemonic:"c.nge.d",syntax:"c.nge.d {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,7,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_33,operands:OPERANDS_194,constraints:&[],},
Encoding{id:"anonymous_16201",mnemonic:"c.le.d",syntax:"c.le.d {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,7,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_33,operands:OPERANDS_194,constraints:&[],},
Encoding{id:"anonymous_16202",mnemonic:"c.ngt.d",syntax:"c.ngt.d {fs}, {ft}",mask:&[252,0,255,255],value:&[84,0,7,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_33,operands:OPERANDS_194,constraints:&[],},
Encoding{id:"anonymous_16204",mnemonic:"bc1t",syntax:"bc1t {offset}",mask:&[255,255,0,0],value:&[67,160,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:1,features:FEATURES_31,operands:OPERANDS_39,constraints:&[],},
Encoding{id:"anonymous_16205",mnemonic:"bc1f",syntax:"bc1f {offset}",mask:&[255,255,0,0],value:&[67,128,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:1,features:FEATURES_31,operands:OPERANDS_39,constraints:&[],},
Encoding{id:"anonymous_16260",mnemonic:"ei",syntax:"ei",mask:&[255,255,255,255],value:&[0,0,87,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_34,operands:&[],constraints:&[],},
Encoding{id:"anonymous_16261",mnemonic:"di",syntax:"di",mask:&[255,255,255,255],value:&[0,0,71,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_34,operands:&[],constraints:&[],},
Encoding{id:"anonymous_16262",mnemonic:"nop",syntax:"nop",mask:&[255,255,255,255],value:&[0,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_34,operands:&[],constraints:&[],},
Encoding{id:"anonymous_16263",mnemonic:"sync",syntax:"sync",mask:&[255,255,255,255],value:&[0,0,107,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_34,operands:&[],constraints:&[],},
Encoding{id:"anonymous_16264",mnemonic:"sdbbp",syntax:"sdbbp",mask:&[255,255,255,255],value:&[0,0,219,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_34,operands:&[],constraints:&[],},
Encoding{id:"anonymous_16265",mnemonic:"sigrie",syntax:"sigrie",mask:&[255,255,255,255],value:&[0,0,0,63],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_34,operands:&[],constraints:&[],},
Encoding{id:"anonymous_16266",mnemonic:"rdhwr",syntax:"rdhwr {rt}, {rs}",mask:&[252,0,255,255],value:&[0,0,1,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_34,operands:OPERANDS_189,constraints:&[],},
Encoding{id:"anonymous_16267",mnemonic:"mtc0",syntax:"mtc0 {rt}, {rs}",mask:&[252,0,255,255],value:&[0,0,2,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_34,operands:OPERANDS_191,constraints:&[],},
Encoding{id:"anonymous_16268",mnemonic:"mthc0",syntax:"mthc0 {rt}, {rs}",mask:&[252,0,255,255],value:&[0,0,2,244],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_34,operands:OPERANDS_191,constraints:&[],},
Encoding{id:"anonymous_16269",mnemonic:"mfc0",syntax:"mfc0 {rt}, {rs}",mask:&[252,0,255,255],value:&[0,0,0,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_34,operands:OPERANDS_190,constraints:&[],},
Encoding{id:"anonymous_16270",mnemonic:"mfhc0",syntax:"mfhc0 {rt}, {rs}",mask:&[252,0,255,255],value:&[0,0,0,244],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_34,operands:OPERANDS_190,constraints:&[],},
Encoding{id:"anonymous_16271",mnemonic:"jalrc.hb",syntax:"jalrc.hb {rs}",mask:&[255,224,255,255],value:&[3,224,31,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_34,operands:OPERANDS_72,constraints:&[],},
Encoding{id:"anonymous_16272",mnemonic:"jal",syntax:"jal {offset}",mask:&[252,0,0,0],value:&[180,0,0,0],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_34,operands:OPERANDS_22,constraints:&[],},
Encoding{id:"anonymous_16273",mnemonic:"dvp",syntax:"dvp",mask:&[255,255,255,255],value:&[0,0,25,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_34,operands:&[],constraints:&[],},
Encoding{id:"anonymous_16274",mnemonic:"evp",syntax:"evp",mask:&[255,255,255,255],value:&[0,0,57,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_34,operands:&[],constraints:&[],},
Encoding{id:"anonymous_16275",mnemonic:"jalrc",syntax:"jalrc {rs}",mask:&[255,224,255,255],value:&[3,224,15,60],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_34,operands:OPERANDS_72,constraints:&[],},
Encoding{id:"anonymous_16276",mnemonic:"and",syntax:"and {rs}, {rt}, {imm}",mask:&[252,0,0,0],value:&[208,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_34,operands:OPERANDS_183,constraints:&[],},
Encoding{id:"anonymous_16277",mnemonic:"and",syntax:"and {rs}, {imm}",mask:&[252,0,0,0],value:&[208,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_34,operands:OPERANDS_184,constraints:&[],},
Encoding{id:"anonymous_16278",mnemonic:"or",syntax:"or {rs}, {rt}, {imm}",mask:&[252,0,0,0],value:&[80,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_34,operands:OPERANDS_183,constraints:&[],},
Encoding{id:"anonymous_16279",mnemonic:"or",syntax:"or {rs}, {imm}",mask:&[252,0,0,0],value:&[80,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_34,operands:OPERANDS_184,constraints:&[],},
Encoding{id:"anonymous_16280",mnemonic:"xor",syntax:"xor {rs}, {rt}, {imm}",mask:&[252,0,0,0],value:&[112,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_34,operands:OPERANDS_183,constraints:&[],},
Encoding{id:"anonymous_16281",mnemonic:"xor",syntax:"xor {rs}, {imm}",mask:&[252,0,0,0],value:&[112,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_34,operands:OPERANDS_184,constraints:&[],},
Encoding{id:"anonymous_16282",mnemonic:"not",syntax:"not {rt}, {rs}",mask:&[255,224,7,255],value:&[0,0,2,208],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_34,operands:OPERANDS_185,constraints:&[],},
Encoding{id:"anonymous_16283",mnemonic:"not",syntax:"not {rt}",mask:&[255,224,7,255],value:&[0,0,2,208],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_34,operands:OPERANDS_186,constraints:&[],},
Encoding{id:"anonymous_16284",mnemonic:"lapc",syntax:"lapc {rd}, {imm}",mask:&[252,24,0,0],value:&[120,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_34,operands:OPERANDS_195,constraints:&[],},
Encoding{id:"anonymous_16285",mnemonic:"neg",syntax:"neg {rt}, {rs}",mask:&[252,31,7,255],value:&[0,0,1,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_34,operands:OPERANDS_56,constraints:&[],},
Encoding{id:"anonymous_16286",mnemonic:"neg",syntax:"neg {rt}",mask:&[252,31,7,255],value:&[0,0,1,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_34,operands:OPERANDS_175,constraints:&[],},
Encoding{id:"anonymous_16287",mnemonic:"negu",syntax:"negu {rt}, {rs}",mask:&[252,31,7,255],value:&[0,0,1,208],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_34,operands:OPERANDS_56,constraints:&[],},
Encoding{id:"anonymous_16288",mnemonic:"negu",syntax:"negu {rt}",mask:&[252,31,7,255],value:&[0,0,1,208],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_34,operands:OPERANDS_175,constraints:&[],},
Encoding{id:"anonymous_16289",mnemonic:"beqz16",syntax:"beqz16 {rs}, {offset}",mask:&[252,0],value:&[140,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_34,operands:OPERANDS_28,constraints:&[],},
Encoding{id:"anonymous_16290",mnemonic:"bnez16",syntax:"bnez16 {rs}, {offset}",mask:&[252,0],value:&[172,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_34,operands:OPERANDS_28,constraints:&[],},
Encoding{id:"anonymous_16291",mnemonic:"b16",syntax:"b16 {offset}",mask:&[252,0],value:&[204,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_35,operands:OPERANDS_21,constraints:&[],},
Encoding{id:"anonymous_16344",mnemonic:"wrdsp",syntax:"wrdsp {rt}",mask:&[252,31,255,255],value:&[0,7,214,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_36,operands:OPERANDS_196,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0015",mnemonic:"move",syntax:"move {op1}, {op2}",mask:&[255,224,7,255],value:&[88,0,1,80],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_197,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0279",mnemonic:"dadd",syntax:"dadd {op1}, {op2}, {op3}",mask:&[252,0,7,255],value:&[88,0,1,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_198,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0281",mnemonic:"daddi",syntax:"daddi {op1}, {op2}, {op3}",mask:&[252,0,0,63],value:&[88,0,0,28],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_199,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0283",mnemonic:"daddiu",syntax:"daddiu {op1}, {op2}, {op3}",mask:&[252,0,0,0],value:&[92,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_200,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0284",mnemonic:"daddu",syntax:"daddu {op1}, {op2}, {op3}",mask:&[252,0,7,255],value:&[88,0,1,80],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_198,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0286",mnemonic:"dclo",syntax:"dclo {op1}, {op2}",mask:&[252,0,255,255],value:&[88,0,75,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_201,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0287",mnemonic:"dclz",syntax:"dclz {op1}, {op2}",mask:&[252,0,255,255],value:&[88,0,91,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_201,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0289",mnemonic:"dext",syntax:"dext {op1}, {op2}, {op3}, {op4}",mask:&[252,0,0,63],value:&[88,0,0,44],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_202,constraints:CONSTRAINTS_5,},
Encoding{id:"GNU_MICRO64_ROW_0290",mnemonic:"dext",syntax:"dext {op1}, {op2}, {op3}, {op4}",mask:&[252,0,0,63],value:&[88,0,0,36],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_203,constraints:CONSTRAINTS_5,},
Encoding{id:"GNU_MICRO64_ROW_0291",mnemonic:"dext",syntax:"dext {op1}, {op2}, {op3}, {op4}",mask:&[252,0,0,63],value:&[88,0,0,20],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_204,constraints:CONSTRAINTS_5,},
Encoding{id:"GNU_MICRO64_ROW_0292",mnemonic:"dextm",syntax:"dextm {op1}, {op2}, {op3}, {op4}",mask:&[252,0,0,63],value:&[88,0,0,36],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_203,constraints:CONSTRAINTS_5,},
Encoding{id:"GNU_MICRO64_ROW_0293",mnemonic:"dextu",syntax:"dextu {op1}, {op2}, {op3}, {op4}",mask:&[252,0,0,63],value:&[88,0,0,20],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_204,constraints:CONSTRAINTS_5,},
Encoding{id:"GNU_MICRO64_ROW_0294",mnemonic:"ddiv",syntax:"ddiv $0, {op2}, {op3}",mask:&[252,0,255,255],value:&[88,0,171,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_205,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0295",mnemonic:"ddiv",syntax:"ddiv $0, {op2}",mask:&[252,31,255,255],value:&[88,0,171,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_206,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0298",mnemonic:"ddivu",syntax:"ddivu $0, {op2}, {op3}",mask:&[252,0,255,255],value:&[88,0,187,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_205,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0299",mnemonic:"ddivu",syntax:"ddivu $0, {op2}",mask:&[252,31,255,255],value:&[88,0,187,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_206,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0304",mnemonic:"dins",syntax:"dins {op1}, {op2}, {op3}, {op4}",mask:&[252,0,0,63],value:&[88,0,0,12],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:1,delay_slots:0,features:FEATURES_37,operands:OPERANDS_207,constraints:CONSTRAINTS_6,},
Encoding{id:"GNU_MICRO64_ROW_0305",mnemonic:"dins",syntax:"dins {op1}, {op2}, {op3}, {op4}",mask:&[252,0,0,63],value:&[88,0,0,4],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:1,delay_slots:0,features:FEATURES_37,operands:OPERANDS_208,constraints:CONSTRAINTS_5,},
Encoding{id:"GNU_MICRO64_ROW_0306",mnemonic:"dins",syntax:"dins {op1}, {op2}, {op3}, {op4}",mask:&[252,0,0,63],value:&[88,0,0,52],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:1,delay_slots:0,features:FEATURES_37,operands:OPERANDS_209,constraints:CONSTRAINTS_5,},
Encoding{id:"GNU_MICRO64_ROW_0307",mnemonic:"dinsm",syntax:"dinsm {op1}, {op2}, {op3}, {op4}",mask:&[252,0,0,63],value:&[88,0,0,4],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:1,delay_slots:0,features:FEATURES_37,operands:OPERANDS_208,constraints:CONSTRAINTS_5,},
Encoding{id:"GNU_MICRO64_ROW_0308",mnemonic:"dinsu",syntax:"dinsu {op1}, {op2}, {op3}, {op4}",mask:&[252,0,0,63],value:&[88,0,0,52],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:1,delay_slots:0,features:FEATURES_37,operands:OPERANDS_209,constraints:CONSTRAINTS_5,},
Encoding{id:"GNU_MICRO64_ROW_0321",mnemonic:"dli",syntax:"dli {op1}, {op2}",mask:&[252,31,0,0],value:&[48,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_210,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0322",mnemonic:"dli",syntax:"dli {op1}, {op2}",mask:&[252,31,0,0],value:&[80,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_211,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0324",mnemonic:"dmfc0",syntax:"dmfc0 {op1}, {op2}",mask:&[252,0,255,255],value:&[88,0,0,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_212,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0325",mnemonic:"dmfc0",syntax:"dmfc0 {op1}, {op2}, {op3}",mask:&[252,0,199,255],value:&[88,0,0,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_213,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0326",mnemonic:"dmfc1",syntax:"dmfc1 {op1}, {op2}",mask:&[252,0,255,255],value:&[84,0,36,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_214,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0327",mnemonic:"dmfc1",syntax:"dmfc1 {op1}, {op2}",mask:&[252,0,255,255],value:&[84,0,36,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_212,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0328",mnemonic:"dmfc2",syntax:"dmfc2 {op1}, {op2}",mask:&[252,0,255,255],value:&[0,0,109,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_212,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0329",mnemonic:"dmfgc0",syntax:"dmfgc0 {op1}, {op2}",mask:&[252,0,255,255],value:&[88,0,4,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_38,operands:OPERANDS_212,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0330",mnemonic:"dmfgc0",syntax:"dmfgc0 {op1}, {op2}, {op3}",mask:&[252,0,199,255],value:&[88,0,4,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_38,operands:OPERANDS_213,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0333",mnemonic:"dmtc0",syntax:"dmtc0 {op1}, {op2}",mask:&[252,0,255,255],value:&[88,0,2,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_212,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0334",mnemonic:"dmtc0",syntax:"dmtc0 {op1}, {op2}, {op3}",mask:&[252,0,199,255],value:&[88,0,2,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_213,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0335",mnemonic:"dmtc1",syntax:"dmtc1 {op1}, {op2}",mask:&[252,0,255,255],value:&[84,0,44,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_214,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0336",mnemonic:"dmtc1",syntax:"dmtc1 {op1}, {op2}",mask:&[252,0,255,255],value:&[84,0,44,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_212,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0337",mnemonic:"dmtc2",syntax:"dmtc2 {op1}, {op2}",mask:&[252,0,255,255],value:&[0,0,125,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_212,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0338",mnemonic:"dmtgc0",syntax:"dmtgc0 {op1}, {op2}",mask:&[252,0,255,255],value:&[88,0,6,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_38,operands:OPERANDS_212,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0339",mnemonic:"dmtgc0",syntax:"dmtgc0 {op1}, {op2}, {op3}",mask:&[252,0,199,255],value:&[88,0,6,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_38,operands:OPERANDS_213,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0346",mnemonic:"dmult",syntax:"dmult {op1}, {op2}",mask:&[252,0,255,255],value:&[88,0,139,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_215,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0347",mnemonic:"dmultu",syntax:"dmultu {op1}, {op2}",mask:&[252,0,255,255],value:&[88,0,155,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_215,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0348",mnemonic:"dneg",syntax:"dneg {op1}, {op2}",mask:&[252,31,7,255],value:&[88,0,1,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_216,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0349",mnemonic:"dnegu",syntax:"dnegu {op1}, {op2}",mask:&[252,31,7,255],value:&[88,0,1,208],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_216,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0350",mnemonic:"drem",syntax:"drem $0, {op2}, {op3}",mask:&[252,0,255,255],value:&[88,0,171,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_205,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0353",mnemonic:"dremu",syntax:"dremu $0, {op2}, {op3}",mask:&[252,0,255,255],value:&[88,0,187,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_205,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0360",mnemonic:"dror",syntax:"dror {op1}, {op2}, {op3}",mask:&[252,0,7,255],value:&[88,0,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_217,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0361",mnemonic:"drorv",syntax:"drorv {op1}, {op2}, {op3}",mask:&[252,0,7,255],value:&[88,0,0,208],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_218,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0362",mnemonic:"dror32",syntax:"dror32 {op1}, {op2}, {op3}",mask:&[252,0,7,255],value:&[88,0,0,200],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_217,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0367",mnemonic:"drotrv",syntax:"drotrv {op1}, {op2}, {op3}",mask:&[252,0,7,255],value:&[88,0,0,208],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_218,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0368",mnemonic:"drotr32",syntax:"drotr32 {op1}, {op2}, {op3}",mask:&[252,0,7,255],value:&[88,0,0,200],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_217,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0369",mnemonic:"dsbh",syntax:"dsbh {op1}, {op2}",mask:&[252,0,255,255],value:&[88,0,123,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_201,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0370",mnemonic:"dshd",syntax:"dshd {op1}, {op2}",mask:&[252,0,255,255],value:&[88,0,251,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_201,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0371",mnemonic:"dsllv",syntax:"dsllv {op1}, {op2}, {op3}",mask:&[252,0,7,255],value:&[88,0,0,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_218,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0372",mnemonic:"dsll32",syntax:"dsll32 {op1}, {op2}, {op3}",mask:&[252,0,7,255],value:&[88,0,0,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_217,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0373",mnemonic:"dsll",syntax:"dsll {op1}, {op2}, {op3}",mask:&[252,0,7,255],value:&[88,0,0,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_218,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0374",mnemonic:"dsll",syntax:"dsll {op1}, {op2}, {op3}",mask:&[252,0,7,255],value:&[88,0,0,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_219,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0375",mnemonic:"dsll",syntax:"dsll {op1}, {op2}, {op3}",mask:&[252,0,7,255],value:&[88,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_217,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0376",mnemonic:"dsrav",syntax:"dsrav {op1}, {op2}, {op3}",mask:&[252,0,7,255],value:&[88,0,0,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_218,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0377",mnemonic:"dsra32",syntax:"dsra32 {op1}, {op2}, {op3}",mask:&[252,0,7,255],value:&[88,0,0,136],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_217,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0378",mnemonic:"dsra",syntax:"dsra {op1}, {op2}, {op3}",mask:&[252,0,7,255],value:&[88,0,0,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_218,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0379",mnemonic:"dsra",syntax:"dsra {op1}, {op2}, {op3}",mask:&[252,0,7,255],value:&[88,0,0,136],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_219,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0380",mnemonic:"dsra",syntax:"dsra {op1}, {op2}, {op3}",mask:&[252,0,7,255],value:&[88,0,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_217,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0381",mnemonic:"dsrlv",syntax:"dsrlv {op1}, {op2}, {op3}",mask:&[252,0,7,255],value:&[88,0,0,80],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_218,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0382",mnemonic:"dsrl32",syntax:"dsrl32 {op1}, {op2}, {op3}",mask:&[252,0,7,255],value:&[88,0,0,72],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_217,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0383",mnemonic:"dsrl",syntax:"dsrl {op1}, {op2}, {op3}",mask:&[252,0,7,255],value:&[88,0,0,80],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_218,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0384",mnemonic:"dsrl",syntax:"dsrl {op1}, {op2}, {op3}",mask:&[252,0,7,255],value:&[88,0,0,72],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_219,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0385",mnemonic:"dsrl",syntax:"dsrl {op1}, {op2}, {op3}",mask:&[252,0,7,255],value:&[88,0,0,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_217,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0386",mnemonic:"dsub",syntax:"dsub {op1}, {op2}, {op3}",mask:&[252,0,7,255],value:&[88,0,1,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_198,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0388",mnemonic:"dsubu",syntax:"dsubu {op1}, {op2}, {op3}",mask:&[252,0,7,255],value:&[88,0,1,208],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_198,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0452",mnemonic:"ld",syntax:"ld {op1}, {op2}({op3})",mask:&[252,0,0,0],value:&[220,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_220,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0461",mnemonic:"ldl",syntax:"ldl {op1}, {op2}({op3})",mask:&[252,0,240,0],value:&[96,0,64,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_221,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0463",mnemonic:"ldm",syntax:"ldm {op1}, {op2}({op3})",mask:&[252,0,240,0],value:&[32,0,112,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_222,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0465",mnemonic:"ldp",syntax:"ldp {op1}, {op2}({op3})",mask:&[252,0,240,0],value:&[32,0,64,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_221,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0467",mnemonic:"ldr",syntax:"ldr {op1}, {op2}({op3})",mask:&[252,0,240,0],value:&[96,0,80,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_221,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0481",mnemonic:"lld",syntax:"lld {op1}, {op2}({op3})",mask:&[252,0,240,0],value:&[96,0,112,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_221,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0509",mnemonic:"lwu",syntax:"lwu {op1}, {op2}({op3})",mask:&[252,0,240,0],value:&[96,0,224,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_221,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0696",mnemonic:"scd",syntax:"scd {op1}, {op2}({op3})",mask:&[252,0,240,0],value:&[96,0,240,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_221,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0699",mnemonic:"sd",syntax:"sd {op1}, {op2}({op3})",mask:&[252,0,0,0],value:&[216,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_220,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0712",mnemonic:"sdl",syntax:"sdl {op1}, {op2}({op3})",mask:&[252,0,240,0],value:&[96,0,192,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_221,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0714",mnemonic:"sdm",syntax:"sdm {op1}, {op2}({op3})",mask:&[252,0,240,0],value:&[32,0,240,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_222,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0716",mnemonic:"sdp",syntax:"sdp {op1}, {op2}({op3})",mask:&[252,0,240,0],value:&[32,0,192,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_221,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_0718",mnemonic:"sdr",syntax:"sdr {op1}, {op2}({op3})",mask:&[252,0,240,0],value:&[96,0,208,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_37,operands:OPERANDS_221,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_1426",mnemonic:"fill.d",syntax:"fill.d {op1}, {op2}",mask:&[255,255,0,63],value:&[91,3,0,46],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_39,operands:OPERANDS_223,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_1442",mnemonic:"copy_s.d",syntax:"copy_s.d {op1}, {op2}[{op3}]",mask:&[255,254,0,63],value:&[88,184,0,22],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_39,operands:OPERANDS_224,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_1446",mnemonic:"copy_u.d",syntax:"copy_u.d {op1}, {op2}[{op3}]",mask:&[255,254,0,63],value:&[88,248,0,22],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_39,operands:OPERANDS_224,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_1450",mnemonic:"insert.d",syntax:"insert.d {op1}[{op2}], {op3}",mask:&[255,254,0,63],value:&[89,56,0,22],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_39,operands:OPERANDS_225,constraints:&[],},
Encoding{id:"GNU_MICRO64_ROW_1585",mnemonic:"dlsa",syntax:"dlsa {op1}, {op2}, {op3}, {op4}",mask:&[252,0,7,63],value:&[88,0,0,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,value_flags:0,delay_slots:0,features:FEATURES_39,operands:OPERANDS_226,constraints:&[],},
];
pub const MAX_OPERANDS: usize = 4;
static ENCODING_IDS: &[(&str,usize)] = &[
("ABSQ_S_PH_MM",0),
("ABSQ_S_QB_MMR2",1),
("ABSQ_S_W_MM",2),
("ADDIUPC_MM",3),
("ADDIUPC_MMR6",4),
("ADDIUR1SP_MM",5),
("ADDIUR2_MM",6),
("ADDIUS5_MM",7),
("ADDIUSP_MM",8),
("ADDIU_MMR6",9),
("ADDQH_PH_MMR2",10),
("ADDQH_R_PH_MMR2",11),
("ADDQH_R_W_MMR2",12),
("ADDQH_W_MMR2",13),
("ADDQ_PH_MM",14),
("ADDQ_S_PH_MM",15),
("ADDQ_S_W_MM",16),
("ADDSC_MM",17),
("ADDU16_MM",18),
("ADDU16_MMR6",19),
("ADDUH_QB_MMR2",20),
("ADDUH_R_QB_MMR2",21),
("ADDU_MMR6",22),
("ADDU_PH_MMR2",23),
("ADDU_QB_MM",24),
("ADDU_S_PH_MMR2",25),
("ADDU_S_QB_MM",26),
("ADDWC_MM",27),
("ADD_MM",28),
("ADD_MMR6",29),
("ADDi_MM",30),
("ADDiu_MM",31),
("ADDu_MM",32),
("ALIGN_MMR6",33),
("ALUIPC_MMR6",34),
("AND16_MM",35),
("AND16_MMR6",36),
("ANDI16_MM",37),
("ANDI16_MMR6",38),
("ANDI_MMR6",39),
("AND_MM",40),
("AND_MMR6",41),
("ANDi_MM",42),
("APPEND_MMR2",43),
("AUIPC_MMR6",44),
("AUI_MMR6",45),
("B16_MM",46),
("BALC_MMR6",47),
("BALIGN_MMR2",48),
("BC16_MMR6",49),
("BC1EQZC_MMR6",50),
("BC1F_MM",51),
("BC1NEZC_MMR6",52),
("BC1T_MM",53),
("BC2EQZC_MMR6",54),
("BC2NEZC_MMR6",55),
("BC_MMR6",56),
("BEQC_MMR6",57),
("BEQC_MMR6_commuted",58),
("BEQZ16_MM",59),
("BEQZALC_MMR6",60),
("BEQZC16_MMR6",61),
("BEQZC_MM",62),
("BEQZC_MMR6",63),
("BEQ_MM",64),
("BGEC_MMR6",65),
("BGEUC_MMR6",66),
("BGEZALC_MMR6",67),
("BGEZALS_MM",68),
("BGEZAL_MM",69),
("BGEZC_MMR6",70),
("BGEZ_MM",71),
("BGTZALC_MMR6",72),
("BGTZC_MMR6",73),
("BGTZ_MM",74),
("BITREV_MM",75),
("BITSWAP_MMR6",76),
("BLEZALC_MMR6",77),
("BLEZC_MMR6",78),
("BLEZ_MM",79),
("BLTC_MMR6",80),
("BLTUC_MMR6",81),
("BLTZALC_MMR6",82),
("BLTZALS_MM",83),
("BLTZAL_MM",84),
("BLTZC_MMR6",85),
("BLTZ_MM",86),
("BNEC_MMR6",87),
("BNEC_MMR6_commuted",88),
("BNEZ16_MM",89),
("BNEZALC_MMR6",90),
("BNEZC16_MMR6",91),
("BNEZC_MM",92),
("BNEZC_MMR6",93),
("BNE_MM",94),
("BNVC_MMR6",95),
("BNVC_MMR6_commuted",96),
("BOVC_MMR6",97),
("BOVC_MMR6_commuted",98),
("BPOSGE32C_MMR3",99),
("BPOSGE32_MM",100),
("BREAK16_MM",101),
("BREAK16_MMR6",102),
("BREAK_MM",103),
("BREAK_MMR6",104),
("CACHEE_MM",105),
("CACHE_MM",106),
("CACHE_MMR6",107),
("CEIL_L_D_MMR6",108),
("CEIL_L_S_MMR6",109),
("CEIL_W_D_MMR6",110),
("CEIL_W_MM",111),
("CEIL_W_S_MM",112),
("CEIL_W_S_MMR6",113),
("CFC1_MM",114),
("CFC2_MM",115),
("CLASS_D_MMR6",116),
("CLASS_S_MMR6",117),
("CLO_MM",118),
("CLO_MMR6",119),
("CLZ_MM",120),
("CLZ_MMR6",121),
("CMPGDU_EQ_QB_MMR2",122),
("CMPGDU_LE_QB_MMR2",123),
("CMPGDU_LT_QB_MMR2",124),
("CMPGU_EQ_QB_MM",125),
("CMPGU_LE_QB_MM",126),
("CMPGU_LT_QB_MM",127),
("CMPU_EQ_QB_MM",128),
("CMPU_LE_QB_MM",129),
("CMPU_LT_QB_MM",130),
("CMP_AF_D_MMR6",131),
("CMP_AF_S_MMR6",132),
("CMP_EQ_D_MMR6",133),
("CMP_EQ_PH_MM",134),
("CMP_EQ_S_MMR6",135),
("CMP_LE_D_MMR6",136),
("CMP_LE_PH_MM",137),
("CMP_LE_S_MMR6",138),
("CMP_LT_D_MMR6",139),
("CMP_LT_PH_MM",140),
("CMP_LT_S_MMR6",141),
("CMP_SAF_D_MMR6",142),
("CMP_SAF_S_MMR6",143),
("CMP_SEQ_D_MMR6",144),
("CMP_SEQ_S_MMR6",145),
("CMP_SLE_D_MMR6",146),
("CMP_SLE_S_MMR6",147),
("CMP_SLT_D_MMR6",148),
("CMP_SLT_S_MMR6",149),
("CMP_SUEQ_D_MMR6",150),
("CMP_SUEQ_S_MMR6",151),
("CMP_SULE_D_MMR6",152),
("CMP_SULE_S_MMR6",153),
("CMP_SULT_D_MMR6",154),
("CMP_SULT_S_MMR6",155),
("CMP_SUN_D_MMR6",156),
("CMP_SUN_S_MMR6",157),
("CMP_UEQ_D_MMR6",158),
("CMP_UEQ_S_MMR6",159),
("CMP_ULE_D_MMR6",160),
("CMP_ULE_S_MMR6",161),
("CMP_ULT_D_MMR6",162),
("CMP_ULT_S_MMR6",163),
("CMP_UN_D_MMR6",164),
("CMP_UN_S_MMR6",165),
("CTC1_MM",166),
("CTC2_MM",167),
("CVT_D32_S_MM",168),
("CVT_D32_W_MM",169),
("CVT_D64_S_MM",170),
("CVT_D64_W_MM",171),
("CVT_D_L_MMR6",172),
("CVT_L_D64_MM",173),
("CVT_L_D_MMR6",174),
("CVT_L_S_MM",175),
("CVT_L_S_MMR6",176),
("CVT_S_D32_MM",177),
("CVT_S_D64_MM",178),
("CVT_S_L_MMR6",179),
("CVT_S_W_MM",180),
("CVT_S_W_MMR6",181),
("CVT_W_D32_MM",182),
("CVT_W_D64_MM",183),
("CVT_W_S_MM",184),
("CVT_W_S_MMR6",185),
("C_EQ_D32_MM",186),
("C_EQ_D64_MM",187),
("C_EQ_S_MM",188),
("C_F_D32_MM",189),
("C_F_D64_MM",190),
("C_F_S_MM",191),
("C_LE_D32_MM",192),
("C_LE_D64_MM",193),
("C_LE_S_MM",194),
("C_LT_D32_MM",195),
("C_LT_D64_MM",196),
("C_LT_S_MM",197),
("C_NGE_D32_MM",198),
("C_NGE_D64_MM",199),
("C_NGE_S_MM",200),
("C_NGLE_D32_MM",201),
("C_NGLE_D64_MM",202),
("C_NGLE_S_MM",203),
("C_NGL_D32_MM",204),
("C_NGL_D64_MM",205),
("C_NGL_S_MM",206),
("C_NGT_D32_MM",207),
("C_NGT_D64_MM",208),
("C_NGT_S_MM",209),
("C_OLE_D32_MM",210),
("C_OLE_D64_MM",211),
("C_OLE_S_MM",212),
("C_OLT_D32_MM",213),
("C_OLT_D64_MM",214),
("C_OLT_S_MM",215),
("C_SEQ_D32_MM",216),
("C_SEQ_D64_MM",217),
("C_SEQ_S_MM",218),
("C_SF_D32_MM",219),
("C_SF_D64_MM",220),
("C_SF_S_MM",221),
("C_UEQ_D32_MM",222),
("C_UEQ_D64_MM",223),
("C_UEQ_S_MM",224),
("C_ULE_D32_MM",225),
("C_ULE_D64_MM",226),
("C_ULE_S_MM",227),
("C_ULT_D32_MM",228),
("C_ULT_D64_MM",229),
("C_ULT_S_MM",230),
("C_UN_D32_MM",231),
("C_UN_D64_MM",232),
("C_UN_S_MM",233),
("DERET_MM",234),
("DERET_MMR6",235),
("DIVU_MMR6",236),
("DIV_MMR6",237),
("DI_MM",238),
("DI_MMR6",239),
("DPAQX_SA_W_PH_MMR2",240),
("DPAQX_S_W_PH_MMR2",241),
("DPAQ_SA_L_W_MM",242),
("DPAQ_S_W_PH_MM",243),
("DPAU_H_QBL_MM",244),
("DPAU_H_QBR_MM",245),
("DPAX_W_PH_MMR2",246),
("DPA_W_PH_MMR2",247),
("DPSQX_SA_W_PH_MMR2",248),
("DPSQX_S_W_PH_MMR2",249),
("DPSQ_SA_L_W_MM",250),
("DPSQ_S_W_PH_MM",251),
("DPSU_H_QBL_MM",252),
("DPSU_H_QBR_MM",253),
("DPSX_W_PH_MMR2",254),
("DPS_W_PH_MMR2",255),
("DVP_MMR6",256),
("EHB_MM",257),
("EHB_MMR6",258),
("EI_MM",259),
("EI_MMR6",260),
("ERETNC_MMR6",261),
("ERET_MM",262),
("ERET_MMR6",263),
("EVP_MMR6",264),
("EXTPDPV_MM",265),
("EXTPDP_MM",266),
("EXTPV_MM",267),
("EXTP_MM",268),
("EXTRV_RS_W_MM",269),
("EXTRV_R_W_MM",270),
("EXTRV_S_H_MM",271),
("EXTRV_W_MM",272),
("EXTR_RS_W_MM",273),
("EXTR_R_W_MM",274),
("EXTR_S_H_MM",275),
("EXTR_W_MM",276),
("EXT_MM",277),
("EXT_MMR6",278),
("FABS_D32_MM",279),
("FABS_D64_MM",280),
("FABS_S_MM",281),
("FADD_D32_MM",282),
("FADD_D64_MM",283),
("FADD_S_MM",284),
("FADD_S_MMR6",285),
("FCMP_D32_MM",286),
("FCMP_S32_MM",287),
("FDIV_D32_MM",288),
("FDIV_D64_MM",289),
("FDIV_S_MM",290),
("FDIV_S_MMR6",291),
("FLOOR_L_D_MMR6",292),
("FLOOR_L_S_MMR6",293),
("FLOOR_W_D_MMR6",294),
("FLOOR_W_MM",295),
("FLOOR_W_S_MM",296),
("FLOOR_W_S_MMR6",297),
("FMOV_D32_MM",298),
("FMOV_D64_MM",299),
("FMOV_D_MMR6",300),
("FMOV_S_MM",301),
("FMOV_S_MMR6",302),
("FMUL_D32_MM",303),
("FMUL_D64_MM",304),
("FMUL_S_MM",305),
("FMUL_S_MMR6",306),
("FNEG_D32_MM",307),
("FNEG_D64_MM",308),
("FNEG_S_MM",309),
("FNEG_S_MMR6",310),
("FSQRT_D32_MM",311),
("FSQRT_D64_MM",312),
("FSQRT_S_MM",313),
("FSUB_D32_MM",314),
("FSUB_D64_MM",315),
("FSUB_S_MM",316),
("FSUB_S_MMR6",317),
("GINVI_MMR6",318),
("GINVT_MMR6",319),
("GNU_MICRO64_ROW_0015",871),
("GNU_MICRO64_ROW_0279",872),
("GNU_MICRO64_ROW_0281",873),
("GNU_MICRO64_ROW_0283",874),
("GNU_MICRO64_ROW_0284",875),
("GNU_MICRO64_ROW_0286",876),
("GNU_MICRO64_ROW_0287",877),
("GNU_MICRO64_ROW_0289",878),
("GNU_MICRO64_ROW_0290",879),
("GNU_MICRO64_ROW_0291",880),
("GNU_MICRO64_ROW_0292",881),
("GNU_MICRO64_ROW_0293",882),
("GNU_MICRO64_ROW_0294",883),
("GNU_MICRO64_ROW_0295",884),
("GNU_MICRO64_ROW_0298",885),
("GNU_MICRO64_ROW_0299",886),
("GNU_MICRO64_ROW_0304",887),
("GNU_MICRO64_ROW_0305",888),
("GNU_MICRO64_ROW_0306",889),
("GNU_MICRO64_ROW_0307",890),
("GNU_MICRO64_ROW_0308",891),
("GNU_MICRO64_ROW_0321",892),
("GNU_MICRO64_ROW_0322",893),
("GNU_MICRO64_ROW_0324",894),
("GNU_MICRO64_ROW_0325",895),
("GNU_MICRO64_ROW_0326",896),
("GNU_MICRO64_ROW_0327",897),
("GNU_MICRO64_ROW_0328",898),
("GNU_MICRO64_ROW_0329",899),
("GNU_MICRO64_ROW_0330",900),
("GNU_MICRO64_ROW_0333",901),
("GNU_MICRO64_ROW_0334",902),
("GNU_MICRO64_ROW_0335",903),
("GNU_MICRO64_ROW_0336",904),
("GNU_MICRO64_ROW_0337",905),
("GNU_MICRO64_ROW_0338",906),
("GNU_MICRO64_ROW_0339",907),
("GNU_MICRO64_ROW_0346",908),
("GNU_MICRO64_ROW_0347",909),
("GNU_MICRO64_ROW_0348",910),
("GNU_MICRO64_ROW_0349",911),
("GNU_MICRO64_ROW_0350",912),
("GNU_MICRO64_ROW_0353",913),
("GNU_MICRO64_ROW_0360",914),
("GNU_MICRO64_ROW_0361",915),
("GNU_MICRO64_ROW_0362",916),
("GNU_MICRO64_ROW_0367",917),
("GNU_MICRO64_ROW_0368",918),
("GNU_MICRO64_ROW_0369",919),
("GNU_MICRO64_ROW_0370",920),
("GNU_MICRO64_ROW_0371",921),
("GNU_MICRO64_ROW_0372",922),
("GNU_MICRO64_ROW_0373",923),
("GNU_MICRO64_ROW_0374",924),
("GNU_MICRO64_ROW_0375",925),
("GNU_MICRO64_ROW_0376",926),
("GNU_MICRO64_ROW_0377",927),
("GNU_MICRO64_ROW_0378",928),
("GNU_MICRO64_ROW_0379",929),
("GNU_MICRO64_ROW_0380",930),
("GNU_MICRO64_ROW_0381",931),
("GNU_MICRO64_ROW_0382",932),
("GNU_MICRO64_ROW_0383",933),
("GNU_MICRO64_ROW_0384",934),
("GNU_MICRO64_ROW_0385",935),
("GNU_MICRO64_ROW_0386",936),
("GNU_MICRO64_ROW_0388",937),
("GNU_MICRO64_ROW_0452",938),
("GNU_MICRO64_ROW_0461",939),
("GNU_MICRO64_ROW_0463",940),
("GNU_MICRO64_ROW_0465",941),
("GNU_MICRO64_ROW_0467",942),
("GNU_MICRO64_ROW_0481",943),
("GNU_MICRO64_ROW_0509",944),
("GNU_MICRO64_ROW_0696",945),
("GNU_MICRO64_ROW_0699",946),
("GNU_MICRO64_ROW_0712",947),
("GNU_MICRO64_ROW_0714",948),
("GNU_MICRO64_ROW_0716",949),
("GNU_MICRO64_ROW_0718",950),
("GNU_MICRO64_ROW_1426",951),
("GNU_MICRO64_ROW_1442",952),
("GNU_MICRO64_ROW_1446",953),
("GNU_MICRO64_ROW_1450",954),
("GNU_MICRO64_ROW_1585",955),
("HYPCALL_MM",320),
("INSV_MM",321),
("INS_MM",322),
("INS_MMR6",323),
("JALR16_MM",324),
("JALRC16_MMR6",325),
("JALRC_HB_MMR6",326),
("JALRC_MMR6",327),
("JALRS16_MM",328),
("JALRS_MM",329),
("JALR_MM",330),
("JALS_MM",331),
("JALX_MM",332),
("JAL_MM",333),
("JIALC_MMR6",334),
("JIC_MMR6",335),
("JR16_MM",336),
("JRADDIUSP",337),
("JRC16_MM",338),
("JRC16_MMR6",339),
("JRCADDIUSP_MMR6",340),
("JR_MM",341),
("J_MM",342),
("LBE_MM",343),
("LBU16_MM",344),
("LBU16_MM_generic_spelling",345),
("LBUX_MM",346),
("LBU_MMR6",347),
("LB_MM",348),
("LB_MMR6",349),
("LBuE_MM",350),
("LBu_MM",351),
("LDC1_D64_MMR6",352),
("LDC1_MM_D32",353),
("LDC1_MM_D64",354),
("LDC2_MMR6",355),
("LEA_ADDiu_MM",356),
("LHE_MM",357),
("LHU16_MM",358),
("LHU16_MM_generic_spelling",359),
("LHX_MM",360),
("LH_MM",361),
("LHuE_MM",362),
("LHu_MM",363),
("LI16_MM",364),
("LI16_MMR6",365),
("LLE_MM",366),
("LL_MM",367),
("LL_MMR6",368),
("LSA_MMR6",369),
("LUI_MMR6",370),
("LUXC1_MM",371),
("LUi_MM",372),
("LW16_MM",373),
("LW16_MM_generic_spelling",374),
("LWC1_MM",375),
("LWC2_MMR6",376),
("LWDSP_MM",377),
("LWE_MM",378),
("LWGP_MM",379),
("LWLE_MM",380),
("LWL_MM",381),
("LWM16_MM",382),
("LWM16_MMR6",383),
("LWM32_MM",384),
("LWPC_MMR6",385),
("LWP_MM",386),
("LWRE_MM",387),
("LWR_MM",388),
("LWSP_MM",389),
("LWU_MM",390),
("LWXC1_MM",391),
("LWXS_MM",392),
("LWX_MM",393),
("LW_MM",394),
("LW_MMR6",395),
("MADDF_D_MMR6",396),
("MADDF_S_MMR6",397),
("MADDU_DSP_MM",398),
("MADDU_MM",399),
("MADD_D32_MM",400),
("MADD_DSP_MM",401),
("MADD_MM",402),
("MADD_S_MM",403),
("MAQ_SA_W_PHL_MM",404),
("MAQ_SA_W_PHR_MM",405),
("MAQ_S_W_PHL_MM",406),
("MAQ_S_W_PHR_MM",407),
("MAXA_D_MMR6",408),
("MAXA_S_MMR6",409),
("MAX_D_MMR6",410),
("MAX_S_MMR6",411),
("MFC0_MMR6",412),
("MFC1_MM",413),
("MFC1_MMR6",414),
("MFC2_MMR6",415),
("MFGC0_MM",416),
("MFHC0_MMR6",417),
("MFHC1_D32_MM",418),
("MFHC1_D64_MM",419),
("MFHC2_MMR6",420),
("MFHGC0_MM",421),
("MFHI16_MM",422),
("MFHI_DSP_MM",423),
("MFHI_MM",424),
("MFLO16_MM",425),
("MFLO_DSP_MM",426),
("MFLO_MM",427),
("MINA_D_MMR6",428),
("MINA_S_MMR6",429),
("MIN_D_MMR6",430),
("MIN_S_MMR6",431),
("MODSUB_MM",432),
("MODU_MMR6",433),
("MOD_MMR6",434),
("MOVE16_MM",435),
("MOVE16_MMR6",436),
("MOVEP_MM",437),
("MOVEP_MMR6",438),
("MOVF_D32_MM",439),
("MOVF_I_MM",440),
("MOVF_S_MM",441),
("MOVN_I_D32_MM",442),
("MOVN_I_MM",443),
("MOVN_I_S_MM",444),
("MOVT_D32_MM",445),
("MOVT_I_MM",446),
("MOVT_S_MM",447),
("MOVZ_I_D32_MM",448),
("MOVZ_I_MM",449),
("MOVZ_I_S_MM",450),
("MSUBF_D_MMR6",451),
("MSUBF_S_MMR6",452),
("MSUBU_DSP_MM",453),
("MSUBU_MM",454),
("MSUB_D32_MM",455),
("MSUB_DSP_MM",456),
("MSUB_MM",457),
("MSUB_S_MM",458),
("MTC0_MMR6",459),
("MTC1_D64_MM",460),
("MTC1_MM",461),
("MTC1_MMR6",462),
("MTC2_MMR6",463),
("MTGC0_MM",464),
("MTHC0_MMR6",465),
("MTHC1_D32_MM",466),
("MTHC1_D64_MM",467),
("MTHC2_MMR6",468),
("MTHGC0_MM",469),
("MTHI_DSP_MM",470),
("MTHI_MM",471),
("MTHLIP_MM",472),
("MTLO_DSP_MM",473),
("MTLO_MM",474),
("MUHU_MMR6",475),
("MUH_MMR6",476),
("MULEQ_S_W_PHL_MM",477),
("MULEQ_S_W_PHR_MM",478),
("MULEU_S_PH_QBL_MM",479),
("MULEU_S_PH_QBR_MM",480),
("MULQ_RS_PH_MM",481),
("MULQ_RS_W_MMR2",482),
("MULQ_S_PH_MMR2",483),
("MULQ_S_W_MMR2",484),
("MULSAQ_S_W_PH_MM",485),
("MULSA_W_PH_MMR2",486),
("MULTU_DSP_MM",487),
("MULT_DSP_MM",488),
("MULT_MM",489),
("MULTu_MM",490),
("MULU_MMR6",491),
("MUL_MM",492),
("MUL_MMR6",493),
("MUL_PH_MMR2",494),
("MUL_S_PH_MMR2",495),
("NMADD_D32_MM",496),
("NMADD_S_MM",497),
("NMSUB_D32_MM",498),
("NMSUB_S_MM",499),
("NOR_MM",500),
("NOR_MMR6",501),
("NOT16_MM",502),
("NOT16_MMR6",503),
("OR16_MM",504),
("OR16_MMR6",505),
("ORI_MMR6",506),
("OR_MM",507),
("OR_MMR6",508),
("ORi_MM",509),
("PACKRL_PH_MM",510),
("PAUSE_MM",511),
("PAUSE_MMR6",512),
("PICK_PH_MM",513),
("PICK_QB_MM",514),
("PRECEQU_PH_QBLA_MM",515),
("PRECEQU_PH_QBL_MM",516),
("PRECEQU_PH_QBRA_MM",517),
("PRECEQU_PH_QBR_MM",518),
("PRECEQ_W_PHL_MM",519),
("PRECEQ_W_PHR_MM",520),
("PRECEU_PH_QBLA_MM",521),
("PRECEU_PH_QBL_MM",522),
("PRECEU_PH_QBRA_MM",523),
("PRECEU_PH_QBR_MM",524),
("PRECRQU_S_QB_PH_MM",525),
("PRECRQ_PH_W_MM",526),
("PRECRQ_QB_PH_MM",527),
("PRECRQ_RS_PH_W_MM",528),
("PRECR_QB_PH_MMR2",529),
("PRECR_SRA_PH_W_MMR2",530),
("PRECR_SRA_R_PH_W_MMR2",531),
("PREFE_MM",532),
("PREFX_MM",533),
("PREF_MM",534),
("PREF_MMR6",535),
("PREPEND_MMR2",536),
("RADDU_W_QB_MM",537),
("RDDSP_MM",538),
("RDHWR_MM",539),
("RDHWR_MMR6",540),
("RDPGPR_MMR6",541),
("RECIP_D32_MM",542),
("RECIP_D64_MM",543),
("RECIP_S_MM",544),
("REPLV_PH_MM",545),
("REPLV_QB_MM",546),
("REPL_PH_MM",547),
("REPL_QB_MM",548),
("RINT_D_MMR6",549),
("RINT_S_MMR6",550),
("ROTRV_MM",551),
("ROTR_MM",552),
("ROUND_L_D_MMR6",553),
("ROUND_L_S_MMR6",554),
("ROUND_W_D_MMR6",555),
("ROUND_W_MM",556),
("ROUND_W_S_MM",557),
("ROUND_W_S_MMR6",558),
("RSQRT_D32_MM",559),
("RSQRT_D64_MM",560),
("RSQRT_S_MM",561),
("SB16_MM",562),
("SB16_MMR6",564),
("SB16_MM_generic_spelling",563),
("SBE_MM",565),
("SB_MM",566),
("SB_MMR6",567),
("SCE_MM",568),
("SC_MM",569),
("SC_MMR6",570),
("SDBBP16_MM",571),
("SDBBP16_MMR6",572),
("SDBBP_MM",573),
("SDBBP_MMR6",574),
("SDC1_D64_MMR6",575),
("SDC1_MM_D32",576),
("SDC1_MM_D64",577),
("SDC2_MMR6",578),
("SDIV_MM",579),
("SEB_MM",580),
("SEH_MM",581),
("SELEQZ_D_MMR6",582),
("SELEQZ_MMR6",583),
("SELEQZ_S_MMR6",584),
("SELNEZ_D_MMR6",585),
("SELNEZ_MMR6",586),
("SELNEZ_S_MMR6",587),
("SEL_D_MMR6",588),
("SEL_S_MMR6",589),
("SH16_MM",590),
("SH16_MMR6",592),
("SH16_MM_generic_spelling",591),
("SHE_MM",593),
("SHILOV_MM",594),
("SHILO_MM",595),
("SHLLV_PH_MM",596),
("SHLLV_QB_MM",597),
("SHLLV_S_PH_MM",598),
("SHLLV_S_W_MM",599),
("SHLL_PH_MM",600),
("SHLL_QB_MM",601),
("SHLL_S_PH_MM",602),
("SHLL_S_W_MM",603),
("SHRAV_PH_MM",604),
("SHRAV_QB_MMR2",605),
("SHRAV_R_PH_MM",606),
("SHRAV_R_QB_MMR2",607),
("SHRAV_R_W_MM",608),
("SHRA_PH_MM",609),
("SHRA_QB_MMR2",610),
("SHRA_R_PH_MM",611),
("SHRA_R_QB_MMR2",612),
("SHRA_R_W_MM",613),
("SHRLV_PH_MMR2",614),
("SHRLV_QB_MM",615),
("SHRL_PH_MMR2",616),
("SHRL_QB_MM",617),
("SH_MM",618),
("SH_MMR6",619),
("SIGRIE_MMR6",620),
("SLL16_MM",621),
("SLL16_MMR6",622),
("SLLV_MM",623),
("SLL_MM",624),
("SLL_MMR6",625),
("SLT_MM",626),
("SLTi_MM",627),
("SLTiu_MM",628),
("SLTu_MM",629),
("SRAV_MM",630),
("SRA_MM",631),
("SRL16_MM",632),
("SRL16_MMR6",633),
("SRLV_MM",634),
("SRL_MM",635),
("SSNOP_MM",636),
("SSNOP_MMR6",637),
("SUBQH_PH_MMR2",638),
("SUBQH_R_PH_MMR2",639),
("SUBQH_R_W_MMR2",640),
("SUBQH_W_MMR2",641),
("SUBQ_PH_MM",642),
("SUBQ_S_PH_MM",643),
("SUBQ_S_W_MM",644),
("SUBU16_MM",645),
("SUBU16_MMR6",646),
("SUBUH_QB_MMR2",647),
("SUBUH_R_QB_MMR2",648),
("SUBU_MMR6",649),
("SUBU_PH_MMR2",650),
("SUBU_QB_MM",651),
("SUBU_S_PH_MMR2",652),
("SUBU_S_QB_MM",653),
("SUB_MM",654),
("SUB_MMR6",655),
("SUBu_MM",656),
("SUXC1_MM",657),
("SW16_MM",658),
("SW16_MMR6",660),
("SW16_MM_generic_spelling",659),
("SWC1_MM",661),
("SWC2_MMR6",662),
("SWDSP_MM",663),
("SWE_MM",664),
("SWLE_MM",665),
("SWL_MM",666),
("SWM16_MM",667),
("SWM16_MMR6",668),
("SWM32_MM",669),
("SWP_MM",670),
("SWRE_MM",671),
("SWR_MM",672),
("SWSP_MM",673),
("SWSP_MMR6",674),
("SWXC1_MM",675),
("SW_MM",676),
("SW_MMR6",677),
("SYNCI_MM",678),
("SYNCI_MMR6",679),
("SYNC_MM",680),
("SYNC_MMR6",681),
("SYSCALL_MM",682),
("TEQI_MM",683),
("TEQ_MM",684),
("TGEIU_MM",685),
("TGEI_MM",686),
("TGEU_MM",687),
("TGE_MM",688),
("TLBGINVF_MM",689),
("TLBGINV_MM",690),
("TLBGP_MM",691),
("TLBGR_MM",692),
("TLBGWI_MM",693),
("TLBGWR_MM",694),
("TLBINVF_MMR6",695),
("TLBINV_MMR6",696),
("TLBP_MM",697),
("TLBR_MM",698),
("TLBWI_MM",699),
("TLBWR_MM",700),
("TLTIU_MM",701),
("TLTI_MM",702),
("TLTU_MM",703),
("TLT_MM",704),
("TNEI_MM",705),
("TNE_MM",706),
("TRUNC_L_D_MMR6",707),
("TRUNC_L_S_MMR6",708),
("TRUNC_W_D_MMR6",709),
("TRUNC_W_MM",710),
("TRUNC_W_S_MM",711),
("TRUNC_W_S_MMR6",712),
("UDIV_MM",713),
("WAIT_MM",714),
("WAIT_MMR6",715),
("WRDSP_MM",716),
("WRPGPR_MMR6",717),
("WSBH_MM",718),
("WSBH_MMR6",719),
("XOR16_MM",720),
("XOR16_MMR6",721),
("XORI_MMR6",722),
("XOR_MM",723),
("XOR_MMR6",724),
("XORi_MM",725),
("anonymous_16086",726),
("anonymous_16087",727),
("anonymous_16088",728),
("anonymous_16089",729),
("anonymous_16090",730),
("anonymous_16091",731),
("anonymous_16092",732),
("anonymous_16093",733),
("anonymous_16094",734),
("anonymous_16095",735),
("anonymous_16096",736),
("anonymous_16097",737),
("anonymous_16098",738),
("anonymous_16099",739),
("anonymous_16100",740),
("anonymous_16101",741),
("anonymous_16102",742),
("anonymous_16103",743),
("anonymous_16104",744),
("anonymous_16105",745),
("anonymous_16106",746),
("anonymous_16107",747),
("anonymous_16108",748),
("anonymous_16109",749),
("anonymous_16110",750),
("anonymous_16111",751),
("anonymous_16112",752),
("anonymous_16113",753),
("anonymous_16114",754),
("anonymous_16115",755),
("anonymous_16116",756),
("anonymous_16118",757),
("anonymous_16119",758),
("anonymous_16121",759),
("anonymous_16122",760),
("anonymous_16124",761),
("anonymous_16125",762),
("anonymous_16127",763),
("anonymous_16128",764),
("anonymous_16130",765),
("anonymous_16131",766),
("anonymous_16133",767),
("anonymous_16134",768),
("anonymous_16136",769),
("anonymous_16137",770),
("anonymous_16138",771),
("anonymous_16139",772),
("anonymous_16140",773),
("anonymous_16141",774),
("anonymous_16142",775),
("anonymous_16143",776),
("anonymous_16144",777),
("anonymous_16145",778),
("anonymous_16146",779),
("anonymous_16147",780),
("anonymous_16148",781),
("anonymous_16149",782),
("anonymous_16150",783),
("anonymous_16151",784),
("anonymous_16152",785),
("anonymous_16153",786),
("anonymous_16154",787),
("anonymous_16155",788),
("anonymous_16156",789),
("anonymous_16157",790),
("anonymous_16158",791),
("anonymous_16159",792),
("anonymous_16160",793),
("anonymous_16161",794),
("anonymous_16162",795),
("anonymous_16163",796),
("anonymous_16164",797),
("anonymous_16165",798),
("anonymous_16166",799),
("anonymous_16167",800),
("anonymous_16168",801),
("anonymous_16169",802),
("anonymous_16170",803),
("anonymous_16171",804),
("anonymous_16172",805),
("anonymous_16173",806),
("anonymous_16174",807),
("anonymous_16175",808),
("anonymous_16176",809),
("anonymous_16177",810),
("anonymous_16178",811),
("anonymous_16179",812),
("anonymous_16180",813),
("anonymous_16181",814),
("anonymous_16182",815),
("anonymous_16183",816),
("anonymous_16184",817),
("anonymous_16185",818),
("anonymous_16186",819),
("anonymous_16187",820),
("anonymous_16188",821),
("anonymous_16189",822),
("anonymous_16190",823),
("anonymous_16191",824),
("anonymous_16192",825),
("anonymous_16193",826),
("anonymous_16194",827),
("anonymous_16195",828),
("anonymous_16196",829),
("anonymous_16197",830),
("anonymous_16198",831),
("anonymous_16199",832),
("anonymous_16200",833),
("anonymous_16201",834),
("anonymous_16202",835),
("anonymous_16204",836),
("anonymous_16205",837),
("anonymous_16260",838),
("anonymous_16261",839),
("anonymous_16262",840),
("anonymous_16263",841),
("anonymous_16264",842),
("anonymous_16265",843),
("anonymous_16266",844),
("anonymous_16267",845),
("anonymous_16268",846),
("anonymous_16269",847),
("anonymous_16270",848),
("anonymous_16271",849),
("anonymous_16272",850),
("anonymous_16273",851),
("anonymous_16274",852),
("anonymous_16275",853),
("anonymous_16276",854),
("anonymous_16277",855),
("anonymous_16278",856),
("anonymous_16279",857),
("anonymous_16280",858),
("anonymous_16281",859),
("anonymous_16282",860),
("anonymous_16283",861),
("anonymous_16284",862),
("anonymous_16285",863),
("anonymous_16286",864),
("anonymous_16287",865),
("anonymous_16288",866),
("anonymous_16289",867),
("anonymous_16290",868),
("anonymous_16291",869),
("anonymous_16344",870),
];
pub static UNSUPPORTED: &[(&str,&str)] = &[
];
pub const DISPATCH_BYTE: usize = 0;
// (instruction bit, zero child/start, one child/count); u32::MAX marks a leaf.
static DECODE_TREE:&[(u32,u32,u32)]=&[
(6,1,438),
(5,2,419),
(2,3,412),
(4,4,409),
(7,5,408),
(0,6,287),
(8,7,186),
(3,8,185),
(16,9,89),
(29,10,47),
(26,11,30),
(30,12,23),
(28,13,20),
(31,14,19),
(19,15,16),
(4294967295,0,5),
(20,17,18),
(4294967295,5,7),
(4294967295,12,5),
(4294967295,17,2),
(31,21,22),
(4294967295,19,6),
(4294967295,25,6),
(31,24,27),
(17,25,26),
(4294967295,31,8),
(4294967295,39,2),
(17,28,29),
(4294967295,41,4),
(4294967295,45,6),
(27,31,38),
(17,32,35),
(25,33,34),
(4294967295,51,6),
(4294967295,57,4),
(28,36,37),
(4294967295,61,6),
(4294967295,67,4),
(30,39,44),
(31,40,43),
(24,41,42),
(4294967295,71,2),
(4294967295,73,7),
(4294967295,80,6),
(17,45,46),
(4294967295,86,6),
(4294967295,92,6),
(17,48,67),
(31,49,56),
(24,50,55),
(19,51,54),
(30,52,53),
(4294967295,98,6),
(4294967295,104,6),
(4294967295,110,8),
(4294967295,118,8),
(18,57,62),
(30,58,61),
(28,59,60),
(4294967295,126,3),
(4294967295,129,8),
(4294967295,137,8),
(30,63,66),
(19,64,65),
(4294967295,145,7),
(4294967295,152,7),
(4294967295,159,7),
(30,68,78),
(19,69,74),
(28,70,71),
(4294967295,166,4),
(18,72,73),
(4294967295,170,7),
(4294967295,177,5),
(28,70,75),
(18,76,77),
(4294967295,182,7),
(4294967295,189,5),
(18,79,84),
(31,80,83),
(20,81,82),
(4294967295,194,6),
(4294967295,200,6),
(4294967295,206,8),
(31,85,88),
(19,86,87),
(4294967295,214,7),
(4294967295,221,7),
(4294967295,228,7),
(30,90,136),
(17,91,109),
(29,92,99),
(26,93,96),
(31,94,95),
(4294967295,235,4),
(4294967295,239,8),
(27,97,98),
(4294967295,247,6),
(4294967295,253,6),
(18,100,106),
(21,101,104),
(28,102,103),
(4294967295,259,5),
(4294967295,264,7),
(28,102,105),
(4294967295,271,7),
(20,107,108),
(4294967295,278,7),
(4294967295,285,7),
(29,110,115),
(24,111,112),
(4294967295,292,7),
(27,113,114),
(4294967295,299,6),
(4294967295,305,4),
(20,116,126),
(22,117,122),
(24,118,121),
(18,119,120),
(4294967295,309,8),
(4294967295,317,6),
(4294967295,323,5),
(24,123,121),
(21,124,125),
(4294967295,328,6),
(4294967295,334,5),
(19,127,130),
(24,128,129),
(4294967295,339,7),
(4294967295,346,4),
(22,131,134),
(24,132,133),
(4294967295,350,7),
(4294967295,357,2),
(24,135,133),
(4294967295,359,7),
(17,137,158),
(29,138,147),
(26,139,144),
(31,140,141),
(4294967295,366,4),
(28,142,143),
(4294967295,370,2),
(4294967295,372,7),
(27,145,146),
(4294967295,379,6),
(4294967295,385,6),
(20,148,153),
(28,149,150),
(4294967295,391,5),
(18,151,152),
(4294967295,396,7),
(4294967295,403,4),
(19,154,156),
(28,149,155),
(4294967295,407,7),
(28,149,157),
(4294967295,414,7),
(20,159,174),
(29,160,165),
(27,161,164),
(28,162,163),
(4294967295,421,4),
(4294967295,425,5),
(4294967295,430,6),
(21,166,171),
(18,167,170),
(22,168,169),
(4294967295,436,8),
(4294967295,444,8),
(4294967295,452,7),
(19,172,173),
(4294967295,459,8),
(4294967295,467,8),
(29,160,175),
(23,176,181),
(18,177,180),
(24,178,179),
(4294967295,475,7),
(4294967295,482,2),
(4294967295,484,8),
(19,182,184),
(24,183,179),
(4294967295,492,8),
(4294967295,500,7),
(4294967295,507,1),
(3,187,185),
(17,188,234),
(29,189,217),
(26,190,203),
(30,191,197),
(31,192,194),
(16,193,94),
(4294967295,508,8),
(16,195,196),
(4294967295,516,6),
(4294967295,522,4),
(16,198,201),
(28,199,200),
(4294967295,526,4),
(4294967295,530,7),
(31,140,202),
(4294967295,537,5),
(27,204,210),
(16,205,207),
(25,33,206),
(4294967295,542,3),
(28,208,209),
(4294967295,545,6),
(4294967295,551,4),
(16,211,214),
(30,212,45),
(24,41,213),
(4294967295,555,7),
(18,215,216),
(4294967295,562,6),
(4294967295,568,6),
(16,218,228),
(31,219,56),
(30,220,225),
(24,221,224),
(18,222,223),
(4294967295,574,6),
(4294967295,580,6),
(4294967295,586,5),
(28,226,227),
(4294967295,591,4),
(4294967295,595,7),
(30,99,229),
(19,230,232),
(28,149,231),
(4294967295,602,8),
(28,149,233),
(4294967295,610,7),
(16,235,256),
(30,236,242),
(29,237,68),
(27,238,241),
(28,239,240),
(4294967295,617,4),
(4294967295,621,5),
(4294967295,626,8),
(29,243,249),
(24,244,246),
(26,245,41),
(4294967295,634,8),
(27,247,248),
(4294967295,642,6),
(4294967295,648,4),
(18,79,250),
(20,251,253),
(31,252,88),
(4294967295,652,7),
(28,254,255),
(4294967295,659,2),
(4294967295,661,8),
(29,257,265),
(28,258,263),
(27,259,260),
(4294967295,669,6),
(18,261,262),
(4294967295,675,6),
(4294967295,681,6),
(30,264,163),
(4294967295,687,7),
(20,266,276),
(22,267,273),
(24,268,272),
(18,269,120),
(21,270,271),
(4294967295,694,7),
(4294967295,701,6),
(4294967295,707,6),
(30,122,274),
(24,275,179),
(4294967295,713,8),
(19,277,281),
(30,127,278),
(23,279,280),
(4294967295,721,8),
(4294967295,729,8),
(21,282,285),
(24,283,284),
(4294967295,737,8),
(4294967295,745,3),
(24,286,284),
(4294967295,748,8),
(3,288,185),
(16,289,352),
(31,290,316),
(29,291,304),
(24,292,298),
(30,293,295),
(28,294,21),
(4294967295,756,5),
(27,296,297),
(4294967295,761,8),
(4294967295,769,4),
(27,299,301),
(25,300,206),
(4294967295,773,6),
(30,302,303),
(4294967295,779,6),
(4294967295,785,4),
(30,305,310),
(28,306,307),
(4294967295,789,7),
(19,308,309),
(4294967295,796,7),
(4294967295,803,7),
(18,311,313),
(28,226,312),
(4294967295,810,6),
(19,314,315),
(4294967295,816,7),
(4294967295,823,6),
(17,317,335),
(29,318,325),
(24,319,322),
(28,320,321),
(4294967295,829,6),
(4294967295,835,6),
(27,323,324),
(4294967295,841,6),
(4294967295,847,4),
(18,326,330),
(30,327,329),
(28,59,328),
(4294967295,851,7),
(4294967295,858,7),
(30,331,334),
(19,332,333),
(4294967295,865,6),
(4294967295,871,6),
(4294967295,877,6),
(29,336,341),
(24,337,338),
(4294967295,883,6),
(27,339,340),
(4294967295,889,6),
(4294967295,895,4),
(18,342,347),
(30,343,346),
(19,344,345),
(4294967295,899,6),
(4294967295,905,6),
(4294967295,911,7),
(30,348,351),
(19,349,350),
(4294967295,918,6),
(4294967295,924,6),
(4294967295,930,6),
(29,353,375),
(24,354,368),
(30,355,362),
(31,356,357),
(4294967295,936,8),
(27,358,361),
(17,359,360),
(4294967295,944,7),
(4294967295,951,3),
(4294967295,954,3),
(31,363,366),
(27,364,365),
(4294967295,957,6),
(4294967295,963,3),
(28,367,143),
(4294967295,966,4),
(27,369,372),
(28,370,371),
(17,208,259),
(4294967295,970,8),
(17,373,374),
(4294967295,978,8),
(4294967295,986,8),
(17,376,386),
(20,377,382),
(28,378,379),
(4294967295,994,8),
(18,380,381),
(4294967295,1002,6),
(4294967295,1008,5),
(28,378,383),
(21,384,385),
(4294967295,1013,8),
(4294967295,1021,7),
(20,387,396),
(22,388,392),
(24,389,391),
(18,269,390),
(4294967295,1028,5),
(4294967295,1033,5),
(24,393,391),
(21,394,395),
(4294967295,1038,8),
(4294967295,1046,6),
(19,397,401),
(24,398,400),
(30,128,399),
(4294967295,1052,5),
(4294967295,1057,4),
(21,402,405),
(30,403,404),
(4294967295,1061,8),
(4294967295,1069,5),
(22,406,407),
(4294967295,1074,7),
(4294967295,1081,7),
(4294967295,1088,4),
(7,410,411),
(4294967295,1092,7),
(4294967295,1099,4),
(3,413,416),
(4,414,415),
(4294967295,1103,5),
(4294967295,1108,5),
(7,417,418),
(4294967295,1113,5),
(4294967295,1118,4),
(4,420,431),
(2,421,428),
(7,422,427),
(3,423,426),
(20,424,425),
(4294967295,1122,8),
(4294967295,1130,6),
(4294967295,1136,1),
(4294967295,1137,4),
(3,429,430),
(4294967295,1141,4),
(4294967295,1145,5),
(7,432,435),
(3,433,434),
(4294967295,1150,7),
(4294967295,1157,3),
(2,436,437),
(4294967295,1160,6),
(4294967295,1166,7),
(2,439,513),
(3,440,479),
(5,441,459),
(13,442,452),
(4,443,449),
(15,444,447),
(7,445,446),
(4294967295,1173,7),
(4294967295,1180,3),
(7,448,446),
(4294967295,1183,7),
(7,450,451),
(4294967295,1190,7),
(4294967295,1197,6),
(4,453,449),
(0,454,456),
(7,455,446),
(4294967295,1203,7),
(1,457,458),
(4294967295,1210,8),
(4294967295,1218,7),
(23,460,471),
(4,461,470),
(22,462,465),
(7,463,464),
(4294967295,1225,6),
(4294967295,1231,3),
(17,466,468),
(7,467,464),
(4294967295,1234,7),
(7,469,464),
(4294967295,1241,7),
(4294967295,1248,7),
(4,472,470),
(20,473,478),
(17,474,476),
(7,475,464),
(4294967295,1255,8),
(7,477,464),
(4294967295,1263,8),
(4294967295,1271,8),
(5,480,510),
(4,481,482),
(4294967295,1279,4),
(27,483,494),
(26,484,491),
(30,485,488),
(31,486,487),
(4294967295,1283,6),
(4294967295,1289,7),
(31,489,490),
(4294967295,1296,7),
(4294967295,1303,7),
(28,492,493),
(4294967295,1310,5),
(4294967295,1315,8),
(16,495,502),
(29,496,499),
(30,497,498),
(4294967295,1323,7),
(4294967295,1330,7),
(17,500,501),
(4294967295,1337,7),
(4294967295,1344,7),
(20,503,506),
(28,504,505),
(4294967295,1351,4),
(4294967295,1355,7),
(28,504,507),
(22,508,509),
(4294967295,1362,6),
(4294967295,1368,5),
(7,511,512),
(4294967295,1373,7),
(4294967295,1380,5),
(4,514,565),
(3,515,562),
(0,516,539),
(11,517,528),
(1,518,523),
(8,519,520),
(4294967295,1385,8),
(14,521,522),
(4294967295,1393,7),
(4294967295,1400,7),
(8,524,525),
(4294967295,1407,8),
(14,526,527),
(4294967295,1415,7),
(4294967295,1422,7),
(1,529,534),
(8,530,531),
(4294967295,1429,8),
(14,532,533),
(4294967295,1437,8),
(4294967295,1445,8),
(8,535,536),
(4294967295,1453,8),
(12,537,538),
(4294967295,1461,8),
(4294967295,1469,7),
(11,540,549),
(14,541,546),
(8,542,543),
(4294967295,1476,8),
(15,544,545),
(4294967295,1484,7),
(4294967295,1491,7),
(8,547,548),
(4294967295,1498,7),
(4294967295,1505,8),
(13,550,557),
(8,551,554),
(14,552,553),
(4294967295,1513,7),
(4294967295,1520,6),
(14,555,556),
(4294967295,1526,8),
(4294967295,1534,7),
(8,558,559),
(4294967295,1541,8),
(14,560,561),
(4294967295,1549,7),
(4294967295,1556,7),
(5,563,564),
(4294967295,1563,5),
(4294967295,1568,4),
(26,566,663),
(16,567,614),
(24,568,590),
(5,569,587),
(28,570,578),
(7,571,577),
(30,572,575),
(25,573,574),
(4294967295,1572,6),
(4294967295,1578,5),
(25,576,574),
(4294967295,1583,6),
(4294967295,1589,5),
(27,579,583),
(7,580,577),
(30,581,582),
(4294967295,1594,5),
(4294967295,1599,5),
(7,584,577),
(17,585,586),
(4294967295,1604,6),
(4294967295,1610,4),
(7,588,589),
(4294967295,1614,7),
(4294967295,1621,7),
(5,591,587),
(17,592,606),
(28,593,597),
(7,594,577),
(25,595,596),
(4294967295,1628,5),
(4294967295,1633,5),
(19,598,602),
(7,599,577),
(30,600,601),
(4294967295,1638,8),
(4294967295,1646,6),
(7,603,577),
(20,604,605),
(4294967295,1652,6),
(4294967295,1658,4),
(28,607,610),
(7,608,577),
(25,595,609),
(4294967295,1662,5),
(7,611,577),
(19,612,613),
(4294967295,1667,7),
(4294967295,1674,4),
(30,615,644),
(17,616,628),
(5,617,587),
(24,618,623),
(28,619,621),
(7,620,577),
(4294967295,1678,7),
(7,622,577),
(4294967295,1685,7),
(7,624,577),
(25,595,625),
(19,626,627),
(4294967295,1692,5),
(4294967295,1697,5),
(5,629,587),
(20,630,638),
(28,631,633),
(7,632,577),
(24,574,595),
(21,634,636),
(7,635,577),
(4294967295,1702,8),
(7,637,577),
(4294967295,1710,8),
(28,631,639),
(21,640,642),
(7,641,577),
(4294967295,1718,8),
(7,643,577),
(4294967295,1726,8),
(5,645,587),
(24,646,651),
(27,647,649),
(7,648,577),
(4294967295,1734,7),
(7,650,577),
(4294967295,1741,7),
(19,652,657),
(7,653,577),
(25,595,654),
(20,655,656),
(4294967295,1748,5),
(4294967295,1753,6),
(7,658,577),
(20,659,661),
(25,595,660),
(4294967295,1759,6),
(25,595,662),
(4294967295,1765,6),
(18,664,707),
(24,665,686),
(16,666,676),
(5,667,587),
(17,668,672),
(7,669,577),
(30,670,671),
(4294967295,1771,6),
(4294967295,1777,6),
(7,673,577),
(30,674,675),
(4294967295,1783,6),
(4294967295,1789,6),
(5,677,587),
(17,678,682),
(7,679,577),
(30,680,681),
(4294967295,1795,6),
(4294967295,1801,6),
(7,683,577),
(30,684,685),
(4294967295,1807,6),
(4294967295,1813,6),
(16,687,697),
(5,688,587),
(17,689,693),
(7,690,577),
(28,691,692),
(4294967295,1819,5),
(4294967295,1824,5),
(7,694,577),
(28,695,696),
(4294967295,1829,5),
(4294967295,1834,5),
(5,698,587),
(17,699,703),
(7,700,577),
(28,701,702),
(4294967295,1839,5),
(4294967295,1844,5),
(7,704,577),
(28,705,706),
(4294967295,1849,5),
(4294967295,1854,5),
(16,708,729),
(17,709,719),
(5,710,587),
(30,711,715),
(7,712,577),
(31,713,714),
(4294967295,1859,6),
(4294967295,1865,6),
(7,716,577),
(31,717,718),
(4294967295,1871,6),
(4294967295,1877,6),
(5,720,587),
(30,721,725),
(7,722,577),
(31,723,724),
(4294967295,1883,6),
(4294967295,1889,6),
(7,726,577),
(31,727,728),
(4294967295,1895,6),
(4294967295,1901,6),
(17,730,740),
(5,731,587),
(30,732,736),
(7,733,577),
(31,734,735),
(4294967295,1907,6),
(4294967295,1913,6),
(7,737,577),
(31,738,739),
(4294967295,1919,6),
(4294967295,1925,6),
(5,741,587),
(30,742,746),
(7,743,577),
(31,744,745),
(4294967295,1931,6),
(4294967295,1937,6),
(7,747,577),
(31,748,749),
(4294967295,1943,6),
(4294967295,1949,6),
];
static DECODE_CANDIDATES:&[u32]=&[727,840,624,625,751,511,512,636,637,624,625,751,257,258,624,625,751,631,752,443,492,493,623,745,748,491,507,508,630,746,749,121,449,476,634,635,747,750,753,40,41,475,551,552,754,771,772,860,861,500,501,134,137,140,125,479,480,777,778,103,104,128,129,130,123,103,104,43,432,536,608,322,323,595,14,15,642,643,33,369,12,13,640,641,322,323,10,11,24,26,322,323,638,639,651,653,322,323,735,737,684,687,277,278,423,426,470,473,277,278,738,740,601,617,704,706,277,278,843,477,478,494,495,529,547,620,527,277,278,48,244,245,246,247,265,267,620,847,848,412,417,526,620,277,278,252,253,254,255,620,277,278,485,486,487,488,620,277,278,783,784,416,421,620,277,278,346,513,277,278,736,240,241,242,243,688,620,248,249,250,251,620,739,398,401,453,456,703,620,269,270,271,272,620,472,405,407,620,277,278,594,404,406,620,277,278,845,846,459,465,613,620,277,278,266,268,538,716,620,277,278,273,274,275,276,620,277,278,785,786,464,469,620,277,278,28,29,237,392,731,732,863,864,236,586,654,655,122,127,481,482,103,104,23,25,604,606,322,323,393,510,528,277,278,0,1,321,518,519,524,620,2,75,516,520,522,537,620,115,415,420,898,620,277,278,167,463,468,905,620,277,278,629,723,724,743,744,322,323,16,17,597,614,103,104,596,598,650,652,76,489,545,579,580,776,277,278,341,780,327,330,277,278,600,602,609,611,620,118,119,329,402,277,278,457,539,781,277,278,515,517,521,523,546,277,278,600,609,611,620,326,490,581,713,775,277,278,602,620,120,399,454,718,719,277,278,22,32,434,583,844,540,733,734,865,866,433,649,656,124,126,483,484,103,104,20,21,605,607,322,323,360,514,525,277,278,690,691,693,318,541,610,620,424,471,548,620,689,692,694,319,717,612,620,851,852,256,264,427,474,620,27,644,103,104,599,615,626,741,742,530,531,647,648,322,323,697,755,682,616,603,620,277,278,696,782,320,616,603,620,277,278,730,839,238,239,620,277,278,234,235,699,616,603,620,277,278,756,841,680,681,603,620,277,278,695,698,700,319,616,277,278,603,620,729,838,259,260,319,620,277,278,262,263,726,714,715,616,277,278,842,573,574,603,620,277,278,344,443,493,623,624,625,745,748,751,491,630,631,746,749,752,236,586,654,655,552,635,753,754,449,475,476,551,634,747,750,844,540,433,649,656,778,103,104,122,124,126,127,103,104,481,482,483,484,595,12,13,14,15,33,369,20,23,604,605,322,323,21,25,606,607,322,323,735,738,684,704,277,278,737,740,687,706,277,278,477,494,495,547,620,478,529,277,278,423,426,470,473,601,617,620,318,319,541,717,548,610,612,620,256,264,424,427,471,474,620,130,123,103,104,43,432,492,507,508,640,641,642,643,33,369,322,323,771,772,860,861,40,41,500,501,128,129,536,608,103,104,638,639,651,653,268,273,276,538,620,277,278,277,278,870,266,274,275,716,464,469,620,16,17,27,644,103,104,530,596,647,650,322,323,531,598,648,652,322,323,597,614,629,723,724,743,744,76,489,545,682,616,277,278,579,580,776,616,277,278,600,602,609,611,603,620,238,239,680,681,320,616,277,278,259,260,319,616,603,620,277,278,261,714,715,616,603,620,277,278,120,326,399,490,573,574,277,278,602,603,620,454,581,713,718,719,775,277,278,624,625,751,322,323,121,40,41,634,635,747,750,753,449,476,322,323,128,134,140,43,123,536,14,15,642,643,33,369,10,11,638,639,346,477,494,495,513,277,278,735,736,737,684,687,688,547,738,739,740,703,704,706,547,404,405,406,407,601,617,870,266,268,538,716,277,278,273,274,275,276,277,278,552,631,752,754,322,323,475,491,551,630,746,749,137,125,479,480,103,104,12,13,24,26,48,244,245,246,247,265,267,847,848,412,417,526,277,278,252,253,254,255,277,278,485,486,487,488,277,278,783,784,416,421,277,278,500,501,507,508,322,323,129,130,432,608,103,104,640,641,651,653,240,241,242,243,277,278,398,401,453,456,277,278,845,846,459,465,613,277,278,248,249,250,251,277,278,269,270,271,272,277,278,785,786,464,469,277,278,28,29,237,392,723,724,322,323,731,732,863,864,586,654,655,629,743,744,236,322,323,22,32,583,626,741,742,434,322,323,844,540,322,323,481,482,483,484,597,599,614,615,20,21,23,25,604,605,606,607,530,531,596,598,647,648,650,652,360,393,510,514,525,528,277,278,1,2,321,520,541,610,115,415,420,898,548,0,167,463,468,518,519,524,612,75,516,522,537,717,905,612,853,327,330,277,278,600,602,609,611,603,118,119,320,329,402,616,277,278,457,539,781,616,277,278,714,715,616,277,278,600,609,611,603,849,120,326,399,490,602,277,278,573,574,603,277,278,581,713,775,602,603,277,278,454,718,719,602,603,277,278,334,63,562,564,370,30,45,566,567,757,758,627,661,767,768,18,19,437,645,646,774,56,64,347,351,728,348,349,435,436,59,61,375,867,355,376,578,662,106,107,941,949,384,386,669,670,940,948,358,335,93,590,592,621,622,632,633,37,38,89,91,868,892,9,31,356,363,759,760,361,618,619,575,576,577,628,769,770,773,47,94,352,353,354,850,50,54,71,86,678,701,702,77,66,67,837,51,74,79,679,683,705,893,506,509,763,764,856,857,39,42,761,762,854,855,779,62,68,69,83,84,92,52,55,77,372,685,686,66,67,99,100,836,53,77,66,67,368,367,381,388,534,535,72,81,82,343,350,366,380,939,942,943,357,362,378,387,939,942,943,332,722,725,765,766,858,859,532,565,568,665,390,666,944,947,105,593,664,671,390,666,944,947,570,72,569,672,945,950,81,82,389,673,674,787,872,921,923,925,955,946,910,926,928,930,936,955,946,871,875,931,933,935,955,946,911,914,915,917,937,955,946,879,881,888,890,946,952,953,954,880,882,889,891,946,922,924,927,929,873,887,946,916,918,932,934,873,887,946,894,899,951,895,900,878,946,901,906,951,902,907,878,946,951,878,887,946,884,876,883,908,912,873,946,886,885,909,913,873,946,877,919,920,873,946,34,44,4,385,862,3,373,658,660,663,676,677,35,383,502,503,504,720,438,379,339,340,35,36,502,438,379,339,340,36,504,720,438,379,101,571,422,425,383,503,438,379,101,339,340,422,36,438,379,571,339,340,425,36,438,379,35,502,504,668,720,721,438,379,102,572,325,35,502,505,438,379,102,572,325,504,505,720,438,379,101,571,422,425,668,721,438,379,101,571,325,422,425,505,438,379,102,572,422,425,505,438,379,336,337,338,382,383,503,438,379,337,339,340,36,382,438,379,336,338,339,340,36,438,379,324,328,383,503,667,438,379,324,328,339,340,36,667,438,379,336,337,382,668,721,438,379,324,667,668,721,438,379,102,325,336,337,382,505,438,379,102,324,325,505,667,438,379,328,338,382,667,668,721,438,379,572,325,338,382,505,438,379,572,325,328,505,667,438,379,7,8,46,49,869,5,6,364,365,549,550,439,441,675,874,496,497,498,499,874,116,117,445,447,391,874,73,80,85,342,938,284,285,305,306,874,290,291,316,317,874,444,450,584,587,589,874,582,585,588,874,60,90,57,87,95,97,331,78,65,70,333,377,394,395,400,403,455,458,874,409,411,429,431,874,114,413,414,418,419,896,897,874,298,299,300,301,302,874,460,461,462,903,904,874,166,466,467,874,408,410,428,430,874,542,543,544,559,560,561,874,311,312,313,874,533,657,496,497,498,499,874,282,283,303,304,397,442,874,173,174,175,176,874,182,183,184,185,874,292,293,294,295,296,297,396,874,707,708,709,710,711,712,396,874,108,109,110,111,112,113,396,874,553,554,555,556,557,558,396,874,288,289,314,315,497,499,874,371,448,451,452,496,498,874,279,280,281,440,874,168,169,170,171,172,874,307,308,309,310,446,874,177,178,179,180,181,874,788,790,188,191,287,874,789,791,224,233,287,874,796,798,218,221,287,874,797,799,203,206,287,874,792,794,212,215,287,874,793,795,227,230,287,874,800,802,194,197,287,874,801,803,200,209,287,874,132,135,159,165,874,131,133,158,164,874,143,145,151,157,874,142,144,150,156,874,138,141,161,163,874,136,139,160,162,874,147,149,153,155,874,146,148,152,154,874,804,820,189,190,286,874,806,822,186,187,286,874,805,821,231,232,286,874,807,823,222,223,286,874,812,828,219,220,286,874,814,830,216,217,286,874,813,829,201,202,286,874,815,831,204,205,286,874,808,824,213,214,286,874,810,826,210,211,286,874,809,825,228,229,286,874,811,827,225,226,286,874,816,832,195,196,286,874,818,834,192,193,286,874,817,833,198,199,286,874,819,835,207,208,286,874,];
static DECODE_ORDER:&[u32]=&[234,235,257,258,261,262,263,511,512,636,637,689,690,691,692,693,694,695,696,697,698,699,700,726,727,729,730,755,756,777,782,838,839,840,841,842,843,851,852,238,239,256,259,260,264,318,341,424,427,471,474,680,681,780,849,853,870,884,886,319,423,426,470,472,473,594,595,0,1,2,75,76,108,109,110,111,112,113,114,115,116,117,118,119,120,121,128,129,130,134,137,140,166,167,168,169,170,171,172,173,174,175,176,177,178,179,180,181,182,183,184,185,279,280,281,292,293,294,295,296,297,298,299,300,301,302,307,308,309,310,311,312,313,320,321,326,327,329,330,399,402,413,414,415,418,419,420,454,457,460,461,462,463,466,467,468,489,490,515,516,517,518,519,520,521,522,523,524,537,539,541,542,543,544,545,546,549,550,553,554,555,556,557,558,559,560,561,573,574,579,580,581,682,707,708,709,710,711,712,713,714,715,717,718,719,731,732,733,734,735,736,737,738,739,740,771,772,775,776,778,781,783,784,785,786,788,789,790,791,792,793,794,795,796,797,798,799,800,801,802,803,804,805,806,807,808,809,810,811,812,813,814,815,816,817,818,819,820,821,822,823,824,825,826,827,828,829,830,831,832,833,834,835,844,845,846,847,848,860,861,863,864,865,866,871,876,877,883,885,894,896,897,898,899,901,903,904,905,906,908,909,910,911,912,913,919,920,951,952,953,954,48,240,241,242,243,244,245,246,247,248,249,250,251,252,253,254,255,265,266,267,268,269,270,271,272,273,274,275,276,398,401,404,405,406,407,453,456,485,486,487,488,538,716,186,187,188,189,190,191,192,193,194,195,196,197,198,199,200,201,202,203,204,205,206,207,208,209,210,211,212,213,214,215,216,217,218,219,220,221,222,223,224,225,226,227,228,229,230,231,232,233,412,416,417,421,439,440,441,445,446,447,459,464,465,469,540,548,601,610,612,617,895,900,902,907,286,287,600,602,609,611,616,684,687,688,703,704,706,10,11,12,13,14,15,16,17,20,21,22,23,24,25,26,27,28,29,32,40,41,43,122,123,124,125,126,127,131,132,133,135,136,138,139,141,142,143,144,145,146,147,148,149,150,151,152,153,154,155,156,157,158,159,160,161,162,163,164,165,236,237,282,283,284,285,288,289,290,291,303,304,305,306,314,315,316,317,346,360,371,391,392,393,396,397,408,409,410,411,428,429,430,431,432,433,434,442,443,444,448,449,450,451,452,475,476,477,478,479,480,481,482,483,484,491,492,493,494,495,500,501,507,508,510,513,514,525,526,527,528,529,530,531,533,536,547,551,552,582,583,584,585,586,587,588,589,596,597,598,599,603,604,605,606,607,608,613,614,615,623,624,625,626,629,630,631,634,635,638,639,640,641,642,643,644,647,648,649,650,651,652,653,654,655,656,657,675,723,724,741,742,743,744,745,746,747,748,749,750,751,752,753,754,872,875,914,915,916,917,918,921,922,923,924,925,926,927,928,929,930,931,932,933,934,935,936,937,99,100,620,728,779,836,837,33,369,955,51,53,105,343,350,357,362,366,368,378,380,387,532,565,568,570,593,664,665,671,101,102,103,104,277,278,322,323,400,403,455,458,496,497,498,499,571,572,873,878,879,880,881,882,887,888,889,890,891,34,44,50,52,54,55,60,62,68,69,71,72,73,74,77,78,79,83,84,86,90,92,324,325,328,334,335,336,337,338,339,340,355,370,372,376,422,425,578,662,678,679,683,685,686,701,702,705,773,774,892,893,35,36,106,107,367,381,382,383,384,386,388,390,502,503,504,505,534,535,569,666,667,668,669,670,672,720,721,939,940,941,942,943,944,945,947,948,949,950,4,385,862,5,6,7,8,18,19,437,438,621,622,632,633,645,646,3,9,30,31,37,38,39,42,45,46,47,49,56,57,59,61,63,64,65,66,67,70,80,81,82,85,87,89,91,93,94,95,97,331,332,333,342,344,347,348,349,351,352,353,354,356,358,361,363,364,365,373,375,377,379,389,394,395,435,436,506,509,562,564,566,567,575,576,577,590,592,618,619,627,628,658,660,661,663,673,674,676,677,722,725,757,758,759,760,761,762,763,764,765,766,767,768,769,770,787,850,854,855,856,857,858,859,867,868,869,874,938,946,];
static ASSEMBLY_LITERALS:&[u64]=&[];
const MAX_INSTRUCTION_BYTES:usize=4;
const MAX_SYNTAX_OPERANDS:usize=4;
struct Syntax{pattern:&'static[u8],display:&'static str,parts:&'static[(u32,u32)]}
static SYNTAXES:&[Syntax]=&[
Syntax{pattern:b"absq_s.ph\xff\x00,\xff\x01",display:"absq_s.ph {rt}, {rs}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"absq_s.qb\xff\x00,\xff\x01",display:"absq_s.qb {rt}, {rs}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"absq_s.w\xff\x00,\xff\x01",display:"absq_s.w {rt}, {rs}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"addiupc\xff\x00,\xff\x01",display:"addiupc {rs}, {imm}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"addiupc\xff\x00,\xff\x01",display:"addiupc {rt}, {imm}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"addiur1sp\xff\x00,\xff\x01",display:"addiur1sp {rd}, {imm}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"addiur2\xff\x00,\xff\x01,\xff\x02",display:"addiur2 {rd}, {rs}, {imm}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"addius5\xff\x00,\xff\x01",display:"addius5 {rd}, {imm}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"addiusp\xff\x00",display:"addiusp {imm}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"addiu\xff\x00,\xff\x01,\xff\x02",display:"addiu {rt}, {rs}, {imm16}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"addqh.ph\xff\x00,\xff\x01,\xff\x02",display:"addqh.ph {rd}, {rs}, {rt}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"addqh_r.ph\xff\x00,\xff\x01,\xff\x02",display:"addqh_r.ph {rd}, {rs}, {rt}",parts:&[(0,11),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"addqh_r.w\xff\x00,\xff\x01,\xff\x02",display:"addqh_r.w {rd}, {rs}, {rt}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"addqh.w\xff\x00,\xff\x01,\xff\x02",display:"addqh.w {rd}, {rs}, {rt}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"addq.ph\xff\x00,\xff\x01,\xff\x02",display:"addq.ph {rd}, {rs}, {rt}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"addq_s.ph\xff\x00,\xff\x01,\xff\x02",display:"addq_s.ph {rd}, {rs}, {rt}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"addq_s.w\xff\x00,\xff\x01,\xff\x02",display:"addq_s.w {rd}, {rs}, {rt}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"addsc\xff\x00,\xff\x01,\xff\x02",display:"addsc {rd}, {rs}, {rt}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"addu16\xff\x00,\xff\x01,\xff\x02",display:"addu16 {rd}, {rs}, {rt}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"adduh.qb\xff\x00,\xff\x01,\xff\x02",display:"adduh.qb {rd}, {rs}, {rt}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"adduh_r.qb\xff\x00,\xff\x01,\xff\x02",display:"adduh_r.qb {rd}, {rs}, {rt}",parts:&[(0,11),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"addu\xff\x00,\xff\x01,\xff\x02",display:"addu {rd}, {rs}, {rt}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"addu.ph\xff\x00,\xff\x01,\xff\x02",display:"addu.ph {rd}, {rs}, {rt}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"addu.qb\xff\x00,\xff\x01,\xff\x02",display:"addu.qb {rd}, {rs}, {rt}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"addu_s.ph\xff\x00,\xff\x01,\xff\x02",display:"addu_s.ph {rd}, {rs}, {rt}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"addu_s.qb\xff\x00,\xff\x01,\xff\x02",display:"addu_s.qb {rd}, {rs}, {rt}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"addwc\xff\x00,\xff\x01,\xff\x02",display:"addwc {rd}, {rs}, {rt}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"add\xff\x00,\xff\x01,\xff\x02",display:"add {rd}, {rs}, {rt}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"addi\xff\x00,\xff\x01,\xff\x02",display:"addi {rt}, {rs}, {imm16}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"align\xff\x00,\xff\x01,\xff\x02,\xff\x03",display:"align {rd}, {rs}, {rt}, {bp}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX-1),(3,u32::MAX),]},
Syntax{pattern:b"aluipc\xff\x00,\xff\x01",display:"aluipc {rt}, {imm}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"and16\xff\x01,\xff\x00",display:"and16 {rt}, {rs}",parts:&[(0,6),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"andi16\xff\x00,\xff\x01,\xff\x02",display:"andi16 {rd}, {rs}, {imm}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"andi\xff\x00,\xff\x01,\xff\x02",display:"andi {rt}, {rs}, {imm16}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"and\xff\x00,\xff\x01,\xff\x02",display:"and {rd}, {rs}, {rt}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"append\xff\x00,\xff\x01,\xff\x02",display:"append {rt}, {rs}, {sa}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"auipc\xff\x00,\xff\x01",display:"auipc {rt}, {imm}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"aui\xff\x00,\xff\x01,\xff\x02",display:"aui {rt}, {rs}, {imm}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"b16\xff\x00",display:"b16 {offset}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"balc\xff\x00",display:"balc {offset}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"balign\xff\x00,\xff\x01,\xff\x02",display:"balign {rt}, {rs}, {bp}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"bc16\xff\x00",display:"bc16 {offset}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"bc1eqzc\xff\x00,\xff\x01",display:"bc1eqzc {rt}, {offset}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"bc1f\xff\x00,\xff\x01",display:"bc1f {fcc}, {offset}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"bc1nezc\xff\x00,\xff\x01",display:"bc1nezc {rt}, {offset}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"bc1t\xff\x00,\xff\x01",display:"bc1t {fcc}, {offset}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"bc2eqzc\xff\x00,\xff\x01",display:"bc2eqzc {rt}, {offset}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"bc2nezc\xff\x00,\xff\x01",display:"bc2nezc {rt}, {offset}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"bc\xff\x00",display:"bc {offset}",parts:&[(0,3),(0,u32::MAX),]},
Syntax{pattern:b"beqc\xff\x00,\xff\x01,\xff\x02",display:"beqc {rs}, {rt}, {offset}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"beqc\xff\x01,\xff\x00,\xff\x02",display:"beqc {rt}, {rs}, {offset}",parts:&[(0,5),(1,u32::MAX-1),(0,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"beqz16\xff\x00,\xff\x01",display:"beqz16 {rs}, {offset}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"beqzalc\xff\x00,\xff\x01",display:"beqzalc {rt}, {offset}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"beqzc16\xff\x00,\xff\x01",display:"beqzc16 {rs}, {offset}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"beqzc\xff\x00,\xff\x01",display:"beqzc {rs}, {offset}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"beq\xff\x00,\xff\x01,\xff\x02",display:"beq {rs}, {rt}, {offset}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"bgec\xff\x00,\xff\x01,\xff\x02",display:"bgec {rs}, {rt}, {offset}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"bgeuc\xff\x00,\xff\x01,\xff\x02",display:"bgeuc {rs}, {rt}, {offset}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"bgezalc\xff\x00,\xff\x01",display:"bgezalc {rt}, {offset}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"bgezals\xff\x00,\xff\x01",display:"bgezals {rs}, {offset}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"bgezal\xff\x00,\xff\x01",display:"bgezal {rs}, {offset}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"bgezc\xff\x00,\xff\x01",display:"bgezc {rt}, {offset}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"bgez\xff\x00,\xff\x01",display:"bgez {rs}, {offset}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"bgtzalc\xff\x00,\xff\x01",display:"bgtzalc {rt}, {offset}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"bgtzc\xff\x00,\xff\x01",display:"bgtzc {rt}, {offset}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"bgtz\xff\x00,\xff\x01",display:"bgtz {rs}, {offset}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"bitrev\xff\x00,\xff\x01",display:"bitrev {rt}, {rs}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"bitswap\xff\x00,\xff\x01",display:"bitswap {rd}, {rt}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"blezalc\xff\x00,\xff\x01",display:"blezalc {rt}, {offset}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"blezc\xff\x00,\xff\x01",display:"blezc {rt}, {offset}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"blez\xff\x00,\xff\x01",display:"blez {rs}, {offset}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"bltc\xff\x00,\xff\x01,\xff\x02",display:"bltc {rs}, {rt}, {offset}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"bltuc\xff\x00,\xff\x01,\xff\x02",display:"bltuc {rs}, {rt}, {offset}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"bltzalc\xff\x00,\xff\x01",display:"bltzalc {rt}, {offset}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"bltzals\xff\x00,\xff\x01",display:"bltzals {rs}, {offset}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"bltzal\xff\x00,\xff\x01",display:"bltzal {rs}, {offset}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"bltzc\xff\x00,\xff\x01",display:"bltzc {rt}, {offset}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"bltz\xff\x00,\xff\x01",display:"bltz {rs}, {offset}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"bnec\xff\x00,\xff\x01,\xff\x02",display:"bnec {rs}, {rt}, {offset}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"bnec\xff\x01,\xff\x00,\xff\x02",display:"bnec {rt}, {rs}, {offset}",parts:&[(0,5),(1,u32::MAX-1),(0,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"bnez16\xff\x00,\xff\x01",display:"bnez16 {rs}, {offset}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"bnezalc\xff\x00,\xff\x01",display:"bnezalc {rt}, {offset}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"bnezc16\xff\x00,\xff\x01",display:"bnezc16 {rs}, {offset}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"bnezc\xff\x00,\xff\x01",display:"bnezc {rs}, {offset}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"bne\xff\x00,\xff\x01,\xff\x02",display:"bne {rs}, {rt}, {offset}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"bnvc\xff\x00,\xff\x01,\xff\x02",display:"bnvc {rt}, {rs}, {offset}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"bnvc\xff\x01,\xff\x00,\xff\x02",display:"bnvc {rs}, {rt}, {offset}",parts:&[(0,5),(1,u32::MAX-1),(0,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"bovc\xff\x00,\xff\x01,\xff\x02",display:"bovc {rt}, {rs}, {offset}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"bovc\xff\x01,\xff\x00,\xff\x02",display:"bovc {rs}, {rt}, {offset}",parts:&[(0,5),(1,u32::MAX-1),(0,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"bposge32c\xff\x00",display:"bposge32c {offset}",parts:&[(0,10),(0,u32::MAX),]},
Syntax{pattern:b"bposge32\xff\x00",display:"bposge32 {offset}",parts:&[(0,9),(0,u32::MAX),]},
Syntax{pattern:b"break16\xff\x00",display:"break16 {code_}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"break\xff\x00,\xff\x01",display:"break {code_1}, {code_2}",parts:&[(0,6),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"cachee\xff\x02,\xff\x00(\xff\x01)",display:"cachee {hint}, {addr_offset}({addr_base})",parts:&[(0,7),(2,u32::MAX),(13,15),(0,u32::MAX),(28,29),(1,u32::MAX),(40,41),]},
Syntax{pattern:b"cache\xff\x02,\xff\x00(\xff\x01)",display:"cache {hint}, {addr_offset}({addr_base})",parts:&[(0,6),(2,u32::MAX),(12,14),(0,u32::MAX),(27,28),(1,u32::MAX),(39,40),]},
Syntax{pattern:b"ceil.l.d\xff\x00,\xff\x01",display:"ceil.l.d {ft}, {fs}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"ceil.l.s\xff\x00,\xff\x01",display:"ceil.l.s {ft}, {fs}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"ceil.w.d\xff\x00,\xff\x01",display:"ceil.w.d {ft}, {fs}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"ceil.w.d\xff\x00,\xff\x01",display:"ceil.w.d {fd}, {fs}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"ceil.w.s\xff\x00,\xff\x01",display:"ceil.w.s {fd}, {fs}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"ceil.w.s\xff\x00,\xff\x01",display:"ceil.w.s {ft}, {fs}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"cfc1\xff\x00,\xff\x01",display:"cfc1 {rt}, {fs}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"cfc2\xff\x00,\xff\x01",display:"cfc2 {rt}, {impl}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"class.d\xff\x00,\xff\x01",display:"class.d {fd}, {fs}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"class.s\xff\x00,\xff\x01",display:"class.s {fd}, {fs}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"clo\xff\x00,\xff\x01",display:"clo {rd}, {rs}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"clo\xff\x00,\xff\x01",display:"clo {rt}, {rs}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"clz\xff\x00,\xff\x01",display:"clz {rd}, {rs}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"clz\xff\x00,\xff\x01",display:"clz {rt}, {rs}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"cmpgdu.eq.qb\xff\x00,\xff\x01,\xff\x02",display:"cmpgdu.eq.qb {rd}, {rs}, {rt}",parts:&[(0,13),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmpgdu.le.qb\xff\x00,\xff\x01,\xff\x02",display:"cmpgdu.le.qb {rd}, {rs}, {rt}",parts:&[(0,13),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmpgdu.lt.qb\xff\x00,\xff\x01,\xff\x02",display:"cmpgdu.lt.qb {rd}, {rs}, {rt}",parts:&[(0,13),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmpgu.eq.qb\xff\x00,\xff\x01,\xff\x02",display:"cmpgu.eq.qb {rd}, {rs}, {rt}",parts:&[(0,12),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmpgu.le.qb\xff\x00,\xff\x01,\xff\x02",display:"cmpgu.le.qb {rd}, {rs}, {rt}",parts:&[(0,12),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmpgu.lt.qb\xff\x00,\xff\x01,\xff\x02",display:"cmpgu.lt.qb {rd}, {rs}, {rt}",parts:&[(0,12),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmpu.eq.qb\xff\x00,\xff\x01",display:"cmpu.eq.qb {rs}, {rt}",parts:&[(0,11),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"cmpu.le.qb\xff\x00,\xff\x01",display:"cmpu.le.qb {rs}, {rt}",parts:&[(0,11),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"cmpu.lt.qb\xff\x00,\xff\x01",display:"cmpu.lt.qb {rs}, {rt}",parts:&[(0,11),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"cmp.af.d\xff\x00,\xff\x01,\xff\x02",display:"cmp.af.d {fd}, {fs}, {ft}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmp.af.s\xff\x00,\xff\x01,\xff\x02",display:"cmp.af.s {fd}, {fs}, {ft}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmp.eq.d\xff\x00,\xff\x01,\xff\x02",display:"cmp.eq.d {fd}, {fs}, {ft}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmp.eq.ph\xff\x00,\xff\x01",display:"cmp.eq.ph {rs}, {rt}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"cmp.eq.s\xff\x00,\xff\x01,\xff\x02",display:"cmp.eq.s {fd}, {fs}, {ft}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmp.le.d\xff\x00,\xff\x01,\xff\x02",display:"cmp.le.d {fd}, {fs}, {ft}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmp.le.ph\xff\x00,\xff\x01",display:"cmp.le.ph {rs}, {rt}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"cmp.le.s\xff\x00,\xff\x01,\xff\x02",display:"cmp.le.s {fd}, {fs}, {ft}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmp.lt.d\xff\x00,\xff\x01,\xff\x02",display:"cmp.lt.d {fd}, {fs}, {ft}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmp.lt.ph\xff\x00,\xff\x01",display:"cmp.lt.ph {rs}, {rt}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"cmp.lt.s\xff\x00,\xff\x01,\xff\x02",display:"cmp.lt.s {fd}, {fs}, {ft}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmp.saf.d\xff\x00,\xff\x01,\xff\x02",display:"cmp.saf.d {fd}, {fs}, {ft}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmp.saf.s\xff\x00,\xff\x01,\xff\x02",display:"cmp.saf.s {fd}, {fs}, {ft}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmp.seq.d\xff\x00,\xff\x01,\xff\x02",display:"cmp.seq.d {fd}, {fs}, {ft}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmp.seq.s\xff\x00,\xff\x01,\xff\x02",display:"cmp.seq.s {fd}, {fs}, {ft}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmp.sle.d\xff\x00,\xff\x01,\xff\x02",display:"cmp.sle.d {fd}, {fs}, {ft}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmp.sle.s\xff\x00,\xff\x01,\xff\x02",display:"cmp.sle.s {fd}, {fs}, {ft}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmp.slt.d\xff\x00,\xff\x01,\xff\x02",display:"cmp.slt.d {fd}, {fs}, {ft}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmp.slt.s\xff\x00,\xff\x01,\xff\x02",display:"cmp.slt.s {fd}, {fs}, {ft}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmp.sueq.d\xff\x00,\xff\x01,\xff\x02",display:"cmp.sueq.d {fd}, {fs}, {ft}",parts:&[(0,11),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmp.sueq.s\xff\x00,\xff\x01,\xff\x02",display:"cmp.sueq.s {fd}, {fs}, {ft}",parts:&[(0,11),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmp.sule.d\xff\x00,\xff\x01,\xff\x02",display:"cmp.sule.d {fd}, {fs}, {ft}",parts:&[(0,11),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmp.sule.s\xff\x00,\xff\x01,\xff\x02",display:"cmp.sule.s {fd}, {fs}, {ft}",parts:&[(0,11),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmp.sult.d\xff\x00,\xff\x01,\xff\x02",display:"cmp.sult.d {fd}, {fs}, {ft}",parts:&[(0,11),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmp.sult.s\xff\x00,\xff\x01,\xff\x02",display:"cmp.sult.s {fd}, {fs}, {ft}",parts:&[(0,11),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmp.sun.d\xff\x00,\xff\x01,\xff\x02",display:"cmp.sun.d {fd}, {fs}, {ft}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmp.sun.s\xff\x00,\xff\x01,\xff\x02",display:"cmp.sun.s {fd}, {fs}, {ft}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmp.ueq.d\xff\x00,\xff\x01,\xff\x02",display:"cmp.ueq.d {fd}, {fs}, {ft}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmp.ueq.s\xff\x00,\xff\x01,\xff\x02",display:"cmp.ueq.s {fd}, {fs}, {ft}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmp.ule.d\xff\x00,\xff\x01,\xff\x02",display:"cmp.ule.d {fd}, {fs}, {ft}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmp.ule.s\xff\x00,\xff\x01,\xff\x02",display:"cmp.ule.s {fd}, {fs}, {ft}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmp.ult.d\xff\x00,\xff\x01,\xff\x02",display:"cmp.ult.d {fd}, {fs}, {ft}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmp.ult.s\xff\x00,\xff\x01,\xff\x02",display:"cmp.ult.s {fd}, {fs}, {ft}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmp.un.d\xff\x00,\xff\x01,\xff\x02",display:"cmp.un.d {fd}, {fs}, {ft}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"cmp.un.s\xff\x00,\xff\x01,\xff\x02",display:"cmp.un.s {fd}, {fs}, {ft}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"ctc1\xff\x01,\xff\x00",display:"ctc1 {rt}, {fs}",parts:&[(0,5),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"ctc2\xff\x01,\xff\x00",display:"ctc2 {rt}, {impl}",parts:&[(0,5),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"cvt.d.s\xff\x00,\xff\x01",display:"cvt.d.s {fd}, {fs}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"cvt.d.w\xff\x00,\xff\x01",display:"cvt.d.w {fd}, {fs}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"cvt.d.l\xff\x00,\xff\x01",display:"cvt.d.l {ft}, {fs}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"cvt.l.d\xff\x00,\xff\x01",display:"cvt.l.d {fd}, {fs}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"cvt.l.d\xff\x00,\xff\x01",display:"cvt.l.d {ft}, {fs}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"cvt.l.s\xff\x00,\xff\x01",display:"cvt.l.s {fd}, {fs}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"cvt.l.s\xff\x00,\xff\x01",display:"cvt.l.s {ft}, {fs}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"cvt.s.d\xff\x00,\xff\x01",display:"cvt.s.d {fd}, {fs}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"cvt.s.l\xff\x00,\xff\x01",display:"cvt.s.l {ft}, {fs}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"cvt.s.w\xff\x00,\xff\x01",display:"cvt.s.w {fd}, {fs}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"cvt.s.w\xff\x00,\xff\x01",display:"cvt.s.w {ft}, {fs}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"cvt.w.d\xff\x00,\xff\x01",display:"cvt.w.d {fd}, {fs}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"cvt.w.s\xff\x00,\xff\x01",display:"cvt.w.s {fd}, {fs}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"cvt.w.s\xff\x00,\xff\x01",display:"cvt.w.s {ft}, {fs}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"c.eq.d\xff\x00,\xff\x01,\xff\x02",display:"c.eq.d {fcc}, {fs}, {ft}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"c.eq.s\xff\x00,\xff\x01,\xff\x02",display:"c.eq.s {fcc}, {fs}, {ft}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"c.f.d\xff\x00,\xff\x01,\xff\x02",display:"c.f.d {fcc}, {fs}, {ft}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"c.f.s\xff\x00,\xff\x01,\xff\x02",display:"c.f.s {fcc}, {fs}, {ft}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"c.le.d\xff\x00,\xff\x01,\xff\x02",display:"c.le.d {fcc}, {fs}, {ft}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"c.le.s\xff\x00,\xff\x01,\xff\x02",display:"c.le.s {fcc}, {fs}, {ft}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"c.lt.d\xff\x00,\xff\x01,\xff\x02",display:"c.lt.d {fcc}, {fs}, {ft}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"c.lt.s\xff\x00,\xff\x01,\xff\x02",display:"c.lt.s {fcc}, {fs}, {ft}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"c.nge.d\xff\x00,\xff\x01,\xff\x02",display:"c.nge.d {fcc}, {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"c.nge.s\xff\x00,\xff\x01,\xff\x02",display:"c.nge.s {fcc}, {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"c.ngle.d\xff\x00,\xff\x01,\xff\x02",display:"c.ngle.d {fcc}, {fs}, {ft}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"c.ngle.s\xff\x00,\xff\x01,\xff\x02",display:"c.ngle.s {fcc}, {fs}, {ft}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"c.ngl.d\xff\x00,\xff\x01,\xff\x02",display:"c.ngl.d {fcc}, {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"c.ngl.s\xff\x00,\xff\x01,\xff\x02",display:"c.ngl.s {fcc}, {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"c.ngt.d\xff\x00,\xff\x01,\xff\x02",display:"c.ngt.d {fcc}, {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"c.ngt.s\xff\x00,\xff\x01,\xff\x02",display:"c.ngt.s {fcc}, {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"c.ole.d\xff\x00,\xff\x01,\xff\x02",display:"c.ole.d {fcc}, {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"c.ole.s\xff\x00,\xff\x01,\xff\x02",display:"c.ole.s {fcc}, {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"c.olt.d\xff\x00,\xff\x01,\xff\x02",display:"c.olt.d {fcc}, {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"c.olt.s\xff\x00,\xff\x01,\xff\x02",display:"c.olt.s {fcc}, {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"c.seq.d\xff\x00,\xff\x01,\xff\x02",display:"c.seq.d {fcc}, {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"c.seq.s\xff\x00,\xff\x01,\xff\x02",display:"c.seq.s {fcc}, {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"c.sf.d\xff\x00,\xff\x01,\xff\x02",display:"c.sf.d {fcc}, {fs}, {ft}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"c.sf.s\xff\x00,\xff\x01,\xff\x02",display:"c.sf.s {fcc}, {fs}, {ft}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"c.ueq.d\xff\x00,\xff\x01,\xff\x02",display:"c.ueq.d {fcc}, {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"c.ueq.s\xff\x00,\xff\x01,\xff\x02",display:"c.ueq.s {fcc}, {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"c.ule.d\xff\x00,\xff\x01,\xff\x02",display:"c.ule.d {fcc}, {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"c.ule.s\xff\x00,\xff\x01,\xff\x02",display:"c.ule.s {fcc}, {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"c.ult.d\xff\x00,\xff\x01,\xff\x02",display:"c.ult.d {fcc}, {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"c.ult.s\xff\x00,\xff\x01,\xff\x02",display:"c.ult.s {fcc}, {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"c.un.d\xff\x00,\xff\x01,\xff\x02",display:"c.un.d {fcc}, {fs}, {ft}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"c.un.s\xff\x00,\xff\x01,\xff\x02",display:"c.un.s {fcc}, {fs}, {ft}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"deret",display:"deret",parts:&[(0,5),]},
Syntax{pattern:b"divu\xff\x00,\xff\x01,\xff\x02",display:"divu {rd}, {rs}, {rt}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"div\xff\x00,\xff\x01,\xff\x02",display:"div {rd}, {rs}, {rt}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"di\xff\x00",display:"di {rt}",parts:&[(0,3),(0,u32::MAX),]},
Syntax{pattern:b"dpaqx_sa.w.ph\xff\x00,\xff\x01,\xff\x02",display:"dpaqx_sa.w.ph {ac}, {rs}, {rt}",parts:&[(0,14),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"dpaqx_s.w.ph\xff\x00,\xff\x01,\xff\x02",display:"dpaqx_s.w.ph {ac}, {rs}, {rt}",parts:&[(0,13),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"dpaq_sa.l.w\xff\x00,\xff\x01,\xff\x02",display:"dpaq_sa.l.w {ac}, {rs}, {rt}",parts:&[(0,12),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"dpaq_s.w.ph\xff\x00,\xff\x01,\xff\x02",display:"dpaq_s.w.ph {ac}, {rs}, {rt}",parts:&[(0,12),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"dpau.h.qbl\xff\x00,\xff\x01,\xff\x02",display:"dpau.h.qbl {ac}, {rs}, {rt}",parts:&[(0,11),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"dpau.h.qbr\xff\x00,\xff\x01,\xff\x02",display:"dpau.h.qbr {ac}, {rs}, {rt}",parts:&[(0,11),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"dpax.w.ph\xff\x00,\xff\x01,\xff\x02",display:"dpax.w.ph {ac}, {rs}, {rt}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"dpa.w.ph\xff\x00,\xff\x01,\xff\x02",display:"dpa.w.ph {ac}, {rs}, {rt}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"dpsqx_sa.w.ph\xff\x00,\xff\x01,\xff\x02",display:"dpsqx_sa.w.ph {ac}, {rs}, {rt}",parts:&[(0,14),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"dpsqx_s.w.ph\xff\x00,\xff\x01,\xff\x02",display:"dpsqx_s.w.ph {ac}, {rs}, {rt}",parts:&[(0,13),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"dpsq_sa.l.w\xff\x00,\xff\x01,\xff\x02",display:"dpsq_sa.l.w {ac}, {rs}, {rt}",parts:&[(0,12),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"dpsq_s.w.ph\xff\x00,\xff\x01,\xff\x02",display:"dpsq_s.w.ph {ac}, {rs}, {rt}",parts:&[(0,12),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"dpsu.h.qbl\xff\x00,\xff\x01,\xff\x02",display:"dpsu.h.qbl {ac}, {rs}, {rt}",parts:&[(0,11),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"dpsu.h.qbr\xff\x00,\xff\x01,\xff\x02",display:"dpsu.h.qbr {ac}, {rs}, {rt}",parts:&[(0,11),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"dpsx.w.ph\xff\x00,\xff\x01,\xff\x02",display:"dpsx.w.ph {ac}, {rs}, {rt}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"dps.w.ph\xff\x00,\xff\x01,\xff\x02",display:"dps.w.ph {ac}, {rs}, {rt}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"dvp\xff\x00",display:"dvp {rs}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"ehb",display:"ehb",parts:&[(0,3),]},
Syntax{pattern:b"ei\xff\x00",display:"ei {rt}",parts:&[(0,3),(0,u32::MAX),]},
Syntax{pattern:b"eretnc",display:"eretnc",parts:&[(0,6),]},
Syntax{pattern:b"eret",display:"eret",parts:&[(0,4),]},
Syntax{pattern:b"evp\xff\x00",display:"evp {rs}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"extpdpv\xff\x00,\xff\x01,\xff\x02",display:"extpdpv {rt}, {ac}, {rs}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"extpdp\xff\x00,\xff\x01,\xff\x02",display:"extpdp {rt}, {ac}, {imm}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"extpv\xff\x00,\xff\x01,\xff\x02",display:"extpv {rt}, {ac}, {rs}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"extp\xff\x00,\xff\x01,\xff\x02",display:"extp {rt}, {ac}, {imm}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"extrv_rs.w\xff\x00,\xff\x01,\xff\x02",display:"extrv_rs.w {rt}, {ac}, {rs}",parts:&[(0,11),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"extrv_r.w\xff\x00,\xff\x01,\xff\x02",display:"extrv_r.w {rt}, {ac}, {rs}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"extrv_s.h\xff\x00,\xff\x01,\xff\x02",display:"extrv_s.h {rt}, {ac}, {rs}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"extrv.w\xff\x00,\xff\x01,\xff\x02",display:"extrv.w {rt}, {ac}, {rs}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"extr_rs.w\xff\x00,\xff\x01,\xff\x02",display:"extr_rs.w {rt}, {ac}, {imm}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"extr_r.w\xff\x00,\xff\x01,\xff\x02",display:"extr_r.w {rt}, {ac}, {imm}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"extr_s.h\xff\x00,\xff\x01,\xff\x02",display:"extr_s.h {rt}, {ac}, {imm}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"extr.w\xff\x00,\xff\x01,\xff\x02",display:"extr.w {rt}, {ac}, {imm}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"ext\xff\x00,\xff\x01,\xff\x02,\xff\x03",display:"ext {rt}, {rs}, {pos}, {size}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),(21,23),(3,u32::MAX),]},
Syntax{pattern:b"abs.d\xff\x00,\xff\x01",display:"abs.d {fd}, {fs}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"abs.s\xff\x00,\xff\x01",display:"abs.s {fd}, {fs}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"add.d\xff\x00,\xff\x01,\xff\x02",display:"add.d {fd}, {fs}, {ft}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"add.s\xff\x00,\xff\x01,\xff\x02",display:"add.s {fd}, {fs}, {ft}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"add.s\xff\x00,\xff\x02,\xff\x01",display:"add.s {fd}, {fs}, {ft}",parts:&[(0,6),(0,u32::MAX-1),(2,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"c.\xff\x02.d\xff\x00,\xff\x01",display:"c.{cond}.d {fs}, {ft}",parts:&[(0,2),(2,u32::MAX),(8,11),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"c.\xff\x02.s\xff\x00,\xff\x01",display:"c.{cond}.s {fs}, {ft}",parts:&[(0,2),(2,u32::MAX),(8,11),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"div.d\xff\x00,\xff\x01,\xff\x02",display:"div.d {fd}, {fs}, {ft}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"div.s\xff\x00,\xff\x01,\xff\x02",display:"div.s {fd}, {fs}, {ft}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"div.s\xff\x00,\xff\x02,\xff\x01",display:"div.s {fd}, {fs}, {ft}",parts:&[(0,6),(0,u32::MAX-1),(2,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"floor.l.d\xff\x00,\xff\x01",display:"floor.l.d {ft}, {fs}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"floor.l.s\xff\x00,\xff\x01",display:"floor.l.s {ft}, {fs}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"floor.w.d\xff\x00,\xff\x01",display:"floor.w.d {ft}, {fs}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"floor.w.d\xff\x00,\xff\x01",display:"floor.w.d {fd}, {fs}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"floor.w.s\xff\x00,\xff\x01",display:"floor.w.s {fd}, {fs}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"floor.w.s\xff\x00,\xff\x01",display:"floor.w.s {ft}, {fs}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"mov.d\xff\x00,\xff\x01",display:"mov.d {fd}, {fs}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"mov.d\xff\x00,\xff\x01",display:"mov.d {ft}, {fs}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"mov.s\xff\x00,\xff\x01",display:"mov.s {fd}, {fs}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"mov.s\xff\x00,\xff\x01",display:"mov.s {ft}, {fs}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"mul.d\xff\x00,\xff\x01,\xff\x02",display:"mul.d {fd}, {fs}, {ft}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"mul.s\xff\x00,\xff\x01,\xff\x02",display:"mul.s {fd}, {fs}, {ft}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"mul.s\xff\x00,\xff\x02,\xff\x01",display:"mul.s {fd}, {fs}, {ft}",parts:&[(0,6),(0,u32::MAX-1),(2,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"neg.d\xff\x00,\xff\x01",display:"neg.d {fd}, {fs}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"neg.s\xff\x00,\xff\x01",display:"neg.s {fd}, {fs}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"neg.s\xff\x00,\xff\x01",display:"neg.s {ft}, {fs}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"sqrt.d\xff\x00,\xff\x01",display:"sqrt.d {fd}, {fs}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"sqrt.s\xff\x00,\xff\x01",display:"sqrt.s {fd}, {fs}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"sub.d\xff\x00,\xff\x01,\xff\x02",display:"sub.d {fd}, {fs}, {ft}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"sub.s\xff\x00,\xff\x01,\xff\x02",display:"sub.s {fd}, {fs}, {ft}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"sub.s\xff\x00,\xff\x02,\xff\x01",display:"sub.s {fd}, {fs}, {ft}",parts:&[(0,6),(0,u32::MAX-1),(2,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"ginvi\xff\x00",display:"ginvi {rs}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"ginvt\xff\x00,\xff\x01",display:"ginvt {rs}, {type}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"hypcall\xff\x00",display:"hypcall {code_}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"insv\xff\x00,\xff\x01",display:"insv {rt}, {rs}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"ins\xff\x00,\xff\x01,\xff\x02,\xff\x03",display:"ins {rt}, {rs}, {pos}, {size}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),(21,23),(3,u32::MAX),]},
Syntax{pattern:b"jalr\xff\x00",display:"jalr {rs}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"jalrc.hb\xff\x00,\xff\x01",display:"jalrc.hb {rt}, {rs}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"jalrc\xff\x00,\xff\x01",display:"jalrc {rt}, {rs}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"jalrs16\xff\x00",display:"jalrs16 {rs}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"jalrs\xff\x00,\xff\x01",display:"jalrs {rd}, {rs}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"jalr\xff\x00,\xff\x01",display:"jalr {rd}, {rs}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"jals\xff\x00",display:"jals {target}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"jalx\xff\x00",display:"jalx {target}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"jal\xff\x00",display:"jal {target}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"jialc\xff\x00,\xff\x01",display:"jialc {rt}, {offset}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"jic\xff\x00,\xff\x01",display:"jic {rt}, {offset}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"jr16\xff\x00",display:"jr16 {rs}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"jraddiusp\xff\x00",display:"jraddiusp {imm}",parts:&[(0,10),(0,u32::MAX),]},
Syntax{pattern:b"jrc\xff\x00",display:"jrc {rs}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"jrc16\xff\x00",display:"jrc16 {rs}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"jrcaddiusp\xff\x00",display:"jrcaddiusp {imm}",parts:&[(0,11),(0,u32::MAX),]},
Syntax{pattern:b"jr\xff\x00",display:"jr {rs}",parts:&[(0,3),(0,u32::MAX),]},
Syntax{pattern:b"j\xff\x00",display:"j {target}",parts:&[(0,2),(0,u32::MAX),]},
Syntax{pattern:b"lbe\xff\x00,\xff\x01(\xff\x02)",display:"lbe {rt}, {addr_offset}({addr_base})",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),(23,24),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"lbu16\xff\x00,\xff\x01(\xff\x02)",display:"lbu16 {rt}, {addr_offset}({addr_base})",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),(25,26),(2,u32::MAX),(37,38),]},
Syntax{pattern:b"lbu\xff\x00,\xff\x01(\xff\x02)",display:"lbu {rt}, {addr_offset}({addr_base})",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),(23,24),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"lbux\xff\x00,\xff\x02(\xff\x01)",display:"lbux {rd}, {index}({base})",parts:&[(0,5),(0,u32::MAX-1),(2,u32::MAX),(18,19),(1,u32::MAX),(25,26),]},
Syntax{pattern:b"lb\xff\x00,\xff\x01(\xff\x02)",display:"lb {rt}, {addr_offset}({addr_base})",parts:&[(0,3),(0,u32::MAX-1),(1,u32::MAX),(22,23),(2,u32::MAX),(34,35),]},
Syntax{pattern:b"lbue\xff\x00,\xff\x01(\xff\x02)",display:"lbue {rt}, {addr_offset}({addr_base})",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),(24,25),(2,u32::MAX),(36,37),]},
Syntax{pattern:b"ldc1\xff\x00,\xff\x01(\xff\x02)",display:"ldc1 {ft}, {addr_offset}({addr_base})",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),(24,25),(2,u32::MAX),(36,37),]},
Syntax{pattern:b"ldc1\xff\x00,\xff\x01(\xff\x02)",display:"ldc1 {rt}, {addr_offset}({addr_base})",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),(24,25),(2,u32::MAX),(36,37),]},
Syntax{pattern:b"ldc2\xff\x00,\xff\x01(\xff\x02)",display:"ldc2 {rt}, {addr_offset}({addr_base})",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),(24,25),(2,u32::MAX),(36,37),]},
Syntax{pattern:b"addiu\xff\x00,\xff\x02,\xff\x01",display:"addiu {rt}, {addr_base}, {addr_offset}",parts:&[(0,6),(0,u32::MAX-1),(2,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"lhe\xff\x00,\xff\x01(\xff\x02)",display:"lhe {rt}, {addr_offset}({addr_base})",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),(23,24),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"lhu16\xff\x00,\xff\x01(\xff\x02)",display:"lhu16 {rt}, {addr_offset}({addr_base})",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),(25,26),(2,u32::MAX),(37,38),]},
Syntax{pattern:b"lhu\xff\x00,\xff\x01(\xff\x02)",display:"lhu {rt}, {addr_offset}({addr_base})",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),(23,24),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"lhx\xff\x00,\xff\x02(\xff\x01)",display:"lhx {rd}, {index}({base})",parts:&[(0,4),(0,u32::MAX-1),(2,u32::MAX),(17,18),(1,u32::MAX),(24,25),]},
Syntax{pattern:b"lh\xff\x00,\xff\x01(\xff\x02)",display:"lh {rt}, {addr_offset}({addr_base})",parts:&[(0,3),(0,u32::MAX-1),(1,u32::MAX),(22,23),(2,u32::MAX),(34,35),]},
Syntax{pattern:b"lhue\xff\x00,\xff\x01(\xff\x02)",display:"lhue {rt}, {addr_offset}({addr_base})",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),(24,25),(2,u32::MAX),(36,37),]},
Syntax{pattern:b"li16\xff\x00,\xff\x01",display:"li16 {rd}, {imm}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"lle\xff\x00,\xff\x01(\xff\x02)",display:"lle {rt}, {addr_offset}({addr_base})",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),(23,24),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"ll\xff\x00,\xff\x01(\xff\x02)",display:"ll {rt}, {addr_offset}({addr_base})",parts:&[(0,3),(0,u32::MAX-1),(1,u32::MAX),(22,23),(2,u32::MAX),(34,35),]},
Syntax{pattern:b"lsa\xff\x02,\xff\x01,\xff\x00,\xff\x03",display:"lsa {rt}, {rs}, {rd}, {imm2}",parts:&[(0,4),(2,u32::MAX-1),(1,u32::MAX-1),(0,u32::MAX-1),(3,u32::MAX),]},
Syntax{pattern:b"lui\xff\x00,\xff\x01",display:"lui {rt}, {imm16}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"luxc1\xff\x00,\xff\x02(\xff\x01)",display:"luxc1 {fd}, {index}({base})",parts:&[(0,6),(0,u32::MAX-1),(2,u32::MAX),(19,20),(1,u32::MAX),(26,27),]},
Syntax{pattern:b"lw16\xff\x00,\xff\x01(\xff\x02)",display:"lw16 {rt}, {addr_offset}({addr_base})",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),(24,25),(2,u32::MAX),(36,37),]},
Syntax{pattern:b"lw\xff\x00,\xff\x01(\xff\x02)",display:"lw {rt}, {addr_offset}({addr_base})",parts:&[(0,3),(0,u32::MAX-1),(1,u32::MAX),(22,23),(2,u32::MAX),(34,35),]},
Syntax{pattern:b"lwc1\xff\x00,\xff\x01(\xff\x02)",display:"lwc1 {rt}, {addr_offset}({addr_base})",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),(24,25),(2,u32::MAX),(36,37),]},
Syntax{pattern:b"lwc2\xff\x00,\xff\x01(\xff\x02)",display:"lwc2 {rt}, {addr_offset}({addr_base})",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),(24,25),(2,u32::MAX),(36,37),]},
Syntax{pattern:b"lwe\xff\x00,\xff\x01(\xff\x02)",display:"lwe {rt}, {addr_offset}({addr_base})",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),(23,24),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"lw\xff\x00,\xff\x01($gp)",display:"lw {rt}, {offset_offset}($gp)",parts:&[(0,3),(0,u32::MAX-1),(1,u32::MAX),(24,29),]},
Syntax{pattern:b"lwle\xff\x00,\xff\x01(\xff\x02)",display:"lwle {rt}, {addr_offset}({addr_base})",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),(24,25),(2,u32::MAX),(36,37),]},
Syntax{pattern:b"lwl\xff\x00,\xff\x01(\xff\x02)",display:"lwl {rt}, {addr_offset}({addr_base})",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),(23,24),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"lwm16\xff\x00,\xff\x01($sp)",display:"lwm16 {rt}, {addr_offset}($sp)",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),(25,30),]},
Syntax{pattern:b"lwm32\xff\x00,\xff\x01(\xff\x02)",display:"lwm32 {rt}, {addr_offset}({addr_base})",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),(25,26),(2,u32::MAX),(37,38),]},
Syntax{pattern:b"lwpc\xff\x00,\xff\x01",display:"lwpc {rt}, {imm}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"lwp\xff\x00,\xff\x01(\xff\x02)",display:"lwp {rt}, {addr_offset}({addr_base})",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),(23,24),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"lwre\xff\x00,\xff\x01(\xff\x02)",display:"lwre {rt}, {addr_offset}({addr_base})",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),(24,25),(2,u32::MAX),(36,37),]},
Syntax{pattern:b"lwr\xff\x00,\xff\x01(\xff\x02)",display:"lwr {rt}, {addr_offset}({addr_base})",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),(23,24),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"lw\xff\x00,\xff\x01($sp)",display:"lw {rt}, {offset_offset}($sp)",parts:&[(0,3),(0,u32::MAX-1),(1,u32::MAX),(24,29),]},
Syntax{pattern:b"lwu\xff\x00,\xff\x01(\xff\x02)",display:"lwu {rt}, {addr_offset}({addr_base})",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),(23,24),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"lwxc1\xff\x00,\xff\x02(\xff\x01)",display:"lwxc1 {fd}, {index}({base})",parts:&[(0,6),(0,u32::MAX-1),(2,u32::MAX),(19,20),(1,u32::MAX),(26,27),]},
Syntax{pattern:b"lwxs\xff\x00,\xff\x02(\xff\x01)",display:"lwxs {rd}, {index}({base})",parts:&[(0,5),(0,u32::MAX-1),(2,u32::MAX),(18,19),(1,u32::MAX),(25,26),]},
Syntax{pattern:b"lwx\xff\x00,\xff\x02(\xff\x01)",display:"lwx {rd}, {index}({base})",parts:&[(0,4),(0,u32::MAX-1),(2,u32::MAX),(17,18),(1,u32::MAX),(24,25),]},
Syntax{pattern:b"maddf.d\xff\x00,\xff\x01,\xff\x02",display:"maddf.d {fd}, {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"maddf.s\xff\x00,\xff\x01,\xff\x02",display:"maddf.s {fd}, {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"maddu\xff\x00,\xff\x01,\xff\x02",display:"maddu {ac}, {rs}, {rt}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"maddu\xff\x00,\xff\x01",display:"maddu {rs}, {rt}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"madd.d\xff\x00,\xff\x01,\xff\x02,\xff\x03",display:"madd.d {fd}, {fr}, {fs}, {ft}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX-1),(3,u32::MAX),]},
Syntax{pattern:b"madd\xff\x00,\xff\x01,\xff\x02",display:"madd {ac}, {rs}, {rt}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"madd\xff\x00,\xff\x01",display:"madd {rs}, {rt}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"madd.s\xff\x00,\xff\x01,\xff\x02,\xff\x03",display:"madd.s {fd}, {fr}, {fs}, {ft}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX-1),(3,u32::MAX),]},
Syntax{pattern:b"maq_sa.w.phl\xff\x00,\xff\x01,\xff\x02",display:"maq_sa.w.phl {ac}, {rs}, {rt}",parts:&[(0,13),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"maq_sa.w.phr\xff\x00,\xff\x01,\xff\x02",display:"maq_sa.w.phr {ac}, {rs}, {rt}",parts:&[(0,13),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"maq_s.w.phl\xff\x00,\xff\x01,\xff\x02",display:"maq_s.w.phl {ac}, {rs}, {rt}",parts:&[(0,12),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"maq_s.w.phr\xff\x00,\xff\x01,\xff\x02",display:"maq_s.w.phr {ac}, {rs}, {rt}",parts:&[(0,12),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"maxa.d\xff\x00,\xff\x01,\xff\x02",display:"maxa.d {fd}, {fs}, {ft}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"maxa.s\xff\x00,\xff\x01,\xff\x02",display:"maxa.s {fd}, {fs}, {ft}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"max.d\xff\x00,\xff\x01,\xff\x02",display:"max.d {fd}, {fs}, {ft}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"max.s\xff\x00,\xff\x01,\xff\x02",display:"max.s {fd}, {fs}, {ft}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"mfc0\xff\x00,\xff\x01,\xff\x02",display:"mfc0 {rt}, {rs}, {sel}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"mfc1\xff\x00,\xff\x01",display:"mfc1 {rt}, {fs}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"mfc2\xff\x00,\xff\x01",display:"mfc2 {rt}, {impl}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"mfgc0\xff\x00,\xff\x01,\xff\x02",display:"mfgc0 {rt}, {rs}, {sel}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"mfhc0\xff\x00,\xff\x01,\xff\x02",display:"mfhc0 {rt}, {rs}, {sel}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"mfhc1\xff\x00,\xff\x01",display:"mfhc1 {rt}, {fs}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"mfhc2\xff\x00,\xff\x01",display:"mfhc2 {rt}, {impl}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"mfhgc0\xff\x00,\xff\x01,\xff\x02",display:"mfhgc0 {rt}, {rs}, {sel}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"mfhi16\xff\x00",display:"mfhi16 {rd}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"mfhi\xff\x00,\xff\x01",display:"mfhi {rs}, {ac}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"mfhi\xff\x00",display:"mfhi {rd}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"mflo16\xff\x00",display:"mflo16 {rd}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"mflo\xff\x00,\xff\x01",display:"mflo {rs}, {ac}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"mflo\xff\x00",display:"mflo {rd}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"mina.d\xff\x00,\xff\x01,\xff\x02",display:"mina.d {fd}, {fs}, {ft}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"mina.s\xff\x00,\xff\x01,\xff\x02",display:"mina.s {fd}, {fs}, {ft}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"min.d\xff\x00,\xff\x01,\xff\x02",display:"min.d {fd}, {fs}, {ft}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"min.s\xff\x00,\xff\x01,\xff\x02",display:"min.s {fd}, {fs}, {ft}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"modsub\xff\x00,\xff\x01,\xff\x02",display:"modsub {rd}, {rs}, {rt}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"modu\xff\x00,\xff\x01,\xff\x02",display:"modu {rd}, {rs}, {rt}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"mod\xff\x00,\xff\x01,\xff\x02",display:"mod {rd}, {rs}, {rt}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"move\xff\x00,\xff\x01",display:"move {rd}, {rs}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"move16\xff\x00,\xff\x01",display:"move16 {rd}, {rs}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"movep\xff\x00,\xff\x01,\xff\x02",display:"movep {rdpair}, {rs}, {rt}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"movf.d\xff\x00,\xff\x01,\xff\x02",display:"movf.d {fd}, {fs}, {fcc}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"movf\xff\x00,\xff\x01,\xff\x02",display:"movf {rd}, {rs}, {fcc}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"movf.s\xff\x00,\xff\x01,\xff\x02",display:"movf.s {fd}, {fs}, {fcc}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"movn.d\xff\x00,\xff\x01,\xff\x02",display:"movn.d {fd}, {fs}, {rt}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"movn\xff\x00,\xff\x01,\xff\x02",display:"movn {rd}, {rs}, {rt}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"movn.s\xff\x00,\xff\x01,\xff\x02",display:"movn.s {fd}, {fs}, {rt}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"movt.d\xff\x00,\xff\x01,\xff\x02",display:"movt.d {fd}, {fs}, {fcc}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"movt\xff\x00,\xff\x01,\xff\x02",display:"movt {rd}, {rs}, {fcc}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"movt.s\xff\x00,\xff\x01,\xff\x02",display:"movt.s {fd}, {fs}, {fcc}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"movz.d\xff\x00,\xff\x01,\xff\x02",display:"movz.d {fd}, {fs}, {rt}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"movz\xff\x00,\xff\x01,\xff\x02",display:"movz {rd}, {rs}, {rt}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"movz.s\xff\x00,\xff\x01,\xff\x02",display:"movz.s {fd}, {fs}, {rt}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"msubf.d\xff\x00,\xff\x01,\xff\x02",display:"msubf.d {fd}, {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"msubf.s\xff\x00,\xff\x01,\xff\x02",display:"msubf.s {fd}, {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"msubu\xff\x00,\xff\x01,\xff\x02",display:"msubu {ac}, {rs}, {rt}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"msubu\xff\x00,\xff\x01",display:"msubu {rs}, {rt}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"msub.d\xff\x00,\xff\x01,\xff\x02,\xff\x03",display:"msub.d {fd}, {fr}, {fs}, {ft}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX-1),(3,u32::MAX),]},
Syntax{pattern:b"msub\xff\x00,\xff\x01,\xff\x02",display:"msub {ac}, {rs}, {rt}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"msub\xff\x00,\xff\x01",display:"msub {rs}, {rt}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"msub.s\xff\x00,\xff\x01,\xff\x02,\xff\x03",display:"msub.s {fd}, {fr}, {fs}, {ft}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX-1),(3,u32::MAX),]},
Syntax{pattern:b"mtc0\xff\x01,\xff\x00,\xff\x02",display:"mtc0 {rt}, {rs}, {sel}",parts:&[(0,5),(1,u32::MAX-1),(0,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"mtc1\xff\x01,\xff\x00",display:"mtc1 {rt}, {fs}",parts:&[(0,5),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"mtc2\xff\x01,\xff\x00",display:"mtc2 {rt}, {impl}",parts:&[(0,5),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"mtgc0\xff\x01,\xff\x00,\xff\x02",display:"mtgc0 {rt}, {rs}, {sel}",parts:&[(0,6),(1,u32::MAX-1),(0,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"mthc0\xff\x01,\xff\x00,\xff\x02",display:"mthc0 {rt}, {rs}, {sel}",parts:&[(0,6),(1,u32::MAX-1),(0,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"mthc1\xff\x01,\xff\x00",display:"mthc1 {rt}, {fs}",parts:&[(0,6),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"mthc2\xff\x01,\xff\x00",display:"mthc2 {rt}, {impl}",parts:&[(0,6),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"mthgc0\xff\x01,\xff\x00,\xff\x02",display:"mthgc0 {rt}, {rs}, {sel}",parts:&[(0,7),(1,u32::MAX-1),(0,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"mthi\xff\x01,\xff\x00",display:"mthi {rs}, {ac}",parts:&[(0,5),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"mthi\xff\x00",display:"mthi {rs}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"mthlip\xff\x01,\xff\x00",display:"mthlip {rs}, {ac}",parts:&[(0,7),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"mtlo\xff\x01,\xff\x00",display:"mtlo {rs}, {ac}",parts:&[(0,5),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"mtlo\xff\x00",display:"mtlo {rs}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"muhu\xff\x00,\xff\x01,\xff\x02",display:"muhu {rd}, {rs}, {rt}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"muh\xff\x00,\xff\x01,\xff\x02",display:"muh {rd}, {rs}, {rt}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"muleq_s.w.phl\xff\x00,\xff\x01,\xff\x02",display:"muleq_s.w.phl {rd}, {rs}, {rt}",parts:&[(0,14),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"muleq_s.w.phr\xff\x00,\xff\x01,\xff\x02",display:"muleq_s.w.phr {rd}, {rs}, {rt}",parts:&[(0,14),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"muleu_s.ph.qbl\xff\x00,\xff\x01,\xff\x02",display:"muleu_s.ph.qbl {rd}, {rs}, {rt}",parts:&[(0,15),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"muleu_s.ph.qbr\xff\x00,\xff\x01,\xff\x02",display:"muleu_s.ph.qbr {rd}, {rs}, {rt}",parts:&[(0,15),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"mulq_rs.ph\xff\x00,\xff\x01,\xff\x02",display:"mulq_rs.ph {rd}, {rs}, {rt}",parts:&[(0,11),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"mulq_rs.w\xff\x00,\xff\x01,\xff\x02",display:"mulq_rs.w {rd}, {rs}, {rt}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"mulq_s.ph\xff\x00,\xff\x01,\xff\x02",display:"mulq_s.ph {rd}, {rs}, {rt}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"mulq_s.w\xff\x00,\xff\x01,\xff\x02",display:"mulq_s.w {rd}, {rs}, {rt}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"mulsaq_s.w.ph\xff\x00,\xff\x01,\xff\x02",display:"mulsaq_s.w.ph {ac}, {rs}, {rt}",parts:&[(0,14),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"mulsa.w.ph\xff\x00,\xff\x01,\xff\x02",display:"mulsa.w.ph {ac}, {rs}, {rt}",parts:&[(0,11),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"multu\xff\x00,\xff\x01,\xff\x02",display:"multu {ac}, {rs}, {rt}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"mult\xff\x00,\xff\x01,\xff\x02",display:"mult {ac}, {rs}, {rt}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"mult\xff\x00,\xff\x01",display:"mult {rs}, {rt}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"multu\xff\x00,\xff\x01",display:"multu {rs}, {rt}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"mulu\xff\x00,\xff\x01,\xff\x02",display:"mulu {rd}, {rs}, {rt}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"mul\xff\x00,\xff\x01,\xff\x02",display:"mul {rd}, {rs}, {rt}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"mul.ph\xff\x00,\xff\x01,\xff\x02",display:"mul.ph {rd}, {rs}, {rt}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"mul_s.ph\xff\x00,\xff\x01,\xff\x02",display:"mul_s.ph {rd}, {rs}, {rt}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"nmadd.d\xff\x00,\xff\x01,\xff\x02,\xff\x03",display:"nmadd.d {fd}, {fr}, {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX-1),(3,u32::MAX),]},
Syntax{pattern:b"nmadd.s\xff\x00,\xff\x01,\xff\x02,\xff\x03",display:"nmadd.s {fd}, {fr}, {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX-1),(3,u32::MAX),]},
Syntax{pattern:b"nmsub.d\xff\x00,\xff\x01,\xff\x02,\xff\x03",display:"nmsub.d {fd}, {fr}, {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX-1),(3,u32::MAX),]},
Syntax{pattern:b"nmsub.s\xff\x00,\xff\x01,\xff\x02,\xff\x03",display:"nmsub.s {fd}, {fr}, {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX-1),(3,u32::MAX),]},
Syntax{pattern:b"nor\xff\x00,\xff\x01,\xff\x02",display:"nor {rd}, {rs}, {rt}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"not16\xff\x00,\xff\x01",display:"not16 {rt}, {rs}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"or16\xff\x01,\xff\x00",display:"or16 {rt}, {rs}",parts:&[(0,5),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"ori\xff\x00,\xff\x01,\xff\x02",display:"ori {rt}, {rs}, {imm16}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"or\xff\x00,\xff\x01,\xff\x02",display:"or {rd}, {rs}, {rt}",parts:&[(0,3),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"packrl.ph\xff\x00,\xff\x01,\xff\x02",display:"packrl.ph {rd}, {rs}, {rt}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"pause",display:"pause",parts:&[(0,5),]},
Syntax{pattern:b"pick.ph\xff\x00,\xff\x01,\xff\x02",display:"pick.ph {rd}, {rs}, {rt}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"pick.qb\xff\x00,\xff\x01,\xff\x02",display:"pick.qb {rd}, {rs}, {rt}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"precequ.ph.qbla\xff\x00,\xff\x01",display:"precequ.ph.qbla {rt}, {rs}",parts:&[(0,16),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"precequ.ph.qbl\xff\x00,\xff\x01",display:"precequ.ph.qbl {rt}, {rs}",parts:&[(0,15),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"precequ.ph.qbra\xff\x00,\xff\x01",display:"precequ.ph.qbra {rt}, {rs}",parts:&[(0,16),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"precequ.ph.qbr\xff\x00,\xff\x01",display:"precequ.ph.qbr {rt}, {rs}",parts:&[(0,15),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"preceq.w.phl\xff\x00,\xff\x01",display:"preceq.w.phl {rt}, {rs}",parts:&[(0,13),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"preceq.w.phr\xff\x00,\xff\x01",display:"preceq.w.phr {rt}, {rs}",parts:&[(0,13),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"preceu.ph.qbla\xff\x00,\xff\x01",display:"preceu.ph.qbla {rt}, {rs}",parts:&[(0,15),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"preceu.ph.qbl\xff\x00,\xff\x01",display:"preceu.ph.qbl {rt}, {rs}",parts:&[(0,14),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"preceu.ph.qbra\xff\x00,\xff\x01",display:"preceu.ph.qbra {rt}, {rs}",parts:&[(0,15),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"preceu.ph.qbr\xff\x00,\xff\x01",display:"preceu.ph.qbr {rt}, {rs}",parts:&[(0,14),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"precrqu_s.qb.ph\xff\x00,\xff\x01,\xff\x02",display:"precrqu_s.qb.ph {rd}, {rs}, {rt}",parts:&[(0,16),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"precrq.ph.w\xff\x00,\xff\x01,\xff\x02",display:"precrq.ph.w {rd}, {rs}, {rt}",parts:&[(0,12),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"precrq.qb.ph\xff\x00,\xff\x01,\xff\x02",display:"precrq.qb.ph {rd}, {rs}, {rt}",parts:&[(0,13),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"precrq_rs.ph.w\xff\x00,\xff\x01,\xff\x02",display:"precrq_rs.ph.w {rd}, {rs}, {rt}",parts:&[(0,15),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"precr.qb.ph\xff\x00,\xff\x01,\xff\x02",display:"precr.qb.ph {rd}, {rs}, {rt}",parts:&[(0,12),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"precr_sra.ph.w\xff\x00,\xff\x01,\xff\x02",display:"precr_sra.ph.w {rt}, {rs}, {sa}",parts:&[(0,15),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"precr_sra_r.ph.w\xff\x00,\xff\x01,\xff\x02",display:"precr_sra_r.ph.w {rt}, {rs}, {sa}",parts:&[(0,17),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"prefe\xff\x02,\xff\x00(\xff\x01)",display:"prefe {hint}, {addr_offset}({addr_base})",parts:&[(0,6),(2,u32::MAX),(12,14),(0,u32::MAX),(27,28),(1,u32::MAX),(39,40),]},
Syntax{pattern:b"prefx\xff\x02,\xff\x01(\xff\x00)",display:"prefx {hint}, {index}({base})",parts:&[(0,6),(2,u32::MAX),(12,14),(1,u32::MAX),(21,22),(0,u32::MAX),(28,29),]},
Syntax{pattern:b"pref\xff\x02,\xff\x00(\xff\x01)",display:"pref {hint}, {addr_offset}({addr_base})",parts:&[(0,5),(2,u32::MAX),(11,13),(0,u32::MAX),(26,27),(1,u32::MAX),(38,39),]},
Syntax{pattern:b"prepend\xff\x00,\xff\x01,\xff\x02",display:"prepend {rt}, {rs}, {sa}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"raddu.w.qb\xff\x00,\xff\x01",display:"raddu.w.qb {rt}, {rs}",parts:&[(0,11),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"rddsp\xff\x00,\xff\x01",display:"rddsp {rt}, {mask}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"rdhwr\xff\x00,\xff\x01,0",display:"rdhwr {rt}, {rd}, 0",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),(16,19),]},
Syntax{pattern:b"rdhwr\xff\x00,\xff\x01,\xff\x02",display:"rdhwr {rt}, {rs}, {sel}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"rdpgpr\xff\x00,\xff\x01",display:"rdpgpr {rt}, {rd}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"recip.d\xff\x00,\xff\x01",display:"recip.d {fd}, {fs}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"recip.s\xff\x00,\xff\x01",display:"recip.s {fd}, {fs}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"replv.ph\xff\x00,\xff\x01",display:"replv.ph {rt}, {rs}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"replv.qb\xff\x00,\xff\x01",display:"replv.qb {rt}, {rs}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"repl.ph\xff\x00,\xff\x01",display:"repl.ph {rd}, {imm}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"repl.qb\xff\x00,\xff\x01",display:"repl.qb {rt}, {imm}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"rint.d\xff\x00,\xff\x01",display:"rint.d {fd}, {fs}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"rint.s\xff\x00,\xff\x01",display:"rint.s {fd}, {fs}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"rotrv\xff\x00,\xff\x01,\xff\x02",display:"rotrv {rd}, {rt}, {rs}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"rotr\xff\x00,\xff\x01,\xff\x02",display:"rotr {rd}, {rt}, {shamt}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"round.l.d\xff\x00,\xff\x01",display:"round.l.d {ft}, {fs}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"round.l.s\xff\x00,\xff\x01",display:"round.l.s {ft}, {fs}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"round.w.d\xff\x00,\xff\x01",display:"round.w.d {ft}, {fs}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"round.w.d\xff\x00,\xff\x01",display:"round.w.d {fd}, {fs}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"round.w.s\xff\x00,\xff\x01",display:"round.w.s {fd}, {fs}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"round.w.s\xff\x00,\xff\x01",display:"round.w.s {ft}, {fs}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"rsqrt.d\xff\x00,\xff\x01",display:"rsqrt.d {fd}, {fs}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"rsqrt.s\xff\x00,\xff\x01",display:"rsqrt.s {fd}, {fs}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"sb16\xff\x00,\xff\x01(\xff\x02)",display:"sb16 {rt}, {addr_offset}({addr_base})",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),(24,25),(2,u32::MAX),(36,37),]},
Syntax{pattern:b"sb\xff\x00,\xff\x01(\xff\x02)",display:"sb {rt}, {addr_offset}({addr_base})",parts:&[(0,3),(0,u32::MAX-1),(1,u32::MAX),(22,23),(2,u32::MAX),(34,35),]},
Syntax{pattern:b"sbe\xff\x00,\xff\x01(\xff\x02)",display:"sbe {rt}, {addr_offset}({addr_base})",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),(23,24),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"sce\xff\x00,\xff\x01(\xff\x02)",display:"sce {rt}, {addr_offset}({addr_base})",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),(23,24),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"sc\xff\x00,\xff\x01(\xff\x02)",display:"sc {rt}, {addr_offset}({addr_base})",parts:&[(0,3),(0,u32::MAX-1),(1,u32::MAX),(22,23),(2,u32::MAX),(34,35),]},
Syntax{pattern:b"sdbbp16\xff\x00",display:"sdbbp16 {code_}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"sdbbp\xff\x00",display:"sdbbp {code_}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"sdc1\xff\x00,\xff\x01(\xff\x02)",display:"sdc1 {ft}, {addr_offset}({addr_base})",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),(24,25),(2,u32::MAX),(36,37),]},
Syntax{pattern:b"sdc1\xff\x00,\xff\x01(\xff\x02)",display:"sdc1 {rt}, {addr_offset}({addr_base})",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),(24,25),(2,u32::MAX),(36,37),]},
Syntax{pattern:b"sdc2\xff\x00,\xff\x01(\xff\x02)",display:"sdc2 {rt}, {addr_offset}({addr_base})",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),(24,25),(2,u32::MAX),(36,37),]},
Syntax{pattern:b"div$zero,\xff\x00,\xff\x01",display:"div $zero, {rs}, {rt}",parts:&[(0,11),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"seb\xff\x00,\xff\x01",display:"seb {rd}, {rt}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"seh\xff\x00,\xff\x01",display:"seh {rd}, {rt}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"seleqz.d\xff\x00,\xff\x01,\xff\x02",display:"seleqz.d {fd}, {fs}, {ft}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"seleqz\xff\x00,\xff\x01,\xff\x02",display:"seleqz {rd}, {rs}, {rt}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"seleqz.s\xff\x00,\xff\x01,\xff\x02",display:"seleqz.s {fd}, {fs}, {ft}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"selnez.d\xff\x00,\xff\x01,\xff\x02",display:"selnez.d {fd}, {fs}, {ft}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"selnez\xff\x00,\xff\x01,\xff\x02",display:"selnez {rd}, {rs}, {rt}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"selnez.s\xff\x00,\xff\x01,\xff\x02",display:"selnez.s {fd}, {fs}, {ft}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"sel.d\xff\x00,\xff\x01,\xff\x02",display:"sel.d {fd}, {fs}, {ft}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"sel.s\xff\x00,\xff\x01,\xff\x02",display:"sel.s {fd}, {fs}, {ft}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"sh16\xff\x00,\xff\x01(\xff\x02)",display:"sh16 {rt}, {addr_offset}({addr_base})",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),(24,25),(2,u32::MAX),(36,37),]},
Syntax{pattern:b"sh\xff\x00,\xff\x01(\xff\x02)",display:"sh {rt}, {addr_offset}({addr_base})",parts:&[(0,3),(0,u32::MAX-1),(1,u32::MAX),(22,23),(2,u32::MAX),(34,35),]},
Syntax{pattern:b"she\xff\x00,\xff\x01(\xff\x02)",display:"she {rt}, {addr_offset}({addr_base})",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),(23,24),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"shilov\xff\x00,\xff\x01",display:"shilov {ac}, {rs}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"shilo\xff\x00,\xff\x01",display:"shilo {ac}, {shift}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"shllv.ph\xff\x00,\xff\x01,\xff\x02",display:"shllv.ph {rd}, {rt}, {rs}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"shllv.qb\xff\x00,\xff\x01,\xff\x02",display:"shllv.qb {rd}, {rt}, {rs}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"shllv_s.ph\xff\x00,\xff\x01,\xff\x02",display:"shllv_s.ph {rd}, {rt}, {rs}",parts:&[(0,11),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"shllv_s.w\xff\x00,\xff\x01,\xff\x02",display:"shllv_s.w {rd}, {rt}, {rs}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"shll.ph\xff\x00,\xff\x01,\xff\x02",display:"shll.ph {rt}, {rs}, {sa}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"shll.qb\xff\x00,\xff\x01,\xff\x02",display:"shll.qb {rt}, {rs}, {sa}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"shll_s.ph\xff\x00,\xff\x01,\xff\x02",display:"shll_s.ph {rt}, {rs}, {sa}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"shll_s.w\xff\x00,\xff\x01,\xff\x02",display:"shll_s.w {rt}, {rs}, {sa}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"shrav.ph\xff\x00,\xff\x01,\xff\x02",display:"shrav.ph {rd}, {rt}, {rs}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"shrav.qb\xff\x00,\xff\x01,\xff\x02",display:"shrav.qb {rd}, {rt}, {rs}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"shrav_r.ph\xff\x00,\xff\x01,\xff\x02",display:"shrav_r.ph {rd}, {rt}, {rs}",parts:&[(0,11),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"shrav_r.qb\xff\x00,\xff\x01,\xff\x02",display:"shrav_r.qb {rd}, {rt}, {rs}",parts:&[(0,11),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"shrav_r.w\xff\x00,\xff\x01,\xff\x02",display:"shrav_r.w {rd}, {rt}, {rs}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"shra.ph\xff\x00,\xff\x01,\xff\x02",display:"shra.ph {rt}, {rs}, {sa}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"shra.qb\xff\x00,\xff\x01,\xff\x02",display:"shra.qb {rt}, {rs}, {sa}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"shra_r.ph\xff\x00,\xff\x01,\xff\x02",display:"shra_r.ph {rt}, {rs}, {sa}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"shra_r.qb\xff\x00,\xff\x01,\xff\x02",display:"shra_r.qb {rt}, {rs}, {sa}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"shra_r.w\xff\x00,\xff\x01,\xff\x02",display:"shra_r.w {rt}, {rs}, {sa}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"shrlv.ph\xff\x00,\xff\x01,\xff\x02",display:"shrlv.ph {rd}, {rt}, {rs}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"shrlv.qb\xff\x00,\xff\x01,\xff\x02",display:"shrlv.qb {rd}, {rt}, {rs}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"shrl.ph\xff\x00,\xff\x01,\xff\x02",display:"shrl.ph {rt}, {rs}, {sa}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"shrl.qb\xff\x00,\xff\x01,\xff\x02",display:"shrl.qb {rt}, {rs}, {sa}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"sigrie\xff\x00",display:"sigrie {code_}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"sll16\xff\x00,\xff\x01,\xff\x02",display:"sll16 {rd}, {rt}, {shamt}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"sllv\xff\x00,\xff\x01,\xff\x02",display:"sllv {rd}, {rt}, {rs}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"sll\xff\x00,\xff\x01,\xff\x02",display:"sll {rd}, {rt}, {shamt}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"slt\xff\x00,\xff\x01,\xff\x02",display:"slt {rd}, {rs}, {rt}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"slti\xff\x00,\xff\x01,\xff\x02",display:"slti {rt}, {rs}, {imm16}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"sltiu\xff\x00,\xff\x01,\xff\x02",display:"sltiu {rt}, {rs}, {imm16}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"sltu\xff\x00,\xff\x01,\xff\x02",display:"sltu {rd}, {rs}, {rt}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"srav\xff\x00,\xff\x01,\xff\x02",display:"srav {rd}, {rt}, {rs}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"sra\xff\x00,\xff\x01,\xff\x02",display:"sra {rd}, {rt}, {shamt}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"srl16\xff\x00,\xff\x01,\xff\x02",display:"srl16 {rd}, {rt}, {shamt}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"srlv\xff\x00,\xff\x01,\xff\x02",display:"srlv {rd}, {rt}, {rs}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"srl\xff\x00,\xff\x01,\xff\x02",display:"srl {rd}, {rt}, {shamt}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"ssnop",display:"ssnop",parts:&[(0,5),]},
Syntax{pattern:b"subqh.ph\xff\x00,\xff\x01,\xff\x02",display:"subqh.ph {rd}, {rs}, {rt}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"subqh_r.ph\xff\x00,\xff\x01,\xff\x02",display:"subqh_r.ph {rd}, {rs}, {rt}",parts:&[(0,11),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"subqh_r.w\xff\x00,\xff\x01,\xff\x02",display:"subqh_r.w {rd}, {rs}, {rt}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"subqh.w\xff\x00,\xff\x01,\xff\x02",display:"subqh.w {rd}, {rs}, {rt}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"subq.ph\xff\x00,\xff\x01,\xff\x02",display:"subq.ph {rd}, {rs}, {rt}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"subq_s.ph\xff\x00,\xff\x01,\xff\x02",display:"subq_s.ph {rd}, {rs}, {rt}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"subq_s.w\xff\x00,\xff\x01,\xff\x02",display:"subq_s.w {rd}, {rs}, {rt}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"subu16\xff\x00,\xff\x01,\xff\x02",display:"subu16 {rd}, {rs}, {rt}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"subuh.qb\xff\x00,\xff\x01,\xff\x02",display:"subuh.qb {rd}, {rs}, {rt}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"subuh_r.qb\xff\x00,\xff\x01,\xff\x02",display:"subuh_r.qb {rd}, {rs}, {rt}",parts:&[(0,11),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"subu\xff\x00,\xff\x01,\xff\x02",display:"subu {rd}, {rs}, {rt}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"subu.ph\xff\x00,\xff\x01,\xff\x02",display:"subu.ph {rd}, {rs}, {rt}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"subu.qb\xff\x00,\xff\x01,\xff\x02",display:"subu.qb {rd}, {rs}, {rt}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"subu_s.ph\xff\x00,\xff\x01,\xff\x02",display:"subu_s.ph {rd}, {rs}, {rt}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"subu_s.qb\xff\x00,\xff\x01,\xff\x02",display:"subu_s.qb {rd}, {rs}, {rt}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"sub\xff\x00,\xff\x01,\xff\x02",display:"sub {rd}, {rs}, {rt}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"suxc1\xff\x00,\xff\x02(\xff\x01)",display:"suxc1 {fs}, {index}({base})",parts:&[(0,6),(0,u32::MAX-1),(2,u32::MAX),(19,20),(1,u32::MAX),(26,27),]},
Syntax{pattern:b"sw16\xff\x00,\xff\x01(\xff\x02)",display:"sw16 {rt}, {addr_offset}({addr_base})",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),(24,25),(2,u32::MAX),(36,37),]},
Syntax{pattern:b"sw\xff\x00,\xff\x01(\xff\x02)",display:"sw {rt}, {addr_offset}({addr_base})",parts:&[(0,3),(0,u32::MAX-1),(1,u32::MAX),(22,23),(2,u32::MAX),(34,35),]},
Syntax{pattern:b"swc1\xff\x00,\xff\x01(\xff\x02)",display:"swc1 {rt}, {addr_offset}({addr_base})",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),(24,25),(2,u32::MAX),(36,37),]},
Syntax{pattern:b"swc2\xff\x00,\xff\x01(\xff\x02)",display:"swc2 {rt}, {addr_offset}({addr_base})",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),(24,25),(2,u32::MAX),(36,37),]},
Syntax{pattern:b"swe\xff\x00,\xff\x01(\xff\x02)",display:"swe {rt}, {addr_offset}({addr_base})",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),(23,24),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"swle\xff\x00,\xff\x01(\xff\x02)",display:"swle {rt}, {addr_offset}({addr_base})",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),(24,25),(2,u32::MAX),(36,37),]},
Syntax{pattern:b"swl\xff\x00,\xff\x01(\xff\x02)",display:"swl {rt}, {addr_offset}({addr_base})",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),(23,24),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"swm16\xff\x00,\xff\x01($sp)",display:"swm16 {rt}, {addr_offset}($sp)",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),(25,30),]},
Syntax{pattern:b"swm32\xff\x00,\xff\x01(\xff\x02)",display:"swm32 {rt}, {addr_offset}({addr_base})",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),(25,26),(2,u32::MAX),(37,38),]},
Syntax{pattern:b"swp\xff\x00,\xff\x01(\xff\x02)",display:"swp {rt}, {addr_offset}({addr_base})",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),(23,24),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"swre\xff\x00,\xff\x01(\xff\x02)",display:"swre {rt}, {addr_offset}({addr_base})",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),(24,25),(2,u32::MAX),(36,37),]},
Syntax{pattern:b"swr\xff\x00,\xff\x01(\xff\x02)",display:"swr {rt}, {addr_offset}({addr_base})",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),(23,24),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"swsp\xff\x00,\xff\x01($sp)",display:"swsp {rt}, {offset_offset}($sp)",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),(26,31),]},
Syntax{pattern:b"sw\xff\x00,\xff\x01($sp)",display:"sw {rt}, {offset_offset}($sp)",parts:&[(0,3),(0,u32::MAX-1),(1,u32::MAX),(24,29),]},
Syntax{pattern:b"swxc1\xff\x00,\xff\x02(\xff\x01)",display:"swxc1 {fs}, {index}({base})",parts:&[(0,6),(0,u32::MAX-1),(2,u32::MAX),(19,20),(1,u32::MAX),(26,27),]},
Syntax{pattern:b"synci\xff\x00(\xff\x01)",display:"synci {addr_offset}({addr_base})",parts:&[(0,6),(0,u32::MAX),(19,20),(1,u32::MAX),(31,32),]},
Syntax{pattern:b"sync\xff\x00",display:"sync {stype}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"syscall\xff\x00",display:"syscall {code_}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"teqi\xff\x00,\xff\x01",display:"teqi {rs}, {imm16}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"teq\xff\x00,\xff\x01,\xff\x02",display:"teq {rs}, {rt}, {code_}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"tgeiu\xff\x00,\xff\x01",display:"tgeiu {rs}, {imm16}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"tgei\xff\x00,\xff\x01",display:"tgei {rs}, {imm16}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"tgeu\xff\x00,\xff\x01,\xff\x02",display:"tgeu {rs}, {rt}, {code_}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"tge\xff\x00,\xff\x01,\xff\x02",display:"tge {rs}, {rt}, {code_}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"tlbginvf",display:"tlbginvf",parts:&[(0,8),]},
Syntax{pattern:b"tlbginv",display:"tlbginv",parts:&[(0,7),]},
Syntax{pattern:b"tlbgp",display:"tlbgp",parts:&[(0,5),]},
Syntax{pattern:b"tlbgr",display:"tlbgr",parts:&[(0,5),]},
Syntax{pattern:b"tlbgwi",display:"tlbgwi",parts:&[(0,6),]},
Syntax{pattern:b"tlbgwr",display:"tlbgwr",parts:&[(0,6),]},
Syntax{pattern:b"tlbinvf",display:"tlbinvf",parts:&[(0,7),]},
Syntax{pattern:b"tlbinv",display:"tlbinv",parts:&[(0,6),]},
Syntax{pattern:b"tlbp",display:"tlbp",parts:&[(0,4),]},
Syntax{pattern:b"tlbr",display:"tlbr",parts:&[(0,4),]},
Syntax{pattern:b"tlbwi",display:"tlbwi",parts:&[(0,5),]},
Syntax{pattern:b"tlbwr",display:"tlbwr",parts:&[(0,5),]},
Syntax{pattern:b"tltiu\xff\x00,\xff\x01",display:"tltiu {rs}, {imm16}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"tlti\xff\x00,\xff\x01",display:"tlti {rs}, {imm16}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"tltu\xff\x00,\xff\x01,\xff\x02",display:"tltu {rs}, {rt}, {code_}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"tlt\xff\x00,\xff\x01,\xff\x02",display:"tlt {rs}, {rt}, {code_}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"tnei\xff\x00,\xff\x01",display:"tnei {rs}, {imm16}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"tne\xff\x00,\xff\x01,\xff\x02",display:"tne {rs}, {rt}, {code_}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"trunc.l.d\xff\x00,\xff\x01",display:"trunc.l.d {ft}, {fs}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"trunc.l.s\xff\x00,\xff\x01",display:"trunc.l.s {ft}, {fs}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"trunc.w.d\xff\x00,\xff\x01",display:"trunc.w.d {ft}, {fs}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"trunc.w.d\xff\x00,\xff\x01",display:"trunc.w.d {fd}, {fs}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"trunc.w.s\xff\x00,\xff\x01",display:"trunc.w.s {fd}, {fs}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"trunc.w.s\xff\x00,\xff\x01",display:"trunc.w.s {ft}, {fs}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"divu$zero,\xff\x00,\xff\x01",display:"divu $zero, {rs}, {rt}",parts:&[(0,12),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"wait\xff\x00",display:"wait {code_}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"wrdsp\xff\x00,\xff\x01",display:"wrdsp {rt}, {mask}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"wrpgpr\xff\x00,\xff\x01",display:"wrpgpr {rt}, {rs}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"wsbh\xff\x00,\xff\x01",display:"wsbh {rd}, {rt}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"wsbh\xff\x00,\xff\x01",display:"wsbh {rt}, {rs}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"xor16\xff\x01,\xff\x00",display:"xor16 {rt}, {rs}",parts:&[(0,6),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"xori\xff\x00,\xff\x01,\xff\x02",display:"xori {rt}, {rs}, {imm16}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"xor\xff\x00,\xff\x01,\xff\x02",display:"xor {rd}, {rs}, {rt}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"wait",display:"wait",parts:&[(0,4),]},
Syntax{pattern:b"nop",display:"nop",parts:&[(0,3),]},
Syntax{pattern:b"ei",display:"ei",parts:&[(0,2),]},
Syntax{pattern:b"di",display:"di",parts:&[(0,2),]},
Syntax{pattern:b"neg\xff\x00,\xff\x01",display:"neg {rt}, {rs}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"neg\xff\x00",display:"neg {rt}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"negu\xff\x00,\xff\x01",display:"negu {rt}, {rs}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"negu\xff\x00",display:"negu {rt}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"teq\xff\x00,\xff\x01",display:"teq {rs}, {rt}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"tge\xff\x00,\xff\x01",display:"tge {rs}, {rt}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"tgeu\xff\x00,\xff\x01",display:"tgeu {rs}, {rt}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"tlt\xff\x00,\xff\x01",display:"tlt {rs}, {rt}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"tltu\xff\x00,\xff\x01",display:"tltu {rs}, {rt}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"tne\xff\x00,\xff\x01",display:"tne {rs}, {rt}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"sgt\xff\x00,\xff\x02,\xff\x01",display:"sgt {rd}, {rs}, {rt}",parts:&[(0,4),(0,u32::MAX-1),(2,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"sgt\xff\x00,\xff\x01",display:"sgt {rs}, {rt}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"sgtu\xff\x00,\xff\x02,\xff\x01",display:"sgtu {rd}, {rs}, {rt}",parts:&[(0,5),(0,u32::MAX-1),(2,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"sgtu\xff\x00,\xff\x01",display:"sgtu {rs}, {rt}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"sll\xff\x00,\xff\x01,\xff\x02",display:"sll {rd}, {rt}, {rs}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"sra\xff\x00,\xff\x01,\xff\x02",display:"sra {rd}, {rt}, {rs}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"srl\xff\x00,\xff\x01,\xff\x02",display:"srl {rd}, {rt}, {rs}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"sll\xff\x00,\xff\x01",display:"sll {rd}, {rt}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"sra\xff\x00,\xff\x01",display:"sra {rd}, {rt}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"srl\xff\x00,\xff\x01",display:"srl {rd}, {rt}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"sll\xff\x00,\xff\x01",display:"sll {rd}, {shamt}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"sra\xff\x00,\xff\x01",display:"sra {rd}, {shamt}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"srl\xff\x00,\xff\x01",display:"srl {rd}, {shamt}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"rotr\xff\x00,\xff\x01",display:"rotr {rt}, {imm}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"syscall",display:"syscall",parts:&[(0,7),]},
Syntax{pattern:b"sync",display:"sync",parts:&[(0,4),]},
Syntax{pattern:b"add\xff\x00,\xff\x01,\xff\x02",display:"add {rs}, {rt}, {imm}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"add\xff\x00,\xff\x01",display:"add {rs}, {imm}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"addu\xff\x00,\xff\x01,\xff\x02",display:"addu {rs}, {rt}, {imm}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"addu\xff\x00,\xff\x01",display:"addu {rs}, {imm}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"and\xff\x00,\xff\x01,\xff\x02",display:"and {rs}, {rt}, {imm}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"and\xff\x00,\xff\x01",display:"and {rs}, {imm}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"or\xff\x00,\xff\x01,\xff\x02",display:"or {rs}, {rt}, {imm}",parts:&[(0,3),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"or\xff\x00,\xff\x01",display:"or {rs}, {imm}",parts:&[(0,3),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"xor\xff\x00,\xff\x01,\xff\x02",display:"xor {rs}, {rt}, {imm}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"xor\xff\x00,\xff\x01",display:"xor {rs}, {imm}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"slt\xff\x00,\xff\x01,\xff\x02",display:"slt {rs}, {rt}, {imm}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"slt\xff\x00,\xff\x01",display:"slt {rs}, {imm}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"sltu\xff\x00,\xff\x01,\xff\x02",display:"sltu {rs}, {rt}, {imm}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"sltu\xff\x00,\xff\x01",display:"sltu {rs}, {imm}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"not\xff\x00,\xff\x01",display:"not {rt}, {rs}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"not\xff\x00",display:"not {rt}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"bnez\xff\x00,\xff\x01",display:"bnez {rs},{offset}",parts:&[(0,5),(0,u32::MAX),(9,10),(1,u32::MAX),]},
Syntax{pattern:b"beqz\xff\x00,\xff\x01",display:"beqz {rs},{offset}",parts:&[(0,5),(0,u32::MAX),(9,10),(1,u32::MAX),]},
Syntax{pattern:b"seh\xff\x00",display:"seh {rd}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"seb\xff\x00",display:"seb {rd}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"break",display:"break",parts:&[(0,5),]},
Syntax{pattern:b"break\xff\x00",display:"break {imm}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"bal\xff\x00",display:"bal {offset}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"j\xff\x00",display:"j {rs}",parts:&[(0,2),(0,u32::MAX),]},
Syntax{pattern:b"rdhwr\xff\x00,\xff\x01",display:"rdhwr {rt}, {rs}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"hypcall",display:"hypcall",parts:&[(0,7),]},
Syntax{pattern:b"mfgc0\xff\x00,\xff\x01",display:"mfgc0 {rt}, {rs}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"mfhgc0\xff\x00,\xff\x01",display:"mfhgc0 {rt}, {rs}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"mtgc0\xff\x01,\xff\x00",display:"mtgc0 {rt}, {rs}",parts:&[(0,6),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"mthgc0\xff\x01,\xff\x00",display:"mthgc0 {rt}, {rs}",parts:&[(0,7),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"c.f.s\xff\x00,\xff\x01",display:"c.f.s {fs}, {ft}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"c.un.s\xff\x00,\xff\x01",display:"c.un.s {fs}, {ft}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"c.eq.s\xff\x00,\xff\x01",display:"c.eq.s {fs}, {ft}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"c.ueq.s\xff\x00,\xff\x01",display:"c.ueq.s {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"c.olt.s\xff\x00,\xff\x01",display:"c.olt.s {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"c.ult.s\xff\x00,\xff\x01",display:"c.ult.s {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"c.ole.s\xff\x00,\xff\x01",display:"c.ole.s {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"c.ule.s\xff\x00,\xff\x01",display:"c.ule.s {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"c.sf.s\xff\x00,\xff\x01",display:"c.sf.s {fs}, {ft}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"c.ngle.s\xff\x00,\xff\x01",display:"c.ngle.s {fs}, {ft}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"c.seq.s\xff\x00,\xff\x01",display:"c.seq.s {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"c.ngl.s\xff\x00,\xff\x01",display:"c.ngl.s {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"c.lt.s\xff\x00,\xff\x01",display:"c.lt.s {fs}, {ft}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"c.nge.s\xff\x00,\xff\x01",display:"c.nge.s {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"c.le.s\xff\x00,\xff\x01",display:"c.le.s {fs}, {ft}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"c.ngt.s\xff\x00,\xff\x01",display:"c.ngt.s {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"c.f.d\xff\x00,\xff\x01",display:"c.f.d {fs}, {ft}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"c.un.d\xff\x00,\xff\x01",display:"c.un.d {fs}, {ft}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"c.eq.d\xff\x00,\xff\x01",display:"c.eq.d {fs}, {ft}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"c.ueq.d\xff\x00,\xff\x01",display:"c.ueq.d {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"c.olt.d\xff\x00,\xff\x01",display:"c.olt.d {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"c.ult.d\xff\x00,\xff\x01",display:"c.ult.d {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"c.ole.d\xff\x00,\xff\x01",display:"c.ole.d {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"c.ule.d\xff\x00,\xff\x01",display:"c.ule.d {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"c.sf.d\xff\x00,\xff\x01",display:"c.sf.d {fs}, {ft}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"c.ngle.d\xff\x00,\xff\x01",display:"c.ngle.d {fs}, {ft}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"c.seq.d\xff\x00,\xff\x01",display:"c.seq.d {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"c.ngl.d\xff\x00,\xff\x01",display:"c.ngl.d {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"c.lt.d\xff\x00,\xff\x01",display:"c.lt.d {fs}, {ft}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"c.nge.d\xff\x00,\xff\x01",display:"c.nge.d {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"c.le.d\xff\x00,\xff\x01",display:"c.le.d {fs}, {ft}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"c.ngt.d\xff\x00,\xff\x01",display:"c.ngt.d {fs}, {ft}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"bc1t\xff\x00",display:"bc1t {offset}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"bc1f\xff\x00",display:"bc1f {offset}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"sdbbp",display:"sdbbp",parts:&[(0,5),]},
Syntax{pattern:b"sigrie",display:"sigrie",parts:&[(0,6),]},
Syntax{pattern:b"mtc0\xff\x01,\xff\x00",display:"mtc0 {rt}, {rs}",parts:&[(0,5),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"mthc0\xff\x01,\xff\x00",display:"mthc0 {rt}, {rs}",parts:&[(0,6),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"mfc0\xff\x00,\xff\x01",display:"mfc0 {rt}, {rs}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"mfhc0\xff\x00,\xff\x01",display:"mfhc0 {rt}, {rs}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"jalrc.hb\xff\x00",display:"jalrc.hb {rs}",parts:&[(0,9),(0,u32::MAX),]},
Syntax{pattern:b"jal\xff\x00",display:"jal {offset}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"dvp",display:"dvp",parts:&[(0,3),]},
Syntax{pattern:b"evp",display:"evp",parts:&[(0,3),]},
Syntax{pattern:b"jalrc\xff\x00",display:"jalrc {rs}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"lapc\xff\x00,\xff\x01",display:"lapc {rd}, {imm}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"wrdsp\xff\x00",display:"wrdsp {rt}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"move\xff\x00,\xff\x01",display:"move {op1}, {op2}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"dadd\xff\x00,\xff\x01,\xff\x02",display:"dadd {op1}, {op2}, {op3}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"daddi\xff\x00,\xff\x01,\xff\x02",display:"daddi {op1}, {op2}, {op3}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"daddiu\xff\x00,\xff\x01,\xff\x02",display:"daddiu {op1}, {op2}, {op3}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"daddu\xff\x00,\xff\x01,\xff\x02",display:"daddu {op1}, {op2}, {op3}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"dclo\xff\x00,\xff\x01",display:"dclo {op1}, {op2}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"dclz\xff\x00,\xff\x01",display:"dclz {op1}, {op2}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"dext\xff\x00,\xff\x01,\xff\x02,\xff\x03",display:"dext {op1}, {op2}, {op3}, {op4}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),(24,26),(3,u32::MAX),]},
Syntax{pattern:b"dextm\xff\x00,\xff\x01,\xff\x02,\xff\x03",display:"dextm {op1}, {op2}, {op3}, {op4}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),(25,27),(3,u32::MAX),]},
Syntax{pattern:b"dextu\xff\x00,\xff\x01,\xff\x02,\xff\x03",display:"dextu {op1}, {op2}, {op3}, {op4}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),(25,27),(3,u32::MAX),]},
Syntax{pattern:b"ddiv$0,\xff\x00,\xff\x01",display:"ddiv $0, {op2}, {op3}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"ddiv$0,\xff\x00",display:"ddiv $0, {op2}",parts:&[(0,9),(0,u32::MAX),]},
Syntax{pattern:b"ddivu$0,\xff\x00,\xff\x01",display:"ddivu $0, {op2}, {op3}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"ddivu$0,\xff\x00",display:"ddivu $0, {op2}",parts:&[(0,10),(0,u32::MAX),]},
Syntax{pattern:b"dins\xff\x00,\xff\x01,\xff\x02,\xff\x03",display:"dins {op1}, {op2}, {op3}, {op4}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),(24,26),(3,u32::MAX),]},
Syntax{pattern:b"dinsm\xff\x00,\xff\x01,\xff\x02,\xff\x03",display:"dinsm {op1}, {op2}, {op3}, {op4}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),(25,27),(3,u32::MAX),]},
Syntax{pattern:b"dinsu\xff\x00,\xff\x01,\xff\x02,\xff\x03",display:"dinsu {op1}, {op2}, {op3}, {op4}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),(25,27),(3,u32::MAX),]},
Syntax{pattern:b"dli\xff\x00,\xff\x01",display:"dli {op1}, {op2}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"dmfc0\xff\x00,\xff\x01",display:"dmfc0 {op1}, {op2}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"dmfc0\xff\x00,\xff\x01,\xff\x02",display:"dmfc0 {op1}, {op2}, {op3}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"dmfc1\xff\x00,\xff\x01",display:"dmfc1 {op1}, {op2}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"dmfc2\xff\x00,\xff\x01",display:"dmfc2 {op1}, {op2}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"dmfgc0\xff\x00,\xff\x01",display:"dmfgc0 {op1}, {op2}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"dmfgc0\xff\x00,\xff\x01,\xff\x02",display:"dmfgc0 {op1}, {op2}, {op3}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"dmtc0\xff\x00,\xff\x01",display:"dmtc0 {op1}, {op2}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"dmtc0\xff\x00,\xff\x01,\xff\x02",display:"dmtc0 {op1}, {op2}, {op3}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"dmtc1\xff\x00,\xff\x01",display:"dmtc1 {op1}, {op2}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"dmtc2\xff\x00,\xff\x01",display:"dmtc2 {op1}, {op2}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"dmtgc0\xff\x00,\xff\x01",display:"dmtgc0 {op1}, {op2}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"dmtgc0\xff\x00,\xff\x01,\xff\x02",display:"dmtgc0 {op1}, {op2}, {op3}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"dmult\xff\x00,\xff\x01",display:"dmult {op1}, {op2}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"dmultu\xff\x00,\xff\x01",display:"dmultu {op1}, {op2}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"dneg\xff\x00,\xff\x01",display:"dneg {op1}, {op2}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"dnegu\xff\x00,\xff\x01",display:"dnegu {op1}, {op2}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"drem$0,\xff\x00,\xff\x01",display:"drem $0, {op2}, {op3}",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"dremu$0,\xff\x00,\xff\x01",display:"dremu $0, {op2}, {op3}",parts:&[(0,10),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"dror\xff\x00,\xff\x01,\xff\x02",display:"dror {op1}, {op2}, {op3}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"drorv\xff\x00,\xff\x01,\xff\x02",display:"drorv {op1}, {op2}, {op3}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"dror32\xff\x00,\xff\x01,\xff\x02",display:"dror32 {op1}, {op2}, {op3}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"drotrv\xff\x00,\xff\x01,\xff\x02",display:"drotrv {op1}, {op2}, {op3}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"drotr32\xff\x00,\xff\x01,\xff\x02",display:"drotr32 {op1}, {op2}, {op3}",parts:&[(0,8),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"dsbh\xff\x00,\xff\x01",display:"dsbh {op1}, {op2}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"dshd\xff\x00,\xff\x01",display:"dshd {op1}, {op2}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"dsllv\xff\x00,\xff\x01,\xff\x02",display:"dsllv {op1}, {op2}, {op3}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"dsll32\xff\x00,\xff\x01,\xff\x02",display:"dsll32 {op1}, {op2}, {op3}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"dsll\xff\x00,\xff\x01,\xff\x02",display:"dsll {op1}, {op2}, {op3}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"dsrav\xff\x00,\xff\x01,\xff\x02",display:"dsrav {op1}, {op2}, {op3}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"dsra32\xff\x00,\xff\x01,\xff\x02",display:"dsra32 {op1}, {op2}, {op3}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"dsra\xff\x00,\xff\x01,\xff\x02",display:"dsra {op1}, {op2}, {op3}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"dsrlv\xff\x00,\xff\x01,\xff\x02",display:"dsrlv {op1}, {op2}, {op3}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"dsrl32\xff\x00,\xff\x01,\xff\x02",display:"dsrl32 {op1}, {op2}, {op3}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"dsrl\xff\x00,\xff\x01,\xff\x02",display:"dsrl {op1}, {op2}, {op3}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"dsub\xff\x00,\xff\x01,\xff\x02",display:"dsub {op1}, {op2}, {op3}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"dsubu\xff\x00,\xff\x01,\xff\x02",display:"dsubu {op1}, {op2}, {op3}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"ld\xff\x00,\xff\x01(\xff\x02)",display:"ld {op1}, {op2}({op3})",parts:&[(0,3),(0,u32::MAX-1),(1,u32::MAX),(15,16),(2,u32::MAX),(21,22),]},
Syntax{pattern:b"ldl\xff\x00,\xff\x01(\xff\x02)",display:"ldl {op1}, {op2}({op3})",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),(16,17),(2,u32::MAX),(22,23),]},
Syntax{pattern:b"ldm\xff\x00,\xff\x01(\xff\x02)",display:"ldm {op1}, {op2}({op3})",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),(16,17),(2,u32::MAX),(22,23),]},
Syntax{pattern:b"ldp\xff\x00,\xff\x01(\xff\x02)",display:"ldp {op1}, {op2}({op3})",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),(16,17),(2,u32::MAX),(22,23),]},
Syntax{pattern:b"ldr\xff\x00,\xff\x01(\xff\x02)",display:"ldr {op1}, {op2}({op3})",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),(16,17),(2,u32::MAX),(22,23),]},
Syntax{pattern:b"lld\xff\x00,\xff\x01(\xff\x02)",display:"lld {op1}, {op2}({op3})",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),(16,17),(2,u32::MAX),(22,23),]},
Syntax{pattern:b"lwu\xff\x00,\xff\x01(\xff\x02)",display:"lwu {op1}, {op2}({op3})",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),(16,17),(2,u32::MAX),(22,23),]},
Syntax{pattern:b"scd\xff\x00,\xff\x01(\xff\x02)",display:"scd {op1}, {op2}({op3})",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),(16,17),(2,u32::MAX),(22,23),]},
Syntax{pattern:b"sd\xff\x00,\xff\x01(\xff\x02)",display:"sd {op1}, {op2}({op3})",parts:&[(0,3),(0,u32::MAX-1),(1,u32::MAX),(15,16),(2,u32::MAX),(21,22),]},
Syntax{pattern:b"sdl\xff\x00,\xff\x01(\xff\x02)",display:"sdl {op1}, {op2}({op3})",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),(16,17),(2,u32::MAX),(22,23),]},
Syntax{pattern:b"sdm\xff\x00,\xff\x01(\xff\x02)",display:"sdm {op1}, {op2}({op3})",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),(16,17),(2,u32::MAX),(22,23),]},
Syntax{pattern:b"sdp\xff\x00,\xff\x01(\xff\x02)",display:"sdp {op1}, {op2}({op3})",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),(16,17),(2,u32::MAX),(22,23),]},
Syntax{pattern:b"sdr\xff\x00,\xff\x01(\xff\x02)",display:"sdr {op1}, {op2}({op3})",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),(16,17),(2,u32::MAX),(22,23),]},
Syntax{pattern:b"fill.d\xff\x00,\xff\x01",display:"fill.d {op1}, {op2}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"copy_s.d\xff\x00,\xff\x01[\xff\x02]",display:"copy_s.d {op1}, {op2}[{op3}]",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX),(21,22),(2,u32::MAX),(27,28),]},
Syntax{pattern:b"copy_u.d\xff\x00,\xff\x01[\xff\x02]",display:"copy_u.d {op1}, {op2}[{op3}]",parts:&[(0,9),(0,u32::MAX-1),(1,u32::MAX),(21,22),(2,u32::MAX),(27,28),]},
Syntax{pattern:b"insert.d\xff\x00[\xff\x01],\xff\x02",display:"insert.d {op1}[{op2}], {op3}",parts:&[(0,9),(0,u32::MAX),(14,15),(1,u32::MAX),(20,23),(2,u32::MAX),]},
Syntax{pattern:b"dlsa\xff\x00,\xff\x01,\xff\x02,\xff\x03",display:"dlsa {op1}, {op2}, {op3}, {op4}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX-1),(3,u32::MAX),]},
];
static SYNTAX_INDEX:&[u32]=&[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,18,19,20,21,22,23,24,25,26,27,27,28,9,21,29,30,31,31,32,32,33,34,34,33,35,36,37,38,39,40,41,42,43,44,45,46,47,48,49,50,51,52,53,54,54,55,56,57,58,59,60,61,62,63,64,65,66,67,68,69,70,71,72,73,74,75,76,77,78,79,80,81,82,83,83,84,85,86,87,88,89,90,91,91,92,92,93,94,94,95,96,97,98,99,100,101,102,103,104,105,106,107,108,109,110,111,112,113,114,115,116,117,118,119,120,121,122,123,124,125,126,127,128,129,130,131,132,133,134,135,136,137,138,139,140,141,142,143,144,145,146,147,148,149,150,151,152,153,154,155,156,155,156,157,158,159,160,161,162,162,163,164,165,166,166,167,168,169,169,170,171,171,172,173,173,174,175,175,176,177,177,178,179,179,180,181,181,182,183,183,184,185,185,186,187,187,188,189,189,190,191,191,192,193,193,194,195,195,196,197,197,198,199,199,200,201,201,202,203,204,204,205,206,207,208,209,210,211,212,213,214,215,216,217,218,219,220,221,222,222,223,223,224,225,225,226,227,228,229,230,231,232,233,234,235,236,237,238,239,239,240,240,241,242,242,243,244,245,246,247,247,248,249,250,251,252,253,254,255,256,256,257,258,259,260,260,261,262,263,263,264,265,266,266,267,268,268,269,270,271,272,273,274,275,275,276,276,277,278,279,280,281,282,283,284,285,286,287,288,289,290,291,292,293,294,295,296,297,296,298,298,299,296,300,301,301,302,303,304,305,306,307,308,309,306,310,310,311,312,312,313,314,315,314,316,317,318,319,317,320,321,322,323,324,324,325,326,327,328,329,330,331,332,333,334,317,317,335,336,337,338,339,340,341,342,343,344,345,346,347,348,349,350,351,352,352,353,354,355,356,356,357,358,359,360,361,362,363,364,365,366,367,368,369,370,371,372,373,374,374,375,376,377,378,379,380,381,382,383,384,385,386,387,388,389,390,391,392,393,394,395,396,396,396,397,398,399,400,400,401,402,403,404,405,406,407,408,409,410,411,412,413,414,415,416,417,418,419,420,421,422,423,424,425,425,426,427,428,429,430,431,432,432,433,433,434,434,435,436,436,435,437,438,438,439,440,441,442,443,444,445,446,447,448,449,450,451,452,453,454,455,456,457,458,459,460,460,461,462,463,464,465,466,467,467,468,469,470,471,472,473,474,475,476,477,478,479,480,481,482,483,483,484,485,486,485,487,486,486,488,489,489,490,490,491,491,492,493,493,494,495,496,497,498,499,500,501,502,503,504,505,506,507,506,508,509,510,511,512,513,514,515,516,517,518,519,520,521,522,523,524,525,526,527,528,529,530,531,532,507,507,533,534,534,535,536,536,537,538,539,540,541,542,543,543,544,545,546,546,547,548,549,550,551,552,553,554,554,555,556,557,558,559,560,561,562,562,557,563,564,565,564,566,567,565,568,569,570,571,571,572,573,574,575,576,577,578,565,565,579,579,580,580,581,582,583,584,585,586,587,588,589,590,591,592,593,594,595,596,597,598,599,600,601,602,603,604,605,606,607,608,609,610,611,612,613,613,614,615,616,617,618,618,619,620,620,619,621,622,622,623,624,625,626,627,628,629,630,631,632,633,634,635,636,637,638,639,640,641,642,643,644,645,646,647,648,649,650,651,652,653,654,655,656,657,658,659,660,661,662,663,664,665,666,667,668,669,670,671,672,673,674,675,676,677,678,679,680,577,681,682,683,684,685,686,687,688,689,690,691,692,693,694,695,696,697,698,699,700,701,702,703,704,705,706,707,708,709,710,711,712,697,698,699,700,701,702,703,704,705,706,707,708,709,710,711,712,713,714,623,624,622,650,715,716,675,717,718,719,720,721,722,723,724,725,655,656,657,658,659,660,665,666,726,625,626,627,628,51,80,38,727,728,729,730,731,732,733,734,735,735,735,736,737,738,739,740,741,742,742,742,743,744,745,745,746,747,748,748,749,750,751,752,753,754,754,755,756,757,758,759,760,761,762,763,764,765,766,767,768,769,770,771,772,773,773,773,774,775,776,776,776,777,778,779,779,779,780,781,782,783,784,785,786,787,788,789,790,791,792,793,794,795,796,797,798,799,];
static MNEMONICS: &[(&str,&[u32],&[u32])] = &[
("abs.d",&[279,280,],&[]),
("abs.s",&[281,],&[]),
("absq_s.ph",&[0,],&[]),
("absq_s.qb",&[1,],&[]),
("absq_s.w",&[2,],&[]),
("add",&[28,29,757,758,],&[]),
("add.d",&[282,283,],&[]),
("add.s",&[284,285,],&[]),
("addi",&[30,],&[]),
("addiu",&[9,31,356,],&[]),
("addiupc",&[3,4,],&[]),
("addiur1sp",&[5,],&[]),
("addiur2",&[6,],&[]),
("addius5",&[7,],&[]),
("addiusp",&[8,],&[]),
("addq.ph",&[14,],&[]),
("addq_s.ph",&[15,],&[]),
("addq_s.w",&[16,],&[]),
("addqh.ph",&[10,],&[]),
("addqh.w",&[13,],&[]),
("addqh_r.ph",&[11,],&[]),
("addqh_r.w",&[12,],&[]),
("addsc",&[17,],&[]),
("addu",&[22,32,759,760,],&[]),
("addu.ph",&[23,],&[]),
("addu.qb",&[24,],&[]),
("addu16",&[18,19,],&[]),
("addu_s.ph",&[25,],&[]),
("addu_s.qb",&[26,],&[]),
("adduh.qb",&[20,],&[]),
("adduh_r.qb",&[21,],&[]),
("addwc",&[27,],&[]),
("align",&[33,],&[]),
("aluipc",&[34,],&[]),
("and",&[40,41,761,762,854,855,],&[]),
("and16",&[35,36,],&[]),
("andi",&[39,42,],&[]),
("andi16",&[37,38,],&[]),
("append",&[43,],&[]),
("aui",&[45,],&[]),
("auipc",&[44,],&[]),
("b16",&[46,869,],&[]),
("bal",&[779,],&[]),
("balc",&[47,],&[]),
("balign",&[48,],&[]),
("bc",&[56,],&[]),
("bc16",&[49,],&[]),
("bc1eqzc",&[50,],&[]),
("bc1f",&[51,837,],&[]),
("bc1nezc",&[52,],&[]),
("bc1t",&[53,836,],&[]),
("bc2eqzc",&[54,],&[]),
("bc2nezc",&[55,],&[]),
("beq",&[64,],&[]),
("beqc",&[57,58,],&[]),
("beqz",&[774,],&[]),
("beqz16",&[59,867,],&[]),
("beqzalc",&[60,],&[]),
("beqzc",&[62,63,],&[]),
("beqzc16",&[61,],&[]),
("bgec",&[65,],&[]),
("bgeuc",&[66,],&[]),
("bgez",&[71,],&[]),
("bgezal",&[69,],&[]),
("bgezalc",&[67,],&[]),
("bgezals",&[68,],&[]),
("bgezc",&[70,],&[]),
("bgtz",&[74,],&[]),
("bgtzalc",&[72,],&[]),
("bgtzc",&[73,],&[]),
("bitrev",&[75,],&[]),
("bitswap",&[76,],&[]),
("blez",&[79,],&[]),
("blezalc",&[77,],&[]),
("blezc",&[78,],&[]),
("bltc",&[80,],&[]),
("bltuc",&[81,],&[]),
("bltz",&[86,],&[]),
("bltzal",&[84,],&[]),
("bltzalc",&[82,],&[]),
("bltzals",&[83,],&[]),
("bltzc",&[85,],&[]),
("bne",&[94,],&[]),
("bnec",&[87,88,],&[]),
("bnez",&[773,],&[]),
("bnez16",&[89,868,],&[]),
("bnezalc",&[90,],&[]),
("bnezc",&[92,93,],&[]),
("bnezc16",&[91,],&[]),
("bnvc",&[95,96,],&[]),
("bovc",&[97,98,],&[]),
("bposge32",&[100,],&[]),
("bposge32c",&[99,],&[]),
("break",&[103,104,777,778,],&[]),
("break16",&[101,102,],&[]),
("c.eq.d",&[186,187,806,822,],&[]),
("c.eq.s",&[188,790,],&[]),
("c.f.d",&[189,190,804,820,],&[]),
("c.f.s",&[191,788,],&[]),
("c.le.d",&[192,193,818,834,],&[]),
("c.le.s",&[194,802,],&[]),
("c.lt.d",&[195,196,816,832,],&[]),
("c.lt.s",&[197,800,],&[]),
("c.nge.d",&[198,199,817,833,],&[]),
("c.nge.s",&[200,801,],&[]),
("c.ngl.d",&[204,205,815,831,],&[]),
("c.ngl.s",&[206,799,],&[]),
("c.ngle.d",&[201,202,813,829,],&[]),
("c.ngle.s",&[203,797,],&[]),
("c.ngt.d",&[207,208,819,835,],&[]),
("c.ngt.s",&[209,803,],&[]),
("c.ole.d",&[210,211,810,826,],&[]),
("c.ole.s",&[212,794,],&[]),
("c.olt.d",&[213,214,808,824,],&[]),
("c.olt.s",&[215,792,],&[]),
("c.seq.d",&[216,217,814,830,],&[]),
("c.seq.s",&[218,798,],&[]),
("c.sf.d",&[219,220,812,828,],&[]),
("c.sf.s",&[221,796,],&[]),
("c.ueq.d",&[222,223,807,823,],&[]),
("c.ueq.s",&[224,791,],&[]),
("c.ule.d",&[225,226,811,827,],&[]),
("c.ule.s",&[227,795,],&[]),
("c.ult.d",&[228,229,809,825,],&[]),
("c.ult.s",&[230,793,],&[]),
("c.un.d",&[231,232,805,821,],&[]),
("c.un.s",&[233,789,],&[]),
("cache",&[106,107,],&[]),
("cachee",&[105,],&[]),
("ceil.l.d",&[108,],&[]),
("ceil.l.s",&[109,],&[]),
("ceil.w.d",&[110,111,],&[]),
("ceil.w.s",&[112,113,],&[]),
("cfc1",&[114,],&[]),
("cfc2",&[115,],&[]),
("class.d",&[116,],&[]),
("class.s",&[117,],&[]),
("clo",&[118,119,],&[]),
("clz",&[120,121,],&[]),
("cmp.af.d",&[131,],&[]),
("cmp.af.s",&[132,],&[]),
("cmp.eq.d",&[133,],&[]),
("cmp.eq.ph",&[134,],&[]),
("cmp.eq.s",&[135,],&[]),
("cmp.le.d",&[136,],&[]),
("cmp.le.ph",&[137,],&[]),
("cmp.le.s",&[138,],&[]),
("cmp.lt.d",&[139,],&[]),
("cmp.lt.ph",&[140,],&[]),
("cmp.lt.s",&[141,],&[]),
("cmp.saf.d",&[142,],&[]),
("cmp.saf.s",&[143,],&[]),
("cmp.seq.d",&[144,],&[]),
("cmp.seq.s",&[145,],&[]),
("cmp.sle.d",&[146,],&[]),
("cmp.sle.s",&[147,],&[]),
("cmp.slt.d",&[148,],&[]),
("cmp.slt.s",&[149,],&[]),
("cmp.sueq.d",&[150,],&[]),
("cmp.sueq.s",&[151,],&[]),
("cmp.sule.d",&[152,],&[]),
("cmp.sule.s",&[153,],&[]),
("cmp.sult.d",&[154,],&[]),
("cmp.sult.s",&[155,],&[]),
("cmp.sun.d",&[156,],&[]),
("cmp.sun.s",&[157,],&[]),
("cmp.ueq.d",&[158,],&[]),
("cmp.ueq.s",&[159,],&[]),
("cmp.ule.d",&[160,],&[]),
("cmp.ule.s",&[161,],&[]),
("cmp.ult.d",&[162,],&[]),
("cmp.ult.s",&[163,],&[]),
("cmp.un.d",&[164,],&[]),
("cmp.un.s",&[165,],&[]),
("cmpgdu.eq.qb",&[122,],&[]),
("cmpgdu.le.qb",&[123,],&[]),
("cmpgdu.lt.qb",&[124,],&[]),
("cmpgu.eq.qb",&[125,],&[]),
("cmpgu.le.qb",&[126,],&[]),
("cmpgu.lt.qb",&[127,],&[]),
("cmpu.eq.qb",&[128,],&[]),
("cmpu.le.qb",&[129,],&[]),
("cmpu.lt.qb",&[130,],&[]),
("copy_s.d",&[952,],&[]),
("copy_u.d",&[953,],&[]),
("ctc1",&[166,],&[]),
("ctc2",&[167,],&[]),
("cvt.d.l",&[172,],&[]),
("cvt.d.s",&[168,170,],&[]),
("cvt.d.w",&[169,171,],&[]),
("cvt.l.d",&[173,174,],&[]),
("cvt.l.s",&[175,176,],&[]),
("cvt.s.d",&[177,178,],&[]),
("cvt.s.l",&[179,],&[]),
("cvt.s.w",&[180,181,],&[]),
("cvt.w.d",&[182,183,],&[]),
("cvt.w.s",&[184,185,],&[]),
("dadd",&[872,],&[]),
("daddi",&[873,],&[]),
("daddiu",&[874,],&[]),
("daddu",&[875,],&[]),
("dclo",&[876,],&[]),
("dclz",&[877,],&[]),
("ddiv",&[883,884,],&[]),
("ddivu",&[885,886,],&[]),
("deret",&[234,235,],&[]),
("dext",&[878,879,880,],&[]),
("dextm",&[881,],&[]),
("dextu",&[882,],&[]),
("di",&[238,239,730,839,],&[]),
("dins",&[887,888,889,],&[]),
("dinsm",&[890,],&[]),
("dinsu",&[891,],&[]),
("div",&[237,579,],&[]),
("div.d",&[288,289,],&[]),
("div.s",&[290,291,],&[]),
("divu",&[236,713,],&[]),
("dli",&[892,893,],&[]),
("dlsa",&[955,],&[]),
("dmfc0",&[894,895,],&[]),
("dmfc1",&[896,897,],&[]),
("dmfc2",&[898,],&[]),
("dmfgc0",&[899,900,],&[]),
("dmtc0",&[901,902,],&[]),
("dmtc1",&[903,904,],&[]),
("dmtc2",&[905,],&[]),
("dmtgc0",&[906,907,],&[]),
("dmult",&[908,],&[]),
("dmultu",&[909,],&[]),
("dneg",&[910,],&[]),
("dnegu",&[911,],&[]),
("dpa.w.ph",&[247,],&[]),
("dpaq_s.w.ph",&[243,],&[]),
("dpaq_sa.l.w",&[242,],&[]),
("dpaqx_s.w.ph",&[241,],&[]),
("dpaqx_sa.w.ph",&[240,],&[]),
("dpau.h.qbl",&[244,],&[]),
("dpau.h.qbr",&[245,],&[]),
("dpax.w.ph",&[246,],&[]),
("dps.w.ph",&[255,],&[]),
("dpsq_s.w.ph",&[251,],&[]),
("dpsq_sa.l.w",&[250,],&[]),
("dpsqx_s.w.ph",&[249,],&[]),
("dpsqx_sa.w.ph",&[248,],&[]),
("dpsu.h.qbl",&[252,],&[]),
("dpsu.h.qbr",&[253,],&[]),
("dpsx.w.ph",&[254,],&[]),
("drem",&[912,],&[]),
("dremu",&[913,],&[]),
("dror",&[914,],&[]),
("dror32",&[916,],&[]),
("drorv",&[915,],&[]),
("drotr32",&[918,],&[]),
("drotrv",&[917,],&[]),
("dsbh",&[919,],&[]),
("dshd",&[920,],&[]),
("dsll",&[923,924,925,],&[]),
("dsll32",&[922,],&[]),
("dsllv",&[921,],&[]),
("dsra",&[928,929,930,],&[]),
("dsra32",&[927,],&[]),
("dsrav",&[926,],&[]),
("dsrl",&[933,934,935,],&[]),
("dsrl32",&[932,],&[]),
("dsrlv",&[931,],&[]),
("dsub",&[936,],&[]),
("dsubu",&[937,],&[]),
("dvp",&[256,851,],&[]),
("ehb",&[257,258,],&[]),
("ei",&[259,260,729,838,],&[]),
("eret",&[262,263,],&[]),
("eretnc",&[261,],&[]),
("evp",&[264,852,],&[]),
("ext",&[277,278,],&[]),
("extp",&[268,],&[]),
("extpdp",&[266,],&[]),
("extpdpv",&[265,],&[]),
("extpv",&[267,],&[]),
("extr.w",&[276,],&[]),
("extr_r.w",&[274,],&[]),
("extr_rs.w",&[273,],&[]),
("extr_s.h",&[275,],&[]),
("extrv.w",&[272,],&[]),
("extrv_r.w",&[270,],&[]),
("extrv_rs.w",&[269,],&[]),
("extrv_s.h",&[271,],&[]),
("fill.d",&[951,],&[]),
("floor.l.d",&[292,],&[]),
("floor.l.s",&[293,],&[]),
("floor.w.d",&[294,295,],&[]),
("floor.w.s",&[296,297,],&[]),
("ginvi",&[318,],&[]),
("ginvt",&[319,],&[]),
("hypcall",&[320,782,],&[]),
("ins",&[322,323,],&[]),
("insert.d",&[954,],&[]),
("insv",&[321,],&[]),
("j",&[342,780,],&[]),
("jal",&[333,850,],&[]),
("jalr",&[324,325,330,],&[]),
("jalrc",&[327,853,],&[]),
("jalrc.hb",&[326,849,],&[]),
("jalrs",&[329,],&[]),
("jalrs16",&[328,],&[]),
("jals",&[331,],&[]),
("jalx",&[332,],&[]),
("jialc",&[334,],&[]),
("jic",&[335,],&[]),
("jr",&[341,],&[]),
("jr16",&[336,],&[]),
("jraddiusp",&[337,],&[]),
("jrc",&[338,],&[]),
("jrc16",&[339,],&[]),
("jrcaddiusp",&[340,],&[]),
("lapc",&[862,],&[]),
("lb",&[348,349,],&[]),
("lbe",&[343,],&[]),
("lbu",&[345,347,351,],&[]),
("lbu16",&[344,],&[]),
("lbue",&[350,],&[]),
("lbux",&[346,],&[]),
("ld",&[938,],&[]),
("ldc1",&[352,353,354,],&[]),
("ldc2",&[355,],&[]),
("ldl",&[939,],&[]),
("ldm",&[940,],&[]),
("ldp",&[941,],&[]),
("ldr",&[942,],&[]),
("lh",&[361,],&[]),
("lhe",&[357,],&[]),
("lhu",&[359,363,],&[]),
("lhu16",&[358,],&[]),
("lhue",&[362,],&[]),
("lhx",&[360,],&[]),
("li16",&[364,365,],&[]),
("ll",&[367,368,],&[]),
("lld",&[943,],&[]),
("lle",&[366,],&[]),
("lsa",&[369,],&[]),
("lui",&[370,372,],&[]),
("luxc1",&[371,],&[]),
("lw",&[374,377,379,389,394,395,],&[374,379,389,377,394,395,]),
("lw16",&[373,],&[]),
("lwc1",&[375,],&[]),
("lwc2",&[376,],&[]),
("lwe",&[378,],&[]),
("lwl",&[381,],&[]),
("lwle",&[380,],&[]),
("lwm16",&[382,383,],&[]),
("lwm32",&[384,],&[]),
("lwp",&[386,],&[]),
("lwpc",&[385,],&[]),
("lwr",&[388,],&[]),
("lwre",&[387,],&[]),
("lwu",&[390,944,],&[]),
("lwx",&[393,],&[]),
("lwxc1",&[391,],&[]),
("lwxs",&[392,],&[]),
("madd",&[401,402,],&[]),
("madd.d",&[400,],&[]),
("madd.s",&[403,],&[]),
("maddf.d",&[396,],&[]),
("maddf.s",&[397,],&[]),
("maddu",&[398,399,],&[]),
("maq_s.w.phl",&[406,],&[]),
("maq_s.w.phr",&[407,],&[]),
("maq_sa.w.phl",&[404,],&[]),
("maq_sa.w.phr",&[405,],&[]),
("max.d",&[410,],&[]),
("max.s",&[411,],&[]),
("maxa.d",&[408,],&[]),
("maxa.s",&[409,],&[]),
("mfc0",&[412,847,],&[]),
("mfc1",&[413,414,],&[]),
("mfc2",&[415,],&[]),
("mfgc0",&[416,783,],&[]),
("mfhc0",&[417,848,],&[]),
("mfhc1",&[418,419,],&[]),
("mfhc2",&[420,],&[]),
("mfhgc0",&[421,784,],&[]),
("mfhi",&[423,424,],&[]),
("mfhi16",&[422,],&[]),
("mflo",&[426,427,],&[]),
("mflo16",&[425,],&[]),
("min.d",&[430,],&[]),
("min.s",&[431,],&[]),
("mina.d",&[428,],&[]),
("mina.s",&[429,],&[]),
("mod",&[434,],&[]),
("modsub",&[432,],&[]),
("modu",&[433,],&[]),
("mov.d",&[298,299,300,],&[]),
("mov.s",&[301,302,],&[]),
("move",&[435,871,],&[]),
("move16",&[436,],&[]),
("movep",&[437,438,],&[]),
("movf",&[440,],&[]),
("movf.d",&[439,],&[]),
("movf.s",&[441,],&[]),
("movn",&[443,],&[]),
("movn.d",&[442,],&[]),
("movn.s",&[444,],&[]),
("movt",&[446,],&[]),
("movt.d",&[445,],&[]),
("movt.s",&[447,],&[]),
("movz",&[449,],&[]),
("movz.d",&[448,],&[]),
("movz.s",&[450,],&[]),
("msub",&[456,457,],&[]),
("msub.d",&[455,],&[]),
("msub.s",&[458,],&[]),
("msubf.d",&[451,],&[]),
("msubf.s",&[452,],&[]),
("msubu",&[453,454,],&[]),
("mtc0",&[459,845,],&[]),
("mtc1",&[460,461,462,],&[]),
("mtc2",&[463,],&[]),
("mtgc0",&[464,785,],&[]),
("mthc0",&[465,846,],&[]),
("mthc1",&[466,467,],&[]),
("mthc2",&[468,],&[]),
("mthgc0",&[469,786,],&[]),
("mthi",&[470,471,],&[]),
("mthlip",&[472,],&[]),
("mtlo",&[473,474,],&[]),
("muh",&[476,],&[]),
("muhu",&[475,],&[]),
("mul",&[492,493,],&[]),
("mul.d",&[303,304,],&[]),
("mul.ph",&[494,],&[]),
("mul.s",&[305,306,],&[]),
("mul_s.ph",&[495,],&[]),
("muleq_s.w.phl",&[477,],&[]),
("muleq_s.w.phr",&[478,],&[]),
("muleu_s.ph.qbl",&[479,],&[]),
("muleu_s.ph.qbr",&[480,],&[]),
("mulq_rs.ph",&[481,],&[]),
("mulq_rs.w",&[482,],&[]),
("mulq_s.ph",&[483,],&[]),
("mulq_s.w",&[484,],&[]),
("mulsa.w.ph",&[486,],&[]),
("mulsaq_s.w.ph",&[485,],&[]),
("mult",&[488,489,],&[]),
("multu",&[487,490,],&[]),
("mulu",&[491,],&[]),
("neg",&[731,732,863,864,],&[]),
("neg.d",&[307,308,],&[]),
("neg.s",&[309,310,],&[]),
("negu",&[733,734,865,866,],&[]),
("nmadd.d",&[496,],&[]),
("nmadd.s",&[497,],&[]),
("nmsub.d",&[498,],&[]),
("nmsub.s",&[499,],&[]),
("nop",&[727,728,840,],&[728,727,840,]),
("nor",&[500,501,],&[]),
("not",&[771,772,860,861,],&[]),
("not16",&[502,503,],&[]),
("or",&[507,508,763,764,856,857,],&[]),
("or16",&[504,505,],&[]),
("ori",&[506,509,],&[]),
("packrl.ph",&[510,],&[]),
("pause",&[511,512,],&[]),
("pick.ph",&[513,],&[]),
("pick.qb",&[514,],&[]),
("preceq.w.phl",&[519,],&[]),
("preceq.w.phr",&[520,],&[]),
("precequ.ph.qbl",&[516,],&[]),
("precequ.ph.qbla",&[515,],&[]),
("precequ.ph.qbr",&[518,],&[]),
("precequ.ph.qbra",&[517,],&[]),
("preceu.ph.qbl",&[522,],&[]),
("preceu.ph.qbla",&[521,],&[]),
("preceu.ph.qbr",&[524,],&[]),
("preceu.ph.qbra",&[523,],&[]),
("precr.qb.ph",&[529,],&[]),
("precr_sra.ph.w",&[530,],&[]),
("precr_sra_r.ph.w",&[531,],&[]),
("precrq.ph.w",&[526,],&[]),
("precrq.qb.ph",&[527,],&[]),
("precrq_rs.ph.w",&[528,],&[]),
("precrqu_s.qb.ph",&[525,],&[]),
("pref",&[534,535,],&[]),
("prefe",&[532,],&[]),
("prefx",&[533,],&[]),
("prepend",&[536,],&[]),
("raddu.w.qb",&[537,],&[]),
("rddsp",&[538,],&[]),
("rdhwr",&[539,540,781,844,],&[]),
("rdpgpr",&[541,],&[]),
("recip.d",&[542,543,],&[]),
("recip.s",&[544,],&[]),
("repl.ph",&[547,],&[]),
("repl.qb",&[548,],&[]),
("replv.ph",&[545,],&[]),
("replv.qb",&[546,],&[]),
("rint.d",&[549,],&[]),
("rint.s",&[550,],&[]),
("rotr",&[552,754,],&[]),
("rotrv",&[551,],&[]),
("round.l.d",&[553,],&[]),
("round.l.s",&[554,],&[]),
("round.w.d",&[555,556,],&[]),
("round.w.s",&[557,558,],&[]),
("rsqrt.d",&[559,560,],&[]),
("rsqrt.s",&[561,],&[]),
("sb",&[563,566,567,],&[]),
("sb16",&[562,564,],&[]),
("sbe",&[565,],&[]),
("sc",&[569,570,],&[]),
("scd",&[945,],&[]),
("sce",&[568,],&[]),
("sd",&[946,],&[]),
("sdbbp",&[573,574,842,],&[]),
("sdbbp16",&[571,572,],&[]),
("sdc1",&[575,576,577,],&[]),
("sdc2",&[578,],&[]),
("sdl",&[947,],&[]),
("sdm",&[948,],&[]),
("sdp",&[949,],&[]),
("sdr",&[950,],&[]),
("seb",&[580,776,],&[]),
("seh",&[581,775,],&[]),
("sel.d",&[588,],&[]),
("sel.s",&[589,],&[]),
("seleqz",&[583,],&[]),
("seleqz.d",&[582,],&[]),
("seleqz.s",&[584,],&[]),
("selnez",&[586,],&[]),
("selnez.d",&[585,],&[]),
("selnez.s",&[587,],&[]),
("sgt",&[741,742,],&[]),
("sgtu",&[743,744,],&[]),
("sh",&[591,618,619,],&[]),
("sh16",&[590,592,],&[]),
("she",&[593,],&[]),
("shilo",&[595,],&[]),
("shilov",&[594,],&[]),
("shll.ph",&[600,],&[]),
("shll.qb",&[601,],&[]),
("shll_s.ph",&[602,],&[]),
("shll_s.w",&[603,],&[]),
("shllv.ph",&[596,],&[]),
("shllv.qb",&[597,],&[]),
("shllv_s.ph",&[598,],&[]),
("shllv_s.w",&[599,],&[]),
("shra.ph",&[609,],&[]),
("shra.qb",&[610,],&[]),
("shra_r.ph",&[611,],&[]),
("shra_r.qb",&[612,],&[]),
("shra_r.w",&[613,],&[]),
("shrav.ph",&[604,],&[]),
("shrav.qb",&[605,],&[]),
("shrav_r.ph",&[606,],&[]),
("shrav_r.qb",&[607,],&[]),
("shrav_r.w",&[608,],&[]),
("shrl.ph",&[616,],&[]),
("shrl.qb",&[617,],&[]),
("shrlv.ph",&[614,],&[]),
("shrlv.qb",&[615,],&[]),
("sigrie",&[620,843,],&[]),
("sll",&[624,625,745,748,751,],&[]),
("sll16",&[621,622,],&[]),
("sllv",&[623,],&[]),
("slt",&[626,767,768,],&[]),
("slti",&[627,],&[]),
("sltiu",&[628,],&[]),
("sltu",&[629,769,770,],&[]),
("sqrt.d",&[311,312,],&[]),
("sqrt.s",&[313,],&[]),
("sra",&[631,746,749,752,],&[]),
("srav",&[630,],&[]),
("srl",&[635,747,750,753,],&[]),
("srl16",&[632,633,],&[]),
("srlv",&[634,],&[]),
("ssnop",&[636,637,],&[]),
("sub",&[654,655,],&[]),
("sub.d",&[314,315,],&[]),
("sub.s",&[316,317,],&[]),
("subq.ph",&[642,],&[]),
("subq_s.ph",&[643,],&[]),
("subq_s.w",&[644,],&[]),
("subqh.ph",&[638,],&[]),
("subqh.w",&[641,],&[]),
("subqh_r.ph",&[639,],&[]),
("subqh_r.w",&[640,],&[]),
("subu",&[649,656,],&[]),
("subu.ph",&[650,],&[]),
("subu.qb",&[651,],&[]),
("subu16",&[645,646,],&[]),
("subu_s.ph",&[652,],&[]),
("subu_s.qb",&[653,],&[]),
("subuh.qb",&[647,],&[]),
("subuh_r.qb",&[648,],&[]),
("suxc1",&[657,],&[]),
("sw",&[659,663,674,676,677,787,],&[659,674,787,663,676,677,]),
("sw16",&[658,660,],&[]),
("swc1",&[661,],&[]),
("swc2",&[662,],&[]),
("swe",&[664,],&[]),
("swl",&[666,],&[]),
("swle",&[665,],&[]),
("swm16",&[667,668,],&[]),
("swm32",&[669,],&[]),
("swp",&[670,],&[]),
("swr",&[672,],&[]),
("swre",&[671,],&[]),
("swsp",&[673,],&[]),
("swxc1",&[675,],&[]),
("sync",&[680,681,756,841,],&[]),
("synci",&[678,679,],&[]),
("syscall",&[682,755,],&[]),
("teq",&[684,735,],&[]),
("teqi",&[683,],&[]),
("tge",&[688,736,],&[]),
("tgei",&[686,],&[]),
("tgeiu",&[685,],&[]),
("tgeu",&[687,737,],&[]),
("tlbginv",&[690,],&[]),
("tlbginvf",&[689,],&[]),
("tlbgp",&[691,],&[]),
("tlbgr",&[692,],&[]),
("tlbgwi",&[693,],&[]),
("tlbgwr",&[694,],&[]),
("tlbinv",&[696,],&[]),
("tlbinvf",&[695,],&[]),
("tlbp",&[697,],&[]),
("tlbr",&[698,],&[]),
("tlbwi",&[699,],&[]),
("tlbwr",&[700,],&[]),
("tlt",&[704,738,],&[]),
("tlti",&[702,],&[]),
("tltiu",&[701,],&[]),
("tltu",&[703,739,],&[]),
("tne",&[706,740,],&[]),
("tnei",&[705,],&[]),
("trunc.l.d",&[707,],&[]),
("trunc.l.s",&[708,],&[]),
("trunc.w.d",&[709,710,],&[]),
("trunc.w.s",&[711,712,],&[]),
("wait",&[714,715,726,],&[]),
("wrdsp",&[716,870,],&[]),
("wrpgpr",&[717,],&[]),
("wsbh",&[718,719,],&[]),
("xor",&[723,724,765,766,858,859,],&[]),
("xor16",&[720,721,],&[]),
("xori",&[722,725,],&[]),
];
static DYNAMIC_MNEMONICS:&[u32]=&[286,287,];
static DYNAMIC_MNEMONICS_SHORTEST:&[u32]=&[];
pub static FEATURE_SETS: &[(&str,&[&str])] = &[
];


#[derive(Clone, Debug)]
pub struct Decoded { pub encoding_index: usize, pub values: [i128;MAX_OPERANDS], pub length: usize }
impl Decoded {
    pub fn encoding(&self) -> &'static Encoding { &ENCODINGS[self.encoding_index] }
    pub fn operands(&self) -> impl Iterator<Item=(&'static Operand,i128)> + '_ {
        self.encoding().operands.iter().zip(self.values.iter().copied())
    }
    pub fn operand(&self,name:&str) -> Option<i128> { self.operands().find(|(o,_)|o.name==name).map(|(_,v)|v) }
    pub fn branch_target(&self,address:u64) -> Option<u64> {
        if !matches!(self.encoding().flow_control,"branch"|"call"|"conditional_call"|"conditional-call"|"conditional_branch"|"conditional-branch"|"unconditional_branch"|"unconditional-branch"|"loop"){return None;}
        let mask=if self.encoding().target_mask==0{u64::MAX}else{self.encoding().target_mask};
        self.encoding().fixed_target.or_else(||self.operands().find(|(o,_)|o.relative).map(|(o,v)|relative_target(o,v,address)))
            .or_else(||self.operands().find(|(o,_)|o.kind=="address").map(|(_,v)|v as u64)).map(|target|target&mask)
    }
    pub fn format(&self,address:u64) -> String {
        let mut out=String::with_capacity(self.encoding().syntax.len()+16);let _=self.write_to(address,&mut out);out
    }
}
fn width(o:&Operand)->u32{u32::from(o.encoded_width)}
fn mask(width:u32)->u64{if width==64{u64::MAX}else{(1u64<<width)-1}}
const SHARED_OPERAND_BITS: u8 = 16;
fn value_named(e:&Encoding,values:&[i128],name:&str)->i128{e.operands.iter().position(|o|o.name==name).map(|i|values[i]).unwrap_or(0)}
fn constraints(e:&Encoding,values:&[i128])->bool{
    e.constraints.iter().all(|c|{
        if !c.unless_zero.is_empty() && value_named(e,values,c.unless_zero)==0{return true;}
        let l=value_named(e,values,c.left);let r=value_named(e,values,c.right);
        match c.kind {"tuple_in"=>c.allowed.iter().any(|row|row.len()==c.operands.len()&&row.iter().zip(c.operands).all(|(&v,&name)|value_named(e,values,name)==v)),"encoded_targets_eq"=>true,"sum_le"=>l.checked_add(r).map_or(r<0,|v|v<=c.limit),"diff_ge"=>l.checked_sub(r).map_or(r<0,|v|v>=c.limit),"ge"=>l>=r,"ne"=>l!=r,"masked_ne"=>(c.left_when_mask!=0&&(l&c.left_when_mask)==0)||(c.right_when_mask!=0&&(r&c.right_when_mask)==0)||(c.equal_mask!=0&&(l&c.equal_mask)==(r&c.equal_mask))||(0..c.left_span.max(1)).all(|i|(0..c.right_span.max(1)).all(|j|((l.wrapping_add(i as i128))&c.limit)!=((r.wrapping_add(j as i128))&c.limit))),"eq"=>l==r,_=>false}
    })
}
fn features(e:&Encoding,active:Option<&[&str]>)->bool{active.is_none_or(|a|e.features.iter().all(|f|a.contains(f)))}
fn decode_values(e:&Encoding,src:&[u8])->Option<[i128;MAX_OPERANDS]>{
    let mut values=[0;MAX_OPERANDS];
    for (i,o) in e.operands.iter().enumerate(){
        let mut raw=0u64;let mut seen=0u64;
        // Generated slices are contiguous runs contained in one physical byte.
        for b in o.bits{
            let field=mask(b.width)<<b.value;let v=(((src[b.instruction/8]>>(b.instruction%8)) as u64)&mask(b.width))<<b.value;
            if (raw^v)&seen&field!=0{return None;}seen|=field;raw|=v;
        }raw^=o.xor;
        if !o.names.is_empty() && ((raw as usize)>=o.names.len()||o.names[raw as usize].is_empty()){return None;}
        let n=operand_number(o,raw)?;
        values[i]=n*o.scale+o.bias;
    }
    if e.value_flags&1!=0 {for(i,o)in e.operands.iter().enumerate(){if !o.bias_operand.is_empty(){let extra=value_named(e,&values,o.bias_operand).checked_mul(if o.bias_scale==0{1}else{o.bias_scale})?;values[i]=values[i].checked_add(extra)?;}}}
    if e.value_flags&2!=0 && e.operands.iter().enumerate().any(|(i,o)|o.implicit&&values[i]!=0){return None;}
    constraints(e,&values).then_some(values)
}
/// Decodes without allocating. With no feature filter the catalog is a union
/// of extensions; use decode_with_features for processors with conflicting ISAs.
pub fn decode(src:&[u8])->Result<Decoded,Error>{decode_with_features(src,None)}
fn decode_candidates(src:&[u8])->&'static[u32]{
    let mut node=0;loop{
        let (bit,zero,one)=DECODE_TREE[node];
        if bit==u32::MAX{break &DECODE_CANDIDATES[zero as usize..zero as usize+one as usize];}
        let Some(&byte)=src.get(bit as usize/8)else{break DECODE_ORDER;};
        node=if byte&(1<<(bit%8))==0{zero as usize}else{one as usize};
    }
}
pub fn decode_with_features(src:&[u8],active:Option<&[&str]>)->Result<Decoded,Error>{
    if src.len()<=DISPATCH_BYTE{
        return Err(if ENCODINGS.iter().any(|e|!e.assembly_only&&features(e,active)&&src.iter().zip(e.mask).zip(e.value).all(|((&s,&m),&v)|s&m==v)){Error::Truncated}else{Error::Unknown});
    }
    let candidates=decode_candidates(src);
    let mut short=false;
    for &index in candidates{let i=index as usize;let e=&ENCODINGS[i];if !features(e,active){continue;}
        if src.iter().zip(e.mask).zip(e.value).any(|((&s,&m),&v)|s&m!=v){continue;}
        if src.len()<e.mask.len(){short=true;continue;}
        if let Some(values)=decode_values(e,src){return Ok(Decoded{encoding_index:i,values,length:e.mask.len()});}
    }Err(if short{Error::Truncated}else{Error::Unknown})
}
pub fn catalog_entry(id:&str)->Option<(usize,&'static Encoding)>{let key=ENCODING_IDS.binary_search_by(|(name,_)|name.cmp(&id)).ok()?;let index=ENCODING_IDS[key].1;Some((index,&ENCODINGS[index]))}
pub fn encoding_count()->usize{ENCODINGS.len()}
pub fn profile(name:&str)->Option<&'static[&'static str]>{FEATURE_SETS.iter().find(|(n,_)|*n==name).map(|(_,f)|*f)}
fn shared_operand_bits_agree(e: &Encoding, raws: &[u64]) -> bool {
    let mut assigned = [0u8; 256];
    let mut values = [0u8; 256];
    for (operand, raw) in e.operands.iter().zip(raws) {
        for slice in operand.bits {
            let byte = slice.instruction / 8;
            let shift = slice.instruction % 8;
            let field = mask(slice.width);
            let physical = (field as u8) << shift;
            let value = ((raw >> slice.value & field) as u8) << shift;
            if (values[byte] ^ value) & assigned[byte] & physical != 0 {
                return false;
            }
            assigned[byte] |= physical;
            values[byte] |= value;
        }
    }
    true
}
/// Values follow Encoding.operands order. Exact encoding checks every field,
/// including split-bit alignment, register sets and cross-operand constraints.
pub fn encode_into(index:usize,values:&[i128],output:&mut[u8])->Result<usize,Error>{
    let e=ENCODINGS.get(index).ok_or(Error::Unknown)?;
    let mut expanded=[0;MAX_OPERANDS];let values=if values.len()==e.operands.len(){values}else{if values.len()!=e.operands.iter().filter(|o|!o.implicit&&!o.optional).count(){return Err(Error::Operand);}let mut input=values.iter();for(i,o)in e.operands.iter().enumerate(){if !o.implicit&&!o.optional{expanded[i]=*input.next().ok_or(Error::Operand)?;}}&expanded[..e.operands.len()]};
    if !constraints(e,values){return Err(Error::Operand);}
    if output.len()<e.value.len(){return Err(Error::BufferTooSmall);}
    // Validate before modifying the caller's buffer.
    let mut raws=[0u64;MAX_OPERANDS];
    for (i,o) in e.operands.iter().enumerate(){if o.implicit&&values[i]!=0{return Err(Error::Operand);}let extra=if o.bias_operand.is_empty(){0}else{value_named(e,values,o.bias_operand).checked_mul(if o.bias_scale==0{1}else{o.bias_scale}).ok_or(Error::Operand)?};let bias=o.bias.checked_add(extra).ok_or(Error::Operand)?;let v=values[i].checked_sub(bias).ok_or(Error::Operand)?;
        let scaled=if o.scale==1{v}else{if v%o.scale!=0{return Err(Error::Operand);}v/o.scale};let n=operand_index(o,scaled).ok_or(Error::Operand)?;let w=width(o);
        if o.signed && o.lookup.is_empty() {if n < -(1i128<<(w-1)) || n>((1i128<<(w-1))-1){return Err(Error::Operand);}}
        else if w<64 {if n<0||n>((1i128<<w)-1){return Err(Error::Operand);}}
        else if n<0 || n>u64::MAX as i128{return Err(Error::Operand);}
        if !o.names.is_empty()&&(n<0||n>=o.names.len() as i128||o.names[n as usize].is_empty()){return Err(Error::Operand);}
        let mut represented=0;for b in o.bits{represented|=mask(b.width)<<b.value;}
        raws[i]=(n as u64)^o.xor;if raws[i]&mask(w)&!represented!=0{return Err(Error::Operand);}
    }
    if e.value_flags & SHARED_OPERAND_BITS != 0 && !shared_operand_bits_agree(e, &raws) {
        return Err(Error::Operand);
    }
    output[..e.value.len()].copy_from_slice(e.value);
    for (i,o) in e.operands.iter().enumerate(){for b in o.bits{output[b.instruction/8]|=(((raws[i]>>b.value)&mask(b.width)) as u8)<<(b.instruction%8);}}
    Ok(e.value.len())
}
pub fn encode(id:&str,values:&[i128])->Result<Vec<u8>,Error>{let(i,e)=catalog_entry(id).ok_or(Error::Unknown)?;let mut out=vec![0;e.value.len()];encode_into(i,values,&mut out)?;Ok(out)}
fn norm(s:&str)->String{s.chars().filter(|c|!c.is_whitespace()).flat_map(char::to_lowercase).collect()}
#[cfg(test)]
fn normalized_eq(s:&str,text:&str)->bool{normalized_prefix(s,text)==Some(text.len())}
fn normalized_prefix(s:&str,text:&str)->Option<usize>{
 if s.is_ascii(){
  let mut input=text.bytes();let mut length=0;
  for &c in s.as_bytes(){if matches!(c,b' '|b'\t'..=b'\r'){continue;}if input.next()!=Some(c.to_ascii_lowercase()){return None;}length+=1;}return Some(length);
 }
 let mut input=text.chars();let mut length=0;
 for c in s.chars().filter(|c|!c.is_whitespace()).flat_map(char::to_lowercase){if input.next()!=Some(c){return None;}length+=c.len_utf8();}Some(length)
}

fn operand_number(o:&Operand,raw:u64)->Option<i128>{
 if !o.lookup.is_empty(){return o.lookup.get(raw as usize).copied();}
 if !o.signed{return Some(raw as i128);}let w=width(o);Some(if w==64{raw as i64 as i128}else if raw&(1<<(w-1))!=0{raw as i128-(1i128<<w)}else{raw as i128})
}
fn operand_index(o:&Operand,value:i128)->Option<i128>{if o.lookup.is_empty(){Some(value)}else{o.lookup.iter().position(|v|*v==value).map(|i|i as i128)}}

fn integer(s:&str)->Option<i128>{
 let (negative,s)=if let Some(s)=s.strip_prefix('-'){(true,s)}else{(false,s.strip_prefix('+').unwrap_or(s))};
 let (base,digits)=if let Some(s)=s.strip_prefix("0x"){(16,s)}else if let Some(s)=s.strip_prefix("0b"){(2,s)}else if let Some(s)=s.strip_prefix("0o"){(8,s)}else{(10,s)};
 let value=i128::from_str_radix(digits,base).ok()?;Some(if negative{-value}else{value})
}
// Literal braces outside an operand are doubled; the first '}' inside an operand closes it.
fn escaped_syntax(s:&str)->String{let mut out=String::with_capacity(s.len());let mut hole=false;let mut chars=s.chars().peekable();while let Some(c)=chars.next(){if hole{hole=c!='}';out.push(c);}else if c=='{'&&chars.peek()==Some(&'{'){chars.next();out.push('\x01');}else if c=='}'&&chars.peek()==Some(&'}'){chars.next();out.push('\x02');}else{hole=c=='{';out.push(c);}}out}
fn syntax_pattern(s:&str)->String{
 let protected=escaped_syntax(s);let mut rest=protected.as_str();let mut out=String::new();
 loop{let Some(i)=rest.find('{')else{out.push_str(&norm(rest));break;};out.push_str(&norm(&rest[..i]));rest=&rest[i..];let Some(j)=rest.find('}')else{out.push_str(rest);break;};out.push_str(&rest[..j+1]);rest=&rest[j+1..];}out
}
fn address_constraints(e:&Encoding,values:&[i128],address:u64)->bool{
 e.constraints.iter().filter(|c|c.kind=="encoded_targets_eq").all(|c|{
  let target=|name:&str|{let o=e.operands.iter().find(|o|o.name==name)?;let extra=if o.bias_operand.is_empty(){0}else{value_named(e,values,o.bias_operand).checked_mul(if o.bias_scale==0{1}else{o.bias_scale})?};Some(relative_target(o,value_named(e,values,name).checked_sub(o.bias)?.checked_sub(extra)?,address))};match(target(c.left),target(c.right)){(Some(l),Some(r))=>l==r,_=>false}
 })
}

fn relative_base(o:&Operand,address:u64)->u64{(address.wrapping_add(o.pc_pre_align_bias as u64)&!mask(o.pc_align_bits)).wrapping_add(o.pc_bias as u64)}
fn relative_wrap_bits(o:&Operand,address:u64)->u32{if o.pc_low_wrap_bits>0&&relative_base(o,address)<(1u64<<o.pc_low_wrap_bits){o.pc_low_wrap_bits}else{o.pc_wrap_bits}}
fn relative_target(o:&Operand,value:i128,address:u64)->u64{
 let base=relative_base(o,address);
 let mut target=if o.pc_region_bits>0{let m=mask(o.pc_region_bits);(base&!m)|(value as u64&m)}else{base.wrapping_add(value as u64)};
 if o.pc_bank_bits>0{let m=mask(o.pc_bank_bits);target=(address&!m)|(target&m);}
 let wrap=relative_wrap_bits(o,address);if wrap>0{target&mask(wrap)}else{target}
}
#[cfg(test)]
fn assembly_norm(s:&str)->String{
 let s=norm(s);let bytes=s.as_bytes();let mut out=String::new();
 for(i,c)in s.char_indices(){
  if c=='-'&&i>0&&i+1<bytes.len()&&bytes[i-1].is_ascii_digit()&&bytes[i+1].is_ascii_digit(){
   let mut start=i;while start>0&&bytes[start-1].is_ascii_digit(){start-=1;}
   if start>1&&matches!(bytes[start-1],b'r'|b'w')&&matches!(bytes[start-2],b'('|b'['){out.push('+');}
  }out.push(c);
 }out
}
fn parse_operand(o:&Operand,s:&str,address:u64)->Option<i128>{
    // __MKASM_PARSE_INDEX__
    let names=OPERAND_NAMES[o.name_index as usize];
    if let Ok(i)=names.binary_search_by(|(name,_)|name.cmp(&s)){return Some(operand_number(o,names[i].1)?*o.scale+o.bias);}
    let s=if o.kind=="register"{if !o.names.is_empty(){return None;}&s[normalized_prefix(o.prefix,s)?..]}else{s};let mut value=integer(s)?;
    if o.kind=="address"&&!o.relative&&(o.signed||width(o)==0)&&value>=(1i128<<63)&&value<=u64::MAX as i128{value=value as u64 as i64 as i128;}
    if !o.relative&&o.input_signed_bits>0{if o.signed&&value>=(1i128<<(o.input_signed_bits-1))&&value<(1i128<<o.input_signed_bits){value-=1i128<<o.input_signed_bits;}else if !o.signed&&value<0&&value>=-(1i128<<(o.input_signed_bits-1)){value+=1i128<<o.input_signed_bits;}}
    if o.relative{let wrap=relative_wrap_bits(o,address);if wrap>0&&wrap<64&&value<0&&value>=-(1i128<<(wrap-1)){value&=mask(wrap) as i128;}if value<i64::MIN as i128||value>u64::MAX as i128{return None;}value=o.position().value_for_target(address,value as u64)?;}Some(value)
}
// Patterns are prepared by the generator. Compare escaped literal braces
// directly, avoiding a temporary String for every recursive matching step.
fn literal_prefix(pattern:&[u8],text:&str)->bool{
 pattern.len()<=text.len()&&pattern.iter().zip(text.bytes()).all(|(&p,t)|match p{1=>b'{',2=>b'}',_=>p}==t)
}
#[inline]
fn match_operand(program:&[u8])->Option<(usize,&[u8])>{
 let(&index,rest)=program.split_first()?;
 if index<255{return Some((index as usize,rest));}
 let raw=rest.get(..4)?;Some((u32::from_le_bytes(raw.try_into().unwrap()) as usize,&rest[4..]))
}
// Names are sorted and unique. Narrow the matching prefix range one byte at a
// time instead of scanning every name for every adjacent-operand endpoint.
// A shorter name sorts before its extensions, including the empty name.
fn named_prefix_end(mut names:&[(&str,u64)],text:&str,lower:usize,upper:usize,ascending:bool)->Option<usize>{
 let mut found=None;let mut offset=0;
 loop{
  // A few direct prefix comparisons are faster than dependent binary probes
  // through the rest of a short name. The range already shares offset bytes.
  if names.len()<=16{
   for &(name,_) in names{let end=name.len();if end>=lower&&end<=upper&&text.as_bytes()[offset..].starts_with(&name.as_bytes()[offset..]){
    found=Some(match found{None=>end,Some(old)=>if ascending{end.min(old)}else{end.max(old)}});
   }}return found;
  }
  if names[0].0.len()==offset{
   if offset>=lower&&offset<=upper{found=Some(offset);if ascending{return found;}}
   names=&names[1..];
  }
  if offset>=upper||offset>=text.len()||names.is_empty(){return found;}
  let byte=text.as_bytes()[offset];
  // Sorted names share this byte throughout the range when its first and
  // last entries agree. Long modifier prefixes need no binary probes.
  let first=names[0].0.as_bytes()[offset];
  if first==names[names.len()-1].0.as_bytes()[offset]{if byte!=first{return found;}offset+=1;continue;}
  let start=names.partition_point(|(name,_)|name.as_bytes()[offset]<byte);names=&names[start..];
  let count=names.partition_point(|(name,_)|name.as_bytes()[offset]==byte);names=&names[..count];
  offset+=1;
 }
}
// Bound numeric parsing by its lexical prefix, rather than reparsing every
// suffix of the remaining instruction. integer remains the authority for signs,
// radix prefixes and overflow, including its shorter decimal "0" fallback.
fn integer_prefix_end(text:&str,upper:usize)->Option<usize>{
 let bytes=&text.as_bytes()[..upper.min(text.len())];let mut end=0;
 if bytes.first().is_some_and(|b|matches!(b,b'-'|b'+')){end+=1;}
 let base=if bytes.get(end)==Some(&b'0'){match bytes.get(end+1){Some(b'x')=>16,Some(b'b')=>2,Some(b'o')=>8,_=>10}}else{10};
 if base!=10{end+=2;}
 if bytes.get(end).is_some_and(|b|matches!(b,b'-'|b'+')){end+=1;}
 while let Some(&b)=bytes.get(end){let digit=match b{b'0'..=b'9'=>b-b'0',b'a'..=b'f'=>b-b'a'+10,b'A'..=b'F'=>b-b'A'+10,_=>break};if digit>=base{break;}end+=1;}
 while end>0{if integer(&text[..end]).is_some(){return Some(end);}end-=1;}None
}
fn syntax_candidate_ends(o:&Operand,text:&str,pattern:&[u8],mut attempt:impl FnMut(usize)->bool)->bool{
 if pattern.is_empty(){return attempt(text.len());}
 let next=&pattern[..pattern.iter().position(|&b|b==0xff).unwrap_or(pattern.len())];
 if !next.is_empty(){
  let first=match next[0]{1=>b'{',2=>b'}',b=>b};let mut depth=0;
  for(i,&c)in text.as_bytes().iter().enumerate(){
   // A literal's first byte is ASCII or a UTF-8 leading byte, so equality
   // also establishes that i is a character boundary before slicing text.
   if depth==0&&c==first&&literal_prefix(next,&text[i..])&&attempt(i){return true;}
   match c{b'{'|b'['|b'('=>depth+=1,b'}'|b']'|b')'=>{if depth>0{depth-=1;}},_=>{}}
  }return false;
 }
 let hole=text.strip_prefix("${").and_then(|tail|tail.find('}')).map(|end|end+3);
 let prefix=if o.kind=="register"{normalized_prefix(o.prefix,text)}else{Some(0)};
 // Keep the original longest-first order (shortest-first for an unprefixed
 // numeric register). Named, numeric and template endpoints may overlap.
 let ascending=o.kind=="register"&&o.names.is_empty()&&prefix.is_none();
 let(mut lower,mut upper)=(0,text.len());
 loop{
  let mut next=None;
  let mut add=|end:usize|{if end>=lower&&end<=upper{next=Some(match next{None=>end,Some(old)=>if ascending{end.min(old)}else{end.max(old)}});}};
  if let Some(end)=hole{add(end);}if text.starts_with('\x03'){add(1);}
  if let Some(end)=named_prefix_end(OPERAND_NAMES[o.name_index as usize],text,lower,upper,ascending){add(end);}
  if o.kind!="register"||o.names.is_empty(){if let Some(p)=prefix{if upper>p{if let Some(end)=integer_prefix_end(&text[p..],upper-p){add(p+end);}}}}
  let Some(end)=next else{return false;};if attempt(end){return true;}
  if ascending{if end==text.len(){return false;}lower=end+1;}else{if end==0{return false;}upper=end-1;}
 }
}
fn match_syntax<T:Clone+PartialEq>(index:usize,text:&str,values:&mut[Option<T>],parse:&impl Fn(&Operand,&str)->Option<T>,merge:&impl Fn(&T,T)->Option<T>)->bool{
 fn visit<T:Clone+PartialEq>(e:&Encoding,pattern:&[u8],text:&str,values:&mut[Option<T>],parse:&impl Fn(&Operand,&str)->Option<T>,merge:&impl Fn(&T,T)->Option<T>)->bool{
  let Some(i)=pattern.iter().position(|&b|b==0xff)else{return pattern.len()==text.len()&&literal_prefix(pattern,text);};
  if !literal_prefix(&pattern[..i],text){return false;}let text=&text[i..];let Some((index,pattern))=match_operand(&pattern[i+1..])else{return false;};
  if index>=e.operands.len(){return false;}
  syntax_candidate_ends(&e.operands[index],text,pattern,|end|{
   let Some(value)=parse(&e.operands[index],&text[..end])else{return false;};let previous=values[index].clone();let value=if let Some(old)=&previous{let Some(value)=merge(old,value)else{return false;};value}else{value};values[index]=Some(value);
   if visit(e,pattern,&text[end..],values,parse,merge){return true;}values[index]=previous;false
  })
 }
 visit(&ENCODINGS[index],SYNTAXES[SYNTAX_INDEX[index] as usize].pattern,text,values,parse,merge)
}
fn syntax_values(index:usize,text:&str,defaults:Vec<Option<Binding>>,parse:impl Fn(&Operand,&str)->Option<Binding>)->Option<Vec<Binding>>{
 let mut values=vec![None;ENCODINGS[index].operands.len()];
 if match_syntax(index,text,&mut values,&parse,&Binding::merge){values.into_iter().zip(defaults).map(|(value,default)|value.or(default)).collect()}else{None}
}
fn native_dollar_token(e:&Encoding,token:&str,address:u64)->bool{
 let token=norm(token);
 if e.operands.iter().any(|o|o.kind=="register"&&parse_operand(o,&token,address).is_some()){return true;}
 let syntax=syntax_pattern(e.syntax);syntax.match_indices(&token).any(|(i,_)|syntax.as_bytes().get(i+token.len()).is_none_or(|b|!b.is_ascii_alphanumeric()&&*b!=b'_'))
}
fn template_text(e:Option<&Encoding>,text:&str,address:u64)->String{
 let mut out=String::new();let bytes=text.as_bytes();let mut i=0;
 while i<bytes.len(){
  if bytes[i]==b'$'&&i+1<bytes.len()&&bytes[i+1]!=b'{'{let mut end=i+1;while end<bytes.len()&&(bytes[end].is_ascii_alphanumeric()||matches!(bytes[end],b'_'|b':')){end+=1;}if end>i+1{if e.is_some_and(|e|native_dollar_token(e,&text[i..end],address)){out.push_str(&text[i..end]);}else{out.push_str("${");out.push_str(&text[i+1..end]);out.push('}');}i=end;continue;}}
  if bytes[i]==b'_'&&(i==0||!bytes[i-1].is_ascii_alphanumeric()&&bytes[i-1]!=b'_')&&(i+1==bytes.len()||!bytes[i+1].is_ascii_alphanumeric()&&bytes[i+1]!=b'_'){out.push('\x03');i+=1;continue;}
  let c=text[i..].chars().next().unwrap();out.push(c);i+=c.len_utf8();
 }out
}

// Numeric assembly does not need Binding's generic merge/clone machinery.
// Keep its backtracking state in a bounded stack instead of recursive closures.
// Equal repeated operands never change an existing value, so a frame need only
// remember whether it introduced that value in order to undo a failed branch.
#[derive(Clone,Copy)]
struct AssemblyMatchFrame{pattern:usize,text:usize,end:usize,operand:usize,assigned:bool}
fn parse_prepared_iterative(index:usize,text:&str,address:u64)->Option<[i128;MAX_OPERANDS]>{
 let e=&ENCODINGS[index];let program=SYNTAXES[SYNTAX_INDEX[index] as usize].pattern;
 let mut parsed=[None;MAX_OPERANDS];let mut frames=[AssemblyMatchFrame{pattern:0,text:0,end:0,operand:0,assigned:false};MAX_SYNTAX_OPERANDS];
 let(mut pattern,mut rest,mut depth,mut retry)=(program,text,0,None);
 loop{
  if let Some(i)=pattern.iter().position(|&b|b==0xff){
   if literal_prefix(&pattern[..i],rest){
    if let Some((operand,next))=match_operand(&pattern[i+1..]){if let Some(o)=e.operands.get(operand){
     let input=&rest[i..];let mut ready=retry.is_none();let previous=parsed[operand];let mut found=None;
     // A final operand has exactly one endpoint and cannot require rollback
     // after it succeeds. Avoid constructing a frame or invoking a callback.
     if next.is_empty(){
      if let Some(value)=parse_operand(o,input,address){if previous.is_none_or(|old|old==value){parsed[operand]=Some(value);break;}}
     }else{
     syntax_candidate_ends(o,input,next,|end|{
      if !ready{if retry==Some(end){ready=true;}return false;}
      let Some(value)=parse_operand(o,&input[..end],address)else{return false;};
      if previous.is_some_and(|old|old!=value){return false;}found=Some((end,value));true
     });
     if let Some((end,value))=found{
      frames[depth]=AssemblyMatchFrame{pattern:program.len()-pattern.len(),text:text.len()-rest.len(),end,operand,assigned:previous.is_none()};
      parsed[operand]=Some(value);depth+=1;pattern=next;rest=&input[end..];retry=None;continue;
     }
     }
    }}
   }
  }else if pattern.len()==rest.len()&&literal_prefix(pattern,rest){break;}
  if depth==0{return None;}depth-=1;let frame=frames[depth];
  if frame.assigned{parsed[frame.operand]=None;}
  pattern=&program[frame.pattern..];rest=&text[frame.text..];retry=Some(frame.end);
 }
 let mut values=[0;MAX_OPERANDS];for(i,o)in e.operands.iter().enumerate(){values[i]=parsed[i].or_else(||(o.implicit||o.optional).then_some(0))?;}
 address_constraints(e,&values,address).then_some(values)
}
fn parse_prepared_syntax(index:usize,text:&str,address:u64)->Option<[i128;MAX_OPERANDS]>{
 let e=&ENCODINGS[index];
 // Short forms have too little recursion to amortize an explicit frame stack.
 // Keep their small matcher, and reserve iterative backtracking for long forms.
 if e.operands.len()>2||SYNTAXES[SYNTAX_INDEX[index] as usize].pattern.len()>32{return parse_prepared_iterative(index,text,address);}
 let mut parsed=[None;MAX_OPERANDS];
 if !match_syntax(index,text,&mut parsed,&|o,token|parse_operand(o,token,address),&|old,new|(*old==new).then_some(new)){return None;}
 let mut values=[0;MAX_OPERANDS];for(i,o)in e.operands.iter().enumerate(){values[i]=parsed[i].or_else(||(o.implicit||o.optional).then_some(0))?;}
 address_constraints(e,&values,address).then_some(values)
}
fn mnemonic_candidates(text:&str,shortest:bool)->&'static[u32]{
 let name=text.split_whitespace().next().unwrap_or("");
 MNEMONICS.binary_search_by(|(n,_,_)|n.bytes().cmp(name.bytes().map(|b|b.to_ascii_lowercase()))).ok().map(|i|{let(_,original,ordered)=MNEMONICS[i];if shortest&&!ordered.is_empty(){ordered}else{original}}).unwrap_or(&[])
}
// Only large candidate sets carry fingerprints; small catalogs compile these
// checks away. Every required trigram belongs to a literal, never an operand.
fn assembly_literal_mask(text:&str)->u64{
 if ASSEMBLY_LITERALS.is_empty(){return 0;}
 let mut mask=0;for b in text.as_bytes().windows(3){let word=u32::from(b[0])|u32::from(b[1])<<8|u32::from(b[2])<<16;mask|=1u64<<(word.wrapping_mul(0x9e3779b1)>>26);}mask
}
fn assembly_literal_matches(index:usize,mask:u64)->bool{
 ASSEMBLY_LITERALS.get(SYNTAX_INDEX[index] as usize).is_none_or(|&required|required&mask==required)
}
// Requirement lists are interned. Large scans repeatedly revisit the same
// lists, often alternating rather than repeating the preceding candidate.
// Entries live only for this call's immutable active set; collisions miss.
type AssemblyFeatureCache=Option<[Option<(&'static[&'static str],bool)>;32]>;
fn assembly_feature_cache(count:usize,active:Option<&[&str]>)->AssemblyFeatureCache{
 if count>64&&active.is_some(){Some([None;32])}else{None}
}
fn assembly_features(e:&Encoding,active:Option<&[&str]>,cache:&mut AssemblyFeatureCache)->bool{
 let Some(cache)=cache else{return features(e,active);};
 let key=e.features.as_ptr() as usize;let slot=((key>>4)^(key>>10))&31;
 if let Some((requirements,admitted))=cache[slot]{if std::ptr::eq(requirements,e.features){return admitted;}}
 let admitted=features(e,active);cache[slot]=Some((e.features,admitted));admitted
}
fn assembly_candidates(text:&str,prepared:&str,address:u64,active:Option<&[&str]>,mut found:impl FnMut(usize,&[i128],&[u8])){
 let mut bytes=[0;MAX_INSTRUCTION_BYTES];let literals=assembly_literal_mask(prepared);let named=mnemonic_candidates(text,false);let mut feature_cache=assembly_feature_cache(named.len()+DYNAMIC_MNEMONICS.len(),active);
 for &i in named.iter().chain(DYNAMIC_MNEMONICS){let i=i as usize;let e=&ENCODINGS[i];if !assembly_literal_matches(i,literals)||!assembly_features(e,active,&mut feature_cache){continue;}
  if let Some(values)=parse_prepared_syntax(i,prepared,address){if let Ok(n)=encode_into(i,&values[..e.operands.len()],&mut bytes){found(i,&values[..e.operands.len()],&bytes[..n]);}}
 }
}
pub fn assemble(text:&str)->Result<Vec<Vec<u8>>,Error>{assemble_at(text,0)}
pub fn assemble_at(text:&str,address:u64)->Result<Vec<Vec<u8>>,Error>{assemble_with_features(text,address,None)}
pub fn assemble_with_features(text:&str,address:u64,active:Option<&[&str]>)->Result<Vec<Vec<u8>>,Error>{
 let prepared=syntax_input(text);let mut out=Vec::new();
 assembly_candidates(text,&prepared,address,active,|_,_,bytes|{if !out.iter().any(|b:&Vec<u8>|b.as_slice()==bytes){out.push(bytes.to_vec());}});
 if out.is_empty(){return Err(Error::Syntax);}out.sort_by_key(Vec::len);Ok(out)
}
/// Reuses normalized input storage for allocation-free instruction assembly once
/// its input capacity is sufficient. The shortest encoding is selected, with
/// catalog order breaking ties, exactly as in assemble_at(text,address)[0].
#[derive(Default,Debug)]
pub struct Assembler {input:String}
impl Assembler {
 pub const fn new()->Self{Self{input:String::new()}}
 pub fn with_capacity(capacity:usize)->Self{Self{input:String::with_capacity(capacity)}}
 pub fn assemble_into(&mut self,text:&str,address:u64,output:&mut[u8])->Result<usize,Error>{self.assemble_with_features_into(text,address,None,output)}
 /// Leaves output unchanged if no form is legal or the buffer is too small.
 pub fn assemble_with_features_into(&mut self,text:&str,address:u64,active:Option<&[&str]>,output:&mut[u8])->Result<usize,Error>{
  syntax_input_into(text,&mut self.input);let mut best=[0;MAX_INSTRUCTION_BYTES];let mut length=None;let literals=assembly_literal_mask(&self.input);let named=mnemonic_candidates(text,true);let mut feature_cache=assembly_feature_cache(named.len()+DYNAMIC_MNEMONICS.len(),active);
  let dynamic=if DYNAMIC_MNEMONICS_SHORTEST.is_empty(){DYNAMIC_MNEMONICS}else{DYNAMIC_MNEMONICS_SHORTEST};
  // Each group is stable by length. The first legal form is its shortest;
  // dynamic mnemonics can replace a named form only with a shorter encoding.
  for candidates in [named,dynamic]{for &i in candidates{let i=i as usize;let e=&ENCODINGS[i];
   if length.is_some_and(|n|e.value.len()>=n){break;}
   if !assembly_literal_matches(i,literals)||!assembly_features(e,active,&mut feature_cache){continue;}
   if let Some(values)=parse_prepared_syntax(i,&self.input,address){
    // encode_into validates before writing, so rejected shorter forms retain best.
    if let Ok(n)=encode_into(i,&values[..e.operands.len()],&mut best){length=Some(n);break;}
   }
  }}
  let n=length.ok_or(Error::Syntax)?;if output.len()<n{return Err(Error::BufferTooSmall);}output[..n].copy_from_slice(&best[..n]);Ok(n)
 }
}

/// A compiled instruction template. $name binds an operand, _ is a wildcard.
#[derive(Clone,Debug)]
pub struct Template { patterns: Vec<(usize,Vec<Binding>)>, address:u64 }
#[derive(Clone,Debug,PartialEq,Eq)]
enum Binding { Fixed(i128), Hole(String), Any, All(Vec<Binding>) }
impl Binding {
 fn atoms(&self)->std::slice::Iter<'_,Self>{match self{Self::All(atoms)=>atoms.iter(),_=>std::slice::from_ref(self).iter()}}
 fn merge(&self,other:Self)->Option<Self>{
  if self==&other{return Some(other);}
  let atoms=self.atoms().chain(other.atoms()).filter(|b|!matches!(b,Self::Any)).cloned().collect::<Vec<_>>();
  let mut fixed=None;
  for atom in &atoms{if let Self::Fixed(value)=atom{if fixed.is_some_and(|old|old!=*value){return None;}fixed=Some(*value);}}
  let mut unique=Vec::with_capacity(atoms.len());for atom in atoms{if !unique.contains(&atom){unique.push(atom);}}Some(Self::All(unique))
 }
 fn encode_value(&self,holes:&[(&str,i128)])->Option<i128>{
  let mut result=None;
  for atom in self.atoms(){let value=match atom{Self::Fixed(value)=>*value,Self::Hole(name)=>holes.iter().find(|(key,_)|*key==name)?.1,Self::Any|Self::All(_)=>return None};
   if result.is_some_and(|old|old!=value){return None;}result=Some(value);
  }result
 }
}
impl Template {
    pub fn parse(text:&str)->Result<Self,Error>{Self::parse_at(text,0)}
    pub fn parse_at(text:&str,address:u64)->Result<Self,Error>{
        Self::parse_with_features(text,address,None)
    }
    pub fn parse_with_features(text:&str,address:u64,active:Option<&[&str]>)->Result<Self,Error>{
        let mut patterns=Vec::new();let native_dollars=text.as_bytes().windows(2).any(|w|w[0]==b'$'&&w[1]!=b'{');let prepared=if native_dollars{String::new()}else{syntax_input(&template_text(None,text,address))};
        let named=mnemonic_candidates(text,false);
        for &i in named.iter().chain(DYNAMIC_MNEMONICS){let i=i as usize;let e=&ENCODINGS[i];if !features(e,active){continue;}let adjusted=native_dollars.then(||syntax_input(&template_text(Some(e),text,address)));let text=adjusted.as_deref().unwrap_or(&prepared);
         let defaults=e.operands.iter().map(|o|(o.implicit||o.optional).then_some(Binding::Fixed(0))).collect();
         if let Some(values)=syntax_values(i,&text,defaults,|o,token|{
          if token=="\x03"{Some(Binding::Any)}else if let Some(hole)=token.strip_prefix("${").and_then(|s|s.strip_suffix('}')){capture_binding(o,hole)}else{parse_operand(o,token,address).map(Binding::Fixed)}
         }){patterns.push((i,values));}
        }if patterns.is_empty(){Err(Error::Syntax)}else{Ok(Self{patterns,address})}
    }
    fn matching_pattern(&self,src:&[u8])->Option<(usize,[i128;MAX_OPERANDS])>{
        for(pattern,(i,bindings))in self.patterns.iter().enumerate(){let e=&ENCODINGS[*i];if src.len()<e.mask.len()||src.iter().zip(e.mask).zip(e.value).any(|((&s,&m),&v)|s&m!=v){continue;}let Some(values)=decode_values(e,src)else{continue;};if !address_constraints(e,&values,self.address){continue;}
            let ok=bindings.iter().zip(&values).enumerate().all(|(index,(binding,&v))|binding.atoms().all(|atom|match atom{
                Binding::Fixed(x)=>*x==v,Binding::Any=>true,
                Binding::Hole(name)=>!bindings[..index].iter().enumerate().any(|(prior,b)|b.atoms().any(|atom|matches!(atom,Binding::Hole(old) if old==name&&values[prior]!=v))),
                Binding::All(_)=>unreachable!(),
            }));if ok{return Some((pattern,values));}
        }None
    }
    /// Tests an already compiled template without allocating captures.
    pub fn is_match(&self,src:&[u8])->bool{self.matching_pattern(src).is_some()}
    /// Captures borrow names from this template. Returns instruction length and
    /// capture count; a short capture buffer is left unchanged.
    pub fn matches_into<'a>(&'a self,src:&[u8],captures:&mut[(&'a str,i128)])->Result<Option<(usize,usize)>,Error>{
        let Some((pattern,values))=self.matching_pattern(src)else{return Ok(None);};let(i,bindings)=&self.patterns[pattern];
        let holes=bindings.iter().enumerate().flat_map(|(index,b)|b.atoms().filter_map(move |atom|if let Binding::Hole(name)=atom{Some((index,name))}else{None}));
        let unique=|index:usize,name:&str|!bindings[..index].iter().any(|b|b.atoms().any(|atom|matches!(atom,Binding::Hole(old) if old==name)));
        let count=holes.clone().filter(|(index,name)|unique(*index,name)).count();
        if captures.len()<count{return Err(Error::BufferTooSmall);}let mut next=0;
        for(index,name)in holes{if unique(index,name){captures[next]=(name.as_str(),values[index]);next+=1;}}
        Ok(Some((ENCODINGS[*i].mask.len(),count)))
    }
    // Fuse validation and owned capture collection; checking a borrowed match
    // first would add a second pass and copy the operand array.
    pub fn matches(&self,src:&[u8])->Option<(usize,Vec<(String,i128)>)>{
        for(i,bindings)in &self.patterns{let e=&ENCODINGS[*i];if src.len()<e.mask.len()||src.iter().zip(e.mask).zip(e.value).any(|((&s,&m),&v)|s&m!=v){continue;}let Some(values)=decode_values(e,src)else{continue;};if !address_constraints(e,&values,self.address){continue;}let mut holes=Vec::new();let mut ok=true;
            for(b,&v)in bindings.iter().zip(&values).flat_map(|(b,v)|b.atoms().map(move |atom|(atom,v))){match b{Binding::Fixed(x)=>{if *x!=v{ok=false;break;}},Binding::Any=>{},Binding::All(_)=>unreachable!(),Binding::Hole(n)=>{if let Some((_,old))=holes.iter().find(|(name,_)|name==n){if *old!=v{ok=false;break;}}else{holes.push((n.clone(),v));}}}}
            if ok{return Some((e.mask.len(),holes));}
        }None
    }
    pub fn encode(&self,holes:&[(&str,i128)])->Result<Vec<Vec<u8>>,Error>{
        let mut out=Vec::new();for(i,bindings)in &self.patterns{let values=bindings.iter().map(|b|b.encode_value(holes)).collect::<Option<Vec<_>>>();if let Some(values)=values{let e=&ENCODINGS[*i];let mut b=vec![0;e.value.len()];if address_constraints(e,&values,self.address)&&encode_into(*i,&values,&mut b).is_ok()&&!out.contains(&b){out.push(b);}}}if out.is_empty(){Err(Error::Operand)}else{Ok(out)}
    }
}

/// Finds legal operand values for a catalog entry, including nonzero, tied and
/// relational constraints. Used by corpus ledgers and generated tests.
pub fn representative(index:usize)->Result<Vec<i128>,Error>{
 representative_with_seed(index,0)
}

fn representative_shared_fields(e: &Encoding, seed: usize) -> Result<Vec<i128>, Error> {
    let mut state = (seed as u64).wrapping_add(0x9e3779b97f4a7c15) | 1;
    let mut displayed = [0u8; 256];
    for operand in e.operands.iter().filter(|o| !o.implicit && !o.optional) {
        for slice in operand.bits {
            displayed[slice.instruction / 8] |= (mask(slice.width) as u8) << (slice.instruction % 8);
        }
    }
    let mut code = [0u8; 256];
    let code = &mut code[..e.value.len()];
    for attempt in 0..256 {
        for ((byte, fixed), shown) in code.iter_mut().zip(e.value).zip(displayed) {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let bits = if attempt == 0 && seed == 0 { 0 } else { state as u8 };
            *byte = fixed | (bits & shown);
        }
        let Some(values) = decode_values(e, code) else { continue; };
        if e.operands.iter().zip(&values).all(|(o, value)| !(o.implicit || o.optional) || *value == 0) {
            return Ok(values[..e.operands.len()].to_vec());
        }
    }
    Err(Error::Operand)
}

/// Selects another legal sample without changing the encoding's operand model.
pub fn representative_with_seed(index:usize,seed:usize)->Result<Vec<i128>,Error>{
 let e=ENCODINGS.get(index).ok_or(Error::Unknown)?;
 if e.value_flags & SHARED_OPERAND_BITS != 0 { return representative_shared_fields(e, seed); }
 let tuple_trials=e.constraints.iter().filter(|c|c.kind=="tuple_in").fold(1usize,|n,c|n.saturating_mul(c.allowed.len()).min(65536));
 let trials=136usize.max(tuple_trials);for offset in 0..trials{let trial=(offset+seed%trials)%trials;
  let mut values=e.operands.iter().enumerate().map(|(i,o)|{
   let raw=if o.names.is_empty(){let seed=if trial==0{0}else{trial+i*(1+trial/16)};let bits=width(o);let mut n=0u64;let mut shift=0;for bit in 0..bits{if o.bits.iter().any(|b|bit>=b.value&&bit<b.value+b.width){if shift<7{n|=(((seed>>shift)&1) as u64)<<bit;}shift+=1;}}if trial>=128&&bits>0{let sign=1u64<<(bits-1);let max=if bits==64{u64::MAX}else{(1u64<<bits)-1};n=match trial-128{0=>max,1=>sign,2=>sign-1,3=>sign.saturating_add(1)&max,4=>max.saturating_sub(1),5=>1,6=>max/2,_=>0};}n}
   else{let names=o.names.iter().enumerate().filter(|(_,n)|!n.is_empty()).map(|(i,_)|i).collect::<Vec<_>>();if names.is_empty(){0}else{names[if trial==0{0}else{(trial+i*(1+trial/16))%names.len()}] as u64}};
   let raw=if o.names.is_empty(){raw^o.xor}else{raw};let n=operand_number(o,raw).unwrap_or_else(||o.lookup.first().copied().unwrap_or(0));n*o.scale+o.bias
  }).collect::<Vec<_>>();
  for(i,o)in e.operands.iter().enumerate(){if !o.bias_operand.is_empty(){values[i]+=value_named(e,&values,o.bias_operand)*if o.bias_scale==0{1}else{o.bias_scale};}}
  let mut tuple_trial=trial;for c in e.constraints.iter().filter(|c|c.kind=="tuple_in"){let row=c.allowed.get(tuple_trial%c.allowed.len()).ok_or(Error::Operand)?;tuple_trial/=c.allowed.len();for(&name,&value)in c.operands.iter().zip(*row){let i=e.operands.iter().position(|o|o.name==name).ok_or(Error::Operand)?;values[i]=value;}}
  for(i,o)in e.operands.iter().enumerate(){if o.implicit||o.optional{values[i]=0;}}
  if encode_into(index,&values,&mut vec![0;e.value.len()]).is_ok(){return Ok(values);}
 }Err(Error::Operand)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shortest_candidate_order_preserves_catalog_ties(){
        for (original,ordered) in MNEMONICS.iter().map(|(_,a,b)|(*a,*b)).chain(std::iter::once((DYNAMIC_MNEMONICS,DYNAMIC_MNEMONICS_SHORTEST))){
            let mut expected=original.to_vec();expected.sort_by_key(|&i|ENCODINGS[i as usize].value.len());
            assert_eq!(if ordered.is_empty(){original}else{ordered},expected);
        }
    }
    #[test]
    fn iterative_assembly_matches_recursive_reference(){
        fn reference(index:usize,text:&str,address:u64)->Option<[i128;MAX_OPERANDS]>{
            let e=&ENCODINGS[index];let mut parsed=[None;MAX_OPERANDS];
            if !match_syntax(index,text,&mut parsed,&|o,t|parse_operand(o,t,address),&|old,new|(*old==new).then_some(new)){return None;}
            let mut values=[0;MAX_OPERANDS];for(i,o)in e.operands.iter().enumerate(){values[i]=parsed[i].or_else(||(o.implicit||o.optional).then_some(0))?;}
            address_constraints(e,&values,address).then_some(values)
        }
        for index in (0..ENCODINGS.len()).step_by((ENCODINGS.len()/257).max(1)){for seed in [0,17,129]{
            let values=representative_with_seed(index,seed).unwrap();let mut all=[0;MAX_OPERANDS];all[..values.len()].copy_from_slice(&values);
            let d=Decoded{encoding_index:index,values:all,length:ENCODINGS[index].value.len()};
            let text=d.format(0x1234);
            for input in [text.clone(),format!("{text}invalidsuffix"),format!("{text}π"),text[..text.char_indices().last().map_or(0,|(i,_)|i)].to_owned()]{
                let prepared=syntax_input(&input);
                let expected=reference(index,&prepared,0x1234);
                assert_eq!(parse_prepared_syntax(index,&prepared,0x1234),expected,"{} {seed} {input:?}",d.encoding().id);
                assert_eq!(parse_prepared_iterative(index,&prepared,0x1234),expected,"iterative {} {seed} {input:?}",d.encoding().id);
            }
        }}
    }
    #[test]
    fn match_program_indices_and_truncation(){
        assert_eq!(match_operand(&[254,b',']),Some((254,&b","[..])));
        assert_eq!(match_operand(&[255,255,0,0,0,b',']),Some((255,&b","[..])));
        assert_eq!(match_operand(&[255,0,1,0,0]),Some((256,&b""[..])));
        assert_eq!(match_operand(&[255,255,255,255,255]),Some((u32::MAX as usize,&b""[..])));
        for n in 0..5{assert_eq!(match_operand(&[255,0,1,0,0][..n]),None);}
    }
    #[test]
    fn named_lookup_matches_original_precedence(){
        let mut seen=vec![false;OPERAND_NAMES.len()];
        for e in ENCODINGS{for o in e.operands{
            if seen[o.name_index as usize]{continue;}seen[o.name_index as usize]=true;
            let names=OPERAND_NAMES[o.name_index as usize];
            // Raw names take precedence over aliases. Within either list
            // the first occurrence of a normalized spelling wins.
            let mut expected=std::collections::BTreeMap::new();
            for (index,name) in o.names.iter().enumerate().filter(|(_,name)|!name.is_empty()){
                expected.entry(norm(name)).or_insert(index as u64);
            }
            for (name,value) in o.aliases{
                expected.entry(norm(name)).or_insert(*value as u64);
            }
            assert_eq!(names.len(),expected.len(),"{}",e.id);
            for (text,value) in expected{
                let found=names.binary_search_by(|(n,_)|n.cmp(&text.as_str())).ok().map(|i|names[i].1);
                assert_eq!(found,Some(value),"{} {text:?}",e.id);
            }
        }}
    }
    #[test]
    fn assembly_feature_cache_matches_direct_admission(){
        for active in std::iter::once(None).chain(FEATURE_SETS.iter().map(|(_,set)|Some(*set))){
            assert!(assembly_feature_cache(64,active).is_none());
            let mut cache=assembly_feature_cache(65,active);
            for _ in 0..2{for e in ENCODINGS.iter().step_by((ENCODINGS.len()/257).max(1)){
                assert_eq!(assembly_features(e,active,&mut cache),features(e,active),"{} {active:?}",e.id);
            }}
        }
    }
    #[test]
    fn literal_delimiter_search_matches_character_reference(){
        let Some(o)=ENCODINGS.iter().flat_map(|e|e.operands).next()else{return;};
        for text in ["", "éπ,v0", "[v0,v1],s0", "(a,{b,c}),d", "{π},ä", "a}b{c,d},é", "πäπtail", "a,b,c"]{
            for next in [&b","[..],&b"\x01"[..],&b"\x02"[..],"π".as_bytes(),"é".as_bytes(),&b"tail"[..]]{
                let mut expected=Vec::new();let mut depth=0;
                for(i,c)in text.char_indices(){if depth==0&&literal_prefix(next,&text[i..]){expected.push(i);}match c{'{'|'['|'('=>depth+=1,'}'|']'|')'=>{if depth>0{depth-=1;}},_=>{}}}
                let mut actual=Vec::new();assert!(!syntax_candidate_ends(o,text,next,|end|{actual.push(end);false}));assert_eq!(actual,expected,"{text:?} {next:?}");
            }
        }
    }
    #[test]
    fn named_prefix_ranges_match_linear_endpoint_search(){
        let mut tables=vec![vec![("",0),("a",1),("ab",2),("abc",3),("abcd",4),("abce",5),("b",6),("ä",7),("ä0",8),("π",9),("π1",10)]];
        tables.extend(OPERAND_NAMES.iter().map(|names|names.to_vec()));
        let mut random=17u32;
        for names in tables{
            let step=(names.len()/17).max(1);
            for name in names.iter().step_by(step).map(|(name,_)|*name).chain(["", "unknown", "π4"]){
                let text=format!("{name}suffix");
                for _ in 0..4{
                    random=random.wrapping_mul(1664525).wrapping_add(1013904223);
                    let lower=if random&1==0{0}else{random as usize%(text.len()+1)};
                    let upper=if random&2==0{text.len()}else{(random>>8)as usize%(text.len()+1)};
                    for ascending in [false,true]{
                        let ends=names.iter().filter_map(|(n,_)|(text.starts_with(n)&&n.len()>=lower&&n.len()<=upper).then_some(n.len()));
                        let expected=if ascending{ends.min()}else{ends.max()};
                        assert_eq!(named_prefix_end(&names,&text,lower,upper,ascending),expected,"{text:?} {lower} {upper} {ascending}");
                    }
                }
            }
        }
    }
    #[test]
    fn numeric_prefix_matches_exhaustive_integer_endpoints(){
        let mut texts=vec!["".to_owned(),"π123".to_owned(),format!("{}1suffix","0".repeat(2048))];
        for sign in ["","+","-","++","--","+-","-+"]{for base in ["","0x","0o","0b"]{for digits in ["","0","1","19","abc","-1","+1","170141183460469231731687303715884105727","170141183460469231731687303715884105728"]{
            texts.push(format!("{sign}{base}{digits}clampπ"));
        }}}
        for text in texts{for upper in (0..=text.len()).step_by((text.len()/100).max(1)){
            // The original integer function may overflow when negating MIN;
            // retain that behavior but do not exercise that panic in this oracle.
            if text.starts_with("--170141183460469231731687303715884105728"){continue;}
            let expected=(1..=upper).rev().find(|&end|text.is_char_boundary(end)&&integer(&text[..end]).is_some());
            assert_eq!(integer_prefix_end(&text,upper),expected,"{text:?} {upper}");
        }}
    }
    #[test]
    fn normalized_names_preserve_whitespace_and_unicode(){
        for name in [" X1\t","R\u{b}2","Ä0","İ3","π4"," A\u{85}B ",""," \t\r\n\u{b}\u{c}"]{
            let expected=norm(name);assert!(normalized_eq(name,&expected));assert_eq!(normalized_prefix(name,&format!("{expected},next")),Some(expected.len()));assert!(!normalized_eq(name,&format!("{expected}x")));
        }
        assert_eq!(normalized_prefix("X1","y1"),None);assert_eq!(normalized_prefix("Ä0","ä1"),None);
    }
    #[test]
    fn generated_patterns_and_normalized_input_match_reference(){
        for (i,e) in ENCODINGS.iter().enumerate(){
            let mut program=SYNTAXES[SYNTAX_INDEX[i] as usize].pattern;let mut readable=Vec::new();
            while let Some(at)=program.iter().position(|&b|b==0xff){
                readable.extend_from_slice(&program[..at]);let(index,rest)=match_operand(&program[at+1..]).unwrap();
                readable.push(b'{');readable.extend_from_slice(e.operands[index].name.as_bytes());readable.push(b'}');program=rest;
            }
            readable.extend_from_slice(program);assert_eq!(readable,syntax_pattern(e.syntax).as_bytes(),"{} match program",e.id);
        }
        for input in ["MOV r1, -8","mem (r2-3)","MEM [W2-1]","r1-3","İ Ä\u{85}π", "x ${MyName} (r2-3)","x ${Unclosed", "x ${A}(r1-2) ${B} [w2-3]"]{
            let mut reference=String::new();let mut rest=input;
            while let Some(i)=rest.find("${"){reference.push_str(&assembly_norm(&rest[..i]));rest=&rest[i..];if let Some(end)=rest.find('}'){reference.push_str(&rest[..end+1]);rest=&rest[end+1..];}else{break;}}
            reference.push_str(&assembly_norm(rest));assert_eq!(syntax_input(input),reference);
        }
    }
    #[test]
    fn every_encoding_round_trips_through_bytes_and_text(){
        let mut assembler=Assembler::with_capacity(1024);let mut assembled_into=[0;MAX_INSTRUCTION_BYTES];
        for(i,e)in ENCODINGS.iter().enumerate(){
            // Different processor generations can assign different framing to
            // the same prefix. Exercise each form in a declared CPU context.
            let active=FEATURE_SETS.iter().find(|(_,features)|e.features.iter().all(|f|features.contains(f))).map(|(_,features)|*features);
            let values=representative(i).unwrap_or_else(|err|panic!("{} representative: {:?}",e.id,err));
            let mut bytes=vec![0;e.value.len()];encode_into(i,&values,&mut bytes).unwrap_or_else(|err|panic!("{}: {:?}",e.id,err));
            if !e.assembly_only {
                let decoded=decode_with_features(&bytes,active).unwrap_or_else(|err|panic!("{}: {:?}",e.id,err));assert_eq!(decoded.length,bytes.len(),"{} decoded as {}",e.id,decoded.encoding().id);
                assert_eq!(encode(decoded.encoding().id,&decoded.values[..decoded.encoding().operands.len()]).unwrap(),bytes,"decoded {}",e.id);
                let preferred=decoded.format(0x1000);let assembled=assemble_with_features(&preferred,0x1000,active).unwrap_or_else(|err|panic!("{} decoded as {}: {} {:?}",e.id,decoded.encoding().id,preferred,err));assert!(assembled.contains(&bytes),"preferred {}: {}",e.id,preferred);
            }
            let text=Decoded{encoding_index:i,values:{let mut v=[0;MAX_OPERANDS];v[..values.len()].copy_from_slice(&values);v},length:bytes.len()}.format(0x1000);
            let assembled=assemble_with_features(&text,0x1000,active).unwrap_or_else(|err|panic!("{}: {} {:?}",e.id,text,err));assert!(assembled.contains(&bytes),"{}: {}",e.id,text);
            let n=assembler.assemble_with_features_into(&text,0x1000,active,&mut assembled_into).unwrap();assert_eq!(&assembled_into[..n],assembled[0],"{} shortest form",e.id);
            assert_eq!(encode(e.id,&values).unwrap(),bytes);
        }
    }
    #[test]
    fn empty_input_is_truncated(){assert_eq!(decode(&[]).unwrap_err(),Error::Truncated);}
}

#[cfg(test)]
mod decode_metadata_tests {
    use super::*;
    #[test]
    fn static_decode_metadata_matches_operand_definitions(){
        for e in ENCODINGS {
            let mut flags=u8::from(e.operands.iter().any(|o|!o.bias_operand.is_empty()))|u8::from(e.operands.iter().any(|o|o.implicit))<<1;
            let mut used = [0u8; 256];
            for slice in e.operands.iter().flat_map(|operand| operand.bits) {
                let byte = slice.instruction / 8;
                let physical = (mask(slice.width) as u8) << (slice.instruction % 8);
                if used[byte] & physical != 0 {
                    flags |= SHARED_OPERAND_BITS;
                }
                used[byte] |= physical;
            }
            assert_eq!(e.value_flags,flags,"{}",e.id);
            for o in e.operands {assert_eq!(width(o),o.bits.iter().map(|b|b.value+b.width).max().unwrap_or(0),"{} {}",e.id,o.name);}
        }
    }
}

/// The complete address calculation for an operand. Values retain the exact
/// semantic units accepted by encode_into, including scaled displacements.
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
pub enum Position {
    Fixed,
    Relative { bias:i128, pre_align_bias:i128, align_bits:u32, region_bits:u32, wrap_bits:u32, low_wrap_bits:u32, bank_bits:u32 },
}
impl Position {
    pub fn is_position_dependent(self)->bool { self!=Self::Fixed }
    fn base(self,address:u64)->Option<(u64,u32,u32)> {
        let Self::Relative{bias,pre_align_bias,align_bits,region_bits,wrap_bits,low_wrap_bits,bank_bits}=self else{return None;};
        if align_bits>63||region_bits>63||wrap_bits>64||low_wrap_bits>63||low_wrap_bits>wrap_bits||bank_bits>63||(bank_bits>0&&(region_bits>0||bank_bits>wrap_bits)){return None;}
        let base=(address.wrapping_add(pre_align_bias as u64)&!mask(align_bits)).wrapping_add(bias as u64);
        let wrap=if low_wrap_bits>0&&base<(1u64<<low_wrap_bits){low_wrap_bits}else{wrap_bits};
        Some((base,region_bits,wrap))
    }
    pub fn target(self,address:u64,value:i128)->Option<u64> {
        let (base,region,wrap)=self.base(address)?;
        let mut target=if region>0{(base&!mask(region))|(value as u64&mask(region))}else{base.wrapping_add(value as u64)};
        if let Self::Relative{bank_bits,..}=self{if bank_bits>0{let m=mask(bank_bits);target=(address&!m)|(target&m);}}
        Some(if wrap>0{target&mask(wrap)}else{target})
    }
    pub fn value_for_target(self,address:u64,target:u64)->Option<i128> {
        let (mut base,region,wrap)=self.base(address)?;
        if wrap>0{if target&!mask(wrap)!=0{return None;}base&=mask(wrap);}
        if region>0{return (target&!mask(region)==base&!mask(region)).then_some((target&mask(region)) as i128);}
        if let Self::Relative{bank_bits,..}=self{if bank_bits>0{let m=mask(bank_bits);let bank=(address&!m)&if wrap>0{mask(wrap)}else{u64::MAX};if target&!m!=bank{return None;}let shift=64-bank_bits;return Some(((target.wrapping_sub(base)<<shift)as i64>>shift)as i128);}}
        let delta=target.wrapping_sub(base);
        Some(if wrap>0&&wrap<64{let shift=64-wrap;((delta<<shift) as i64>>shift) as i128}else{delta as i64 as i128})
    }
}

/// Necessary bounds for an operand, min + k*step through max. exact means the
/// whole progression is admitted by the field itself; relational constraints
/// and dependent biases are reported conservatively by template hole domains.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Domain { pub min:i128, pub max:i128, pub step:i128, pub exact:bool }
impl Domain {
    pub fn new(min:i128,max:i128,step:i128,exact:bool)->Self {
        let step=step.max(1);let max=if max<=min{min}else{max-(max.rem_euclid(step)-min.rem_euclid(step)).rem_euclid(step)};Self{min,max,step:if min==max{1}else{step},exact}
    }
    pub fn contains(&self,value:i128)->bool {
        self.step>0&&(self.min..=self.max).contains(&value)&&(self.step==1||value.rem_euclid(self.step)==self.min.rem_euclid(self.step))
    }
    pub fn covers(&self,other:&Self)->bool {
        self.step>0&&other.step>0&&self.min<=other.min&&other.max<=self.max&&self.contains(other.min)&&(other.min==other.max||other.step%self.step==0)
    }
}
#[cfg(test)]
fn domain_gcd(mut a:i128,mut b:i128)->i128 {while b!=0{let r=a%b;a=b;b=r;}a.abs()}
impl Operand {
    pub fn is_register(&self)->bool {self.kind=="register"}
    pub fn is_integer(&self)->bool {!self.is_register()}
    pub fn position(&self)->Position {
        if !self.relative{Position::Fixed}else{Position::Relative{bias:self.pc_bias,pre_align_bias:self.pc_pre_align_bias,align_bits:self.pc_align_bits,region_bits:self.pc_region_bits,wrap_bits:self.pc_wrap_bits,low_wrap_bits:self.pc_low_wrap_bits,bank_bits:self.pc_bank_bits}}
    }
    pub fn domain(&self)->Domain { OPERAND_DOMAINS[self.domain_index as usize] }
    #[cfg(test)]
    fn reference_domain(&self)->Domain {
        if self.implicit{return Domain{min:0,max:0,step:1,exact:true};}
        if !self.bias_operand.is_empty(){return Domain{min:i128::MIN,max:i128::MAX,step:1,exact:false};}
        let mut represented=0u64;for b in self.bits{represented|=mask(b.width)<<b.value;}
        if !self.names.is_empty()||!self.lookup.is_empty(){
            let count=if !self.names.is_empty(){self.names.len()}else{self.lookup.len()};
            let mut min=i128::MAX;let mut max=i128::MIN;let mut step=0;let mut first=None;let mut admitted=0i128;
            for raw in 0..count{
                if (raw as u64^self.xor)&!represented!=0||(!self.names.is_empty()&&self.names[raw].is_empty()){continue;}
                let Some(value)=operand_number(self,raw as u64).and_then(|v|v.checked_mul(self.scale)).and_then(|v|v.checked_add(self.bias))else{continue;};
                if let Some(base)=first{step=domain_gcd(step,value-base);}else{first=Some(value);}
                min=min.min(value);max=max.max(value);admitted+=1;
            }
            if admitted==0{return Domain{min:1,max:0,step:1,exact:true};}
            let step=step.max(1);return Domain{min,max,step,exact:(max-min)/step+1==admitted};
        }
        let w=width(self);
        if w==0{return Domain::new(self.bias,self.bias,1,true);}
        let sign=1u64<<(w-1);
        let fixed=self.xor&!represented;
        let (min,max)=if self.signed&&represented&sign!=0{(fixed as i128-sign as i128,(fixed|(represented&(sign-1))) as i128)}else{(fixed as i128,(fixed|represented) as i128)};
        let step=(1i128<<represented.trailing_zeros().min(63))*self.scale;
        let normalized=represented>>represented.trailing_zeros().min(63);
        Domain{min:min*self.scale+self.bias,max:max*self.scale+self.bias,step:if min==max{1}else{step},exact:normalized==u64::MAX||normalized&(normalized+1)==0}
    }
}

#[derive(Clone,Debug,PartialEq,Eq)]
pub struct OperandSpan {pub start:usize,pub end:usize,pub encoding:&'static str,pub instruction_index:usize,pub operand_index:usize,pub name:&'static str,pub class:&'static str,pub kind:&'static str,pub value:i128,pub position:Position,pub domain:Domain}
impl OperandSpan {pub fn position_dependent(&self)->bool{self.position.is_position_dependent()}}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Described {pub text:String,pub operands:Vec<OperandSpan>}

fn write_operand(out:&mut impl fmt::Write,d:&Decoded,o:&Operand,value:i128,address:u64)->fmt::Result {
    if o.identity_names {
        if value>=0&&(value as usize)<o.names.len()&&!o.names[value as usize].is_empty(){return out.write_str(o.names[value as usize]);}
    } else if !o.names.is_empty(){
        let extra=if o.bias_operand.is_empty(){0}else{value_named(d.encoding(),&d.values,o.bias_operand)*if o.bias_scale==0{1}else{o.bias_scale}};
        let raw=operand_index(o,(value-o.bias-extra)/o.scale).unwrap_or(-1);
        if raw>=0&&(raw as usize)<o.names.len()&&!o.names[raw as usize].is_empty(){return out.write_str(o.names[raw as usize]);}
    }
    // __MKASM_WRITE_INDEX__
    if o.kind=="register"{out.write_str(o.prefix)?;number_text::integer(out,value)}
    else if o.kind=="address"&&!o.relative{let mask=if d.encoding().target_mask==0{u64::MAX}else{u64::MAX>>d.encoding().target_mask.leading_zeros()};number_text::hex(out,value as u64&mask)}
    else if o.relative{number_text::hex(out,relative_target(o,value,address))}
    else{number_text::integer(out,value)}
}
// Literal escapes are already resolved in the generated display table.
fn write_literal(out:&mut impl fmt::Write,text:&str)->fmt::Result{out.write_str(text)}

impl Decoded {
    /// Appends formatted assembly to a caller-owned writer without allocating
    /// in the codec. A reusable String or fixed buffer avoids per-call storage.
    pub fn write_to(&self,address:u64,out:&mut impl fmt::Write)->fmt::Result{
        let syntax=&SYNTAXES[SYNTAX_INDEX[self.encoding_index] as usize];
        for &(index,end) in syntax.parts{if end>=u32::MAX-1 {
            let i=index as usize;let operand=&self.encoding().operands[i];let value=self.values[i];
            if end==u32::MAX-1 {
                let names=COMMA_NAMES[operand.comma_names as usize];
                if value>=0&&(value as usize)<names.len()&&!names[value as usize].is_empty(){out.write_str(names[value as usize])?;continue;}
            }
            write_operand(out,self,operand,value,address)?;
            if end==u32::MAX-1{out.write_str(", ")?;}
        } else{write_literal(out,&syntax.display[index as usize..end as usize])?;}}Ok(())
    }
}
fn render_decoded(d:&Decoded,address:u64,capture:bool)->Described {
    let syntax=&SYNTAXES[SYNTAX_INDEX[d.encoding_index] as usize];
    let mut out=Described{text:String::with_capacity(d.encoding().syntax.len()+16),operands:if capture{Vec::with_capacity(d.encoding().operands.len())}else{Vec::new()}};
    for &(index,end) in syntax.parts{if end>=u32::MAX-1{
        let i=index as usize;let o=&d.encoding().operands[i];let value=d.values[i];let start=out.text.len();let _=write_operand(&mut out.text,d,o,value,address);
        if capture{let mut domain=o.domain();domain.exact&=d.encoding().constraints.is_empty();out.operands.push(OperandSpan{start,end:out.text.len(),encoding:d.encoding().id,instruction_index:0,operand_index:i,name:o.name,class:o.class,kind:o.kind,value,position:o.position(),domain});}
        if end==u32::MAX-1 {out.text.push_str(", ");}
    }else{let _=write_literal(&mut out.text,&syntax.display[index as usize..end as usize]);}}out
}
pub fn describe(src:&[u8],address:u64)->Result<Described,Error>{describe_with_features(src,address,None)}
pub fn describe_with_features(src:&[u8],address:u64,active:Option<&[&str]>)->Result<Described,Error>{Ok(decode_with_features(src,active)?.describe(address))}
impl Decoded {
    pub fn describe(&self,address:u64)->Described{render_decoded(self,address,true)}
    pub fn encode_into(&self,output:&mut[u8])->Result<usize,Error>{encode_into(self.encoding_index,&self.values[..self.encoding().operands.len()],output)}
    /// Validates the complete form before committing an operand edit.
    pub fn set_operand(&mut self,name:&str,value:i128)->Result<(),Error>{
        let index=self.encoding().operands.iter().position(|o|o.name==name).ok_or(Error::Operand)?;
        let mut next=self.clone();next.values[index]=value;let mut bytes=[0u8;256];next.encode_into(&mut bytes)?;*self=next;Ok(())
    }
    /// Preserves statically encoded PC-relative targets and every other field.
    /// An exact form that cannot reach its old target returns Operand.
    pub fn relocated(&self,from:u64,to:u64)->Result<Self,Error>{
        let mut next=self.clone();
        if from!=to{for(i,o)in self.encoding().operands.iter().enumerate(){if o.relative{let target=relative_target(o,self.values[i],from);next.values[i]=o.position().value_for_target(to,target).ok_or(Error::Operand)?;}}}
        let mut bytes=[0u8;256];next.encode_into(&mut bytes)?;
        if !address_constraints(next.encoding(),&next.values,to){return Err(Error::Operand);}
        Ok(next)
    }
    pub fn relocate_into(&self,from:u64,to:u64,output:&mut[u8])->Result<usize,Error>{self.relocated(from,to)?.encode_into(output)}
}

#[derive(Clone,Debug,PartialEq,Eq)]
pub struct HoleDomain {pub encoding:&'static str,pub operand:&'static str,pub class:&'static str,pub kind:&'static str,pub domain:Domain,pub position:Position}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Hole {pub name:String,pub domains:Vec<HoleDomain>}
impl Hole {
    pub fn position(&self)->Option<Position>{let first=self.domains.first()?.position;self.domains.iter().all(|d|d.position==first).then_some(first)}
}
#[derive(Clone,Copy,Debug)]
pub struct ByteFilter {pub encoding:&'static str,pub mask:&'static[u8],pub value:&'static[u8]}
impl ByteFilter {pub fn matches(&self,src:&[u8])->bool{src.len()>=self.mask.len()&&src.iter().zip(self.mask).zip(self.value).all(|((&b,&m),&v)|b&m==v)}}
fn capture_binding(o:&Operand,hole:&str)->Option<Binding>{
    let (name,class)=hole.split_once(':').map_or((hole,None),|(n,c)|(n,Some(c)));
    if name.is_empty()||!name.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_'){return None;}
    if class.is_some_and(|c|c.is_empty()||!(c.eq_ignore_ascii_case(o.class)||c.eq_ignore_ascii_case(o.kind)||(c.eq_ignore_ascii_case("integer")&&o.is_integer()))){return None;}
    Some(Binding::Hole(name.to_owned()))
}
// Assembly literals are case insensitive; capture names retain their identity.
fn syntax_input(text:&str)->String{let mut out=String::with_capacity(text.len());syntax_input_into(text,&mut out);out}
fn append_assembly_norm(text:&str,out:&mut String){
 let base=out.len();
 if text.is_ascii(){for b in text.bytes(){if !matches!(b,b' '|b'\t'..=b'\r'){out.push(b.to_ascii_lowercase() as char);}}}
 else{out.extend(text.chars().filter(|c|!c.is_whitespace()).flat_map(char::to_lowercase));}
 let mut i=base;
 while i<out.len(){let bytes=out.as_bytes();
  if bytes[i]==b'-'&&i>base&&i+1<bytes.len()&&bytes[i-1].is_ascii_digit()&&bytes[i+1].is_ascii_digit(){
   let mut start=i;while start>base&&bytes[start-1].is_ascii_digit(){start-=1;}
   if start>base+1&&matches!(bytes[start-1],b'r'|b'w')&&matches!(bytes[start-2],b'('|b'['){out.insert(i,'+');i+=1;}
  }else if bytes[i]==b'-'&&i>=base+3&&i+1<bytes.len()&&bytes[i+1].is_ascii_digit()&&bytes[i-3]==b'('&&bytes[i-2]==b'i'&&matches!(bytes[i-1],b'x'|b'y'){out.insert(i,'+');i+=1;}
  i+=1;
 }
}
fn syntax_input_into(text:&str,out:&mut String){
 out.clear();let mut rest=text;
 while let Some(i)=rest.find("${"){
  append_assembly_norm(&rest[..i],out);rest=&rest[i..];
  let Some(end)=rest.find('}')else{append_assembly_norm(rest,out);return;};
  out.push_str(&rest[..end+1]);rest=&rest[end+1..];
 }append_assembly_norm(rest,out);
}
impl Template {
    /// Opens every explicit field of one exact catalog form, including optional
    /// ignored bits. Unlike text normalization this preserves those raw fields.
    pub fn for_encoding(id:&str,address:u64)->Result<Self,Error>{
        let(i,e)=catalog_entry(id).ok_or(Error::Unknown)?;
        Ok(Self{patterns:vec![(i,e.operands.iter().map(|o|if o.implicit{Binding::Fixed(0)}else{Binding::Hole(o.name.to_owned())}).collect())],address})
    }
    pub fn encodings(&self)->Vec<&'static str>{self.patterns.iter().map(|(i,_)|ENCODINGS[*i].id).collect()}
    pub fn holes(&self)->Vec<Hole>{
        let mut holes:Vec<Hole>=Vec::new();
        for(i,bindings)in &self.patterns{let e=&ENCODINGS[*i];for(o,b,fixed)in e.operands.iter().zip(bindings).flat_map(|(o,b)|{let fixed=b.atoms().find_map(|atom|if let Binding::Fixed(value)=atom{Some(*value)}else{None});b.atoms().map(move |atom|(o,atom,fixed))}){if let Binding::Hole(name)=b{
            let index=if let Some(index)=holes.iter().position(|h|h.name==*name){index}else{holes.push(Hole{name:name.clone(),domains:Vec::new()});holes.len()-1};
            let mut domain=fixed.map_or_else(||o.domain(),|value|Domain::new(value,value,1,true));domain.exact&=e.constraints.is_empty();
            let d=HoleDomain{encoding:e.id,operand:o.name,class:o.class,kind:o.kind,domain,position:o.position()};if !holes[index].domains.contains(&d){holes[index].domains.push(d);}
        }}}
        holes
    }
    pub fn hole_position(&self,index:usize)->Option<Position>{self.holes().get(index)?.position()}
    /// Necessary opcode filters; fixed text operands and relational constraints
    /// are checked by matches. Iteration and could_match do not allocate.
    pub fn byte_filters(&self)->impl Iterator<Item=ByteFilter>+'_ {self.patterns.iter().map(|(i,_)|{let e=&ENCODINGS[*i];ByteFilter{encoding:e.id,mask:e.mask,value:e.value}})}
    pub fn could_match(&self,src:&[u8])->bool{self.byte_filters().any(|f|f.matches(src))}
}

#[cfg(test)]
mod parity_tests {
    use super::*;
    #[test]
    fn generated_domains_match_reference(){for e in ENCODINGS{for o in e.operands{assert_eq!(o.domain(),o.reference_domain(),"{} {}",e.id,o.name);}}}
    #[test]
    fn complete_corpus_analysis_templates_and_relocation(){
        use std::io::Write;
        let mut ledger=std::env::var_os("MKASM_CORPUS_LEDGER_DIR").map(|dir|{
            std::fs::create_dir_all(&dir).unwrap();
            std::io::BufWriter::new(std::fs::File::create(std::path::Path::new(&dir).join(format!("{ARCHITECTURE}.tsv"))).unwrap())
        });
        let mut visited=0;
        for (index,e) in ENCODINGS.iter().enumerate(){
            let active=FEATURE_SETS.iter().find(|(_,f)|e.features.iter().all(|r|f.contains(r))).map(|(_,f)|*f);
            let exact=Template::for_encoding(e.id,0x1000).unwrap();
            for seed in [0,1,128]{
                let values=representative_with_seed(index,seed).unwrap_or_else(|err|panic!("{} sample {seed}: {err:?}",e.id));
                let bytes=encode(e.id,&values).unwrap();
                let d=Decoded{encoding_index:index,values:{let mut all=[0;MAX_OPERANDS];all[..values.len()].copy_from_slice(&values);all},length:bytes.len()};
                let description=d.describe(0x1000);
                assert_eq!(description.operands.len(),escaped_syntax(e.syntax).matches('{').count(),"{} spans",e.id);
                for span in &description.operands{
                    assert!(span.start<=span.end&&span.end<=description.text.len(),"{} span bounds",e.id);
                    assert!(span.domain.contains(span.value),"{} {} domain {:?} excludes {}",e.id,span.name,span.domain,span.value);
                    if let Some(target)=span.position.target(0x1000,span.value){assert_eq!(Some(target),span.position.target(0x1000,span.position.value_for_target(0x1000,target).unwrap()),"{} position inverse",e.id);}
                }
                assert!(exact.could_match(&bytes),"{} prefilter",e.id);
                let (length,captures)=exact.matches(&bytes).unwrap_or_else(||panic!("{} exact template",e.id));assert_eq!(length,bytes.len());
                let borrowed=captures.iter().map(|(n,v)|(n.as_str(),*v)).collect::<Vec<_>>();assert!(exact.encode(&borrowed).unwrap().contains(&bytes),"{} template bytes",e.id);
                for hole in exact.holes(){let value=captures.iter().find(|(n,_)|*n==hole.name).unwrap().1;assert!(hole.domains.iter().all(|d|d.domain.contains(value)),"{} hole {}",e.id,hole.name);}
                let mut output=[0xcc;256];assert_eq!(d.relocate_into(0x1000,0x1000,&mut output).unwrap(),bytes.len());assert_eq!(&output[..bytes.len()],bytes);
                if !e.operands.iter().any(|o|o.relative){assert_eq!(d.relocate_into(0x1000,0x1010,&mut output).unwrap(),bytes.len());assert_eq!(&output[..bytes.len()],bytes);}
                if seed==1{
                    let mut pattern=description.text.clone();
                    for span in description.operands.iter().rev(){pattern.replace_range(span.start..span.end,&format!("${{{}}}",span.name));}
                    let t=Template::parse_with_features(&pattern,0x1000,active).unwrap_or_else(|err|panic!("{} template {pattern}: {err:?}",e.id));
                    let (length,captured)=t.matches(&bytes).unwrap_or_else(||panic!("{} template does not match {pattern}",e.id));assert_eq!(length,bytes.len());
                    let holes=captured.iter().map(|(n,v)|(n.as_str(),*v)).collect::<Vec<_>>();assert!(t.encode(&holes).unwrap().contains(&bytes),"{} text template",e.id);
                    if let Some(file)=&mut ledger{write!(file,"{}\t",e.id).unwrap();for b in &bytes{write!(file,"{b:02x}").unwrap();}writeln!(file,"\t{:?}",description.text).unwrap();}
                }
            }
            visited+=1;
        }
        assert_eq!(visited,ENCODINGS.len());if let Some(file)=&mut ledger{file.flush().unwrap();}
    }
}

/// Encoded address purpose, independent of text formatting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddressReferenceKind {
    Branch,
    Data,
    Literal,
    Absolute,
}
#[derive(Clone, Debug)]
pub struct AddressReference {
    pub operand_index: usize,
    pub kind: AddressReferenceKind,
    /// Physical byte/bit slices; the integer's low bit is `value`.
    pub bits: &'static [BitSlice],
    pub signed: bool,
    pub scale: i128,
    pub bias: i128,
    pub position: Position,
    pub domain: Domain,
    pub target: u64,
}
fn reference_kind(e: &Encoding, o: &Operand) -> AddressReferenceKind {
    if matches!(
        e.flow_control,
        "branch"
            | "call"
            | "conditional_call"
            | "conditional-call"
            | "conditional_branch"
            | "conditional-branch"
            | "unconditional_branch"
            | "unconditional-branch"
            | "loop"
    ) {
        AddressReferenceKind::Branch
    } else if !o.relative {
        AddressReferenceKind::Absolute
    } else if o.kind == "address" {
        AddressReferenceKind::Literal
    } else {
        AddressReferenceKind::Data
    }
}
fn reference_target(e: &Encoding, o: &Operand, value: i128, address: u64) -> u64 {
    let target = if o.relative {
        relative_target(o, value, address)
    } else {
        value as u64
    };
    if reference_kind(e, o) == AddressReferenceKind::Branch && e.target_mask != 0 {
        target & e.target_mask
    } else {
        target
    }
}
// A destination mask declares both architectural truncation and alignment.
// Only its highest set bit bounds modular address-space membership: clearing
// alignment bits while computing offsets would confuse adjacent bytes.
fn reference_address_mask(e: &Encoding, position: Position, address: u64) -> u64 {
    let mut bits = if e.target_mask == 0 {
        64
    } else {
        64 - e.target_mask.leading_zeros()
    };
    if let Some((_, _, wrap)) = position.base(address) {
        if wrap > 0 {
            bits = bits.min(wrap);
        }
    }
    mask(bits)
}
fn internal_offset(
    target: u64,
    old_ip: u64,
    len: usize,
    address_mask: u64,
) -> Result<Option<usize>, BlockRelocateError> {
    if (len as u128) > address_mask as u128 + 1 {
        return Err(BlockRelocateError::Unsupported);
    }
    let offset = target.wrapping_sub(old_ip) & address_mask;
    Ok((offset < len as u64).then_some(offset as usize))
}
impl Decoded {
    pub fn address_references(&self, address: u64) -> Vec<AddressReference> {
        self.encoding()
            .operands
            .iter()
            .enumerate()
            .filter(|(_, o)| o.relative || o.kind == "address")
            .map(|(i, o)| AddressReference {
                operand_index: i,
                kind: reference_kind(self.encoding(), o),
                bits: o.bits,
                signed: o.signed,
                scale: o.scale,
                bias: o.bias,
                position: o.position(),
                domain: o.domain(),
                target: reference_target(self.encoding(), o, self.values[i], address),
            })
            .collect()
    }
    /// Full form and address validation precedes the caller's first byte write.
    pub fn rewrite_reference(
        &self,
        address: u64,
        operand_index: usize,
        target: u64,
        output: &mut [u8],
    ) -> Result<usize, Error> {
        let o = self
            .encoding()
            .operands
            .get(operand_index)
            .ok_or(Error::Operand)?;
        if !o.relative && o.kind != "address" {
            return Err(Error::Operand);
        }
        if reference_kind(self.encoding(), o) == AddressReferenceKind::Branch
            && self.encoding().target_mask != 0
            && target & !self.encoding().target_mask != 0
        {
            return Err(Error::Operand);
        }
        let mut next = self.clone();
        next.values[operand_index] = if o.relative {
            o.position()
                .value_for_target(address, target)
                .ok_or(Error::Operand)?
        } else {
            target as i128
        };
        if !address_constraints(next.encoding(), &next.values, address) {
            return Err(Error::Operand);
        }
        let mut bytes = vec![0; next.length];
        let length = next.encode_into(&mut bytes)?;
        let values = decode_values(next.encoding(), &bytes).ok_or(Error::Operand)?;
        if reference_target(next.encoding(), o, values[operand_index], address) != target {
            return Err(Error::Operand);
        }
        if output.len() < length {
            return Err(Error::BufferTooSmall);
        }
        output[..length].copy_from_slice(&bytes[..length]);
        Ok(length)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockRelocateError {
    Decode(Error),
    Encode(Error),
    AddressOverflow,
    MidInstructionTarget,
    PositionDiscovery,
    Unsupported,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RelocatedBlock {
    pub bytes: Vec<u8>,
    pub offsets: Vec<(usize, usize)>,
    pub original_len: usize,
}
/// Fixed-form catalog block relocation. Architectures with delay slots or
/// position-dependent opcode-only destinations require a dedicated adapter.
/// Range errors explicitly reject transformations for which the imported
/// catalog provides no equivalence contract; x86's dedicated API relaxes JMP/Jcc.
pub fn relocate_block(
    original: &[u8],
    old_ip: u64,
    new_ip: u64,
) -> Result<RelocatedBlock, BlockRelocateError> {
    old_ip
        .checked_add(
            u64::try_from(original.len()).map_err(|_| BlockRelocateError::AddressOverflow)?,
        )
        .ok_or(BlockRelocateError::AddressOverflow)?;
    new_ip
        .checked_add(original.len() as u64)
        .ok_or(BlockRelocateError::AddressOverflow)?;
    let mut items = Vec::new();
    let mut offset = 0;
    while offset < original.len() {
        let d = decode(&original[offset..]).map_err(BlockRelocateError::Decode)?;
        if d.length == 0
            || offset
                .checked_add(d.length)
                .is_none_or(|n| n > original.len())
        {
            return Err(BlockRelocateError::Decode(Error::Truncated));
        }
        if d.encoding().delay_slots > 0 {
            return Err(BlockRelocateError::Unsupported);
        }
        let from = old_ip + offset as u64;
        if matches!(
            d.encoding().flow_control,
            "call" | "conditional_call" | "conditional-call"
        ) {
            let position = d
                .encoding()
                .operands
                .iter()
                .find(|o| o.relative)
                .or_else(|| d.encoding().operands.iter().find(|o| o.kind == "address"))
                .map_or(Position::Fixed, Operand::position);
            let address_mask = reference_address_mask(d.encoding(), position, from);
            if d.branch_target(from) == Some((from + d.length as u64) & address_mask) {
                return Err(BlockRelocateError::PositionDiscovery);
            }
        }
        items.push((offset, d.clone()));
        offset += d.length;
    }
    let mut result = Vec::with_capacity(original.len());
    for (offset, d) in &items {
        let from = old_ip + *offset as u64;
        let to = new_ip + *offset as u64;
        let mut next = d.clone();
        let mut expected = Vec::new();
        for r in d.address_references(from) {
            let mut target = r.target;
            let address_mask = reference_address_mask(d.encoding(), r.position, from);
            if r.kind == AddressReferenceKind::Branch {
                if let Some(target_offset) =
                    internal_offset(target, old_ip, original.len(), address_mask)?
                {
                    if !items.iter().any(|(o, _)| *o == target_offset) {
                        return Err(BlockRelocateError::MidInstructionTarget);
                    }
                    let new_mask = reference_address_mask(d.encoding(), r.position, to);
                    if original.len() as u128 > new_mask as u128 + 1 {
                        return Err(BlockRelocateError::Unsupported);
                    }
                    target = (new_ip + target_offset as u64) & new_mask;
                }
                if d.encoding().target_mask != 0 && target & !d.encoding().target_mask != 0 {
                    return Err(BlockRelocateError::Encode(Error::Operand));
                }
            }
            expected.push((r.operand_index, target));
            let o = &d.encoding().operands[r.operand_index];
            if o.relative {
                next.values[r.operand_index] = o
                    .position()
                    .value_for_target(to, target)
                    .ok_or(BlockRelocateError::Encode(Error::Operand))?;
            } else if target != r.target {
                next.values[r.operand_index] = target as i128;
            }
        }
        if let Some(target) = d
            .branch_target(from)
            .filter(|_| d.encoding().fixed_target.is_some())
        {
            let address_mask = reference_address_mask(d.encoding(), Position::Fixed, from);
            if let Some(target_offset) =
                internal_offset(target, old_ip, original.len(), address_mask)?
            {
                if !items.iter().any(|(o, _)| *o == target_offset) {
                    return Err(BlockRelocateError::MidInstructionTarget);
                }
                if ((new_ip + target_offset as u64) & address_mask) != target {
                    return Err(BlockRelocateError::Unsupported);
                }
            }
        }
        if !address_constraints(next.encoding(), &next.values, to) {
            return Err(BlockRelocateError::Encode(Error::Operand));
        }
        let start = result.len();
        result.resize(start + next.length, 0);
        next.encode_into(&mut result[start..])
            .map_err(BlockRelocateError::Encode)?;
        let values = decode_values(next.encoding(), &result[start..])
            .ok_or(BlockRelocateError::Encode(Error::Operand))?;
        for (index, target) in expected {
            if reference_target(
                next.encoding(),
                &next.encoding().operands[index],
                values[index],
                to,
            ) != target
            {
                return Err(BlockRelocateError::Encode(Error::Operand));
            }
        }
    }
    Ok(RelocatedBlock {
        bytes: result,
        offsets: items.iter().map(|(o, _)| (*o, *o)).collect(),
        original_len: original.len(),
    })
}
pub fn relocate_block_into(
    original: &[u8],
    old_ip: u64,
    new_ip: u64,
    output: &mut [u8],
) -> Result<usize, BlockRelocateError> {
    let block = relocate_block(original, old_ip, new_ip)?;
    if output.len() < block.bytes.len() {
        return Err(BlockRelocateError::Encode(Error::BufferTooSmall));
    }
    output[..block.bytes.len()].copy_from_slice(&block.bytes);
    Ok(block.bytes.len())
}



pub mod execution_context;
pub use execution_context::{ExecutionContext, assemble_with_context};
