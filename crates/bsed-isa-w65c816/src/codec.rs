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
    pub flow_control: &'static str, pub fixed_target:Option<u64>, pub target_mask:u64, pub assembly_only:bool, pub explicit_profile:bool, value_flags:u8, pub delay_slots:usize, pub constraints: &'static [Constraint],
}
/// A recognized architectural decode fault. LiteralBytes is independent
/// of how many bytes the caller supplied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EncodingFault {
    pub mnemonic: &'static str,
    pub kind: &'static str,
    pub opcode_bytes: u8,
    pub literal_bytes: u8,
    pub slot_restriction: &'static str,
}
struct EncodingFaultPattern {
    mask: &'static [u8],
    value: &'static [u8],
    feature: &'static str,
    fault: EncodingFault,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error { Truncated, Unknown, InvalidEncoding(EncodingFault), Operand, BufferTooSmall, Syntax }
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
Domain{min:0,max:255,step:1,exact:true},
Domain{min:0,max:65535,step:1,exact:true},
Domain{min:0,max:16777215,step:1,exact:true},
Domain{min:-128,max:127,step:1,exact:true},
Domain{min:-32768,max:32767,step:1,exact:true},
];
static OPERAND_NAMES:&[&[(&str,u64)]]=&[
&[],
];
static COMMA_NAMES:&[&[&str]]=&[
&[],
];
static FEATURES_0:&[&str]=&["accumulator8",];
static FEATURES_1:&[&str]=&["accumulator16",];
static FEATURES_2:&[&str]=&["index8",];
static FEATURES_3:&[&str]=&["index16",];
static OPERANDS_0:&[Operand]=&[Operand{name:"signature",kind:"immediate",class:"Signature",signed:false,input_signed_bits:8,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},];
static OPERANDS_1:&[Operand]=&[Operand{name:"address",kind:"address",class:"DirectXIndirect",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},];
static OPERANDS_2:&[Operand]=&[Operand{name:"address",kind:"address",class:"StackRelative",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},];
static OPERANDS_3:&[Operand]=&[Operand{name:"address",kind:"address",class:"Direct",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},];
static OPERANDS_4:&[Operand]=&[Operand{name:"address",kind:"address",class:"DirectIndirectLong",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},];
static OPERANDS_5:&[Operand]=&[Operand{name:"value",kind:"immediate",class:"Immediate",signed:false,input_signed_bits:8,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},];
static OPERANDS_6:&[Operand]=&[Operand{name:"value",kind:"immediate",class:"Immediate",signed:false,input_signed_bits:16,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},BitSlice{instruction:16,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:1},];
static OPERANDS_7:&[Operand]=&[Operand{name:"address",kind:"address",class:"Absolute",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},BitSlice{instruction:16,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:1},];
static OPERANDS_8:&[Operand]=&[Operand{name:"address",kind:"address",class:"AbsoluteLong",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:16,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:24,domain_index:2},];
static OPERANDS_9:&[Operand]=&[Operand{name:"target",kind:"displacement",class:"Relative",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:2,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:24,pc_low_wrap_bits:0,pc_bank_bits:16,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:3},];
static OPERANDS_10:&[Operand]=&[Operand{name:"address",kind:"address",class:"DirectIndirectY",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},];
static OPERANDS_11:&[Operand]=&[Operand{name:"address",kind:"address",class:"DirectIndirect",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},];
static OPERANDS_12:&[Operand]=&[Operand{name:"address",kind:"address",class:"StackRelativeIndirectY",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},];
static OPERANDS_13:&[Operand]=&[Operand{name:"address",kind:"address",class:"DirectX",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},];
static OPERANDS_14:&[Operand]=&[Operand{name:"address",kind:"address",class:"DirectIndirectLongY",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},];
static OPERANDS_15:&[Operand]=&[Operand{name:"address",kind:"address",class:"AbsoluteY",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},BitSlice{instruction:16,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:1},];
static OPERANDS_16:&[Operand]=&[Operand{name:"address",kind:"address",class:"AbsoluteX",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},BitSlice{instruction:16,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:1},];
static OPERANDS_17:&[Operand]=&[Operand{name:"address",kind:"address",class:"AbsoluteLongX",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:16,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:24,domain_index:2},];
static OPERANDS_18:&[Operand]=&[Operand{name:"address",kind:"address",class:"JsrAbsolute",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:16,pc_wrap_bits:24,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},BitSlice{instruction:16,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:1},];
static OPERANDS_19:&[Operand]=&[Operand{name:"source",kind:"immediate",class:"BlockMove",signed:false,input_signed_bits:8,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},Operand{name:"destination",kind:"immediate",class:"BlockMove",signed:false,input_signed_bits:8,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},];
static OPERANDS_20:&[Operand]=&[Operand{name:"address",kind:"address",class:"JmpAbsolute",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:16,pc_wrap_bits:24,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},BitSlice{instruction:16,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:1},];
static OPERANDS_21:&[Operand]=&[Operand{name:"target",kind:"displacement",class:"RelativeLong",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:3,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:24,pc_low_wrap_bits:0,pc_bank_bits:16,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},BitSlice{instruction:16,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:4},];
static OPERANDS_22:&[Operand]=&[Operand{name:"address",kind:"address",class:"JmpAbsoluteIndirect",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},BitSlice{instruction:16,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:1},];
static OPERANDS_23:&[Operand]=&[Operand{name:"address",kind:"address",class:"AbsoluteXIndirect",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},BitSlice{instruction:16,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:1},];
static OPERANDS_24:&[Operand]=&[Operand{name:"address",kind:"address",class:"DirectY",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},];
static OPERANDS_25:&[Operand]=&[Operand{name:"address",kind:"address",class:"AbsoluteIndirectLong",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},BitSlice{instruction:16,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:1},];
pub const ARCHITECTURE: &str = "w65c816";
pub static ENCODINGS: &[Encoding] = &[
Encoding{id:"brk_00_Signature",mnemonic:"brk",syntax:"brk #{signature}",mask:&[255,0],value:&[0,0],flow_control:"trap",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_0,constraints:&[],},
Encoding{id:"ora_01_DirectXIndirect",mnemonic:"ora",syntax:"ora ({address},x)",mask:&[255,0],value:&[1,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_1,constraints:&[],},
Encoding{id:"cop_02_Signature",mnemonic:"cop",syntax:"cop #{signature}",mask:&[255,0],value:&[2,0],flow_control:"trap",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_0,constraints:&[],},
Encoding{id:"ora_03_StackRelative",mnemonic:"ora",syntax:"ora {address},s",mask:&[255,0],value:&[3,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_2,constraints:&[],},
Encoding{id:"tsb_04_Direct",mnemonic:"tsb",syntax:"tsb {address}",mask:&[255,0],value:&[4,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"ora_05_Direct",mnemonic:"ora",syntax:"ora {address}",mask:&[255,0],value:&[5,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"asl_06_Direct",mnemonic:"asl",syntax:"asl {address}",mask:&[255,0],value:&[6,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"ora_07_DirectIndirectLong",mnemonic:"ora",syntax:"ora [{address}]",mask:&[255,0],value:&[7,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_4,constraints:&[],},
Encoding{id:"php_08_Implicit",mnemonic:"php",syntax:"php",mask:&[255],value:&[8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"ora_09_Immediate_8",mnemonic:"ora",syntax:"ora #{value}",mask:&[255,0],value:&[9,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"ora_09_Immediate_16",mnemonic:"ora",syntax:"ora #{value}",mask:&[255,0,0],value:&[9,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"asl_0a_Accumulator",mnemonic:"asl",syntax:"asl a",mask:&[255],value:&[10],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"phd_0b_Implicit",mnemonic:"phd",syntax:"phd",mask:&[255],value:&[11],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"tsb_0c_Absolute",mnemonic:"tsb",syntax:"tsb {address}",mask:&[255,0,0],value:&[12,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_7,constraints:&[],},
Encoding{id:"ora_0d_Absolute",mnemonic:"ora",syntax:"ora {address}",mask:&[255,0,0],value:&[13,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_7,constraints:&[],},
Encoding{id:"asl_0e_Absolute",mnemonic:"asl",syntax:"asl {address}",mask:&[255,0,0],value:&[14,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_7,constraints:&[],},
Encoding{id:"ora_0f_AbsoluteLong",mnemonic:"ora",syntax:"ora {address}",mask:&[255,0,0,0],value:&[15,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_8,constraints:&[],},
Encoding{id:"bpl_10_Relative",mnemonic:"bpl",syntax:"bpl {target}",mask:&[255,0],value:&[16,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_9,constraints:&[],},
Encoding{id:"ora_11_DirectIndirectY",mnemonic:"ora",syntax:"ora ({address}),y",mask:&[255,0],value:&[17,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_10,constraints:&[],},
Encoding{id:"ora_12_DirectIndirect",mnemonic:"ora",syntax:"ora ({address})",mask:&[255,0],value:&[18,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_11,constraints:&[],},
Encoding{id:"ora_13_StackRelativeIndirectY",mnemonic:"ora",syntax:"ora ({address},s),y",mask:&[255,0],value:&[19,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_12,constraints:&[],},
Encoding{id:"trb_14_Direct",mnemonic:"trb",syntax:"trb {address}",mask:&[255,0],value:&[20,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"ora_15_DirectX",mnemonic:"ora",syntax:"ora {address},x",mask:&[255,0],value:&[21,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_13,constraints:&[],},
Encoding{id:"asl_16_DirectX",mnemonic:"asl",syntax:"asl {address},x",mask:&[255,0],value:&[22,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_13,constraints:&[],},
Encoding{id:"ora_17_DirectIndirectLongY",mnemonic:"ora",syntax:"ora [{address}],y",mask:&[255,0],value:&[23,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_14,constraints:&[],},
Encoding{id:"clc_18_Implicit",mnemonic:"clc",syntax:"clc",mask:&[255],value:&[24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"ora_19_AbsoluteY",mnemonic:"ora",syntax:"ora {address},y",mask:&[255,0,0],value:&[25,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_15,constraints:&[],},
Encoding{id:"inc_1a_Accumulator",mnemonic:"inc",syntax:"inc a",mask:&[255],value:&[26],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"tcs_1b_Implicit",mnemonic:"tcs",syntax:"tcs",mask:&[255],value:&[27],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"trb_1c_Absolute",mnemonic:"trb",syntax:"trb {address}",mask:&[255,0,0],value:&[28,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_7,constraints:&[],},
Encoding{id:"ora_1d_AbsoluteX",mnemonic:"ora",syntax:"ora {address},x",mask:&[255,0,0],value:&[29,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_16,constraints:&[],},
Encoding{id:"asl_1e_AbsoluteX",mnemonic:"asl",syntax:"asl {address},x",mask:&[255,0,0],value:&[30,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_16,constraints:&[],},
Encoding{id:"ora_1f_AbsoluteLongX",mnemonic:"ora",syntax:"ora {address},x",mask:&[255,0,0,0],value:&[31,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_17,constraints:&[],},
Encoding{id:"jsr_20_JsrAbsolute",mnemonic:"jsr",syntax:"jsr {address}",mask:&[255,0,0],value:&[32,0,0],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_18,constraints:&[],},
Encoding{id:"and_21_DirectXIndirect",mnemonic:"and",syntax:"and ({address},x)",mask:&[255,0],value:&[33,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_1,constraints:&[],},
Encoding{id:"jsl_22_AbsoluteLong",mnemonic:"jsl",syntax:"jsl {address}",mask:&[255,0,0,0],value:&[34,0,0,0],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_8,constraints:&[],},
Encoding{id:"and_23_StackRelative",mnemonic:"and",syntax:"and {address},s",mask:&[255,0],value:&[35,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_2,constraints:&[],},
Encoding{id:"bit_24_Direct",mnemonic:"bit",syntax:"bit {address}",mask:&[255,0],value:&[36,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"and_25_Direct",mnemonic:"and",syntax:"and {address}",mask:&[255,0],value:&[37,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"rol_26_Direct",mnemonic:"rol",syntax:"rol {address}",mask:&[255,0],value:&[38,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"and_27_DirectIndirectLong",mnemonic:"and",syntax:"and [{address}]",mask:&[255,0],value:&[39,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_4,constraints:&[],},
Encoding{id:"plp_28_Implicit",mnemonic:"plp",syntax:"plp",mask:&[255],value:&[40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"and_29_Immediate_8",mnemonic:"and",syntax:"and #{value}",mask:&[255,0],value:&[41,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"and_29_Immediate_16",mnemonic:"and",syntax:"and #{value}",mask:&[255,0,0],value:&[41,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"rol_2a_Accumulator",mnemonic:"rol",syntax:"rol a",mask:&[255],value:&[42],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"pld_2b_Implicit",mnemonic:"pld",syntax:"pld",mask:&[255],value:&[43],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"bit_2c_Absolute",mnemonic:"bit",syntax:"bit {address}",mask:&[255,0,0],value:&[44,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_7,constraints:&[],},
Encoding{id:"and_2d_Absolute",mnemonic:"and",syntax:"and {address}",mask:&[255,0,0],value:&[45,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_7,constraints:&[],},
Encoding{id:"rol_2e_Absolute",mnemonic:"rol",syntax:"rol {address}",mask:&[255,0,0],value:&[46,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_7,constraints:&[],},
Encoding{id:"and_2f_AbsoluteLong",mnemonic:"and",syntax:"and {address}",mask:&[255,0,0,0],value:&[47,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_8,constraints:&[],},
Encoding{id:"bmi_30_Relative",mnemonic:"bmi",syntax:"bmi {target}",mask:&[255,0],value:&[48,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_9,constraints:&[],},
Encoding{id:"and_31_DirectIndirectY",mnemonic:"and",syntax:"and ({address}),y",mask:&[255,0],value:&[49,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_10,constraints:&[],},
Encoding{id:"and_32_DirectIndirect",mnemonic:"and",syntax:"and ({address})",mask:&[255,0],value:&[50,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_11,constraints:&[],},
Encoding{id:"and_33_StackRelativeIndirectY",mnemonic:"and",syntax:"and ({address},s),y",mask:&[255,0],value:&[51,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_12,constraints:&[],},
Encoding{id:"bit_34_DirectX",mnemonic:"bit",syntax:"bit {address},x",mask:&[255,0],value:&[52,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_13,constraints:&[],},
Encoding{id:"and_35_DirectX",mnemonic:"and",syntax:"and {address},x",mask:&[255,0],value:&[53,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_13,constraints:&[],},
Encoding{id:"rol_36_DirectX",mnemonic:"rol",syntax:"rol {address},x",mask:&[255,0],value:&[54,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_13,constraints:&[],},
Encoding{id:"and_37_DirectIndirectLongY",mnemonic:"and",syntax:"and [{address}],y",mask:&[255,0],value:&[55,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_14,constraints:&[],},
Encoding{id:"sec_38_Implicit",mnemonic:"sec",syntax:"sec",mask:&[255],value:&[56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"and_39_AbsoluteY",mnemonic:"and",syntax:"and {address},y",mask:&[255,0,0],value:&[57,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_15,constraints:&[],},
Encoding{id:"dec_3a_Accumulator",mnemonic:"dec",syntax:"dec a",mask:&[255],value:&[58],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"tsc_3b_Implicit",mnemonic:"tsc",syntax:"tsc",mask:&[255],value:&[59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"bit_3c_AbsoluteX",mnemonic:"bit",syntax:"bit {address},x",mask:&[255,0,0],value:&[60,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_16,constraints:&[],},
Encoding{id:"and_3d_AbsoluteX",mnemonic:"and",syntax:"and {address},x",mask:&[255,0,0],value:&[61,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_16,constraints:&[],},
Encoding{id:"rol_3e_AbsoluteX",mnemonic:"rol",syntax:"rol {address},x",mask:&[255,0,0],value:&[62,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_16,constraints:&[],},
Encoding{id:"and_3f_AbsoluteLongX",mnemonic:"and",syntax:"and {address},x",mask:&[255,0,0,0],value:&[63,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_17,constraints:&[],},
Encoding{id:"rti_40_Rts",mnemonic:"rti",syntax:"rti",mask:&[255],value:&[64],flow_control:"return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"eor_41_DirectXIndirect",mnemonic:"eor",syntax:"eor ({address},x)",mask:&[255,0],value:&[65,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_1,constraints:&[],},
Encoding{id:"wdm_42_Signature",mnemonic:"wdm",syntax:"wdm #{signature}",mask:&[255,0],value:&[66,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_0,constraints:&[],},
Encoding{id:"eor_43_StackRelative",mnemonic:"eor",syntax:"eor {address},s",mask:&[255,0],value:&[67,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_2,constraints:&[],},
Encoding{id:"mvp_44_BlockMove",mnemonic:"mvp",syntax:"mvp #{source},#{destination}",mask:&[255,0,0],value:&[68,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_19,constraints:&[],},
Encoding{id:"eor_45_Direct",mnemonic:"eor",syntax:"eor {address}",mask:&[255,0],value:&[69,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"lsr_46_Direct",mnemonic:"lsr",syntax:"lsr {address}",mask:&[255,0],value:&[70,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"eor_47_DirectIndirectLong",mnemonic:"eor",syntax:"eor [{address}]",mask:&[255,0],value:&[71,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pha_48_Implicit",mnemonic:"pha",syntax:"pha",mask:&[255],value:&[72],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"eor_49_Immediate_8",mnemonic:"eor",syntax:"eor #{value}",mask:&[255,0],value:&[73,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"eor_49_Immediate_16",mnemonic:"eor",syntax:"eor #{value}",mask:&[255,0,0],value:&[73,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"lsr_4a_Accumulator",mnemonic:"lsr",syntax:"lsr a",mask:&[255],value:&[74],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"phk_4b_Implicit",mnemonic:"phk",syntax:"phk",mask:&[255],value:&[75],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"jmp_4c_JmpAbsolute",mnemonic:"jmp",syntax:"jmp {address}",mask:&[255,0,0],value:&[76,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"eor_4d_Absolute",mnemonic:"eor",syntax:"eor {address}",mask:&[255,0,0],value:&[77,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_7,constraints:&[],},
Encoding{id:"lsr_4e_Absolute",mnemonic:"lsr",syntax:"lsr {address}",mask:&[255,0,0],value:&[78,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_7,constraints:&[],},
Encoding{id:"eor_4f_AbsoluteLong",mnemonic:"eor",syntax:"eor {address}",mask:&[255,0,0,0],value:&[79,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_8,constraints:&[],},
Encoding{id:"bvc_50_Relative",mnemonic:"bvc",syntax:"bvc {target}",mask:&[255,0],value:&[80,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_9,constraints:&[],},
Encoding{id:"eor_51_DirectIndirectY",mnemonic:"eor",syntax:"eor ({address}),y",mask:&[255,0],value:&[81,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_10,constraints:&[],},
Encoding{id:"eor_52_DirectIndirect",mnemonic:"eor",syntax:"eor ({address})",mask:&[255,0],value:&[82,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_11,constraints:&[],},
Encoding{id:"eor_53_StackRelativeIndirectY",mnemonic:"eor",syntax:"eor ({address},s),y",mask:&[255,0],value:&[83,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_12,constraints:&[],},
Encoding{id:"mvn_54_BlockMove",mnemonic:"mvn",syntax:"mvn #{source},#{destination}",mask:&[255,0,0],value:&[84,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_19,constraints:&[],},
Encoding{id:"eor_55_DirectX",mnemonic:"eor",syntax:"eor {address},x",mask:&[255,0],value:&[85,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_13,constraints:&[],},
Encoding{id:"lsr_56_DirectX",mnemonic:"lsr",syntax:"lsr {address},x",mask:&[255,0],value:&[86,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_13,constraints:&[],},
Encoding{id:"eor_57_DirectIndirectLongY",mnemonic:"eor",syntax:"eor [{address}],y",mask:&[255,0],value:&[87,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_14,constraints:&[],},
Encoding{id:"cli_58_Implicit",mnemonic:"cli",syntax:"cli",mask:&[255],value:&[88],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"eor_59_AbsoluteY",mnemonic:"eor",syntax:"eor {address},y",mask:&[255,0,0],value:&[89,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_15,constraints:&[],},
Encoding{id:"phy_5a_Implicit",mnemonic:"phy",syntax:"phy",mask:&[255],value:&[90],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"tcd_5b_Implicit",mnemonic:"tcd",syntax:"tcd",mask:&[255],value:&[91],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"jml_5c_AbsoluteLong",mnemonic:"jml",syntax:"jml {address}",mask:&[255,0,0,0],value:&[92,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_8,constraints:&[],},
Encoding{id:"eor_5d_AbsoluteX",mnemonic:"eor",syntax:"eor {address},x",mask:&[255,0,0],value:&[93,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_16,constraints:&[],},
Encoding{id:"lsr_5e_AbsoluteX",mnemonic:"lsr",syntax:"lsr {address},x",mask:&[255,0,0],value:&[94,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_16,constraints:&[],},
Encoding{id:"eor_5f_AbsoluteLongX",mnemonic:"eor",syntax:"eor {address},x",mask:&[255,0,0,0],value:&[95,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_17,constraints:&[],},
Encoding{id:"rts_60_Rts",mnemonic:"rts",syntax:"rts",mask:&[255],value:&[96],flow_control:"return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"adc_61_DirectXIndirect",mnemonic:"adc",syntax:"adc ({address},x)",mask:&[255,0],value:&[97,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_1,constraints:&[],},
Encoding{id:"per_62_RelativeLong",mnemonic:"per",syntax:"per {target}",mask:&[255,0,0],value:&[98,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"adc_63_StackRelative",mnemonic:"adc",syntax:"adc {address},s",mask:&[255,0],value:&[99,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_2,constraints:&[],},
Encoding{id:"stz_64_Direct",mnemonic:"stz",syntax:"stz {address}",mask:&[255,0],value:&[100,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"adc_65_Direct",mnemonic:"adc",syntax:"adc {address}",mask:&[255,0],value:&[101,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"ror_66_Direct",mnemonic:"ror",syntax:"ror {address}",mask:&[255,0],value:&[102,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"adc_67_DirectIndirectLong",mnemonic:"adc",syntax:"adc [{address}]",mask:&[255,0],value:&[103,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pla_68_Implicit",mnemonic:"pla",syntax:"pla",mask:&[255],value:&[104],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"adc_69_Immediate_8",mnemonic:"adc",syntax:"adc #{value}",mask:&[255,0],value:&[105,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"adc_69_Immediate_16",mnemonic:"adc",syntax:"adc #{value}",mask:&[255,0,0],value:&[105,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"ror_6a_Accumulator",mnemonic:"ror",syntax:"ror a",mask:&[255],value:&[106],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"rtl_6b_Implicit",mnemonic:"rtl",syntax:"rtl",mask:&[255],value:&[107],flow_control:"return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"jmp_6c_JmpAbsoluteIndirect",mnemonic:"jmp",syntax:"jmp ({address})",mask:&[255,0,0],value:&[108,0,0],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"adc_6d_Absolute",mnemonic:"adc",syntax:"adc {address}",mask:&[255,0,0],value:&[109,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_7,constraints:&[],},
Encoding{id:"ror_6e_Absolute",mnemonic:"ror",syntax:"ror {address}",mask:&[255,0,0],value:&[110,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_7,constraints:&[],},
Encoding{id:"adc_6f_AbsoluteLong",mnemonic:"adc",syntax:"adc {address}",mask:&[255,0,0,0],value:&[111,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_8,constraints:&[],},
Encoding{id:"bvs_70_Relative",mnemonic:"bvs",syntax:"bvs {target}",mask:&[255,0],value:&[112,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_9,constraints:&[],},
Encoding{id:"adc_71_DirectIndirectY",mnemonic:"adc",syntax:"adc ({address}),y",mask:&[255,0],value:&[113,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_10,constraints:&[],},
Encoding{id:"adc_72_DirectIndirect",mnemonic:"adc",syntax:"adc ({address})",mask:&[255,0],value:&[114,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_11,constraints:&[],},
Encoding{id:"adc_73_StackRelativeIndirectY",mnemonic:"adc",syntax:"adc ({address},s),y",mask:&[255,0],value:&[115,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_12,constraints:&[],},
Encoding{id:"stz_74_DirectX",mnemonic:"stz",syntax:"stz {address},x",mask:&[255,0],value:&[116,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_13,constraints:&[],},
Encoding{id:"adc_75_DirectX",mnemonic:"adc",syntax:"adc {address},x",mask:&[255,0],value:&[117,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_13,constraints:&[],},
Encoding{id:"ror_76_DirectX",mnemonic:"ror",syntax:"ror {address},x",mask:&[255,0],value:&[118,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_13,constraints:&[],},
Encoding{id:"adc_77_DirectIndirectLongY",mnemonic:"adc",syntax:"adc [{address}],y",mask:&[255,0],value:&[119,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_14,constraints:&[],},
Encoding{id:"sei_78_Implicit",mnemonic:"sei",syntax:"sei",mask:&[255],value:&[120],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"adc_79_AbsoluteY",mnemonic:"adc",syntax:"adc {address},y",mask:&[255,0,0],value:&[121,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_15,constraints:&[],},
Encoding{id:"ply_7a_Implicit",mnemonic:"ply",syntax:"ply",mask:&[255],value:&[122],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"tdc_7b_Implicit",mnemonic:"tdc",syntax:"tdc",mask:&[255],value:&[123],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"jmp_7c_AbsoluteXIndirect",mnemonic:"jmp",syntax:"jmp ({address},x)",mask:&[255,0,0],value:&[124,0,0],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_23,constraints:&[],},
Encoding{id:"adc_7d_AbsoluteX",mnemonic:"adc",syntax:"adc {address},x",mask:&[255,0,0],value:&[125,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_16,constraints:&[],},
Encoding{id:"ror_7e_AbsoluteX",mnemonic:"ror",syntax:"ror {address},x",mask:&[255,0,0],value:&[126,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_16,constraints:&[],},
Encoding{id:"adc_7f_AbsoluteLongX",mnemonic:"adc",syntax:"adc {address},x",mask:&[255,0,0,0],value:&[127,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_17,constraints:&[],},
Encoding{id:"bra_80_Relative",mnemonic:"bra",syntax:"bra {target}",mask:&[255,0],value:&[128,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_9,constraints:&[],},
Encoding{id:"sta_81_DirectXIndirect",mnemonic:"sta",syntax:"sta ({address},x)",mask:&[255,0],value:&[129,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_1,constraints:&[],},
Encoding{id:"brl_82_RelativeLong",mnemonic:"brl",syntax:"brl {target}",mask:&[255,0,0],value:&[130,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"sta_83_StackRelative",mnemonic:"sta",syntax:"sta {address},s",mask:&[255,0],value:&[131,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_2,constraints:&[],},
Encoding{id:"sty_84_Direct",mnemonic:"sty",syntax:"sty {address}",mask:&[255,0],value:&[132,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"sta_85_Direct",mnemonic:"sta",syntax:"sta {address}",mask:&[255,0],value:&[133,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"stx_86_Direct",mnemonic:"stx",syntax:"stx {address}",mask:&[255,0],value:&[134,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"sta_87_DirectIndirectLong",mnemonic:"sta",syntax:"sta [{address}]",mask:&[255,0],value:&[135,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_4,constraints:&[],},
Encoding{id:"dey_88_Implicit",mnemonic:"dey",syntax:"dey",mask:&[255],value:&[136],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"bit_89_Immediate_8",mnemonic:"bit",syntax:"bit #{value}",mask:&[255,0],value:&[137,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"bit_89_Immediate_16",mnemonic:"bit",syntax:"bit #{value}",mask:&[255,0,0],value:&[137,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"txa_8a_Implicit",mnemonic:"txa",syntax:"txa",mask:&[255],value:&[138],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"phb_8b_Implicit",mnemonic:"phb",syntax:"phb",mask:&[255],value:&[139],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"sty_8c_Absolute",mnemonic:"sty",syntax:"sty {address}",mask:&[255,0,0],value:&[140,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_7,constraints:&[],},
Encoding{id:"sta_8d_Absolute",mnemonic:"sta",syntax:"sta {address}",mask:&[255,0,0],value:&[141,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_7,constraints:&[],},
Encoding{id:"stx_8e_Absolute",mnemonic:"stx",syntax:"stx {address}",mask:&[255,0,0],value:&[142,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_7,constraints:&[],},
Encoding{id:"sta_8f_AbsoluteLong",mnemonic:"sta",syntax:"sta {address}",mask:&[255,0,0,0],value:&[143,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_8,constraints:&[],},
Encoding{id:"bcc_90_Relative",mnemonic:"bcc",syntax:"bcc {target}",mask:&[255,0],value:&[144,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_9,constraints:&[],},
Encoding{id:"sta_91_DirectIndirectY",mnemonic:"sta",syntax:"sta ({address}),y",mask:&[255,0],value:&[145,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_10,constraints:&[],},
Encoding{id:"sta_92_DirectIndirect",mnemonic:"sta",syntax:"sta ({address})",mask:&[255,0],value:&[146,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_11,constraints:&[],},
Encoding{id:"sta_93_StackRelativeIndirectY",mnemonic:"sta",syntax:"sta ({address},s),y",mask:&[255,0],value:&[147,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_12,constraints:&[],},
Encoding{id:"sty_94_DirectX",mnemonic:"sty",syntax:"sty {address},x",mask:&[255,0],value:&[148,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_13,constraints:&[],},
Encoding{id:"sta_95_DirectX",mnemonic:"sta",syntax:"sta {address},x",mask:&[255,0],value:&[149,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_13,constraints:&[],},
Encoding{id:"stx_96_DirectY",mnemonic:"stx",syntax:"stx {address},y",mask:&[255,0],value:&[150,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_24,constraints:&[],},
Encoding{id:"sta_97_DirectIndirectLongY",mnemonic:"sta",syntax:"sta [{address}],y",mask:&[255,0],value:&[151,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_14,constraints:&[],},
Encoding{id:"tya_98_Implicit",mnemonic:"tya",syntax:"tya",mask:&[255],value:&[152],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"sta_99_AbsoluteY",mnemonic:"sta",syntax:"sta {address},y",mask:&[255,0,0],value:&[153,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_15,constraints:&[],},
Encoding{id:"txs_9a_Implicit",mnemonic:"txs",syntax:"txs",mask:&[255],value:&[154],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"txy_9b_Implicit",mnemonic:"txy",syntax:"txy",mask:&[255],value:&[155],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"stz_9c_Absolute",mnemonic:"stz",syntax:"stz {address}",mask:&[255,0,0],value:&[156,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_7,constraints:&[],},
Encoding{id:"sta_9d_AbsoluteX",mnemonic:"sta",syntax:"sta {address},x",mask:&[255,0,0],value:&[157,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_16,constraints:&[],},
Encoding{id:"stz_9e_AbsoluteX",mnemonic:"stz",syntax:"stz {address},x",mask:&[255,0,0],value:&[158,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_16,constraints:&[],},
Encoding{id:"sta_9f_AbsoluteLongX",mnemonic:"sta",syntax:"sta {address},x",mask:&[255,0,0,0],value:&[159,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_17,constraints:&[],},
Encoding{id:"ldy_a0_Immediate_8",mnemonic:"ldy",syntax:"ldy #{value}",mask:&[255,0],value:&[160,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"ldy_a0_Immediate_16",mnemonic:"ldy",syntax:"ldy #{value}",mask:&[255,0,0],value:&[160,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"lda_a1_DirectXIndirect",mnemonic:"lda",syntax:"lda ({address},x)",mask:&[255,0],value:&[161,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_1,constraints:&[],},
Encoding{id:"ldx_a2_Immediate_8",mnemonic:"ldx",syntax:"ldx #{value}",mask:&[255,0],value:&[162,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"ldx_a2_Immediate_16",mnemonic:"ldx",syntax:"ldx #{value}",mask:&[255,0,0],value:&[162,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"lda_a3_StackRelative",mnemonic:"lda",syntax:"lda {address},s",mask:&[255,0],value:&[163,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_2,constraints:&[],},
Encoding{id:"ldy_a4_Direct",mnemonic:"ldy",syntax:"ldy {address}",mask:&[255,0],value:&[164,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"lda_a5_Direct",mnemonic:"lda",syntax:"lda {address}",mask:&[255,0],value:&[165,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"ldx_a6_Direct",mnemonic:"ldx",syntax:"ldx {address}",mask:&[255,0],value:&[166,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"lda_a7_DirectIndirectLong",mnemonic:"lda",syntax:"lda [{address}]",mask:&[255,0],value:&[167,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_4,constraints:&[],},
Encoding{id:"tay_a8_Implicit",mnemonic:"tay",syntax:"tay",mask:&[255],value:&[168],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"lda_a9_Immediate_8",mnemonic:"lda",syntax:"lda #{value}",mask:&[255,0],value:&[169,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"lda_a9_Immediate_16",mnemonic:"lda",syntax:"lda #{value}",mask:&[255,0,0],value:&[169,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"tax_aa_Implicit",mnemonic:"tax",syntax:"tax",mask:&[255],value:&[170],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"plb_ab_Implicit",mnemonic:"plb",syntax:"plb",mask:&[255],value:&[171],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"ldy_ac_Absolute",mnemonic:"ldy",syntax:"ldy {address}",mask:&[255,0,0],value:&[172,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_7,constraints:&[],},
Encoding{id:"lda_ad_Absolute",mnemonic:"lda",syntax:"lda {address}",mask:&[255,0,0],value:&[173,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_7,constraints:&[],},
Encoding{id:"ldx_ae_Absolute",mnemonic:"ldx",syntax:"ldx {address}",mask:&[255,0,0],value:&[174,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_7,constraints:&[],},
Encoding{id:"lda_af_AbsoluteLong",mnemonic:"lda",syntax:"lda {address}",mask:&[255,0,0,0],value:&[175,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_8,constraints:&[],},
Encoding{id:"bcs_b0_Relative",mnemonic:"bcs",syntax:"bcs {target}",mask:&[255,0],value:&[176,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_9,constraints:&[],},
Encoding{id:"lda_b1_DirectIndirectY",mnemonic:"lda",syntax:"lda ({address}),y",mask:&[255,0],value:&[177,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_10,constraints:&[],},
Encoding{id:"lda_b2_DirectIndirect",mnemonic:"lda",syntax:"lda ({address})",mask:&[255,0],value:&[178,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_11,constraints:&[],},
Encoding{id:"lda_b3_StackRelativeIndirectY",mnemonic:"lda",syntax:"lda ({address},s),y",mask:&[255,0],value:&[179,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_12,constraints:&[],},
Encoding{id:"ldy_b4_DirectX",mnemonic:"ldy",syntax:"ldy {address},x",mask:&[255,0],value:&[180,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_13,constraints:&[],},
Encoding{id:"lda_b5_DirectX",mnemonic:"lda",syntax:"lda {address},x",mask:&[255,0],value:&[181,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_13,constraints:&[],},
Encoding{id:"ldx_b6_DirectY",mnemonic:"ldx",syntax:"ldx {address},y",mask:&[255,0],value:&[182,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_24,constraints:&[],},
Encoding{id:"lda_b7_DirectIndirectLongY",mnemonic:"lda",syntax:"lda [{address}],y",mask:&[255,0],value:&[183,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_14,constraints:&[],},
Encoding{id:"clv_b8_Implicit",mnemonic:"clv",syntax:"clv",mask:&[255],value:&[184],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"lda_b9_AbsoluteY",mnemonic:"lda",syntax:"lda {address},y",mask:&[255,0,0],value:&[185,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_15,constraints:&[],},
Encoding{id:"tsx_ba_Implicit",mnemonic:"tsx",syntax:"tsx",mask:&[255],value:&[186],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"tyx_bb_Implicit",mnemonic:"tyx",syntax:"tyx",mask:&[255],value:&[187],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"ldy_bc_AbsoluteX",mnemonic:"ldy",syntax:"ldy {address},x",mask:&[255,0,0],value:&[188,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_16,constraints:&[],},
Encoding{id:"lda_bd_AbsoluteX",mnemonic:"lda",syntax:"lda {address},x",mask:&[255,0,0],value:&[189,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_16,constraints:&[],},
Encoding{id:"ldx_be_AbsoluteY",mnemonic:"ldx",syntax:"ldx {address},y",mask:&[255,0,0],value:&[190,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_15,constraints:&[],},
Encoding{id:"lda_bf_AbsoluteLongX",mnemonic:"lda",syntax:"lda {address},x",mask:&[255,0,0,0],value:&[191,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_17,constraints:&[],},
Encoding{id:"cpy_c0_Immediate_8",mnemonic:"cpy",syntax:"cpy #{value}",mask:&[255,0],value:&[192,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"cpy_c0_Immediate_16",mnemonic:"cpy",syntax:"cpy #{value}",mask:&[255,0,0],value:&[192,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"cmp_c1_DirectXIndirect",mnemonic:"cmp",syntax:"cmp ({address},x)",mask:&[255,0],value:&[193,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_1,constraints:&[],},
Encoding{id:"rep_c2_Immediate",mnemonic:"rep",syntax:"rep #{value}",mask:&[255,0],value:&[194,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"cmp_c3_StackRelative",mnemonic:"cmp",syntax:"cmp {address},s",mask:&[255,0],value:&[195,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_2,constraints:&[],},
Encoding{id:"cpy_c4_Direct",mnemonic:"cpy",syntax:"cpy {address}",mask:&[255,0],value:&[196,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"cmp_c5_Direct",mnemonic:"cmp",syntax:"cmp {address}",mask:&[255,0],value:&[197,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"dec_c6_Direct",mnemonic:"dec",syntax:"dec {address}",mask:&[255,0],value:&[198,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"cmp_c7_DirectIndirectLong",mnemonic:"cmp",syntax:"cmp [{address}]",mask:&[255,0],value:&[199,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_4,constraints:&[],},
Encoding{id:"iny_c8_Implicit",mnemonic:"iny",syntax:"iny",mask:&[255],value:&[200],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"cmp_c9_Immediate_8",mnemonic:"cmp",syntax:"cmp #{value}",mask:&[255,0],value:&[201,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"cmp_c9_Immediate_16",mnemonic:"cmp",syntax:"cmp #{value}",mask:&[255,0,0],value:&[201,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"dex_ca_Implicit",mnemonic:"dex",syntax:"dex",mask:&[255],value:&[202],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"wai_cb_Implicit",mnemonic:"wai",syntax:"wai",mask:&[255],value:&[203],flow_control:"stop",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"cpy_cc_Absolute",mnemonic:"cpy",syntax:"cpy {address}",mask:&[255,0,0],value:&[204,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_7,constraints:&[],},
Encoding{id:"cmp_cd_Absolute",mnemonic:"cmp",syntax:"cmp {address}",mask:&[255,0,0],value:&[205,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_7,constraints:&[],},
Encoding{id:"dec_ce_Absolute",mnemonic:"dec",syntax:"dec {address}",mask:&[255,0,0],value:&[206,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_7,constraints:&[],},
Encoding{id:"cmp_cf_AbsoluteLong",mnemonic:"cmp",syntax:"cmp {address}",mask:&[255,0,0,0],value:&[207,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_8,constraints:&[],},
Encoding{id:"bne_d0_Relative",mnemonic:"bne",syntax:"bne {target}",mask:&[255,0],value:&[208,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_9,constraints:&[],},
Encoding{id:"cmp_d1_DirectIndirectY",mnemonic:"cmp",syntax:"cmp ({address}),y",mask:&[255,0],value:&[209,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_10,constraints:&[],},
Encoding{id:"cmp_d2_DirectIndirect",mnemonic:"cmp",syntax:"cmp ({address})",mask:&[255,0],value:&[210,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_11,constraints:&[],},
Encoding{id:"cmp_d3_StackRelativeIndirectY",mnemonic:"cmp",syntax:"cmp ({address},s),y",mask:&[255,0],value:&[211,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_12,constraints:&[],},
Encoding{id:"pei_d4_DirectIndirect",mnemonic:"pei",syntax:"pei ({address})",mask:&[255,0],value:&[212,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_11,constraints:&[],},
Encoding{id:"cmp_d5_DirectX",mnemonic:"cmp",syntax:"cmp {address},x",mask:&[255,0],value:&[213,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_13,constraints:&[],},
Encoding{id:"dec_d6_DirectX",mnemonic:"dec",syntax:"dec {address},x",mask:&[255,0],value:&[214,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_13,constraints:&[],},
Encoding{id:"cmp_d7_DirectIndirectLongY",mnemonic:"cmp",syntax:"cmp [{address}],y",mask:&[255,0],value:&[215,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_14,constraints:&[],},
Encoding{id:"cld_d8_Implicit",mnemonic:"cld",syntax:"cld",mask:&[255],value:&[216],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"cmp_d9_AbsoluteY",mnemonic:"cmp",syntax:"cmp {address},y",mask:&[255,0,0],value:&[217,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_15,constraints:&[],},
Encoding{id:"phx_da_Implicit",mnemonic:"phx",syntax:"phx",mask:&[255],value:&[218],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"stp_db_Implicit",mnemonic:"stp",syntax:"stp",mask:&[255],value:&[219],flow_control:"stop",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"jml_dc_AbsoluteIndirectLong",mnemonic:"jml",syntax:"jml [{address}]",mask:&[255,0,0],value:&[220,0,0],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_25,constraints:&[],},
Encoding{id:"cmp_dd_AbsoluteX",mnemonic:"cmp",syntax:"cmp {address},x",mask:&[255,0,0],value:&[221,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_16,constraints:&[],},
Encoding{id:"dec_de_AbsoluteX",mnemonic:"dec",syntax:"dec {address},x",mask:&[255,0,0],value:&[222,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_16,constraints:&[],},
Encoding{id:"cmp_df_AbsoluteLongX",mnemonic:"cmp",syntax:"cmp {address},x",mask:&[255,0,0,0],value:&[223,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_17,constraints:&[],},
Encoding{id:"cpx_e0_Immediate_8",mnemonic:"cpx",syntax:"cpx #{value}",mask:&[255,0],value:&[224,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"cpx_e0_Immediate_16",mnemonic:"cpx",syntax:"cpx #{value}",mask:&[255,0,0],value:&[224,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"sbc_e1_DirectXIndirect",mnemonic:"sbc",syntax:"sbc ({address},x)",mask:&[255,0],value:&[225,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_1,constraints:&[],},
Encoding{id:"sep_e2_Immediate",mnemonic:"sep",syntax:"sep #{value}",mask:&[255,0],value:&[226,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"sbc_e3_StackRelative",mnemonic:"sbc",syntax:"sbc {address},s",mask:&[255,0],value:&[227,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_2,constraints:&[],},
Encoding{id:"cpx_e4_Direct",mnemonic:"cpx",syntax:"cpx {address}",mask:&[255,0],value:&[228,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"sbc_e5_Direct",mnemonic:"sbc",syntax:"sbc {address}",mask:&[255,0],value:&[229,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"inc_e6_Direct",mnemonic:"inc",syntax:"inc {address}",mask:&[255,0],value:&[230,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"sbc_e7_DirectIndirectLong",mnemonic:"sbc",syntax:"sbc [{address}]",mask:&[255,0],value:&[231,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_4,constraints:&[],},
Encoding{id:"inx_e8_Implicit",mnemonic:"inx",syntax:"inx",mask:&[255],value:&[232],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"sbc_e9_Immediate_8",mnemonic:"sbc",syntax:"sbc #{value}",mask:&[255,0],value:&[233,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"sbc_e9_Immediate_16",mnemonic:"sbc",syntax:"sbc #{value}",mask:&[255,0,0],value:&[233,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"nop_ea_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[234],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"xba_eb_Implicit",mnemonic:"xba",syntax:"xba",mask:&[255],value:&[235],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"cpx_ec_Absolute",mnemonic:"cpx",syntax:"cpx {address}",mask:&[255,0,0],value:&[236,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_7,constraints:&[],},
Encoding{id:"sbc_ed_Absolute",mnemonic:"sbc",syntax:"sbc {address}",mask:&[255,0,0],value:&[237,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_7,constraints:&[],},
Encoding{id:"inc_ee_Absolute",mnemonic:"inc",syntax:"inc {address}",mask:&[255,0,0],value:&[238,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_7,constraints:&[],},
Encoding{id:"sbc_ef_AbsoluteLong",mnemonic:"sbc",syntax:"sbc {address}",mask:&[255,0,0,0],value:&[239,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_8,constraints:&[],},
Encoding{id:"beq_f0_Relative",mnemonic:"beq",syntax:"beq {target}",mask:&[255,0],value:&[240,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_9,constraints:&[],},
Encoding{id:"sbc_f1_DirectIndirectY",mnemonic:"sbc",syntax:"sbc ({address}),y",mask:&[255,0],value:&[241,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_10,constraints:&[],},
Encoding{id:"sbc_f2_DirectIndirect",mnemonic:"sbc",syntax:"sbc ({address})",mask:&[255,0],value:&[242,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_11,constraints:&[],},
Encoding{id:"sbc_f3_StackRelativeIndirectY",mnemonic:"sbc",syntax:"sbc ({address},s),y",mask:&[255,0],value:&[243,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_12,constraints:&[],},
Encoding{id:"pea_f4_Absolute",mnemonic:"pea",syntax:"pea {address}",mask:&[255,0,0],value:&[244,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_7,constraints:&[],},
Encoding{id:"sbc_f5_DirectX",mnemonic:"sbc",syntax:"sbc {address},x",mask:&[255,0],value:&[245,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_13,constraints:&[],},
Encoding{id:"inc_f6_DirectX",mnemonic:"inc",syntax:"inc {address},x",mask:&[255,0],value:&[246,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_13,constraints:&[],},
Encoding{id:"sbc_f7_DirectIndirectLongY",mnemonic:"sbc",syntax:"sbc [{address}],y",mask:&[255,0],value:&[247,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_14,constraints:&[],},
Encoding{id:"sed_f8_Implicit",mnemonic:"sed",syntax:"sed",mask:&[255],value:&[248],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"sbc_f9_AbsoluteY",mnemonic:"sbc",syntax:"sbc {address},y",mask:&[255,0,0],value:&[249,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_15,constraints:&[],},
Encoding{id:"plx_fa_Implicit",mnemonic:"plx",syntax:"plx",mask:&[255],value:&[250],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"xce_fb_Implicit",mnemonic:"xce",syntax:"xce",mask:&[255],value:&[251],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"jsr_fc_AbsoluteXIndirect",mnemonic:"jsr",syntax:"jsr ({address},x)",mask:&[255,0,0],value:&[252,0,0],flow_control:"indirect_call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_23,constraints:&[],},
Encoding{id:"sbc_fd_AbsoluteX",mnemonic:"sbc",syntax:"sbc {address},x",mask:&[255,0,0],value:&[253,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_16,constraints:&[],},
Encoding{id:"inc_fe_AbsoluteX",mnemonic:"inc",syntax:"inc {address},x",mask:&[255,0,0],value:&[254,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_16,constraints:&[],},
Encoding{id:"sbc_ff_AbsoluteLongX",mnemonic:"sbc",syntax:"sbc {address},x",mask:&[255,0,0,0],value:&[255,0,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_17,constraints:&[],},
];
pub const MAX_OPERANDS: usize = 2;
static ENCODING_IDS: &[(&str,usize)] = &[
("adc_61_DirectXIndirect",100),
("adc_63_StackRelative",102),
("adc_65_Direct",104),
("adc_67_DirectIndirectLong",106),
("adc_69_Immediate_16",109),
("adc_69_Immediate_8",108),
("adc_6d_Absolute",113),
("adc_6f_AbsoluteLong",115),
("adc_71_DirectIndirectY",117),
("adc_72_DirectIndirect",118),
("adc_73_StackRelativeIndirectY",119),
("adc_75_DirectX",121),
("adc_77_DirectIndirectLongY",123),
("adc_79_AbsoluteY",125),
("adc_7d_AbsoluteX",129),
("adc_7f_AbsoluteLongX",131),
("and_21_DirectXIndirect",34),
("and_23_StackRelative",36),
("and_25_Direct",38),
("and_27_DirectIndirectLong",40),
("and_29_Immediate_16",43),
("and_29_Immediate_8",42),
("and_2d_Absolute",47),
("and_2f_AbsoluteLong",49),
("and_31_DirectIndirectY",51),
("and_32_DirectIndirect",52),
("and_33_StackRelativeIndirectY",53),
("and_35_DirectX",55),
("and_37_DirectIndirectLongY",57),
("and_39_AbsoluteY",59),
("and_3d_AbsoluteX",63),
("and_3f_AbsoluteLongX",65),
("asl_06_Direct",6),
("asl_0a_Accumulator",11),
("asl_0e_Absolute",15),
("asl_16_DirectX",23),
("asl_1e_AbsoluteX",31),
("bcc_90_Relative",149),
("bcs_b0_Relative",184),
("beq_f0_Relative",252),
("bit_24_Direct",37),
("bit_2c_Absolute",46),
("bit_34_DirectX",54),
("bit_3c_AbsoluteX",62),
("bit_89_Immediate_16",142),
("bit_89_Immediate_8",141),
("bmi_30_Relative",50),
("bne_d0_Relative",218),
("bpl_10_Relative",17),
("bra_80_Relative",132),
("brk_00_Signature",0),
("brl_82_RelativeLong",134),
("bvc_50_Relative",83),
("bvs_70_Relative",116),
("clc_18_Implicit",25),
("cld_d8_Implicit",226),
("cli_58_Implicit",91),
("clv_b8_Implicit",192),
("cmp_c1_DirectXIndirect",202),
("cmp_c3_StackRelative",204),
("cmp_c5_Direct",206),
("cmp_c7_DirectIndirectLong",208),
("cmp_c9_Immediate_16",211),
("cmp_c9_Immediate_8",210),
("cmp_cd_Absolute",215),
("cmp_cf_AbsoluteLong",217),
("cmp_d1_DirectIndirectY",219),
("cmp_d2_DirectIndirect",220),
("cmp_d3_StackRelativeIndirectY",221),
("cmp_d5_DirectX",223),
("cmp_d7_DirectIndirectLongY",225),
("cmp_d9_AbsoluteY",227),
("cmp_dd_AbsoluteX",231),
("cmp_df_AbsoluteLongX",233),
("cop_02_Signature",2),
("cpx_e0_Immediate_16",235),
("cpx_e0_Immediate_8",234),
("cpx_e4_Direct",239),
("cpx_ec_Absolute",248),
("cpy_c0_Immediate_16",201),
("cpy_c0_Immediate_8",200),
("cpy_c4_Direct",205),
("cpy_cc_Absolute",214),
("dec_3a_Accumulator",60),
("dec_c6_Direct",207),
("dec_ce_Absolute",216),
("dec_d6_DirectX",224),
("dec_de_AbsoluteX",232),
("dex_ca_Implicit",212),
("dey_88_Implicit",140),
("eor_41_DirectXIndirect",67),
("eor_43_StackRelative",69),
("eor_45_Direct",71),
("eor_47_DirectIndirectLong",73),
("eor_49_Immediate_16",76),
("eor_49_Immediate_8",75),
("eor_4d_Absolute",80),
("eor_4f_AbsoluteLong",82),
("eor_51_DirectIndirectY",84),
("eor_52_DirectIndirect",85),
("eor_53_StackRelativeIndirectY",86),
("eor_55_DirectX",88),
("eor_57_DirectIndirectLongY",90),
("eor_59_AbsoluteY",92),
("eor_5d_AbsoluteX",96),
("eor_5f_AbsoluteLongX",98),
("inc_1a_Accumulator",27),
("inc_e6_Direct",241),
("inc_ee_Absolute",250),
("inc_f6_DirectX",258),
("inc_fe_AbsoluteX",266),
("inx_e8_Implicit",243),
("iny_c8_Implicit",209),
("jml_5c_AbsoluteLong",95),
("jml_dc_AbsoluteIndirectLong",230),
("jmp_4c_JmpAbsolute",79),
("jmp_6c_JmpAbsoluteIndirect",112),
("jmp_7c_AbsoluteXIndirect",128),
("jsl_22_AbsoluteLong",35),
("jsr_20_JsrAbsolute",33),
("jsr_fc_AbsoluteXIndirect",264),
("lda_a1_DirectXIndirect",167),
("lda_a3_StackRelative",170),
("lda_a5_Direct",172),
("lda_a7_DirectIndirectLong",174),
("lda_a9_Immediate_16",177),
("lda_a9_Immediate_8",176),
("lda_ad_Absolute",181),
("lda_af_AbsoluteLong",183),
("lda_b1_DirectIndirectY",185),
("lda_b2_DirectIndirect",186),
("lda_b3_StackRelativeIndirectY",187),
("lda_b5_DirectX",189),
("lda_b7_DirectIndirectLongY",191),
("lda_b9_AbsoluteY",193),
("lda_bd_AbsoluteX",197),
("lda_bf_AbsoluteLongX",199),
("ldx_a2_Immediate_16",169),
("ldx_a2_Immediate_8",168),
("ldx_a6_Direct",173),
("ldx_ae_Absolute",182),
("ldx_b6_DirectY",190),
("ldx_be_AbsoluteY",198),
("ldy_a0_Immediate_16",166),
("ldy_a0_Immediate_8",165),
("ldy_a4_Direct",171),
("ldy_ac_Absolute",180),
("ldy_b4_DirectX",188),
("ldy_bc_AbsoluteX",196),
("lsr_46_Direct",72),
("lsr_4a_Accumulator",77),
("lsr_4e_Absolute",81),
("lsr_56_DirectX",89),
("lsr_5e_AbsoluteX",97),
("mvn_54_BlockMove",87),
("mvp_44_BlockMove",70),
("nop_ea_Implicit",246),
("ora_01_DirectXIndirect",1),
("ora_03_StackRelative",3),
("ora_05_Direct",5),
("ora_07_DirectIndirectLong",7),
("ora_09_Immediate_16",10),
("ora_09_Immediate_8",9),
("ora_0d_Absolute",14),
("ora_0f_AbsoluteLong",16),
("ora_11_DirectIndirectY",18),
("ora_12_DirectIndirect",19),
("ora_13_StackRelativeIndirectY",20),
("ora_15_DirectX",22),
("ora_17_DirectIndirectLongY",24),
("ora_19_AbsoluteY",26),
("ora_1d_AbsoluteX",30),
("ora_1f_AbsoluteLongX",32),
("pea_f4_Absolute",256),
("pei_d4_DirectIndirect",222),
("per_62_RelativeLong",101),
("pha_48_Implicit",74),
("phb_8b_Implicit",144),
("phd_0b_Implicit",12),
("phk_4b_Implicit",78),
("php_08_Implicit",8),
("phx_da_Implicit",228),
("phy_5a_Implicit",93),
("pla_68_Implicit",107),
("plb_ab_Implicit",179),
("pld_2b_Implicit",45),
("plp_28_Implicit",41),
("plx_fa_Implicit",262),
("ply_7a_Implicit",126),
("rep_c2_Immediate",203),
("rol_26_Direct",39),
("rol_2a_Accumulator",44),
("rol_2e_Absolute",48),
("rol_36_DirectX",56),
("rol_3e_AbsoluteX",64),
("ror_66_Direct",105),
("ror_6a_Accumulator",110),
("ror_6e_Absolute",114),
("ror_76_DirectX",122),
("ror_7e_AbsoluteX",130),
("rti_40_Rts",66),
("rtl_6b_Implicit",111),
("rts_60_Rts",99),
("sbc_e1_DirectXIndirect",236),
("sbc_e3_StackRelative",238),
("sbc_e5_Direct",240),
("sbc_e7_DirectIndirectLong",242),
("sbc_e9_Immediate_16",245),
("sbc_e9_Immediate_8",244),
("sbc_ed_Absolute",249),
("sbc_ef_AbsoluteLong",251),
("sbc_f1_DirectIndirectY",253),
("sbc_f2_DirectIndirect",254),
("sbc_f3_StackRelativeIndirectY",255),
("sbc_f5_DirectX",257),
("sbc_f7_DirectIndirectLongY",259),
("sbc_f9_AbsoluteY",261),
("sbc_fd_AbsoluteX",265),
("sbc_ff_AbsoluteLongX",267),
("sec_38_Implicit",58),
("sed_f8_Implicit",260),
("sei_78_Implicit",124),
("sep_e2_Immediate",237),
("sta_81_DirectXIndirect",133),
("sta_83_StackRelative",135),
("sta_85_Direct",137),
("sta_87_DirectIndirectLong",139),
("sta_8d_Absolute",146),
("sta_8f_AbsoluteLong",148),
("sta_91_DirectIndirectY",150),
("sta_92_DirectIndirect",151),
("sta_93_StackRelativeIndirectY",152),
("sta_95_DirectX",154),
("sta_97_DirectIndirectLongY",156),
("sta_99_AbsoluteY",158),
("sta_9d_AbsoluteX",162),
("sta_9f_AbsoluteLongX",164),
("stp_db_Implicit",229),
("stx_86_Direct",138),
("stx_8e_Absolute",147),
("stx_96_DirectY",155),
("sty_84_Direct",136),
("sty_8c_Absolute",145),
("sty_94_DirectX",153),
("stz_64_Direct",103),
("stz_74_DirectX",120),
("stz_9c_Absolute",161),
("stz_9e_AbsoluteX",163),
("tax_aa_Implicit",178),
("tay_a8_Implicit",175),
("tcd_5b_Implicit",94),
("tcs_1b_Implicit",28),
("tdc_7b_Implicit",127),
("trb_14_Direct",21),
("trb_1c_Absolute",29),
("tsb_04_Direct",4),
("tsb_0c_Absolute",13),
("tsc_3b_Implicit",61),
("tsx_ba_Implicit",194),
("txa_8a_Implicit",143),
("txs_9a_Implicit",159),
("txy_9b_Implicit",160),
("tya_98_Implicit",157),
("tyx_bb_Implicit",195),
("wai_cb_Implicit",213),
("wdm_42_Signature",68),
("xba_eb_Implicit",247),
("xce_fb_Implicit",263),
];
pub static UNSUPPORTED: &[(&str,&str)] = &[
];
pub const DISPATCH_BYTE: usize = 0;
static ENCODING_FAULTS: &[EncodingFaultPattern] = &[
];
// (instruction bit, zero child/start, one child/count); u32::MAX marks a leaf.
static DECODE_TREE:&[(u32,u32,u32)]=&[
(6,1,44),
(0,2,21),
(1,3,12),
(2,4,9),
(3,5,8),
(4,6,7),
(4294967295,0,5),
(4294967295,5,4),
(4294967295,9,8),
(3,10,11),
(4294967295,17,8),
(4294967295,25,8),
(2,13,18),
(3,14,17),
(4,15,16),
(4294967295,33,5),
(4294967295,38,4),
(4294967295,42,8),
(3,19,20),
(4294967295,50,8),
(4294967295,58,8),
(5,22,33),
(7,23,28),
(1,24,27),
(2,25,26),
(4294967295,66,5),
(4294967295,71,4),
(4294967295,75,8),
(1,29,32),
(2,30,31),
(4294967295,83,5),
(4294967295,88,4),
(4294967295,92,8),
(7,34,39),
(1,35,38),
(2,36,37),
(4294967295,100,5),
(4294967295,105,4),
(4294967295,109,8),
(1,40,43),
(2,41,42),
(4294967295,117,5),
(4294967295,122,4),
(4294967295,126,8),
(5,45,66),
(0,46,55),
(1,47,52),
(2,48,51),
(3,49,50),
(4294967295,134,5),
(4294967295,139,4),
(4294967295,143,8),
(2,53,54),
(4294967295,151,8),
(4294967295,159,8),
(7,56,61),
(1,57,60),
(2,58,59),
(4294967295,167,5),
(4294967295,172,4),
(4294967295,176,8),
(1,62,65),
(2,63,64),
(4294967295,184,5),
(4294967295,189,4),
(4294967295,193,8),
(0,67,76),
(1,68,73),
(2,69,72),
(3,70,71),
(4294967295,201,5),
(4294967295,206,4),
(4294967295,210,8),
(2,74,75),
(4294967295,218,8),
(4294967295,226,8),
(7,77,82),
(1,78,81),
(2,79,80),
(4294967295,234,5),
(4294967295,239,4),
(4294967295,243,8),
(1,83,86),
(2,84,85),
(4294967295,251,5),
(4294967295,256,4),
(4294967295,260,8),
];
static DECODE_CANDIDATES:&[u32]=&[0,33,132,165,166,17,50,149,184,8,25,41,58,140,157,175,192,4,21,37,54,136,153,171,188,13,29,46,62,145,161,180,196,2,35,134,168,169,19,52,151,186,11,27,44,60,143,159,178,194,6,23,39,56,138,155,173,190,15,31,48,64,147,163,182,198,1,9,10,18,26,5,14,22,30,3,7,12,16,20,24,28,32,133,141,142,150,158,137,146,154,162,135,139,144,148,152,156,160,164,34,42,43,51,59,38,47,55,63,36,40,45,49,53,57,61,65,167,176,177,185,193,172,181,189,197,170,174,179,183,187,191,195,199,66,83,200,201,218,74,91,209,226,70,79,87,95,205,214,222,230,68,77,85,93,203,212,220,228,72,81,89,97,207,216,224,232,67,75,76,84,92,71,80,88,96,69,73,78,82,86,90,94,98,202,210,211,219,227,206,215,223,231,204,208,213,217,221,225,229,233,99,116,234,235,252,107,124,243,260,103,112,120,128,239,248,256,264,101,110,118,126,237,246,254,262,105,114,122,130,241,250,258,266,100,108,109,117,125,104,113,121,129,102,106,111,115,119,123,127,131,236,244,245,253,261,240,249,257,265,238,242,247,251,255,259,263,267,];
static DECODE_ORDER:&[u32]=&[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32,33,34,35,36,37,38,39,40,41,42,43,44,45,46,47,48,49,50,51,52,53,54,55,56,57,58,59,60,61,62,63,64,65,66,67,68,69,70,71,72,73,74,75,76,77,78,79,80,81,82,83,84,85,86,87,88,89,90,91,92,93,94,95,96,97,98,99,100,101,102,103,104,105,106,107,108,109,110,111,112,113,114,115,116,117,118,119,120,121,122,123,124,125,126,127,128,129,130,131,132,133,134,135,136,137,138,139,140,141,142,143,144,145,146,147,148,149,150,151,152,153,154,155,156,157,158,159,160,161,162,163,164,165,166,167,168,169,170,171,172,173,174,175,176,177,178,179,180,181,182,183,184,185,186,187,188,189,190,191,192,193,194,195,196,197,198,199,200,201,202,203,204,205,206,207,208,209,210,211,212,213,214,215,216,217,218,219,220,221,222,223,224,225,226,227,228,229,230,231,232,233,234,235,236,237,238,239,240,241,242,243,244,245,246,247,248,249,250,251,252,253,254,255,256,257,258,259,260,261,262,263,264,265,266,267,];
static ASSEMBLY_LITERALS:&[u64]=&[];
const MAX_INSTRUCTION_BYTES:usize=4;
const MAX_SYNTAX_OPERANDS:usize=2;
struct Syntax{pattern:&'static[u8],display:&'static str,parts:&'static[(u32,u32)]}
static SYNTAXES:&[Syntax]=&[
Syntax{pattern:b"brk#\xff\x00",display:"brk #{signature}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"ora(\xff\x00,x)",display:"ora ({address},x)",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"cop#\xff\x00",display:"cop #{signature}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"ora\xff\x00,s",display:"ora {address},s",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"tsb\xff\x00",display:"tsb {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"ora\xff\x00",display:"ora {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"asl\xff\x00",display:"asl {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"ora[\xff\x00]",display:"ora [{address}]",parts:&[(0,5),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"php",display:"php",parts:&[(0,3),]},
Syntax{pattern:b"ora#\xff\x00",display:"ora #{value}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"asla",display:"asl a",parts:&[(0,5),]},
Syntax{pattern:b"phd",display:"phd",parts:&[(0,3),]},
Syntax{pattern:b"bpl\xff\x00",display:"bpl {target}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"ora(\xff\x00),y",display:"ora ({address}),y",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"ora(\xff\x00)",display:"ora ({address})",parts:&[(0,5),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"ora(\xff\x00,s),y",display:"ora ({address},s),y",parts:&[(0,5),(0,u32::MAX),(14,19),]},
Syntax{pattern:b"trb\xff\x00",display:"trb {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"ora\xff\x00,x",display:"ora {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"asl\xff\x00,x",display:"asl {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"ora[\xff\x00],y",display:"ora [{address}],y",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"clc",display:"clc",parts:&[(0,3),]},
Syntax{pattern:b"ora\xff\x00,y",display:"ora {address},y",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"inca",display:"inc a",parts:&[(0,5),]},
Syntax{pattern:b"tcs",display:"tcs",parts:&[(0,3),]},
Syntax{pattern:b"jsr\xff\x00",display:"jsr {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"and(\xff\x00,x)",display:"and ({address},x)",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"jsl\xff\x00",display:"jsl {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"and\xff\x00,s",display:"and {address},s",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"bit\xff\x00",display:"bit {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"and\xff\x00",display:"and {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"rol\xff\x00",display:"rol {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"and[\xff\x00]",display:"and [{address}]",parts:&[(0,5),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"plp",display:"plp",parts:&[(0,3),]},
Syntax{pattern:b"and#\xff\x00",display:"and #{value}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"rola",display:"rol a",parts:&[(0,5),]},
Syntax{pattern:b"pld",display:"pld",parts:&[(0,3),]},
Syntax{pattern:b"bmi\xff\x00",display:"bmi {target}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"and(\xff\x00),y",display:"and ({address}),y",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"and(\xff\x00)",display:"and ({address})",parts:&[(0,5),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"and(\xff\x00,s),y",display:"and ({address},s),y",parts:&[(0,5),(0,u32::MAX),(14,19),]},
Syntax{pattern:b"bit\xff\x00,x",display:"bit {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"and\xff\x00,x",display:"and {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"rol\xff\x00,x",display:"rol {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"and[\xff\x00],y",display:"and [{address}],y",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"sec",display:"sec",parts:&[(0,3),]},
Syntax{pattern:b"and\xff\x00,y",display:"and {address},y",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"deca",display:"dec a",parts:&[(0,5),]},
Syntax{pattern:b"tsc",display:"tsc",parts:&[(0,3),]},
Syntax{pattern:b"rti",display:"rti",parts:&[(0,3),]},
Syntax{pattern:b"eor(\xff\x00,x)",display:"eor ({address},x)",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"wdm#\xff\x00",display:"wdm #{signature}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"eor\xff\x00,s",display:"eor {address},s",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"mvp#\xff\x00,#\xff\x01",display:"mvp #{source},#{destination}",parts:&[(0,5),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"eor\xff\x00",display:"eor {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"lsr\xff\x00",display:"lsr {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"eor[\xff\x00]",display:"eor [{address}]",parts:&[(0,5),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"pha",display:"pha",parts:&[(0,3),]},
Syntax{pattern:b"eor#\xff\x00",display:"eor #{value}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"lsra",display:"lsr a",parts:&[(0,5),]},
Syntax{pattern:b"phk",display:"phk",parts:&[(0,3),]},
Syntax{pattern:b"jmp\xff\x00",display:"jmp {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"bvc\xff\x00",display:"bvc {target}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"eor(\xff\x00),y",display:"eor ({address}),y",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"eor(\xff\x00)",display:"eor ({address})",parts:&[(0,5),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"eor(\xff\x00,s),y",display:"eor ({address},s),y",parts:&[(0,5),(0,u32::MAX),(14,19),]},
Syntax{pattern:b"mvn#\xff\x00,#\xff\x01",display:"mvn #{source},#{destination}",parts:&[(0,5),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"eor\xff\x00,x",display:"eor {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"lsr\xff\x00,x",display:"lsr {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"eor[\xff\x00],y",display:"eor [{address}],y",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"cli",display:"cli",parts:&[(0,3),]},
Syntax{pattern:b"eor\xff\x00,y",display:"eor {address},y",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"phy",display:"phy",parts:&[(0,3),]},
Syntax{pattern:b"tcd",display:"tcd",parts:&[(0,3),]},
Syntax{pattern:b"jml\xff\x00",display:"jml {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"rts",display:"rts",parts:&[(0,3),]},
Syntax{pattern:b"adc(\xff\x00,x)",display:"adc ({address},x)",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"per\xff\x00",display:"per {target}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"adc\xff\x00,s",display:"adc {address},s",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"stz\xff\x00",display:"stz {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"adc\xff\x00",display:"adc {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"ror\xff\x00",display:"ror {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"adc[\xff\x00]",display:"adc [{address}]",parts:&[(0,5),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"pla",display:"pla",parts:&[(0,3),]},
Syntax{pattern:b"adc#\xff\x00",display:"adc #{value}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"rora",display:"ror a",parts:&[(0,5),]},
Syntax{pattern:b"rtl",display:"rtl",parts:&[(0,3),]},
Syntax{pattern:b"jmp(\xff\x00)",display:"jmp ({address})",parts:&[(0,5),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"bvs\xff\x00",display:"bvs {target}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"adc(\xff\x00),y",display:"adc ({address}),y",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"adc(\xff\x00)",display:"adc ({address})",parts:&[(0,5),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"adc(\xff\x00,s),y",display:"adc ({address},s),y",parts:&[(0,5),(0,u32::MAX),(14,19),]},
Syntax{pattern:b"stz\xff\x00,x",display:"stz {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"adc\xff\x00,x",display:"adc {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"ror\xff\x00,x",display:"ror {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"adc[\xff\x00],y",display:"adc [{address}],y",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"sei",display:"sei",parts:&[(0,3),]},
Syntax{pattern:b"adc\xff\x00,y",display:"adc {address},y",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"ply",display:"ply",parts:&[(0,3),]},
Syntax{pattern:b"tdc",display:"tdc",parts:&[(0,3),]},
Syntax{pattern:b"jmp(\xff\x00,x)",display:"jmp ({address},x)",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"bra\xff\x00",display:"bra {target}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"sta(\xff\x00,x)",display:"sta ({address},x)",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"brl\xff\x00",display:"brl {target}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"sta\xff\x00,s",display:"sta {address},s",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"sty\xff\x00",display:"sty {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"sta\xff\x00",display:"sta {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"stx\xff\x00",display:"stx {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"sta[\xff\x00]",display:"sta [{address}]",parts:&[(0,5),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"dey",display:"dey",parts:&[(0,3),]},
Syntax{pattern:b"bit#\xff\x00",display:"bit #{value}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"txa",display:"txa",parts:&[(0,3),]},
Syntax{pattern:b"phb",display:"phb",parts:&[(0,3),]},
Syntax{pattern:b"bcc\xff\x00",display:"bcc {target}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"sta(\xff\x00),y",display:"sta ({address}),y",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"sta(\xff\x00)",display:"sta ({address})",parts:&[(0,5),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"sta(\xff\x00,s),y",display:"sta ({address},s),y",parts:&[(0,5),(0,u32::MAX),(14,19),]},
Syntax{pattern:b"sty\xff\x00,x",display:"sty {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"sta\xff\x00,x",display:"sta {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"stx\xff\x00,y",display:"stx {address},y",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"sta[\xff\x00],y",display:"sta [{address}],y",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"tya",display:"tya",parts:&[(0,3),]},
Syntax{pattern:b"sta\xff\x00,y",display:"sta {address},y",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"txs",display:"txs",parts:&[(0,3),]},
Syntax{pattern:b"txy",display:"txy",parts:&[(0,3),]},
Syntax{pattern:b"ldy#\xff\x00",display:"ldy #{value}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"lda(\xff\x00,x)",display:"lda ({address},x)",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"ldx#\xff\x00",display:"ldx #{value}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"lda\xff\x00,s",display:"lda {address},s",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"ldy\xff\x00",display:"ldy {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"lda\xff\x00",display:"lda {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"ldx\xff\x00",display:"ldx {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"lda[\xff\x00]",display:"lda [{address}]",parts:&[(0,5),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"tay",display:"tay",parts:&[(0,3),]},
Syntax{pattern:b"lda#\xff\x00",display:"lda #{value}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"tax",display:"tax",parts:&[(0,3),]},
Syntax{pattern:b"plb",display:"plb",parts:&[(0,3),]},
Syntax{pattern:b"bcs\xff\x00",display:"bcs {target}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"lda(\xff\x00),y",display:"lda ({address}),y",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"lda(\xff\x00)",display:"lda ({address})",parts:&[(0,5),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"lda(\xff\x00,s),y",display:"lda ({address},s),y",parts:&[(0,5),(0,u32::MAX),(14,19),]},
Syntax{pattern:b"ldy\xff\x00,x",display:"ldy {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"lda\xff\x00,x",display:"lda {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"ldx\xff\x00,y",display:"ldx {address},y",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"lda[\xff\x00],y",display:"lda [{address}],y",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"clv",display:"clv",parts:&[(0,3),]},
Syntax{pattern:b"lda\xff\x00,y",display:"lda {address},y",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"tsx",display:"tsx",parts:&[(0,3),]},
Syntax{pattern:b"tyx",display:"tyx",parts:&[(0,3),]},
Syntax{pattern:b"cpy#\xff\x00",display:"cpy #{value}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"cmp(\xff\x00,x)",display:"cmp ({address},x)",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"rep#\xff\x00",display:"rep #{value}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"cmp\xff\x00,s",display:"cmp {address},s",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"cpy\xff\x00",display:"cpy {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"cmp\xff\x00",display:"cmp {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"dec\xff\x00",display:"dec {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"cmp[\xff\x00]",display:"cmp [{address}]",parts:&[(0,5),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"iny",display:"iny",parts:&[(0,3),]},
Syntax{pattern:b"cmp#\xff\x00",display:"cmp #{value}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"dex",display:"dex",parts:&[(0,3),]},
Syntax{pattern:b"wai",display:"wai",parts:&[(0,3),]},
Syntax{pattern:b"bne\xff\x00",display:"bne {target}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"cmp(\xff\x00),y",display:"cmp ({address}),y",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"cmp(\xff\x00)",display:"cmp ({address})",parts:&[(0,5),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"cmp(\xff\x00,s),y",display:"cmp ({address},s),y",parts:&[(0,5),(0,u32::MAX),(14,19),]},
Syntax{pattern:b"pei(\xff\x00)",display:"pei ({address})",parts:&[(0,5),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"cmp\xff\x00,x",display:"cmp {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"dec\xff\x00,x",display:"dec {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"cmp[\xff\x00],y",display:"cmp [{address}],y",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"cld",display:"cld",parts:&[(0,3),]},
Syntax{pattern:b"cmp\xff\x00,y",display:"cmp {address},y",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"phx",display:"phx",parts:&[(0,3),]},
Syntax{pattern:b"stp",display:"stp",parts:&[(0,3),]},
Syntax{pattern:b"jml[\xff\x00]",display:"jml [{address}]",parts:&[(0,5),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"cpx#\xff\x00",display:"cpx #{value}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"sbc(\xff\x00,x)",display:"sbc ({address},x)",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"sep#\xff\x00",display:"sep #{value}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"sbc\xff\x00,s",display:"sbc {address},s",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"cpx\xff\x00",display:"cpx {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"sbc\xff\x00",display:"sbc {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"inc\xff\x00",display:"inc {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"sbc[\xff\x00]",display:"sbc [{address}]",parts:&[(0,5),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"inx",display:"inx",parts:&[(0,3),]},
Syntax{pattern:b"sbc#\xff\x00",display:"sbc #{value}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"nop",display:"nop",parts:&[(0,3),]},
Syntax{pattern:b"xba",display:"xba",parts:&[(0,3),]},
Syntax{pattern:b"beq\xff\x00",display:"beq {target}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"sbc(\xff\x00),y",display:"sbc ({address}),y",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"sbc(\xff\x00)",display:"sbc ({address})",parts:&[(0,5),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"sbc(\xff\x00,s),y",display:"sbc ({address},s),y",parts:&[(0,5),(0,u32::MAX),(14,19),]},
Syntax{pattern:b"pea\xff\x00",display:"pea {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"sbc\xff\x00,x",display:"sbc {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"inc\xff\x00,x",display:"inc {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"sbc[\xff\x00],y",display:"sbc [{address}],y",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"sed",display:"sed",parts:&[(0,3),]},
Syntax{pattern:b"sbc\xff\x00,y",display:"sbc {address},y",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"plx",display:"plx",parts:&[(0,3),]},
Syntax{pattern:b"xce",display:"xce",parts:&[(0,3),]},
Syntax{pattern:b"jsr(\xff\x00,x)",display:"jsr ({address},x)",parts:&[(0,5),(0,u32::MAX),(14,17),]},
];
static SYNTAX_INDEX:&[u32]=&[0,1,2,3,4,5,6,7,8,9,9,10,11,4,5,6,5,12,13,14,15,16,17,18,19,20,21,22,23,16,17,18,17,24,25,26,27,28,29,30,31,32,33,33,34,35,28,29,30,29,36,37,38,39,40,41,42,43,44,45,46,47,40,41,42,41,48,49,50,51,52,53,54,55,56,57,57,58,59,60,53,54,53,61,62,63,64,65,66,67,68,69,70,71,72,73,66,67,66,74,75,76,77,78,79,80,81,82,83,83,84,85,86,79,80,79,87,88,89,90,91,92,93,94,95,96,97,98,99,92,93,92,100,101,102,103,104,105,106,107,108,109,109,110,111,104,105,106,105,112,113,114,115,116,117,118,119,120,121,122,123,78,117,91,117,124,124,125,126,126,127,128,129,130,131,132,133,133,134,135,128,129,130,129,136,137,138,139,140,141,142,143,144,145,146,147,140,141,142,141,148,148,149,150,151,152,153,154,155,156,157,157,158,159,152,153,154,153,160,161,162,163,164,165,166,167,168,169,170,171,172,165,166,165,173,173,174,175,176,177,178,179,180,181,182,182,183,184,177,178,179,178,185,186,187,188,189,190,191,192,193,194,195,196,197,190,191,190,];
static MNEMONICS: &[(&str,&[u32],&[u32])] = &[
("adc",&[100,102,104,106,108,109,113,115,117,118,119,121,123,125,129,131,],&[100,102,104,106,108,117,118,119,121,123,109,113,125,129,115,131,]),
("and",&[34,36,38,40,42,43,47,49,51,52,53,55,57,59,63,65,],&[34,36,38,40,42,51,52,53,55,57,43,47,59,63,49,65,]),
("asl",&[6,11,15,23,31,],&[11,6,23,15,31,]),
("bcc",&[149,],&[]),
("bcs",&[184,],&[]),
("beq",&[252,],&[]),
("bit",&[37,46,54,62,141,142,],&[37,54,141,46,62,142,]),
("bmi",&[50,],&[]),
("bne",&[218,],&[]),
("bpl",&[17,],&[]),
("bra",&[132,],&[]),
("brk",&[0,],&[]),
("brl",&[134,],&[]),
("bvc",&[83,],&[]),
("bvs",&[116,],&[]),
("clc",&[25,],&[]),
("cld",&[226,],&[]),
("cli",&[91,],&[]),
("clv",&[192,],&[]),
("cmp",&[202,204,206,208,210,211,215,217,219,220,221,223,225,227,231,233,],&[202,204,206,208,210,219,220,221,223,225,211,215,227,231,217,233,]),
("cop",&[2,],&[]),
("cpx",&[234,235,239,248,],&[234,239,235,248,]),
("cpy",&[200,201,205,214,],&[200,205,201,214,]),
("dec",&[60,207,216,224,232,],&[60,207,224,216,232,]),
("dex",&[212,],&[]),
("dey",&[140,],&[]),
("eor",&[67,69,71,73,75,76,80,82,84,85,86,88,90,92,96,98,],&[67,69,71,73,75,84,85,86,88,90,76,80,92,96,82,98,]),
("inc",&[27,241,250,258,266,],&[27,241,258,250,266,]),
("inx",&[243,],&[]),
("iny",&[209,],&[]),
("jml",&[95,230,],&[230,95,]),
("jmp",&[79,112,128,],&[]),
("jsl",&[35,],&[]),
("jsr",&[33,264,],&[]),
("lda",&[167,170,172,174,176,177,181,183,185,186,187,189,191,193,197,199,],&[167,170,172,174,176,185,186,187,189,191,177,181,193,197,183,199,]),
("ldx",&[168,169,173,182,190,198,],&[168,173,190,169,182,198,]),
("ldy",&[165,166,171,180,188,196,],&[165,171,188,166,180,196,]),
("lsr",&[72,77,81,89,97,],&[77,72,89,81,97,]),
("mvn",&[87,],&[]),
("mvp",&[70,],&[]),
("nop",&[246,],&[]),
("ora",&[1,3,5,7,9,10,14,16,18,19,20,22,24,26,30,32,],&[1,3,5,7,9,18,19,20,22,24,10,14,26,30,16,32,]),
("pea",&[256,],&[]),
("pei",&[222,],&[]),
("per",&[101,],&[]),
("pha",&[74,],&[]),
("phb",&[144,],&[]),
("phd",&[12,],&[]),
("phk",&[78,],&[]),
("php",&[8,],&[]),
("phx",&[228,],&[]),
("phy",&[93,],&[]),
("pla",&[107,],&[]),
("plb",&[179,],&[]),
("pld",&[45,],&[]),
("plp",&[41,],&[]),
("plx",&[262,],&[]),
("ply",&[126,],&[]),
("rep",&[203,],&[]),
("rol",&[39,44,48,56,64,],&[44,39,56,48,64,]),
("ror",&[105,110,114,122,130,],&[110,105,122,114,130,]),
("rti",&[66,],&[]),
("rtl",&[111,],&[]),
("rts",&[99,],&[]),
("sbc",&[236,238,240,242,244,245,249,251,253,254,255,257,259,261,265,267,],&[236,238,240,242,244,253,254,255,257,259,245,249,261,265,251,267,]),
("sec",&[58,],&[]),
("sed",&[260,],&[]),
("sei",&[124,],&[]),
("sep",&[237,],&[]),
("sta",&[133,135,137,139,146,148,150,151,152,154,156,158,162,164,],&[133,135,137,139,150,151,152,154,156,146,158,162,148,164,]),
("stp",&[229,],&[]),
("stx",&[138,147,155,],&[138,155,147,]),
("sty",&[136,145,153,],&[136,153,145,]),
("stz",&[103,120,161,163,],&[]),
("tax",&[178,],&[]),
("tay",&[175,],&[]),
("tcd",&[94,],&[]),
("tcs",&[28,],&[]),
("tdc",&[127,],&[]),
("trb",&[21,29,],&[]),
("tsb",&[4,13,],&[]),
("tsc",&[61,],&[]),
("tsx",&[194,],&[]),
("txa",&[143,],&[]),
("txs",&[159,],&[]),
("txy",&[160,],&[]),
("tya",&[157,],&[]),
("tyx",&[195,],&[]),
("wai",&[213,],&[]),
("wdm",&[68,],&[]),
("xba",&[247,],&[]),
("xce",&[263,],&[]),
];
static DYNAMIC_MNEMONICS:&[u32]=&[];
static DYNAMIC_MNEMONICS_SHORTEST:&[u32]=&[];
pub static FEATURE_SETS: &[(&str,&[&str])] = &[
("emulation",&["accumulator8","index8",]),
("m16x16",&["accumulator16","index16",]),
("m16x8",&["accumulator16","index8",]),
("m8x16",&["accumulator8","index16",]),
("m8x8",&["accumulator8","index8",]),
];
static PROGRAM_ADDRESS_WIDTHS: &[(&str,u8)] = &[
];


#[derive(Clone, Debug)]
pub struct Decoded {
    pub encoding_index: usize,
    pub values: [i128;MAX_OPERANDS],
    pub length: usize,
    source_bytes: [u8; MAX_INSTRUCTION_BYTES],
    // __MKASM_DECODED_FIELDS__
    program_address_width: u8,
    program_address_feature: Option<&'static str>,
}
impl Decoded {
    pub(crate) fn from_parts(encoding_index: usize, values: [i128; MAX_OPERANDS], bytes: &[u8]) -> Self {
        let mut source_bytes = [0; MAX_INSTRUCTION_BYTES];
        source_bytes[..bytes.len()].copy_from_slice(bytes);
        Self { encoding_index, values, length: bytes.len(), source_bytes,
            // __MKASM_DECODED_INIT__
            program_address_width: 0, program_address_feature: None }
    }
    /// Construct a decoded view of one exact encoded form.
    pub fn from_encoding(encoding_index: usize, operands: &[i128]) -> Result<Self, Error> {
        let mut bytes = [0; MAX_INSTRUCTION_BYTES];
        let length = encode_into(encoding_index, operands, &mut bytes)?;
        let bytes = &bytes[..length];
        let values = decode_values(&ENCODINGS[encoding_index], bytes).ok_or(Error::Operand)?;
        Ok(Self::from_parts(encoding_index, values, bytes))
    }
    /// Original input bytes, including unmodeled fields, before any operand edits.
    pub fn source_bytes(&self) -> &[u8] { &self.source_bytes[..self.length] }
    /// Zero when the selected decode features do not determine the code address width.
    pub fn program_address_width(&self) -> u8 { self.program_address_width }
    /// Identifies the feature that selected the code address width, when unique.
    pub fn program_address_feature(&self) -> Option<&'static str> { self.program_address_feature }
    pub fn encoding(&self) -> &'static Encoding { &ENCODINGS[self.encoding_index] }
    pub fn operands(&self) -> impl Iterator<Item=(&'static Operand,i128)> + '_ {
        self.encoding().operands.iter().zip(self.values.iter().copied())
    }
    pub fn operand(&self,name:&str) -> Option<i128> { self.operands().find(|(o,_)|o.name==name).map(|(_,v)|v) }
    pub fn branch_target(&self,address:u64) -> Option<u64> {
        let mask=self.branch_target_mask();
        if let Some(target)=self.encoding().fixed_target{return Some(target&mask);}
        if !matches!(self.encoding().flow_control,"branch"|"call"|"conditional_call"|"conditional-call"|"conditional_branch"|"conditional-branch"|"unconditional_branch"|"unconditional-branch"|"loop"){return None;}
        self.operands().find(|(o,_)|o.relative).map(|(o,v)|relative_target(o,v,address))
            .or_else(||self.operands().find(|(o,_)|o.kind=="address").map(|(_,v)|v as u64)).map(|target|target&mask)
    }
    fn branch_target_mask(&self) -> u64 {
        let encoding = self.encoding().target_mask;
        let encoding_mask = if encoding == 0 { u64::MAX } else { encoding };
        if self.program_address_width == 0 { return encoding_mask; }
        encoding_mask & mask(u32::from(self.program_address_width))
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
fn features(e:&Encoding,active:Option<&[&str]>)->bool{
    match active { Some(a) => e.features.iter().all(|f|a.contains(f)), None => !e.explicit_profile }
}
fn program_address_context(active: Option<&[&str]>) -> (u8, Option<&'static str>) {
    let Some(active) = active else { return (0, None); };
    let mut selected = (0, None);
    for &(feature, width) in PROGRAM_ADDRESS_WIDTHS {
        if !active.contains(&feature) { continue; }
        match selected.0 {
            0 => selected = (width, Some(feature)),
            previous if previous == width => selected.1 = None,
            _ => return (0, None),
        }
    }
    selected
}
fn program_address_width(active: Option<&[&str]>) -> u8 {
    program_address_context(active).0
}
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
    let mut short = false;
    for pattern in ENCODING_FAULTS {
        if !pattern.feature.is_empty() && !active.is_some_and(|features| features.contains(&pattern.feature)) {
            continue;
        }
        if src.iter().zip(pattern.mask).zip(pattern.value).any(|((&byte, &mask), &value)| byte & mask != value) {
            continue;
        }
        if src.len() >= pattern.mask.len() {
            return Err(Error::InvalidEncoding(pattern.fault));
        }
        short = true;
    }
    if src.len()<=DISPATCH_BYTE{
        return Err(if short || ENCODINGS.iter().any(|e|!e.assembly_only&&features(e,active)&&src.iter().zip(e.mask).zip(e.value).all(|((&s,&m),&v)|s&m==v)){Error::Truncated}else{Error::Unknown});
    }
    let candidates=decode_candidates(src);
    for &index in candidates{let i=index as usize;let e=&ENCODINGS[i];if !features(e,active){continue;}
        if src.iter().zip(e.mask).zip(e.value).any(|((&s,&m),&v)|s&m!=v){continue;}
        if src.len()<e.mask.len(){short=true;continue;}
        if let Some(values)=decode_values(e,src){
            let mut result = Decoded::from_parts(i,values,&src[..e.mask.len()]);
            (result.program_address_width, result.program_address_feature) = program_address_context(active);
            return Ok(result);
        }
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
    parse_operand_at_position(o,s,address,o.position())
}
fn parse_profile_operand(e:&Encoding,o:&Operand,s:&str,address:u64,width:u8)->Option<i128>{
    parse_operand_at_position(o,s,address,program_operand_position(e,o,width))
}
fn parse_operand_at_position(o:&Operand,s:&str,address:u64,position:Position)->Option<i128>{
    // __MKASM_PARSE_INDEX__
    let names=OPERAND_NAMES[o.name_index as usize];
    if let Ok(i)=names.binary_search_by(|(name,_)|name.cmp(&s)){return Some(operand_number(o,names[i].1)?*o.scale+o.bias);}
    let s=if o.kind=="register"{if !o.names.is_empty(){return None;}&s[normalized_prefix(o.prefix,s)?..]}else{s};let mut value=integer(s)?;
    if o.kind=="address"&&!o.relative&&(o.signed||width(o)==0)&&value>=(1i128<<63)&&value<=u64::MAX as i128{value=value as u64 as i64 as i128;}
    if !o.relative&&o.input_signed_bits>0{if o.signed&&value>=(1i128<<(o.input_signed_bits-1))&&value<(1i128<<o.input_signed_bits){value-=1i128<<o.input_signed_bits;}else if !o.signed&&value<0&&value>=-(1i128<<(o.input_signed_bits-1)){value+=1i128<<o.input_signed_bits;}}
    if o.relative{let (_,_,wrap)=position.base(address)?;if wrap>0&&wrap<64&&value<0&&value>=-(1i128<<(wrap-1)){value&=mask(wrap) as i128;}if value<i64::MIN as i128||value>u64::MAX as i128{return None;}value=position.value_for_target(address,value as u64)?;}Some(value)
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
fn parse_prepared_iterative(index:usize,text:&str,address:u64,program_width:u8)->Option<[i128;MAX_OPERANDS]>{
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
      if let Some(value)=parse_profile_operand(e,o,input,address,program_width){if previous.is_none_or(|old|old==value){parsed[operand]=Some(value);break;}}
     }else{
     syntax_candidate_ends(o,input,next,|end|{
      if !ready{if retry==Some(end){ready=true;}return false;}
      let Some(value)=parse_profile_operand(e,o,&input[..end],address,program_width)else{return false;};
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
fn parse_prepared_syntax(index:usize,text:&str,address:u64,program_width:u8)->Option<[i128;MAX_OPERANDS]>{
 let e=&ENCODINGS[index];
 // Short forms have too little recursion to amortize an explicit frame stack.
 // Keep their small matcher, and reserve iterative backtracking for long forms.
 if e.operands.len()>2||SYNTAXES[SYNTAX_INDEX[index] as usize].pattern.len()>32{return parse_prepared_iterative(index,text,address,program_width);}
 let mut parsed=[None;MAX_OPERANDS];
 if !match_syntax(index,text,&mut parsed,&|o,token|parse_profile_operand(e,o,token,address,program_width),&|old,new|(*old==new).then_some(new)){return None;}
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
 let program_width=program_address_width(active);let mut bytes=[0;MAX_INSTRUCTION_BYTES];let literals=assembly_literal_mask(prepared);let named=mnemonic_candidates(text,false);let mut feature_cache=assembly_feature_cache(named.len()+DYNAMIC_MNEMONICS.len(),active);
 for &i in named.iter().chain(DYNAMIC_MNEMONICS){let i=i as usize;let e=&ENCODINGS[i];if !assembly_literal_matches(i,literals)||!assembly_features(e,active,&mut feature_cache){continue;}
  if let Some(values)=parse_prepared_syntax(i,prepared,address,program_width){if let Ok(n)=encode_into(i,&values[..e.operands.len()],&mut bytes){found(i,&values[..e.operands.len()],&bytes[..n]);}}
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
  syntax_input_into(text,&mut self.input);let program_width=program_address_width(active);let mut best=[0;MAX_INSTRUCTION_BYTES];let mut length=None;let literals=assembly_literal_mask(&self.input);let named=mnemonic_candidates(text,true);let mut feature_cache=assembly_feature_cache(named.len()+DYNAMIC_MNEMONICS.len(),active);
  let dynamic=if DYNAMIC_MNEMONICS_SHORTEST.is_empty(){DYNAMIC_MNEMONICS}else{DYNAMIC_MNEMONICS_SHORTEST};
  // Each group is stable by length. The first legal form is its shortest;
  // dynamic mnemonics can replace a named form only with a shorter encoding.
  for candidates in [named,dynamic]{for &i in candidates{let i=i as usize;let e=&ENCODINGS[i];
   if length.is_some_and(|n|e.value.len()>=n){break;}
   if !assembly_literal_matches(i,literals)||!assembly_features(e,active,&mut feature_cache){continue;}
   if let Some(values)=parse_prepared_syntax(i,&self.input,address,program_width){
    // encode_into validates before writing, so rejected shorter forms retain best.
    if let Ok(n)=encode_into(i,&values[..e.operands.len()],&mut best){length=Some(n);break;}
   }
  }}
  let n=length.ok_or(Error::Syntax)?;if output.len()<n{return Err(Error::BufferTooSmall);}output[..n].copy_from_slice(&best[..n]);Ok(n)
 }
}

/// A compiled instruction template. $name binds an operand, _ is a wildcard.
#[derive(Clone,Debug)]
pub struct Template { patterns: Vec<(usize,Vec<Binding>)>, address:u64, program_width:u8 }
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
        let program_width=program_address_width(active);let named=mnemonic_candidates(text,false);
        for &i in named.iter().chain(DYNAMIC_MNEMONICS){let i=i as usize;let e=&ENCODINGS[i];if !features(e,active){continue;}let adjusted=native_dollars.then(||syntax_input(&template_text(Some(e),text,address)));let text=adjusted.as_deref().unwrap_or(&prepared);
         let defaults=e.operands.iter().map(|o|(o.implicit||o.optional).then_some(Binding::Fixed(0))).collect();
         if let Some(values)=syntax_values(i,&text,defaults,|o,token|{
          if token=="\x03"{Some(Binding::Any)}else if let Some(hole)=token.strip_prefix("${").and_then(|s|s.strip_suffix('}')){capture_binding(o,hole)}else{parse_profile_operand(e,o,token,address,program_width).map(Binding::Fixed)}
         }){patterns.push((i,values));}
        }if patterns.is_empty(){Err(Error::Syntax)}else{Ok(Self{patterns,address,program_width})}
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
            let d=Decoded::from_parts(index,all,ENCODINGS[index].value);
            let text=d.format(0x1234);
            for input in [text.clone(),format!("{text}invalidsuffix"),format!("{text}π"),text[..text.char_indices().last().map_or(0,|(i,_)|i)].to_owned()]{
                let prepared=syntax_input(&input);
                let expected=reference(index,&prepared,0x1234);
                assert_eq!(parse_prepared_syntax(index,&prepared,0x1234,0),expected,"{} {seed} {input:?}",d.encoding().id);
                assert_eq!(parse_prepared_iterative(index,&prepared,0x1234,0),expected,"iterative {} {seed} {input:?}",d.encoding().id);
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
            let text=Decoded::from_parts(i,{let mut v=[0;MAX_OPERANDS];v[..values.len()].copy_from_slice(&values);v},&bytes).format(0x1000);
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
    else if o.relative{
        let target = if d.program_address_width() == 0 { relative_target(o,value,address) }
            else { reference_position(d,o).target(address,value).ok_or(fmt::Error)? };
        number_text::hex(out,target)
    }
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
        if capture{let mut domain=o.domain();domain.exact&=d.encoding().constraints.is_empty();out.operands.push(OperandSpan{start,end:out.text.len(),encoding:d.encoding().id,instruction_index:0,operand_index:i,name:o.name,class:o.class,kind:o.kind,value,position:reference_position(d,o),domain});}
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
        if from!=to{for(i,o)in self.encoding().operands.iter().enumerate(){if o.relative{let position=reference_position(self,o);let target=position.target(from,self.values[i]).ok_or(Error::Operand)?;next.values[i]=position.value_for_target(to,target).ok_or(Error::Operand)?;}}}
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
        Ok(Self{patterns:vec![(i,e.operands.iter().map(|o|if o.implicit{Binding::Fixed(0)}else{Binding::Hole(o.name.to_owned())}).collect())],address,program_width:0})
    }
    pub fn encodings(&self)->Vec<&'static str>{self.patterns.iter().map(|(i,_)|ENCODINGS[*i].id).collect()}
    pub fn holes(&self)->Vec<Hole>{
        let mut holes:Vec<Hole>=Vec::new();
        for(i,bindings)in &self.patterns{let e=&ENCODINGS[*i];for(o,b,fixed)in e.operands.iter().zip(bindings).flat_map(|(o,b)|{let fixed=b.atoms().find_map(|atom|if let Binding::Fixed(value)=atom{Some(*value)}else{None});b.atoms().map(move |atom|(o,atom,fixed))}){if let Binding::Hole(name)=b{
            let index=if let Some(index)=holes.iter().position(|h|h.name==*name){index}else{holes.push(Hole{name:name.clone(),domains:Vec::new()});holes.len()-1};
            let mut domain=fixed.map_or_else(||o.domain(),|value|Domain::new(value,value,1,true));domain.exact&=e.constraints.is_empty();
            let d=HoleDomain{encoding:e.id,operand:o.name,class:o.class,kind:o.kind,domain,position:program_operand_position(e,o,self.program_width)};if !holes[index].domains.contains(&d){holes[index].domains.push(d);}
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
                let d=Decoded::from_parts(index,{let mut all=[0;MAX_OPERANDS];all[..values.len()].copy_from_slice(&values);all},&bytes);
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
fn reference_target(d: &Decoded, o: &Operand, value: i128, address: u64) -> u64 {
    let target = if o.relative {
        relative_target(o, value, address)
    } else {
        value as u64
    };
    if reference_kind(d.encoding(), o) == AddressReferenceKind::Branch {
        target & d.branch_target_mask()
    } else {
        target
    }
}
fn reference_position(d: &Decoded, o: &Operand) -> Position {
    program_operand_position(d.encoding(), o, d.program_address_width())
}
fn program_operand_position(e: &Encoding, o: &Operand, program_width: u8) -> Position {
    let mut position = o.position();
    let width = u32::from(program_width);
    if width != 0 && reference_kind(e, o) == AddressReferenceKind::Branch {
        if let Position::Relative { wrap_bits, low_wrap_bits, .. } = &mut position {
            if *wrap_bits == 0 || *wrap_bits > width {
                *wrap_bits = width;
            }
            *low_wrap_bits = (*low_wrap_bits).min(width);
        }
    }
    position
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
                position: reference_position(self, o),
                domain: o.domain(),
                target: reference_target(self, o, self.values[i], address),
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
            && target & !self.branch_target_mask() != 0
        {
            return Err(Error::Operand);
        }
        let mut next = self.clone();
        next.values[operand_index] = if o.relative {
            reference_position(self, o)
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
        if reference_target(&next, o, values[operand_index], address) != target {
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
                &next,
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
