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
Domain{min:0,max:18446744073709551615,step:1,exact:true},
Domain{min:0,max:31,step:1,exact:true},
Domain{min:-2147483648,max:2147483647,step:1,exact:true},
Domain{min:0,max:1,step:1,exact:true},
Domain{min:0,max:7,step:1,exact:true},
Domain{min:0,max:4294967295,step:1,exact:true},
Domain{min:-9223372036854775808,max:9223372036854775807,step:1,exact:true},
Domain{min:0,max:15,step:1,exact:true},
Domain{min:-256,max:254,step:2,exact:true},
Domain{min:-32768,max:32767,step:1,exact:true},
Domain{min:0,max:65535,step:1,exact:true},
];
static OPERAND_NAMES:&[&[(&str,u64)]]=&[
&[],
&[("[flags]",0),("[ip]",1),],
];
static COMMA_NAMES:&[&[&str]]=&[
&[],
&["[flags], ","[ip], ",],
];
static REGISTER_NAMES_0:&[&str]=&["[flags]","[ip]",];
static OPERANDS_0:&[Operand]=&[Operand{name:"code",kind:"immediate",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},];
static OPERANDS_1:&[Operand]=&[Operand{name:"target",kind:"address",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},BitSlice{instruction:32,value:16,width:8},BitSlice{instruction:40,value:24,width:8},BitSlice{instruction:48,value:32,width:8},BitSlice{instruction:56,value:40,width:8},BitSlice{instruction:64,value:48,width:8},BitSlice{instruction:72,value:56,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:64,domain_index:1},];
static OPERANDS_2:&[Operand]=&[Operand{name:"target",kind:"address",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},BitSlice{instruction:32,value:16,width:8},BitSlice{instruction:40,value:24,width:8},BitSlice{instruction:48,value:32,width:8},BitSlice{instruction:56,value:40,width:8},BitSlice{instruction:64,value:48,width:8},BitSlice{instruction:72,value:56,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:64,domain_index:1},Operand{name:"encoding_bits",kind:"immediate",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:4},BitSlice{instruction:14,value:4,width:1},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:2},];
static OPERANDS_3:&[Operand]=&[Operand{name:"target",kind:"address",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},BitSlice{instruction:32,value:16,width:8},BitSlice{instruction:40,value:24,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:32,domain_index:3},];
static OPERANDS_4:&[Operand]=&[Operand{name:"target",kind:"address",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},BitSlice{instruction:32,value:16,width:8},BitSlice{instruction:40,value:24,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:32,domain_index:3},Operand{name:"encoding_bits",kind:"immediate",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:1},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:1,domain_index:4},];
static OPERANDS_5:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},];
static OPERANDS_6:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"encoding_bits",kind:"immediate",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:1},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:1,domain_index:4},];
static OPERANDS_7:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op1_offset",kind:"immediate",class:"",signed:true,input_signed_bits:32,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},BitSlice{instruction:32,value:16,width:8},BitSlice{instruction:40,value:24,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:32,domain_index:3},];
static OPERANDS_8:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op1_offset",kind:"immediate",class:"",signed:true,input_signed_bits:32,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},BitSlice{instruction:32,value:16,width:8},BitSlice{instruction:40,value:24,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:32,domain_index:3},Operand{name:"encoding_bits",kind:"immediate",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:1},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:1,domain_index:4},];
static OPERANDS_9:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op1_offset",kind:"ebc_index",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},BitSlice{instruction:32,value:16,width:8},BitSlice{instruction:40,value:24,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:32,domain_index:6},];
static OPERANDS_10:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op1_offset",kind:"ebc_index",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},BitSlice{instruction:32,value:16,width:8},BitSlice{instruction:40,value:24,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:32,domain_index:6},Operand{name:"encoding_bits",kind:"immediate",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:1},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:1,domain_index:4},];
static OPERANDS_11:&[Operand]=&[Operand{name:"target",kind:"address",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:10,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},BitSlice{instruction:32,value:16,width:8},BitSlice{instruction:40,value:24,width:8},BitSlice{instruction:48,value:32,width:8},BitSlice{instruction:56,value:40,width:8},BitSlice{instruction:64,value:48,width:8},BitSlice{instruction:72,value:56,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:64,domain_index:7},];
static OPERANDS_12:&[Operand]=&[Operand{name:"target",kind:"address",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:10,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},BitSlice{instruction:32,value:16,width:8},BitSlice{instruction:40,value:24,width:8},BitSlice{instruction:48,value:32,width:8},BitSlice{instruction:56,value:40,width:8},BitSlice{instruction:64,value:48,width:8},BitSlice{instruction:72,value:56,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:64,domain_index:7},Operand{name:"encoding_bits",kind:"immediate",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:4},BitSlice{instruction:14,value:4,width:1},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:2},];
static OPERANDS_13:&[Operand]=&[Operand{name:"target",kind:"address",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:6,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},BitSlice{instruction:32,value:16,width:8},BitSlice{instruction:40,value:24,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:32,domain_index:3},];
static OPERANDS_14:&[Operand]=&[Operand{name:"target",kind:"address",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:6,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},BitSlice{instruction:32,value:16,width:8},BitSlice{instruction:40,value:24,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:32,domain_index:3},Operand{name:"encoding_bits",kind:"immediate",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:1},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:1,domain_index:4},];
static OPERANDS_15:&[Operand]=&[Operand{name:"target",kind:"address",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},BitSlice{instruction:32,value:16,width:8},BitSlice{instruction:40,value:24,width:8},BitSlice{instruction:48,value:32,width:8},BitSlice{instruction:56,value:40,width:8},BitSlice{instruction:64,value:48,width:8},BitSlice{instruction:72,value:56,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:64,domain_index:1},Operand{name:"encoding_bits",kind:"immediate",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:4},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:4,domain_index:8},];
static OPERANDS_16:&[Operand]=&[Operand{name:"target",kind:"address",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:10,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},BitSlice{instruction:32,value:16,width:8},BitSlice{instruction:40,value:24,width:8},BitSlice{instruction:48,value:32,width:8},BitSlice{instruction:56,value:40,width:8},BitSlice{instruction:64,value:48,width:8},BitSlice{instruction:72,value:56,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:64,domain_index:7},Operand{name:"encoding_bits",kind:"immediate",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:4},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:4,domain_index:8},];
static OPERANDS_17:&[Operand]=&[Operand{name:"target",kind:"address",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:2,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:2,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:9},];
static OPERANDS_18:&[Operand]=&[Operand{name:"target",kind:"address",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:2,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:2,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:9},Operand{name:"encoding_bits",kind:"immediate",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:6,value:0,width:1},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:1,domain_index:4},];
static OPERANDS_19:&[Operand]=&[Operand{name:"target",kind:"address",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},BitSlice{instruction:32,value:16,width:8},BitSlice{instruction:40,value:24,width:8},BitSlice{instruction:48,value:32,width:8},BitSlice{instruction:56,value:40,width:8},BitSlice{instruction:64,value:48,width:8},BitSlice{instruction:72,value:56,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:64,domain_index:1},Operand{name:"encoding_bits",kind:"immediate",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:5},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:2},];
static OPERANDS_20:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op2",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:12,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},];
static OPERANDS_21:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op2",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:12,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op2_offset",kind:"immediate",class:"",signed:true,input_signed_bits:16,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:10},];
static OPERANDS_22:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op2",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:12,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op2_offset",kind:"ebc_index",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:11},];
static OPERANDS_23:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op1_offset",kind:"ebc_index",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:11},Operand{name:"op2",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:12,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},];
static OPERANDS_24:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op1_offset",kind:"ebc_index",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:11},Operand{name:"op2",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:12,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op2_offset",kind:"ebc_index",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:32,value:0,width:8},BitSlice{instruction:40,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:11},];
static OPERANDS_25:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op2",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:12,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op2_offset",kind:"ebc_index",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},BitSlice{instruction:32,value:16,width:8},BitSlice{instruction:40,value:24,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:32,domain_index:6},];
static OPERANDS_26:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op1_offset",kind:"ebc_index",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},BitSlice{instruction:32,value:16,width:8},BitSlice{instruction:40,value:24,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:32,domain_index:6},Operand{name:"op2",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:12,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},];
static OPERANDS_27:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op1_offset",kind:"ebc_index",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},BitSlice{instruction:32,value:16,width:8},BitSlice{instruction:40,value:24,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:32,domain_index:6},Operand{name:"op2",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:12,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op2_offset",kind:"ebc_index",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:48,value:0,width:8},BitSlice{instruction:56,value:8,width:8},BitSlice{instruction:64,value:16,width:8},BitSlice{instruction:72,value:24,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:32,domain_index:6},];
static OPERANDS_28:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op1_offset",kind:"ebc_index",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:11},Operand{name:"op2",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:12,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op2_offset",kind:"immediate",class:"",signed:true,input_signed_bits:16,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:32,value:0,width:8},BitSlice{instruction:40,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:10},];
static OPERANDS_29:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op2",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:12,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op2_offset",kind:"immediate",class:"",signed:true,input_signed_bits:32,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},BitSlice{instruction:32,value:16,width:8},BitSlice{instruction:40,value:24,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:32,domain_index:3},];
static OPERANDS_30:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op1_offset",kind:"ebc_index",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},BitSlice{instruction:32,value:16,width:8},BitSlice{instruction:40,value:24,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:32,domain_index:6},Operand{name:"op2",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:12,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op2_offset",kind:"immediate",class:"",signed:true,input_signed_bits:32,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:48,value:0,width:8},BitSlice{instruction:56,value:8,width:8},BitSlice{instruction:64,value:16,width:8},BitSlice{instruction:72,value:24,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:32,domain_index:3},];
static OPERANDS_31:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op2",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:12,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op2_offset",kind:"ebc_index",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},BitSlice{instruction:32,value:16,width:8},BitSlice{instruction:40,value:24,width:8},BitSlice{instruction:48,value:32,width:8},BitSlice{instruction:56,value:40,width:8},BitSlice{instruction:64,value:48,width:8},BitSlice{instruction:72,value:56,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:64,domain_index:1},];
static OPERANDS_32:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op1_offset",kind:"ebc_index",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},BitSlice{instruction:32,value:16,width:8},BitSlice{instruction:40,value:24,width:8},BitSlice{instruction:48,value:32,width:8},BitSlice{instruction:56,value:40,width:8},BitSlice{instruction:64,value:48,width:8},BitSlice{instruction:72,value:56,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:64,domain_index:1},Operand{name:"op2",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:12,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},];
static OPERANDS_33:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op1_offset",kind:"ebc_index",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},BitSlice{instruction:32,value:16,width:8},BitSlice{instruction:40,value:24,width:8},BitSlice{instruction:48,value:32,width:8},BitSlice{instruction:56,value:40,width:8},BitSlice{instruction:64,value:48,width:8},BitSlice{instruction:72,value:56,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:64,domain_index:1},Operand{name:"op2",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:12,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op2_offset",kind:"ebc_index",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:80,value:0,width:8},BitSlice{instruction:88,value:8,width:8},BitSlice{instruction:96,value:16,width:8},BitSlice{instruction:104,value:24,width:8},BitSlice{instruction:112,value:32,width:8},BitSlice{instruction:120,value:40,width:8},BitSlice{instruction:128,value:48,width:8},BitSlice{instruction:136,value:56,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:64,domain_index:1},];
static OPERANDS_34:&[Operand]=&[Operand{name:"op2",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:12,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},];
static OPERANDS_35:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"special",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:3},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:3,domain_index:4},];
static OPERANDS_36:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op1_offset",kind:"immediate",class:"",signed:true,input_signed_bits:16,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:10},];
static OPERANDS_37:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op1_offset",kind:"ebc_index",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:11},];
static OPERANDS_38:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"value",kind:"immediate",class:"",signed:true,input_signed_bits:16,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:10},];
static OPERANDS_39:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op1_offset",kind:"ebc_index",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:11},Operand{name:"value",kind:"immediate",class:"",signed:true,input_signed_bits:16,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:32,value:0,width:8},BitSlice{instruction:40,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:10},];
static OPERANDS_40:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"value",kind:"immediate",class:"",signed:true,input_signed_bits:32,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},BitSlice{instruction:32,value:16,width:8},BitSlice{instruction:40,value:24,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:32,domain_index:3},];
static OPERANDS_41:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op1_offset",kind:"ebc_index",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:11},Operand{name:"value",kind:"immediate",class:"",signed:true,input_signed_bits:32,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:32,value:0,width:8},BitSlice{instruction:40,value:8,width:8},BitSlice{instruction:48,value:16,width:8},BitSlice{instruction:56,value:24,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:32,domain_index:3},];
static OPERANDS_42:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"value",kind:"immediate",class:"",signed:true,input_signed_bits:64,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},BitSlice{instruction:32,value:16,width:8},BitSlice{instruction:40,value:24,width:8},BitSlice{instruction:48,value:32,width:8},BitSlice{instruction:56,value:40,width:8},BitSlice{instruction:64,value:48,width:8},BitSlice{instruction:72,value:56,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:64,domain_index:7},];
static OPERANDS_43:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op1_offset",kind:"ebc_index",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:11},Operand{name:"value",kind:"immediate",class:"",signed:true,input_signed_bits:64,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:32,value:0,width:8},BitSlice{instruction:40,value:8,width:8},BitSlice{instruction:48,value:16,width:8},BitSlice{instruction:56,value:24,width:8},BitSlice{instruction:64,value:32,width:8},BitSlice{instruction:72,value:40,width:8},BitSlice{instruction:80,value:48,width:8},BitSlice{instruction:88,value:56,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:64,domain_index:7},];
static OPERANDS_44:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"index",kind:"ebc_index",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:11},];
static OPERANDS_45:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op1_offset",kind:"ebc_index",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:11},Operand{name:"index",kind:"ebc_index",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:32,value:0,width:8},BitSlice{instruction:40,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:11},];
static OPERANDS_46:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"index",kind:"ebc_index",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},BitSlice{instruction:32,value:16,width:8},BitSlice{instruction:40,value:24,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:32,domain_index:6},];
static OPERANDS_47:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op1_offset",kind:"ebc_index",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:11},Operand{name:"index",kind:"ebc_index",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:32,value:0,width:8},BitSlice{instruction:40,value:8,width:8},BitSlice{instruction:48,value:16,width:8},BitSlice{instruction:56,value:24,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:32,domain_index:6},];
static OPERANDS_48:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"index",kind:"ebc_index",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},BitSlice{instruction:32,value:16,width:8},BitSlice{instruction:40,value:24,width:8},BitSlice{instruction:48,value:32,width:8},BitSlice{instruction:56,value:40,width:8},BitSlice{instruction:64,value:48,width:8},BitSlice{instruction:72,value:56,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:64,domain_index:1},];
static OPERANDS_49:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op1_offset",kind:"ebc_index",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:11},Operand{name:"index",kind:"ebc_index",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:32,value:0,width:8},BitSlice{instruction:40,value:8,width:8},BitSlice{instruction:48,value:16,width:8},BitSlice{instruction:56,value:24,width:8},BitSlice{instruction:64,value:32,width:8},BitSlice{instruction:72,value:40,width:8},BitSlice{instruction:80,value:48,width:8},BitSlice{instruction:88,value:56,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:64,domain_index:1},];
static OPERANDS_50:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"target",kind:"address",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:4,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:10},];
static OPERANDS_51:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op1_offset",kind:"ebc_index",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:11},Operand{name:"target",kind:"address",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:6,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:32,value:0,width:8},BitSlice{instruction:40,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:10},];
static OPERANDS_52:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"target",kind:"address",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:6,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},BitSlice{instruction:32,value:16,width:8},BitSlice{instruction:40,value:24,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:32,domain_index:3},];
static OPERANDS_53:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op1_offset",kind:"ebc_index",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:11},Operand{name:"target",kind:"address",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:8,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:32,value:0,width:8},BitSlice{instruction:40,value:8,width:8},BitSlice{instruction:48,value:16,width:8},BitSlice{instruction:56,value:24,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:32,domain_index:3},];
static OPERANDS_54:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"target",kind:"address",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:10,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},BitSlice{instruction:32,value:16,width:8},BitSlice{instruction:40,value:24,width:8},BitSlice{instruction:48,value:32,width:8},BitSlice{instruction:56,value:40,width:8},BitSlice{instruction:64,value:48,width:8},BitSlice{instruction:72,value:56,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:64,domain_index:7},];
static OPERANDS_55:&[Operand]=&[Operand{name:"op1",kind:"register",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"op1_offset",kind:"ebc_index",class:"",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:11},Operand{name:"target",kind:"address",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:12,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:32,value:0,width:8},BitSlice{instruction:40,value:8,width:8},BitSlice{instruction:48,value:16,width:8},BitSlice{instruction:56,value:24,width:8},BitSlice{instruction:64,value:32,width:8},BitSlice{instruction:72,value:40,width:8},BitSlice{instruction:80,value:48,width:8},BitSlice{instruction:88,value:56,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:64,domain_index:7},];
static CONSTRAINTS_0:&[Constraint]=&[Constraint{kind:"ne",left:"encoding_bits",right:"",unless_zero:"",limit:0,left_when_mask:0,right_when_mask:0,equal_mask:0,left_span:0,right_span:0,operands:&[],allowed:&[]},];
pub const ARCHITECTURE: &str = "ebc";
pub static ENCODINGS: &[Encoding] = &[
Encoding{id:"break_0000_00",mnemonic:"break",syntax:"break {code}",mask:&[255,0],value:&[0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_0,constraints:&[],},
Encoding{id:"jmp64_c100_ff",mnemonic:"jmp64",syntax:"jmp64 {target}",mask:&[255,255,0,0,0,0,0,0,0,0],value:&[193,0,0,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_1,constraints:&[],},
Encoding{id:"jmp64_c100_ff_bits",mnemonic:"jmp64",syntax:"jmp64 {target} bits({encoding_bits})",mask:&[255,176,0,0,0,0,0,0,0,0],value:&[193,0,0,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_2,constraints:CONSTRAINTS_0,},
Encoding{id:"jmp32_8100_ff",mnemonic:"jmp32",syntax:"jmp32 {target}",mask:&[255,255,0,0,0,0],value:&[129,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"jmp32_8100_ff_bits",mnemonic:"jmp32",syntax:"jmp32 {target} bits({encoding_bits})",mask:&[255,191,0,0,0,0],value:&[129,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_4,constraints:CONSTRAINTS_0,},
Encoding{id:"jmp32_0100_f8",mnemonic:"jmp32",syntax:"jmp32 {op1}",mask:&[255,248],value:&[1,0],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"jmp32_0100_f8_bits",mnemonic:"jmp32",syntax:"jmp32 {op1} bits({encoding_bits})",mask:&[255,184],value:&[1,0],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_6,constraints:CONSTRAINTS_0,},
Encoding{id:"jmp32_0108_f8",mnemonic:"jmp32",syntax:"jmp32 @{op1}",mask:&[255,248],value:&[1,8],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"jmp32_0108_f8_bits",mnemonic:"jmp32",syntax:"jmp32 @{op1} bits({encoding_bits})",mask:&[255,184],value:&[1,8],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_6,constraints:CONSTRAINTS_0,},
Encoding{id:"jmp32_8100_f8",mnemonic:"jmp32",syntax:"jmp32 {op1}({op1_offset})",mask:&[255,248,0,0,0,0],value:&[129,0,0,0,0,0],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_7,constraints:&[],},
Encoding{id:"jmp32_8100_f8_bits",mnemonic:"jmp32",syntax:"jmp32 {op1}({op1_offset}) bits({encoding_bits})",mask:&[255,184,0,0,0,0],value:&[129,0,0,0,0,0],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_8,constraints:CONSTRAINTS_0,},
Encoding{id:"jmp32_8108_f8",mnemonic:"jmp32",syntax:"jmp32 @{op1}({op1_offset})",mask:&[255,248,0,0,0,0],value:&[129,8,0,0,0,0],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_9,constraints:&[],},
Encoding{id:"jmp32_8108_f8_bits",mnemonic:"jmp32",syntax:"jmp32 @{op1}({op1_offset}) bits({encoding_bits})",mask:&[255,184,0,0,0,0],value:&[129,8,0,0,0,0],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_10,constraints:CONSTRAINTS_0,},
Encoding{id:"jmp64_c110_ff",mnemonic:"jmp64",syntax:"jmp64 rel {target}",mask:&[255,255,0,0,0,0,0,0,0,0],value:&[193,16,0,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_11,constraints:&[],},
Encoding{id:"jmp64_c110_ff_bits",mnemonic:"jmp64",syntax:"jmp64 rel {target} bits({encoding_bits})",mask:&[255,176,0,0,0,0,0,0,0,0],value:&[193,16,0,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_12,constraints:CONSTRAINTS_0,},
Encoding{id:"jmp32_8110_ff",mnemonic:"jmp32",syntax:"jmp32 rel {target}",mask:&[255,255,0,0,0,0],value:&[129,16,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_13,constraints:&[],},
Encoding{id:"jmp32_8110_ff_bits",mnemonic:"jmp32",syntax:"jmp32 rel {target} bits({encoding_bits})",mask:&[255,191,0,0,0,0],value:&[129,16,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_14,constraints:CONSTRAINTS_0,},
Encoding{id:"jmp32_0110_f8",mnemonic:"jmp32",syntax:"jmp32 rel {op1}",mask:&[255,248],value:&[1,16],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"jmp32_0110_f8_bits",mnemonic:"jmp32",syntax:"jmp32 rel {op1} bits({encoding_bits})",mask:&[255,184],value:&[1,16],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_6,constraints:CONSTRAINTS_0,},
Encoding{id:"jmp32_0118_f8",mnemonic:"jmp32",syntax:"jmp32 rel @{op1}",mask:&[255,248],value:&[1,24],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"jmp32_0118_f8_bits",mnemonic:"jmp32",syntax:"jmp32 rel @{op1} bits({encoding_bits})",mask:&[255,184],value:&[1,24],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_6,constraints:CONSTRAINTS_0,},
Encoding{id:"jmp32_8110_f8",mnemonic:"jmp32",syntax:"jmp32 rel {op1}({op1_offset})",mask:&[255,248,0,0,0,0],value:&[129,16,0,0,0,0],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_7,constraints:&[],},
Encoding{id:"jmp32_8110_f8_bits",mnemonic:"jmp32",syntax:"jmp32 rel {op1}({op1_offset}) bits({encoding_bits})",mask:&[255,184,0,0,0,0],value:&[129,16,0,0,0,0],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_8,constraints:CONSTRAINTS_0,},
Encoding{id:"jmp32_8118_f8",mnemonic:"jmp32",syntax:"jmp32 rel @{op1}({op1_offset})",mask:&[255,248,0,0,0,0],value:&[129,24,0,0,0,0],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_9,constraints:&[],},
Encoding{id:"jmp32_8118_f8_bits",mnemonic:"jmp32",syntax:"jmp32 rel @{op1}({op1_offset}) bits({encoding_bits})",mask:&[255,184,0,0,0,0],value:&[129,24,0,0,0,0],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_10,constraints:CONSTRAINTS_0,},
Encoding{id:"jmp64cc_c180_ff",mnemonic:"jmp64cc",syntax:"jmp64cc {target}",mask:&[255,255,0,0,0,0,0,0,0,0],value:&[193,128,0,0,0,0,0,0,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_1,constraints:&[],},
Encoding{id:"jmp64cc_c180_ff_bits",mnemonic:"jmp64cc",syntax:"jmp64cc {target} bits({encoding_bits})",mask:&[255,240,0,0,0,0,0,0,0,0],value:&[193,128,0,0,0,0,0,0,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_15,constraints:CONSTRAINTS_0,},
Encoding{id:"jmp32cc_8180_ff",mnemonic:"jmp32cc",syntax:"jmp32cc {target}",mask:&[255,255,0,0,0,0],value:&[129,128,0,0,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"jmp32cc_0180_f8",mnemonic:"jmp32cc",syntax:"jmp32cc {op1}",mask:&[255,248],value:&[1,128],flow_control:"indirect_conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"jmp32cc_0188_f8",mnemonic:"jmp32cc",syntax:"jmp32cc @{op1}",mask:&[255,248],value:&[1,136],flow_control:"indirect_conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"jmp32cc_8180_f8",mnemonic:"jmp32cc",syntax:"jmp32cc {op1}({op1_offset})",mask:&[255,248,0,0,0,0],value:&[129,128,0,0,0,0],flow_control:"indirect_conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_7,constraints:&[],},
Encoding{id:"jmp32cc_8188_f8",mnemonic:"jmp32cc",syntax:"jmp32cc @{op1}({op1_offset})",mask:&[255,248,0,0,0,0],value:&[129,136,0,0,0,0],flow_control:"indirect_conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_9,constraints:&[],},
Encoding{id:"jmp64cc_c190_ff",mnemonic:"jmp64cc",syntax:"jmp64cc rel {target}",mask:&[255,255,0,0,0,0,0,0,0,0],value:&[193,144,0,0,0,0,0,0,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_11,constraints:&[],},
Encoding{id:"jmp64cc_c190_ff_bits",mnemonic:"jmp64cc",syntax:"jmp64cc rel {target} bits({encoding_bits})",mask:&[255,240,0,0,0,0,0,0,0,0],value:&[193,144,0,0,0,0,0,0,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_16,constraints:CONSTRAINTS_0,},
Encoding{id:"jmp32cc_8190_ff",mnemonic:"jmp32cc",syntax:"jmp32cc rel {target}",mask:&[255,255,0,0,0,0],value:&[129,144,0,0,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_13,constraints:&[],},
Encoding{id:"jmp32cc_0190_f8",mnemonic:"jmp32cc",syntax:"jmp32cc rel {op1}",mask:&[255,248],value:&[1,144],flow_control:"indirect_conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"jmp32cc_0198_f8",mnemonic:"jmp32cc",syntax:"jmp32cc rel @{op1}",mask:&[255,248],value:&[1,152],flow_control:"indirect_conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"jmp32cc_8190_f8",mnemonic:"jmp32cc",syntax:"jmp32cc rel {op1}({op1_offset})",mask:&[255,248,0,0,0,0],value:&[129,144,0,0,0,0],flow_control:"indirect_conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_7,constraints:&[],},
Encoding{id:"jmp32cc_8198_f8",mnemonic:"jmp32cc",syntax:"jmp32cc rel @{op1}({op1_offset})",mask:&[255,248,0,0,0,0],value:&[129,152,0,0,0,0],flow_control:"indirect_conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_9,constraints:&[],},
Encoding{id:"jmp64cs_c1c0_ff",mnemonic:"jmp64cs",syntax:"jmp64cs {target}",mask:&[255,255,0,0,0,0,0,0,0,0],value:&[193,192,0,0,0,0,0,0,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_1,constraints:&[],},
Encoding{id:"jmp64cs_c1c0_ff_bits",mnemonic:"jmp64cs",syntax:"jmp64cs {target} bits({encoding_bits})",mask:&[255,240,0,0,0,0,0,0,0,0],value:&[193,192,0,0,0,0,0,0,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_15,constraints:CONSTRAINTS_0,},
Encoding{id:"jmp32cs_81c0_ff",mnemonic:"jmp32cs",syntax:"jmp32cs {target}",mask:&[255,255,0,0,0,0],value:&[129,192,0,0,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"jmp32cs_01c0_f8",mnemonic:"jmp32cs",syntax:"jmp32cs {op1}",mask:&[255,248],value:&[1,192],flow_control:"indirect_conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"jmp32cs_01c8_f8",mnemonic:"jmp32cs",syntax:"jmp32cs @{op1}",mask:&[255,248],value:&[1,200],flow_control:"indirect_conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"jmp32cs_81c0_f8",mnemonic:"jmp32cs",syntax:"jmp32cs {op1}({op1_offset})",mask:&[255,248,0,0,0,0],value:&[129,192,0,0,0,0],flow_control:"indirect_conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_7,constraints:&[],},
Encoding{id:"jmp32cs_81c8_f8",mnemonic:"jmp32cs",syntax:"jmp32cs @{op1}({op1_offset})",mask:&[255,248,0,0,0,0],value:&[129,200,0,0,0,0],flow_control:"indirect_conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_9,constraints:&[],},
Encoding{id:"jmp64cs_c1d0_ff",mnemonic:"jmp64cs",syntax:"jmp64cs rel {target}",mask:&[255,255,0,0,0,0,0,0,0,0],value:&[193,208,0,0,0,0,0,0,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_11,constraints:&[],},
Encoding{id:"jmp64cs_c1d0_ff_bits",mnemonic:"jmp64cs",syntax:"jmp64cs rel {target} bits({encoding_bits})",mask:&[255,240,0,0,0,0,0,0,0,0],value:&[193,208,0,0,0,0,0,0,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_16,constraints:CONSTRAINTS_0,},
Encoding{id:"jmp32cs_81d0_ff",mnemonic:"jmp32cs",syntax:"jmp32cs rel {target}",mask:&[255,255,0,0,0,0],value:&[129,208,0,0,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_13,constraints:&[],},
Encoding{id:"jmp32cs_01d0_f8",mnemonic:"jmp32cs",syntax:"jmp32cs rel {op1}",mask:&[255,248],value:&[1,208],flow_control:"indirect_conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"jmp32cs_01d8_f8",mnemonic:"jmp32cs",syntax:"jmp32cs rel @{op1}",mask:&[255,248],value:&[1,216],flow_control:"indirect_conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"jmp32cs_81d0_f8",mnemonic:"jmp32cs",syntax:"jmp32cs rel {op1}({op1_offset})",mask:&[255,248,0,0,0,0],value:&[129,208,0,0,0,0],flow_control:"indirect_conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_7,constraints:&[],},
Encoding{id:"jmp32cs_81d8_f8",mnemonic:"jmp32cs",syntax:"jmp32cs rel @{op1}({op1_offset})",mask:&[255,248,0,0,0,0],value:&[129,216,0,0,0,0],flow_control:"indirect_conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_9,constraints:&[],},
Encoding{id:"jmp8_0200_00",mnemonic:"jmp8",syntax:"jmp8 {target}",mask:&[255,0],value:&[2,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_17,constraints:&[],},
Encoding{id:"jmp8_0200_00_bits",mnemonic:"jmp8",syntax:"jmp8 {target} bits({encoding_bits})",mask:&[191,0],value:&[2,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_18,constraints:CONSTRAINTS_0,},
Encoding{id:"jmp8cc_8200_00",mnemonic:"jmp8cc",syntax:"jmp8cc {target}",mask:&[255,0],value:&[130,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_17,constraints:&[],},
Encoding{id:"jmp8cs_c200_00",mnemonic:"jmp8cs",syntax:"jmp8cs {target}",mask:&[255,0],value:&[194,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_17,constraints:&[],},
Encoding{id:"call64_c300_ff",mnemonic:"call64",syntax:"call64 {target}",mask:&[255,255,0,0,0,0,0,0,0,0],value:&[195,0,0,0,0,0,0,0,0,0],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_1,constraints:&[],},
Encoding{id:"call64_c300_ff_bits",mnemonic:"call64",syntax:"call64 {target} bits({encoding_bits})",mask:&[255,224,0,0,0,0,0,0,0,0],value:&[195,0,0,0,0,0,0,0,0,0],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_19,constraints:CONSTRAINTS_0,},
Encoding{id:"call32_8300_ff",mnemonic:"call32",syntax:"call32 {target}",mask:&[255,255,0,0,0,0],value:&[131,0,0,0,0,0],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"call32_0300_f8",mnemonic:"call32",syntax:"call32 {op1}",mask:&[255,248],value:&[3,0],flow_control:"indirect_call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"call32_0308_f8",mnemonic:"call32",syntax:"call32 @{op1}",mask:&[255,248],value:&[3,8],flow_control:"indirect_call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"call32_8300_f8",mnemonic:"call32",syntax:"call32 {op1}({op1_offset})",mask:&[255,248,0,0,0,0],value:&[131,0,0,0,0,0],flow_control:"indirect_call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_7,constraints:&[],},
Encoding{id:"call32_8308_f8",mnemonic:"call32",syntax:"call32 @{op1}({op1_offset})",mask:&[255,248,0,0,0,0],value:&[131,8,0,0,0,0],flow_control:"indirect_call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_9,constraints:&[],},
Encoding{id:"call32_8310_ff",mnemonic:"call32",syntax:"call32 rel {target}",mask:&[255,255,0,0,0,0],value:&[131,16,0,0,0,0],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_13,constraints:&[],},
Encoding{id:"call32_0310_f8",mnemonic:"call32",syntax:"call32 rel {op1}",mask:&[255,248],value:&[3,16],flow_control:"indirect_call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"call32_0318_f8",mnemonic:"call32",syntax:"call32 rel @{op1}",mask:&[255,248],value:&[3,24],flow_control:"indirect_call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"call32_8310_f8",mnemonic:"call32",syntax:"call32 rel {op1}({op1_offset})",mask:&[255,248,0,0,0,0],value:&[131,16,0,0,0,0],flow_control:"indirect_call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_7,constraints:&[],},
Encoding{id:"call32_8318_f8",mnemonic:"call32",syntax:"call32 rel @{op1}({op1_offset})",mask:&[255,248,0,0,0,0],value:&[131,24,0,0,0,0],flow_control:"indirect_call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_9,constraints:&[],},
Encoding{id:"callex64_c320_ff",mnemonic:"callex64",syntax:"callex64 {target}",mask:&[255,255,0,0,0,0,0,0,0,0],value:&[195,32,0,0,0,0,0,0,0,0],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_1,constraints:&[],},
Encoding{id:"callex64_c320_ff_bits",mnemonic:"callex64",syntax:"callex64 {target} bits({encoding_bits})",mask:&[255,224,0,0,0,0,0,0,0,0],value:&[195,32,0,0,0,0,0,0,0,0],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_19,constraints:CONSTRAINTS_0,},
Encoding{id:"callex32_8320_ff",mnemonic:"callex32",syntax:"callex32 {target}",mask:&[255,255,0,0,0,0],value:&[131,32,0,0,0,0],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"callex32_0320_f8",mnemonic:"callex32",syntax:"callex32 {op1}",mask:&[255,248],value:&[3,32],flow_control:"indirect_call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"callex32_0328_f8",mnemonic:"callex32",syntax:"callex32 @{op1}",mask:&[255,248],value:&[3,40],flow_control:"indirect_call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"callex32_8320_f8",mnemonic:"callex32",syntax:"callex32 {op1}({op1_offset})",mask:&[255,248,0,0,0,0],value:&[131,32,0,0,0,0],flow_control:"indirect_call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_7,constraints:&[],},
Encoding{id:"callex32_8328_f8",mnemonic:"callex32",syntax:"callex32 @{op1}({op1_offset})",mask:&[255,248,0,0,0,0],value:&[131,40,0,0,0,0],flow_control:"indirect_call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_9,constraints:&[],},
Encoding{id:"callex32_8330_ff",mnemonic:"callex32",syntax:"callex32 rel {target}",mask:&[255,255,0,0,0,0],value:&[131,48,0,0,0,0],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_13,constraints:&[],},
Encoding{id:"callex32_0330_f8",mnemonic:"callex32",syntax:"callex32 rel {op1}",mask:&[255,248],value:&[3,48],flow_control:"indirect_call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"callex32_0338_f8",mnemonic:"callex32",syntax:"callex32 rel @{op1}",mask:&[255,248],value:&[3,56],flow_control:"indirect_call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"callex32_8330_f8",mnemonic:"callex32",syntax:"callex32 rel {op1}({op1_offset})",mask:&[255,248,0,0,0,0],value:&[131,48,0,0,0,0],flow_control:"indirect_call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_7,constraints:&[],},
Encoding{id:"callex32_8338_f8",mnemonic:"callex32",syntax:"callex32 rel @{op1}({op1_offset})",mask:&[255,248,0,0,0,0],value:&[131,56,0,0,0,0],flow_control:"indirect_call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_9,constraints:&[],},
Encoding{id:"ret_0400_ff",mnemonic:"ret",syntax:"ret",mask:&[255,255],value:&[4,0],flow_control:"return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"cmp32eq_0500_88",mnemonic:"cmp32eq",syntax:"cmp32eq {op1}, {op2}",mask:&[255,136],value:&[5,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"cmp32eq_0580_88",mnemonic:"cmp32eq",syntax:"cmp32eq {op1}, @{op2}",mask:&[255,136],value:&[5,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"cmp32eq_8500_88",mnemonic:"cmp32eq",syntax:"cmp32eq {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[133,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"cmp32eq_8580_88",mnemonic:"cmp32eq",syntax:"cmp32eq {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[133,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"cmp64eq_4500_88",mnemonic:"cmp64eq",syntax:"cmp64eq {op1}, {op2}",mask:&[255,136],value:&[69,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"cmp64eq_4580_88",mnemonic:"cmp64eq",syntax:"cmp64eq {op1}, @{op2}",mask:&[255,136],value:&[69,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"cmp64eq_c500_88",mnemonic:"cmp64eq",syntax:"cmp64eq {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[197,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"cmp64eq_c580_88",mnemonic:"cmp64eq",syntax:"cmp64eq {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[197,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"cmp32lte_0600_88",mnemonic:"cmp32lte",syntax:"cmp32lte {op1}, {op2}",mask:&[255,136],value:&[6,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"cmp32lte_0680_88",mnemonic:"cmp32lte",syntax:"cmp32lte {op1}, @{op2}",mask:&[255,136],value:&[6,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"cmp32lte_8600_88",mnemonic:"cmp32lte",syntax:"cmp32lte {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[134,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"cmp32lte_8680_88",mnemonic:"cmp32lte",syntax:"cmp32lte {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[134,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"cmp64lte_4600_88",mnemonic:"cmp64lte",syntax:"cmp64lte {op1}, {op2}",mask:&[255,136],value:&[70,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"cmp64lte_4680_88",mnemonic:"cmp64lte",syntax:"cmp64lte {op1}, @{op2}",mask:&[255,136],value:&[70,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"cmp64lte_c600_88",mnemonic:"cmp64lte",syntax:"cmp64lte {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[198,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"cmp64lte_c680_88",mnemonic:"cmp64lte",syntax:"cmp64lte {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[198,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"cmp32gte_0700_88",mnemonic:"cmp32gte",syntax:"cmp32gte {op1}, {op2}",mask:&[255,136],value:&[7,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"cmp32gte_0780_88",mnemonic:"cmp32gte",syntax:"cmp32gte {op1}, @{op2}",mask:&[255,136],value:&[7,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"cmp32gte_8700_88",mnemonic:"cmp32gte",syntax:"cmp32gte {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[135,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"cmp32gte_8780_88",mnemonic:"cmp32gte",syntax:"cmp32gte {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[135,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"cmp64gte_4700_88",mnemonic:"cmp64gte",syntax:"cmp64gte {op1}, {op2}",mask:&[255,136],value:&[71,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"cmp64gte_4780_88",mnemonic:"cmp64gte",syntax:"cmp64gte {op1}, @{op2}",mask:&[255,136],value:&[71,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"cmp64gte_c700_88",mnemonic:"cmp64gte",syntax:"cmp64gte {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[199,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"cmp64gte_c780_88",mnemonic:"cmp64gte",syntax:"cmp64gte {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[199,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"cmp32ulte_0800_88",mnemonic:"cmp32ulte",syntax:"cmp32ulte {op1}, {op2}",mask:&[255,136],value:&[8,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"cmp32ulte_0880_88",mnemonic:"cmp32ulte",syntax:"cmp32ulte {op1}, @{op2}",mask:&[255,136],value:&[8,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"cmp32ulte_8800_88",mnemonic:"cmp32ulte",syntax:"cmp32ulte {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[136,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"cmp32ulte_8880_88",mnemonic:"cmp32ulte",syntax:"cmp32ulte {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[136,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"cmp64ulte_4800_88",mnemonic:"cmp64ulte",syntax:"cmp64ulte {op1}, {op2}",mask:&[255,136],value:&[72,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"cmp64ulte_4880_88",mnemonic:"cmp64ulte",syntax:"cmp64ulte {op1}, @{op2}",mask:&[255,136],value:&[72,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"cmp64ulte_c800_88",mnemonic:"cmp64ulte",syntax:"cmp64ulte {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[200,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"cmp64ulte_c880_88",mnemonic:"cmp64ulte",syntax:"cmp64ulte {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[200,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"cmp32ugte_0900_88",mnemonic:"cmp32ugte",syntax:"cmp32ugte {op1}, {op2}",mask:&[255,136],value:&[9,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"cmp32ugte_0980_88",mnemonic:"cmp32ugte",syntax:"cmp32ugte {op1}, @{op2}",mask:&[255,136],value:&[9,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"cmp32ugte_8900_88",mnemonic:"cmp32ugte",syntax:"cmp32ugte {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[137,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"cmp32ugte_8980_88",mnemonic:"cmp32ugte",syntax:"cmp32ugte {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[137,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"cmp64ugte_4900_88",mnemonic:"cmp64ugte",syntax:"cmp64ugte {op1}, {op2}",mask:&[255,136],value:&[73,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"cmp64ugte_4980_88",mnemonic:"cmp64ugte",syntax:"cmp64ugte {op1}, @{op2}",mask:&[255,136],value:&[73,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"cmp64ugte_c900_88",mnemonic:"cmp64ugte",syntax:"cmp64ugte {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[201,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"cmp64ugte_c980_88",mnemonic:"cmp64ugte",syntax:"cmp64ugte {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[201,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"not32_0a00_88",mnemonic:"not32",syntax:"not32 {op1}, {op2}",mask:&[255,136],value:&[10,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"not32_0a80_88",mnemonic:"not32",syntax:"not32 {op1}, @{op2}",mask:&[255,136],value:&[10,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"not32_8a00_88",mnemonic:"not32",syntax:"not32 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[138,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"not32_8a80_88",mnemonic:"not32",syntax:"not32 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[138,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"not32_0a08_88",mnemonic:"not32",syntax:"not32 @{op1}, {op2}",mask:&[255,136],value:&[10,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"not32_0a88_88",mnemonic:"not32",syntax:"not32 @{op1}, @{op2}",mask:&[255,136],value:&[10,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"not32_8a08_88",mnemonic:"not32",syntax:"not32 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[138,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"not32_8a88_88",mnemonic:"not32",syntax:"not32 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[138,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"not64_4a00_88",mnemonic:"not64",syntax:"not64 {op1}, {op2}",mask:&[255,136],value:&[74,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"not64_4a80_88",mnemonic:"not64",syntax:"not64 {op1}, @{op2}",mask:&[255,136],value:&[74,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"not64_ca00_88",mnemonic:"not64",syntax:"not64 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[202,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"not64_ca80_88",mnemonic:"not64",syntax:"not64 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[202,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"not64_4a08_88",mnemonic:"not64",syntax:"not64 @{op1}, {op2}",mask:&[255,136],value:&[74,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"not64_4a88_88",mnemonic:"not64",syntax:"not64 @{op1}, @{op2}",mask:&[255,136],value:&[74,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"not64_ca08_88",mnemonic:"not64",syntax:"not64 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[202,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"not64_ca88_88",mnemonic:"not64",syntax:"not64 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[202,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"neg32_0b00_88",mnemonic:"neg32",syntax:"neg32 {op1}, {op2}",mask:&[255,136],value:&[11,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"neg32_0b80_88",mnemonic:"neg32",syntax:"neg32 {op1}, @{op2}",mask:&[255,136],value:&[11,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"neg32_8b00_88",mnemonic:"neg32",syntax:"neg32 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[139,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"neg32_8b80_88",mnemonic:"neg32",syntax:"neg32 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[139,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"neg32_0b08_88",mnemonic:"neg32",syntax:"neg32 @{op1}, {op2}",mask:&[255,136],value:&[11,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"neg32_0b88_88",mnemonic:"neg32",syntax:"neg32 @{op1}, @{op2}",mask:&[255,136],value:&[11,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"neg32_8b08_88",mnemonic:"neg32",syntax:"neg32 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[139,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"neg32_8b88_88",mnemonic:"neg32",syntax:"neg32 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[139,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"neg64_4b00_88",mnemonic:"neg64",syntax:"neg64 {op1}, {op2}",mask:&[255,136],value:&[75,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"neg64_4b80_88",mnemonic:"neg64",syntax:"neg64 {op1}, @{op2}",mask:&[255,136],value:&[75,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"neg64_cb00_88",mnemonic:"neg64",syntax:"neg64 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[203,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"neg64_cb80_88",mnemonic:"neg64",syntax:"neg64 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[203,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"neg64_4b08_88",mnemonic:"neg64",syntax:"neg64 @{op1}, {op2}",mask:&[255,136],value:&[75,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"neg64_4b88_88",mnemonic:"neg64",syntax:"neg64 @{op1}, @{op2}",mask:&[255,136],value:&[75,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"neg64_cb08_88",mnemonic:"neg64",syntax:"neg64 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[203,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"neg64_cb88_88",mnemonic:"neg64",syntax:"neg64 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[203,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"add32_0c00_88",mnemonic:"add32",syntax:"add32 {op1}, {op2}",mask:&[255,136],value:&[12,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"add32_0c80_88",mnemonic:"add32",syntax:"add32 {op1}, @{op2}",mask:&[255,136],value:&[12,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"add32_8c00_88",mnemonic:"add32",syntax:"add32 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[140,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"add32_8c80_88",mnemonic:"add32",syntax:"add32 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[140,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"add32_0c08_88",mnemonic:"add32",syntax:"add32 @{op1}, {op2}",mask:&[255,136],value:&[12,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"add32_0c88_88",mnemonic:"add32",syntax:"add32 @{op1}, @{op2}",mask:&[255,136],value:&[12,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"add32_8c08_88",mnemonic:"add32",syntax:"add32 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[140,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"add32_8c88_88",mnemonic:"add32",syntax:"add32 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[140,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"add64_4c00_88",mnemonic:"add64",syntax:"add64 {op1}, {op2}",mask:&[255,136],value:&[76,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"add64_4c80_88",mnemonic:"add64",syntax:"add64 {op1}, @{op2}",mask:&[255,136],value:&[76,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"add64_cc00_88",mnemonic:"add64",syntax:"add64 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[204,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"add64_cc80_88",mnemonic:"add64",syntax:"add64 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[204,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"add64_4c08_88",mnemonic:"add64",syntax:"add64 @{op1}, {op2}",mask:&[255,136],value:&[76,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"add64_4c88_88",mnemonic:"add64",syntax:"add64 @{op1}, @{op2}",mask:&[255,136],value:&[76,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"add64_cc08_88",mnemonic:"add64",syntax:"add64 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[204,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"add64_cc88_88",mnemonic:"add64",syntax:"add64 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[204,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"sub32_0d00_88",mnemonic:"sub32",syntax:"sub32 {op1}, {op2}",mask:&[255,136],value:&[13,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"sub32_0d80_88",mnemonic:"sub32",syntax:"sub32 {op1}, @{op2}",mask:&[255,136],value:&[13,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"sub32_8d00_88",mnemonic:"sub32",syntax:"sub32 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[141,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"sub32_8d80_88",mnemonic:"sub32",syntax:"sub32 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[141,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"sub32_0d08_88",mnemonic:"sub32",syntax:"sub32 @{op1}, {op2}",mask:&[255,136],value:&[13,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"sub32_0d88_88",mnemonic:"sub32",syntax:"sub32 @{op1}, @{op2}",mask:&[255,136],value:&[13,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"sub32_8d08_88",mnemonic:"sub32",syntax:"sub32 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[141,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"sub32_8d88_88",mnemonic:"sub32",syntax:"sub32 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[141,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"sub64_4d00_88",mnemonic:"sub64",syntax:"sub64 {op1}, {op2}",mask:&[255,136],value:&[77,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"sub64_4d80_88",mnemonic:"sub64",syntax:"sub64 {op1}, @{op2}",mask:&[255,136],value:&[77,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"sub64_cd00_88",mnemonic:"sub64",syntax:"sub64 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[205,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"sub64_cd80_88",mnemonic:"sub64",syntax:"sub64 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[205,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"sub64_4d08_88",mnemonic:"sub64",syntax:"sub64 @{op1}, {op2}",mask:&[255,136],value:&[77,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"sub64_4d88_88",mnemonic:"sub64",syntax:"sub64 @{op1}, @{op2}",mask:&[255,136],value:&[77,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"sub64_cd08_88",mnemonic:"sub64",syntax:"sub64 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[205,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"sub64_cd88_88",mnemonic:"sub64",syntax:"sub64 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[205,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"mul32_0e00_88",mnemonic:"mul32",syntax:"mul32 {op1}, {op2}",mask:&[255,136],value:&[14,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"mul32_0e80_88",mnemonic:"mul32",syntax:"mul32 {op1}, @{op2}",mask:&[255,136],value:&[14,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"mul32_8e00_88",mnemonic:"mul32",syntax:"mul32 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[142,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"mul32_8e80_88",mnemonic:"mul32",syntax:"mul32 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[142,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"mul32_0e08_88",mnemonic:"mul32",syntax:"mul32 @{op1}, {op2}",mask:&[255,136],value:&[14,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"mul32_0e88_88",mnemonic:"mul32",syntax:"mul32 @{op1}, @{op2}",mask:&[255,136],value:&[14,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"mul32_8e08_88",mnemonic:"mul32",syntax:"mul32 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[142,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"mul32_8e88_88",mnemonic:"mul32",syntax:"mul32 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[142,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"mul64_4e00_88",mnemonic:"mul64",syntax:"mul64 {op1}, {op2}",mask:&[255,136],value:&[78,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"mul64_4e80_88",mnemonic:"mul64",syntax:"mul64 {op1}, @{op2}",mask:&[255,136],value:&[78,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"mul64_ce00_88",mnemonic:"mul64",syntax:"mul64 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[206,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"mul64_ce80_88",mnemonic:"mul64",syntax:"mul64 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[206,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"mul64_4e08_88",mnemonic:"mul64",syntax:"mul64 @{op1}, {op2}",mask:&[255,136],value:&[78,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"mul64_4e88_88",mnemonic:"mul64",syntax:"mul64 @{op1}, @{op2}",mask:&[255,136],value:&[78,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"mul64_ce08_88",mnemonic:"mul64",syntax:"mul64 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[206,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"mul64_ce88_88",mnemonic:"mul64",syntax:"mul64 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[206,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"mulu32_0f00_88",mnemonic:"mulu32",syntax:"mulu32 {op1}, {op2}",mask:&[255,136],value:&[15,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"mulu32_0f80_88",mnemonic:"mulu32",syntax:"mulu32 {op1}, @{op2}",mask:&[255,136],value:&[15,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"mulu32_8f00_88",mnemonic:"mulu32",syntax:"mulu32 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[143,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"mulu32_8f80_88",mnemonic:"mulu32",syntax:"mulu32 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[143,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"mulu32_0f08_88",mnemonic:"mulu32",syntax:"mulu32 @{op1}, {op2}",mask:&[255,136],value:&[15,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"mulu32_0f88_88",mnemonic:"mulu32",syntax:"mulu32 @{op1}, @{op2}",mask:&[255,136],value:&[15,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"mulu32_8f08_88",mnemonic:"mulu32",syntax:"mulu32 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[143,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"mulu32_8f88_88",mnemonic:"mulu32",syntax:"mulu32 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[143,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"mulu64_4f00_88",mnemonic:"mulu64",syntax:"mulu64 {op1}, {op2}",mask:&[255,136],value:&[79,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"mulu64_4f80_88",mnemonic:"mulu64",syntax:"mulu64 {op1}, @{op2}",mask:&[255,136],value:&[79,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"mulu64_cf00_88",mnemonic:"mulu64",syntax:"mulu64 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[207,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"mulu64_cf80_88",mnemonic:"mulu64",syntax:"mulu64 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[207,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"mulu64_4f08_88",mnemonic:"mulu64",syntax:"mulu64 @{op1}, {op2}",mask:&[255,136],value:&[79,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"mulu64_4f88_88",mnemonic:"mulu64",syntax:"mulu64 @{op1}, @{op2}",mask:&[255,136],value:&[79,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"mulu64_cf08_88",mnemonic:"mulu64",syntax:"mulu64 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[207,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"mulu64_cf88_88",mnemonic:"mulu64",syntax:"mulu64 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[207,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"div32_1000_88",mnemonic:"div32",syntax:"div32 {op1}, {op2}",mask:&[255,136],value:&[16,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"div32_1080_88",mnemonic:"div32",syntax:"div32 {op1}, @{op2}",mask:&[255,136],value:&[16,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"div32_9000_88",mnemonic:"div32",syntax:"div32 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[144,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"div32_9080_88",mnemonic:"div32",syntax:"div32 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[144,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"div32_1008_88",mnemonic:"div32",syntax:"div32 @{op1}, {op2}",mask:&[255,136],value:&[16,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"div32_1088_88",mnemonic:"div32",syntax:"div32 @{op1}, @{op2}",mask:&[255,136],value:&[16,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"div32_9008_88",mnemonic:"div32",syntax:"div32 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[144,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"div32_9088_88",mnemonic:"div32",syntax:"div32 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[144,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"div64_5000_88",mnemonic:"div64",syntax:"div64 {op1}, {op2}",mask:&[255,136],value:&[80,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"div64_5080_88",mnemonic:"div64",syntax:"div64 {op1}, @{op2}",mask:&[255,136],value:&[80,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"div64_d000_88",mnemonic:"div64",syntax:"div64 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[208,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"div64_d080_88",mnemonic:"div64",syntax:"div64 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[208,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"div64_5008_88",mnemonic:"div64",syntax:"div64 @{op1}, {op2}",mask:&[255,136],value:&[80,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"div64_5088_88",mnemonic:"div64",syntax:"div64 @{op1}, @{op2}",mask:&[255,136],value:&[80,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"div64_d008_88",mnemonic:"div64",syntax:"div64 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[208,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"div64_d088_88",mnemonic:"div64",syntax:"div64 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[208,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"divu32_1100_88",mnemonic:"divu32",syntax:"divu32 {op1}, {op2}",mask:&[255,136],value:&[17,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"divu32_1180_88",mnemonic:"divu32",syntax:"divu32 {op1}, @{op2}",mask:&[255,136],value:&[17,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"divu32_9100_88",mnemonic:"divu32",syntax:"divu32 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[145,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"divu32_9180_88",mnemonic:"divu32",syntax:"divu32 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[145,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"divu32_1108_88",mnemonic:"divu32",syntax:"divu32 @{op1}, {op2}",mask:&[255,136],value:&[17,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"divu32_1188_88",mnemonic:"divu32",syntax:"divu32 @{op1}, @{op2}",mask:&[255,136],value:&[17,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"divu32_9108_88",mnemonic:"divu32",syntax:"divu32 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[145,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"divu32_9188_88",mnemonic:"divu32",syntax:"divu32 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[145,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"divu64_5100_88",mnemonic:"divu64",syntax:"divu64 {op1}, {op2}",mask:&[255,136],value:&[81,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"divu64_5180_88",mnemonic:"divu64",syntax:"divu64 {op1}, @{op2}",mask:&[255,136],value:&[81,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"divu64_d100_88",mnemonic:"divu64",syntax:"divu64 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[209,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"divu64_d180_88",mnemonic:"divu64",syntax:"divu64 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[209,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"divu64_5108_88",mnemonic:"divu64",syntax:"divu64 @{op1}, {op2}",mask:&[255,136],value:&[81,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"divu64_5188_88",mnemonic:"divu64",syntax:"divu64 @{op1}, @{op2}",mask:&[255,136],value:&[81,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"divu64_d108_88",mnemonic:"divu64",syntax:"divu64 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[209,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"divu64_d188_88",mnemonic:"divu64",syntax:"divu64 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[209,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"mod32_1200_88",mnemonic:"mod32",syntax:"mod32 {op1}, {op2}",mask:&[255,136],value:&[18,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"mod32_1280_88",mnemonic:"mod32",syntax:"mod32 {op1}, @{op2}",mask:&[255,136],value:&[18,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"mod32_9200_88",mnemonic:"mod32",syntax:"mod32 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[146,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"mod32_9280_88",mnemonic:"mod32",syntax:"mod32 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[146,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"mod32_1208_88",mnemonic:"mod32",syntax:"mod32 @{op1}, {op2}",mask:&[255,136],value:&[18,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"mod32_1288_88",mnemonic:"mod32",syntax:"mod32 @{op1}, @{op2}",mask:&[255,136],value:&[18,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"mod32_9208_88",mnemonic:"mod32",syntax:"mod32 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[146,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"mod32_9288_88",mnemonic:"mod32",syntax:"mod32 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[146,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"mod64_5200_88",mnemonic:"mod64",syntax:"mod64 {op1}, {op2}",mask:&[255,136],value:&[82,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"mod64_5280_88",mnemonic:"mod64",syntax:"mod64 {op1}, @{op2}",mask:&[255,136],value:&[82,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"mod64_d200_88",mnemonic:"mod64",syntax:"mod64 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[210,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"mod64_d280_88",mnemonic:"mod64",syntax:"mod64 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[210,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"mod64_5208_88",mnemonic:"mod64",syntax:"mod64 @{op1}, {op2}",mask:&[255,136],value:&[82,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"mod64_5288_88",mnemonic:"mod64",syntax:"mod64 @{op1}, @{op2}",mask:&[255,136],value:&[82,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"mod64_d208_88",mnemonic:"mod64",syntax:"mod64 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[210,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"mod64_d288_88",mnemonic:"mod64",syntax:"mod64 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[210,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"modu32_1300_88",mnemonic:"modu32",syntax:"modu32 {op1}, {op2}",mask:&[255,136],value:&[19,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"modu32_1380_88",mnemonic:"modu32",syntax:"modu32 {op1}, @{op2}",mask:&[255,136],value:&[19,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"modu32_9300_88",mnemonic:"modu32",syntax:"modu32 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[147,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"modu32_9380_88",mnemonic:"modu32",syntax:"modu32 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[147,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"modu32_1308_88",mnemonic:"modu32",syntax:"modu32 @{op1}, {op2}",mask:&[255,136],value:&[19,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"modu32_1388_88",mnemonic:"modu32",syntax:"modu32 @{op1}, @{op2}",mask:&[255,136],value:&[19,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"modu32_9308_88",mnemonic:"modu32",syntax:"modu32 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[147,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"modu32_9388_88",mnemonic:"modu32",syntax:"modu32 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[147,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"modu64_5300_88",mnemonic:"modu64",syntax:"modu64 {op1}, {op2}",mask:&[255,136],value:&[83,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"modu64_5380_88",mnemonic:"modu64",syntax:"modu64 {op1}, @{op2}",mask:&[255,136],value:&[83,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"modu64_d300_88",mnemonic:"modu64",syntax:"modu64 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[211,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"modu64_d380_88",mnemonic:"modu64",syntax:"modu64 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[211,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"modu64_5308_88",mnemonic:"modu64",syntax:"modu64 @{op1}, {op2}",mask:&[255,136],value:&[83,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"modu64_5388_88",mnemonic:"modu64",syntax:"modu64 @{op1}, @{op2}",mask:&[255,136],value:&[83,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"modu64_d308_88",mnemonic:"modu64",syntax:"modu64 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[211,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"modu64_d388_88",mnemonic:"modu64",syntax:"modu64 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[211,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"and32_1400_88",mnemonic:"and32",syntax:"and32 {op1}, {op2}",mask:&[255,136],value:&[20,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"and32_1480_88",mnemonic:"and32",syntax:"and32 {op1}, @{op2}",mask:&[255,136],value:&[20,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"and32_9400_88",mnemonic:"and32",syntax:"and32 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[148,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"and32_9480_88",mnemonic:"and32",syntax:"and32 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[148,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"and32_1408_88",mnemonic:"and32",syntax:"and32 @{op1}, {op2}",mask:&[255,136],value:&[20,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"and32_1488_88",mnemonic:"and32",syntax:"and32 @{op1}, @{op2}",mask:&[255,136],value:&[20,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"and32_9408_88",mnemonic:"and32",syntax:"and32 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[148,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"and32_9488_88",mnemonic:"and32",syntax:"and32 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[148,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"and64_5400_88",mnemonic:"and64",syntax:"and64 {op1}, {op2}",mask:&[255,136],value:&[84,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"and64_5480_88",mnemonic:"and64",syntax:"and64 {op1}, @{op2}",mask:&[255,136],value:&[84,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"and64_d400_88",mnemonic:"and64",syntax:"and64 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[212,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"and64_d480_88",mnemonic:"and64",syntax:"and64 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[212,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"and64_5408_88",mnemonic:"and64",syntax:"and64 @{op1}, {op2}",mask:&[255,136],value:&[84,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"and64_5488_88",mnemonic:"and64",syntax:"and64 @{op1}, @{op2}",mask:&[255,136],value:&[84,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"and64_d408_88",mnemonic:"and64",syntax:"and64 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[212,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"and64_d488_88",mnemonic:"and64",syntax:"and64 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[212,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"or32_1500_88",mnemonic:"or32",syntax:"or32 {op1}, {op2}",mask:&[255,136],value:&[21,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"or32_1580_88",mnemonic:"or32",syntax:"or32 {op1}, @{op2}",mask:&[255,136],value:&[21,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"or32_9500_88",mnemonic:"or32",syntax:"or32 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[149,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"or32_9580_88",mnemonic:"or32",syntax:"or32 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[149,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"or32_1508_88",mnemonic:"or32",syntax:"or32 @{op1}, {op2}",mask:&[255,136],value:&[21,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"or32_1588_88",mnemonic:"or32",syntax:"or32 @{op1}, @{op2}",mask:&[255,136],value:&[21,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"or32_9508_88",mnemonic:"or32",syntax:"or32 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[149,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"or32_9588_88",mnemonic:"or32",syntax:"or32 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[149,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"or64_5500_88",mnemonic:"or64",syntax:"or64 {op1}, {op2}",mask:&[255,136],value:&[85,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"or64_5580_88",mnemonic:"or64",syntax:"or64 {op1}, @{op2}",mask:&[255,136],value:&[85,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"or64_d500_88",mnemonic:"or64",syntax:"or64 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[213,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"or64_d580_88",mnemonic:"or64",syntax:"or64 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[213,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"or64_5508_88",mnemonic:"or64",syntax:"or64 @{op1}, {op2}",mask:&[255,136],value:&[85,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"or64_5588_88",mnemonic:"or64",syntax:"or64 @{op1}, @{op2}",mask:&[255,136],value:&[85,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"or64_d508_88",mnemonic:"or64",syntax:"or64 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[213,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"or64_d588_88",mnemonic:"or64",syntax:"or64 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[213,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"xor32_1600_88",mnemonic:"xor32",syntax:"xor32 {op1}, {op2}",mask:&[255,136],value:&[22,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"xor32_1680_88",mnemonic:"xor32",syntax:"xor32 {op1}, @{op2}",mask:&[255,136],value:&[22,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"xor32_9600_88",mnemonic:"xor32",syntax:"xor32 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[150,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"xor32_9680_88",mnemonic:"xor32",syntax:"xor32 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[150,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"xor32_1608_88",mnemonic:"xor32",syntax:"xor32 @{op1}, {op2}",mask:&[255,136],value:&[22,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"xor32_1688_88",mnemonic:"xor32",syntax:"xor32 @{op1}, @{op2}",mask:&[255,136],value:&[22,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"xor32_9608_88",mnemonic:"xor32",syntax:"xor32 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[150,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"xor32_9688_88",mnemonic:"xor32",syntax:"xor32 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[150,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"xor64_5600_88",mnemonic:"xor64",syntax:"xor64 {op1}, {op2}",mask:&[255,136],value:&[86,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"xor64_5680_88",mnemonic:"xor64",syntax:"xor64 {op1}, @{op2}",mask:&[255,136],value:&[86,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"xor64_d600_88",mnemonic:"xor64",syntax:"xor64 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[214,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"xor64_d680_88",mnemonic:"xor64",syntax:"xor64 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[214,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"xor64_5608_88",mnemonic:"xor64",syntax:"xor64 @{op1}, {op2}",mask:&[255,136],value:&[86,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"xor64_5688_88",mnemonic:"xor64",syntax:"xor64 @{op1}, @{op2}",mask:&[255,136],value:&[86,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"xor64_d608_88",mnemonic:"xor64",syntax:"xor64 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[214,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"xor64_d688_88",mnemonic:"xor64",syntax:"xor64 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[214,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"shl32_1700_88",mnemonic:"shl32",syntax:"shl32 {op1}, {op2}",mask:&[255,136],value:&[23,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"shl32_1780_88",mnemonic:"shl32",syntax:"shl32 {op1}, @{op2}",mask:&[255,136],value:&[23,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"shl32_9700_88",mnemonic:"shl32",syntax:"shl32 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[151,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"shl32_9780_88",mnemonic:"shl32",syntax:"shl32 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[151,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"shl32_1708_88",mnemonic:"shl32",syntax:"shl32 @{op1}, {op2}",mask:&[255,136],value:&[23,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"shl32_1788_88",mnemonic:"shl32",syntax:"shl32 @{op1}, @{op2}",mask:&[255,136],value:&[23,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"shl32_9708_88",mnemonic:"shl32",syntax:"shl32 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[151,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"shl32_9788_88",mnemonic:"shl32",syntax:"shl32 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[151,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"shl64_5700_88",mnemonic:"shl64",syntax:"shl64 {op1}, {op2}",mask:&[255,136],value:&[87,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"shl64_5780_88",mnemonic:"shl64",syntax:"shl64 {op1}, @{op2}",mask:&[255,136],value:&[87,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"shl64_d700_88",mnemonic:"shl64",syntax:"shl64 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[215,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"shl64_d780_88",mnemonic:"shl64",syntax:"shl64 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[215,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"shl64_5708_88",mnemonic:"shl64",syntax:"shl64 @{op1}, {op2}",mask:&[255,136],value:&[87,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"shl64_5788_88",mnemonic:"shl64",syntax:"shl64 @{op1}, @{op2}",mask:&[255,136],value:&[87,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"shl64_d708_88",mnemonic:"shl64",syntax:"shl64 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[215,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"shl64_d788_88",mnemonic:"shl64",syntax:"shl64 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[215,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"shr32_1800_88",mnemonic:"shr32",syntax:"shr32 {op1}, {op2}",mask:&[255,136],value:&[24,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"shr32_1880_88",mnemonic:"shr32",syntax:"shr32 {op1}, @{op2}",mask:&[255,136],value:&[24,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"shr32_9800_88",mnemonic:"shr32",syntax:"shr32 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[152,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"shr32_9880_88",mnemonic:"shr32",syntax:"shr32 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[152,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"shr32_1808_88",mnemonic:"shr32",syntax:"shr32 @{op1}, {op2}",mask:&[255,136],value:&[24,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"shr32_1888_88",mnemonic:"shr32",syntax:"shr32 @{op1}, @{op2}",mask:&[255,136],value:&[24,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"shr32_9808_88",mnemonic:"shr32",syntax:"shr32 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[152,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"shr32_9888_88",mnemonic:"shr32",syntax:"shr32 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[152,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"shr64_5800_88",mnemonic:"shr64",syntax:"shr64 {op1}, {op2}",mask:&[255,136],value:&[88,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"shr64_5880_88",mnemonic:"shr64",syntax:"shr64 {op1}, @{op2}",mask:&[255,136],value:&[88,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"shr64_d800_88",mnemonic:"shr64",syntax:"shr64 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[216,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"shr64_d880_88",mnemonic:"shr64",syntax:"shr64 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[216,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"shr64_5808_88",mnemonic:"shr64",syntax:"shr64 @{op1}, {op2}",mask:&[255,136],value:&[88,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"shr64_5888_88",mnemonic:"shr64",syntax:"shr64 @{op1}, @{op2}",mask:&[255,136],value:&[88,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"shr64_d808_88",mnemonic:"shr64",syntax:"shr64 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[216,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"shr64_d888_88",mnemonic:"shr64",syntax:"shr64 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[216,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"ashr32_1900_88",mnemonic:"ashr32",syntax:"ashr32 {op1}, {op2}",mask:&[255,136],value:&[25,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"ashr32_1980_88",mnemonic:"ashr32",syntax:"ashr32 {op1}, @{op2}",mask:&[255,136],value:&[25,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"ashr32_9900_88",mnemonic:"ashr32",syntax:"ashr32 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[153,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"ashr32_9980_88",mnemonic:"ashr32",syntax:"ashr32 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[153,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"ashr32_1908_88",mnemonic:"ashr32",syntax:"ashr32 @{op1}, {op2}",mask:&[255,136],value:&[25,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"ashr32_1988_88",mnemonic:"ashr32",syntax:"ashr32 @{op1}, @{op2}",mask:&[255,136],value:&[25,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"ashr32_9908_88",mnemonic:"ashr32",syntax:"ashr32 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[153,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"ashr32_9988_88",mnemonic:"ashr32",syntax:"ashr32 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[153,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"ashr64_5900_88",mnemonic:"ashr64",syntax:"ashr64 {op1}, {op2}",mask:&[255,136],value:&[89,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"ashr64_5980_88",mnemonic:"ashr64",syntax:"ashr64 {op1}, @{op2}",mask:&[255,136],value:&[89,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"ashr64_d900_88",mnemonic:"ashr64",syntax:"ashr64 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[217,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"ashr64_d980_88",mnemonic:"ashr64",syntax:"ashr64 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[217,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"ashr64_5908_88",mnemonic:"ashr64",syntax:"ashr64 @{op1}, {op2}",mask:&[255,136],value:&[89,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"ashr64_5988_88",mnemonic:"ashr64",syntax:"ashr64 @{op1}, @{op2}",mask:&[255,136],value:&[89,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"ashr64_d908_88",mnemonic:"ashr64",syntax:"ashr64 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[217,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"ashr64_d988_88",mnemonic:"ashr64",syntax:"ashr64 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[217,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"extndb32_1a00_88",mnemonic:"extndb32",syntax:"extndb32 {op1}, {op2}",mask:&[255,136],value:&[26,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"extndb32_1a80_88",mnemonic:"extndb32",syntax:"extndb32 {op1}, @{op2}",mask:&[255,136],value:&[26,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"extndb32_9a00_88",mnemonic:"extndb32",syntax:"extndb32 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[154,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"extndb32_9a80_88",mnemonic:"extndb32",syntax:"extndb32 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[154,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"extndb32_1a08_88",mnemonic:"extndb32",syntax:"extndb32 @{op1}, {op2}",mask:&[255,136],value:&[26,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"extndb32_1a88_88",mnemonic:"extndb32",syntax:"extndb32 @{op1}, @{op2}",mask:&[255,136],value:&[26,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"extndb32_9a08_88",mnemonic:"extndb32",syntax:"extndb32 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[154,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"extndb32_9a88_88",mnemonic:"extndb32",syntax:"extndb32 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[154,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"extndb64_5a00_88",mnemonic:"extndb64",syntax:"extndb64 {op1}, {op2}",mask:&[255,136],value:&[90,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"extndb64_5a80_88",mnemonic:"extndb64",syntax:"extndb64 {op1}, @{op2}",mask:&[255,136],value:&[90,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"extndb64_da00_88",mnemonic:"extndb64",syntax:"extndb64 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[218,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"extndb64_da80_88",mnemonic:"extndb64",syntax:"extndb64 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[218,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"extndb64_5a08_88",mnemonic:"extndb64",syntax:"extndb64 @{op1}, {op2}",mask:&[255,136],value:&[90,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"extndb64_5a88_88",mnemonic:"extndb64",syntax:"extndb64 @{op1}, @{op2}",mask:&[255,136],value:&[90,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"extndb64_da08_88",mnemonic:"extndb64",syntax:"extndb64 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[218,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"extndb64_da88_88",mnemonic:"extndb64",syntax:"extndb64 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[218,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"extndw32_1b00_88",mnemonic:"extndw32",syntax:"extndw32 {op1}, {op2}",mask:&[255,136],value:&[27,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"extndw32_1b80_88",mnemonic:"extndw32",syntax:"extndw32 {op1}, @{op2}",mask:&[255,136],value:&[27,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"extndw32_9b00_88",mnemonic:"extndw32",syntax:"extndw32 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[155,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"extndw32_9b80_88",mnemonic:"extndw32",syntax:"extndw32 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[155,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"extndw32_1b08_88",mnemonic:"extndw32",syntax:"extndw32 @{op1}, {op2}",mask:&[255,136],value:&[27,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"extndw32_1b88_88",mnemonic:"extndw32",syntax:"extndw32 @{op1}, @{op2}",mask:&[255,136],value:&[27,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"extndw32_9b08_88",mnemonic:"extndw32",syntax:"extndw32 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[155,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"extndw32_9b88_88",mnemonic:"extndw32",syntax:"extndw32 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[155,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"extndw64_5b00_88",mnemonic:"extndw64",syntax:"extndw64 {op1}, {op2}",mask:&[255,136],value:&[91,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"extndw64_5b80_88",mnemonic:"extndw64",syntax:"extndw64 {op1}, @{op2}",mask:&[255,136],value:&[91,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"extndw64_db00_88",mnemonic:"extndw64",syntax:"extndw64 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[219,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"extndw64_db80_88",mnemonic:"extndw64",syntax:"extndw64 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[219,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"extndw64_5b08_88",mnemonic:"extndw64",syntax:"extndw64 @{op1}, {op2}",mask:&[255,136],value:&[91,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"extndw64_5b88_88",mnemonic:"extndw64",syntax:"extndw64 @{op1}, @{op2}",mask:&[255,136],value:&[91,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"extndw64_db08_88",mnemonic:"extndw64",syntax:"extndw64 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[219,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"extndw64_db88_88",mnemonic:"extndw64",syntax:"extndw64 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[219,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"extndd32_1c00_88",mnemonic:"extndd32",syntax:"extndd32 {op1}, {op2}",mask:&[255,136],value:&[28,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"extndd32_1c80_88",mnemonic:"extndd32",syntax:"extndd32 {op1}, @{op2}",mask:&[255,136],value:&[28,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"extndd32_9c00_88",mnemonic:"extndd32",syntax:"extndd32 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[156,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"extndd32_9c80_88",mnemonic:"extndd32",syntax:"extndd32 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[156,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"extndd32_1c08_88",mnemonic:"extndd32",syntax:"extndd32 @{op1}, {op2}",mask:&[255,136],value:&[28,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"extndd32_1c88_88",mnemonic:"extndd32",syntax:"extndd32 @{op1}, @{op2}",mask:&[255,136],value:&[28,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"extndd32_9c08_88",mnemonic:"extndd32",syntax:"extndd32 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[156,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"extndd32_9c88_88",mnemonic:"extndd32",syntax:"extndd32 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[156,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"extndd64_5c00_88",mnemonic:"extndd64",syntax:"extndd64 {op1}, {op2}",mask:&[255,136],value:&[92,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"extndd64_5c80_88",mnemonic:"extndd64",syntax:"extndd64 {op1}, @{op2}",mask:&[255,136],value:&[92,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"extndd64_dc00_88",mnemonic:"extndd64",syntax:"extndd64 {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[220,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"extndd64_dc80_88",mnemonic:"extndd64",syntax:"extndd64 {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[220,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"extndd64_5c08_88",mnemonic:"extndd64",syntax:"extndd64 @{op1}, {op2}",mask:&[255,136],value:&[92,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"extndd64_5c88_88",mnemonic:"extndd64",syntax:"extndd64 @{op1}, @{op2}",mask:&[255,136],value:&[92,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"extndd64_dc08_88",mnemonic:"extndd64",syntax:"extndd64 @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[220,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"extndd64_dc88_88",mnemonic:"extndd64",syntax:"extndd64 @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[220,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"movbw_1d00_88",mnemonic:"movbw",syntax:"movbw {op1}, {op2}",mask:&[255,136],value:&[29,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movbw_1d80_88",mnemonic:"movbw",syntax:"movbw {op1}, @{op2}",mask:&[255,136],value:&[29,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movbw_5d00_88",mnemonic:"movbw",syntax:"movbw {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[93,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"movbw_5d80_88",mnemonic:"movbw",syntax:"movbw {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[93,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"movbw_1d08_88",mnemonic:"movbw",syntax:"movbw @{op1}, {op2}",mask:&[255,136],value:&[29,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movbw_1d88_88",mnemonic:"movbw",syntax:"movbw @{op1}, @{op2}",mask:&[255,136],value:&[29,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movbw_5d08_88",mnemonic:"movbw",syntax:"movbw @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[93,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"movbw_5d88_88",mnemonic:"movbw",syntax:"movbw @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[93,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"movbw_9d08_88",mnemonic:"movbw",syntax:"movbw @{op1}({op1_offset}), {op2}",mask:&[255,136,0,0],value:&[157,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_23,constraints:&[],},
Encoding{id:"movbw_9d88_88",mnemonic:"movbw",syntax:"movbw @{op1}({op1_offset}), @{op2}",mask:&[255,136,0,0],value:&[157,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_23,constraints:&[],},
Encoding{id:"movbw_dd08_88",mnemonic:"movbw",syntax:"movbw @{op1}({op1_offset}), {op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[221,8,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_24,constraints:&[],},
Encoding{id:"movbw_dd88_88",mnemonic:"movbw",syntax:"movbw @{op1}({op1_offset}), @{op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[221,136,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_24,constraints:&[],},
Encoding{id:"movww_1e00_88",mnemonic:"movww",syntax:"movww {op1}, {op2}",mask:&[255,136],value:&[30,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movww_1e80_88",mnemonic:"movww",syntax:"movww {op1}, @{op2}",mask:&[255,136],value:&[30,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movww_5e00_88",mnemonic:"movww",syntax:"movww {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[94,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"movww_5e80_88",mnemonic:"movww",syntax:"movww {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[94,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"movww_1e08_88",mnemonic:"movww",syntax:"movww @{op1}, {op2}",mask:&[255,136],value:&[30,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movww_1e88_88",mnemonic:"movww",syntax:"movww @{op1}, @{op2}",mask:&[255,136],value:&[30,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movww_5e08_88",mnemonic:"movww",syntax:"movww @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[94,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"movww_5e88_88",mnemonic:"movww",syntax:"movww @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[94,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"movww_9e08_88",mnemonic:"movww",syntax:"movww @{op1}({op1_offset}), {op2}",mask:&[255,136,0,0],value:&[158,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_23,constraints:&[],},
Encoding{id:"movww_9e88_88",mnemonic:"movww",syntax:"movww @{op1}({op1_offset}), @{op2}",mask:&[255,136,0,0],value:&[158,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_23,constraints:&[],},
Encoding{id:"movww_de08_88",mnemonic:"movww",syntax:"movww @{op1}({op1_offset}), {op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[222,8,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_24,constraints:&[],},
Encoding{id:"movww_de88_88",mnemonic:"movww",syntax:"movww @{op1}({op1_offset}), @{op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[222,136,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_24,constraints:&[],},
Encoding{id:"movdw_1f00_88",mnemonic:"movdw",syntax:"movdw {op1}, {op2}",mask:&[255,136],value:&[31,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movdw_1f80_88",mnemonic:"movdw",syntax:"movdw {op1}, @{op2}",mask:&[255,136],value:&[31,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movdw_5f00_88",mnemonic:"movdw",syntax:"movdw {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[95,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"movdw_5f80_88",mnemonic:"movdw",syntax:"movdw {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[95,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"movdw_1f08_88",mnemonic:"movdw",syntax:"movdw @{op1}, {op2}",mask:&[255,136],value:&[31,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movdw_1f88_88",mnemonic:"movdw",syntax:"movdw @{op1}, @{op2}",mask:&[255,136],value:&[31,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movdw_5f08_88",mnemonic:"movdw",syntax:"movdw @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[95,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"movdw_5f88_88",mnemonic:"movdw",syntax:"movdw @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[95,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"movdw_9f08_88",mnemonic:"movdw",syntax:"movdw @{op1}({op1_offset}), {op2}",mask:&[255,136,0,0],value:&[159,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_23,constraints:&[],},
Encoding{id:"movdw_9f88_88",mnemonic:"movdw",syntax:"movdw @{op1}({op1_offset}), @{op2}",mask:&[255,136,0,0],value:&[159,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_23,constraints:&[],},
Encoding{id:"movdw_df08_88",mnemonic:"movdw",syntax:"movdw @{op1}({op1_offset}), {op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[223,8,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_24,constraints:&[],},
Encoding{id:"movdw_df88_88",mnemonic:"movdw",syntax:"movdw @{op1}({op1_offset}), @{op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[223,136,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_24,constraints:&[],},
Encoding{id:"movqw_2000_88",mnemonic:"movqw",syntax:"movqw {op1}, {op2}",mask:&[255,136],value:&[32,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movqw_2080_88",mnemonic:"movqw",syntax:"movqw {op1}, @{op2}",mask:&[255,136],value:&[32,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movqw_6000_88",mnemonic:"movqw",syntax:"movqw {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[96,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"movqw_6080_88",mnemonic:"movqw",syntax:"movqw {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[96,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"movqw_2008_88",mnemonic:"movqw",syntax:"movqw @{op1}, {op2}",mask:&[255,136],value:&[32,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movqw_2088_88",mnemonic:"movqw",syntax:"movqw @{op1}, @{op2}",mask:&[255,136],value:&[32,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movqw_6008_88",mnemonic:"movqw",syntax:"movqw @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[96,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"movqw_6088_88",mnemonic:"movqw",syntax:"movqw @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[96,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"movqw_a008_88",mnemonic:"movqw",syntax:"movqw @{op1}({op1_offset}), {op2}",mask:&[255,136,0,0],value:&[160,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_23,constraints:&[],},
Encoding{id:"movqw_a088_88",mnemonic:"movqw",syntax:"movqw @{op1}({op1_offset}), @{op2}",mask:&[255,136,0,0],value:&[160,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_23,constraints:&[],},
Encoding{id:"movqw_e008_88",mnemonic:"movqw",syntax:"movqw @{op1}({op1_offset}), {op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[224,8,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_24,constraints:&[],},
Encoding{id:"movqw_e088_88",mnemonic:"movqw",syntax:"movqw @{op1}({op1_offset}), @{op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[224,136,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_24,constraints:&[],},
Encoding{id:"movbd_2100_88",mnemonic:"movbd",syntax:"movbd {op1}, {op2}",mask:&[255,136],value:&[33,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movbd_2180_88",mnemonic:"movbd",syntax:"movbd {op1}, @{op2}",mask:&[255,136],value:&[33,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movbd_6100_88",mnemonic:"movbd",syntax:"movbd {op1}, {op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[97,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_25,constraints:&[],},
Encoding{id:"movbd_6180_88",mnemonic:"movbd",syntax:"movbd {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[97,128,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_25,constraints:&[],},
Encoding{id:"movbd_2108_88",mnemonic:"movbd",syntax:"movbd @{op1}, {op2}",mask:&[255,136],value:&[33,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movbd_2188_88",mnemonic:"movbd",syntax:"movbd @{op1}, @{op2}",mask:&[255,136],value:&[33,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movbd_6108_88",mnemonic:"movbd",syntax:"movbd @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[97,8,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_25,constraints:&[],},
Encoding{id:"movbd_6188_88",mnemonic:"movbd",syntax:"movbd @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[97,136,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_25,constraints:&[],},
Encoding{id:"movbd_a108_88",mnemonic:"movbd",syntax:"movbd @{op1}({op1_offset}), {op2}",mask:&[255,136,0,0,0,0],value:&[161,8,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_26,constraints:&[],},
Encoding{id:"movbd_a188_88",mnemonic:"movbd",syntax:"movbd @{op1}({op1_offset}), @{op2}",mask:&[255,136,0,0,0,0],value:&[161,136,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_26,constraints:&[],},
Encoding{id:"movbd_e108_88",mnemonic:"movbd",syntax:"movbd @{op1}({op1_offset}), {op2}({op2_offset})",mask:&[255,136,0,0,0,0,0,0,0,0],value:&[225,8,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_27,constraints:&[],},
Encoding{id:"movbd_e188_88",mnemonic:"movbd",syntax:"movbd @{op1}({op1_offset}), @{op2}({op2_offset})",mask:&[255,136,0,0,0,0,0,0,0,0],value:&[225,136,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_27,constraints:&[],},
Encoding{id:"movwd_2200_88",mnemonic:"movwd",syntax:"movwd {op1}, {op2}",mask:&[255,136],value:&[34,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movwd_2280_88",mnemonic:"movwd",syntax:"movwd {op1}, @{op2}",mask:&[255,136],value:&[34,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movwd_6200_88",mnemonic:"movwd",syntax:"movwd {op1}, {op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[98,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_25,constraints:&[],},
Encoding{id:"movwd_6280_88",mnemonic:"movwd",syntax:"movwd {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[98,128,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_25,constraints:&[],},
Encoding{id:"movwd_2208_88",mnemonic:"movwd",syntax:"movwd @{op1}, {op2}",mask:&[255,136],value:&[34,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movwd_2288_88",mnemonic:"movwd",syntax:"movwd @{op1}, @{op2}",mask:&[255,136],value:&[34,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movwd_6208_88",mnemonic:"movwd",syntax:"movwd @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[98,8,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_25,constraints:&[],},
Encoding{id:"movwd_6288_88",mnemonic:"movwd",syntax:"movwd @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[98,136,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_25,constraints:&[],},
Encoding{id:"movwd_a208_88",mnemonic:"movwd",syntax:"movwd @{op1}({op1_offset}), {op2}",mask:&[255,136,0,0,0,0],value:&[162,8,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_26,constraints:&[],},
Encoding{id:"movwd_a288_88",mnemonic:"movwd",syntax:"movwd @{op1}({op1_offset}), @{op2}",mask:&[255,136,0,0,0,0],value:&[162,136,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_26,constraints:&[],},
Encoding{id:"movwd_e208_88",mnemonic:"movwd",syntax:"movwd @{op1}({op1_offset}), {op2}({op2_offset})",mask:&[255,136,0,0,0,0,0,0,0,0],value:&[226,8,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_27,constraints:&[],},
Encoding{id:"movwd_e288_88",mnemonic:"movwd",syntax:"movwd @{op1}({op1_offset}), @{op2}({op2_offset})",mask:&[255,136,0,0,0,0,0,0,0,0],value:&[226,136,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_27,constraints:&[],},
Encoding{id:"movdd_2300_88",mnemonic:"movdd",syntax:"movdd {op1}, {op2}",mask:&[255,136],value:&[35,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movdd_2380_88",mnemonic:"movdd",syntax:"movdd {op1}, @{op2}",mask:&[255,136],value:&[35,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movdd_6300_88",mnemonic:"movdd",syntax:"movdd {op1}, {op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[99,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_25,constraints:&[],},
Encoding{id:"movdd_6380_88",mnemonic:"movdd",syntax:"movdd {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[99,128,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_25,constraints:&[],},
Encoding{id:"movdd_2308_88",mnemonic:"movdd",syntax:"movdd @{op1}, {op2}",mask:&[255,136],value:&[35,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movdd_2388_88",mnemonic:"movdd",syntax:"movdd @{op1}, @{op2}",mask:&[255,136],value:&[35,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movdd_6308_88",mnemonic:"movdd",syntax:"movdd @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[99,8,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_25,constraints:&[],},
Encoding{id:"movdd_6388_88",mnemonic:"movdd",syntax:"movdd @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[99,136,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_25,constraints:&[],},
Encoding{id:"movdd_a308_88",mnemonic:"movdd",syntax:"movdd @{op1}({op1_offset}), {op2}",mask:&[255,136,0,0,0,0],value:&[163,8,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_26,constraints:&[],},
Encoding{id:"movdd_a388_88",mnemonic:"movdd",syntax:"movdd @{op1}({op1_offset}), @{op2}",mask:&[255,136,0,0,0,0],value:&[163,136,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_26,constraints:&[],},
Encoding{id:"movdd_e308_88",mnemonic:"movdd",syntax:"movdd @{op1}({op1_offset}), {op2}({op2_offset})",mask:&[255,136,0,0,0,0,0,0,0,0],value:&[227,8,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_27,constraints:&[],},
Encoding{id:"movdd_e388_88",mnemonic:"movdd",syntax:"movdd @{op1}({op1_offset}), @{op2}({op2_offset})",mask:&[255,136,0,0,0,0,0,0,0,0],value:&[227,136,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_27,constraints:&[],},
Encoding{id:"movqd_2400_88",mnemonic:"movqd",syntax:"movqd {op1}, {op2}",mask:&[255,136],value:&[36,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movqd_2480_88",mnemonic:"movqd",syntax:"movqd {op1}, @{op2}",mask:&[255,136],value:&[36,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movqd_6400_88",mnemonic:"movqd",syntax:"movqd {op1}, {op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[100,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_25,constraints:&[],},
Encoding{id:"movqd_6480_88",mnemonic:"movqd",syntax:"movqd {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[100,128,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_25,constraints:&[],},
Encoding{id:"movqd_2408_88",mnemonic:"movqd",syntax:"movqd @{op1}, {op2}",mask:&[255,136],value:&[36,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movqd_2488_88",mnemonic:"movqd",syntax:"movqd @{op1}, @{op2}",mask:&[255,136],value:&[36,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movqd_6408_88",mnemonic:"movqd",syntax:"movqd @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[100,8,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_25,constraints:&[],},
Encoding{id:"movqd_6488_88",mnemonic:"movqd",syntax:"movqd @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[100,136,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_25,constraints:&[],},
Encoding{id:"movqd_a408_88",mnemonic:"movqd",syntax:"movqd @{op1}({op1_offset}), {op2}",mask:&[255,136,0,0,0,0],value:&[164,8,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_26,constraints:&[],},
Encoding{id:"movqd_a488_88",mnemonic:"movqd",syntax:"movqd @{op1}({op1_offset}), @{op2}",mask:&[255,136,0,0,0,0],value:&[164,136,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_26,constraints:&[],},
Encoding{id:"movqd_e408_88",mnemonic:"movqd",syntax:"movqd @{op1}({op1_offset}), {op2}({op2_offset})",mask:&[255,136,0,0,0,0,0,0,0,0],value:&[228,8,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_27,constraints:&[],},
Encoding{id:"movqd_e488_88",mnemonic:"movqd",syntax:"movqd @{op1}({op1_offset}), @{op2}({op2_offset})",mask:&[255,136,0,0,0,0,0,0,0,0],value:&[228,136,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_27,constraints:&[],},
Encoding{id:"movsnw_2500_88",mnemonic:"movsnw",syntax:"movsnw {op1}, {op2}",mask:&[255,136],value:&[37,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movsnw_2580_88",mnemonic:"movsnw",syntax:"movsnw {op1}, @{op2}",mask:&[255,136],value:&[37,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movsnw_6500_88",mnemonic:"movsnw",syntax:"movsnw {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[101,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"movsnw_6580_88",mnemonic:"movsnw",syntax:"movsnw {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[101,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"movsnw_2508_88",mnemonic:"movsnw",syntax:"movsnw @{op1}, {op2}",mask:&[255,136],value:&[37,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movsnw_2588_88",mnemonic:"movsnw",syntax:"movsnw @{op1}, @{op2}",mask:&[255,136],value:&[37,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movsnw_6508_88",mnemonic:"movsnw",syntax:"movsnw @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[101,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"movsnw_6588_88",mnemonic:"movsnw",syntax:"movsnw @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[101,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"movsnw_a508_88",mnemonic:"movsnw",syntax:"movsnw @{op1}({op1_offset}), {op2}",mask:&[255,136,0,0],value:&[165,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_23,constraints:&[],},
Encoding{id:"movsnw_a588_88",mnemonic:"movsnw",syntax:"movsnw @{op1}({op1_offset}), @{op2}",mask:&[255,136,0,0],value:&[165,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_23,constraints:&[],},
Encoding{id:"movsnw_e508_88",mnemonic:"movsnw",syntax:"movsnw @{op1}({op1_offset}), {op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[229,8,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_28,constraints:&[],},
Encoding{id:"movsnw_e588_88",mnemonic:"movsnw",syntax:"movsnw @{op1}({op1_offset}), @{op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[229,136,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_24,constraints:&[],},
Encoding{id:"movsnd_2600_88",mnemonic:"movsnd",syntax:"movsnd {op1}, {op2}",mask:&[255,136],value:&[38,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movsnd_2680_88",mnemonic:"movsnd",syntax:"movsnd {op1}, @{op2}",mask:&[255,136],value:&[38,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movsnd_6600_88",mnemonic:"movsnd",syntax:"movsnd {op1}, {op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[102,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_29,constraints:&[],},
Encoding{id:"movsnd_6680_88",mnemonic:"movsnd",syntax:"movsnd {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[102,128,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_25,constraints:&[],},
Encoding{id:"movsnd_2608_88",mnemonic:"movsnd",syntax:"movsnd @{op1}, {op2}",mask:&[255,136],value:&[38,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movsnd_2688_88",mnemonic:"movsnd",syntax:"movsnd @{op1}, @{op2}",mask:&[255,136],value:&[38,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movsnd_6608_88",mnemonic:"movsnd",syntax:"movsnd @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[102,8,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_29,constraints:&[],},
Encoding{id:"movsnd_6688_88",mnemonic:"movsnd",syntax:"movsnd @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[102,136,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_25,constraints:&[],},
Encoding{id:"movsnd_a608_88",mnemonic:"movsnd",syntax:"movsnd @{op1}({op1_offset}), {op2}",mask:&[255,136,0,0,0,0],value:&[166,8,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_26,constraints:&[],},
Encoding{id:"movsnd_a688_88",mnemonic:"movsnd",syntax:"movsnd @{op1}({op1_offset}), @{op2}",mask:&[255,136,0,0,0,0],value:&[166,136,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_26,constraints:&[],},
Encoding{id:"movsnd_e608_88",mnemonic:"movsnd",syntax:"movsnd @{op1}({op1_offset}), {op2}({op2_offset})",mask:&[255,136,0,0,0,0,0,0,0,0],value:&[230,8,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_30,constraints:&[],},
Encoding{id:"movsnd_e688_88",mnemonic:"movsnd",syntax:"movsnd @{op1}({op1_offset}), @{op2}({op2_offset})",mask:&[255,136,0,0,0,0,0,0,0,0],value:&[230,136,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_27,constraints:&[],},
Encoding{id:"movqq_2800_88",mnemonic:"movqq",syntax:"movqq {op1}, {op2}",mask:&[255,136],value:&[40,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movqq_2880_88",mnemonic:"movqq",syntax:"movqq {op1}, @{op2}",mask:&[255,136],value:&[40,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movqq_6800_88",mnemonic:"movqq",syntax:"movqq {op1}, {op2}({op2_offset})",mask:&[255,136,0,0,0,0,0,0,0,0],value:&[104,0,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_31,constraints:&[],},
Encoding{id:"movqq_6880_88",mnemonic:"movqq",syntax:"movqq {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0,0,0,0,0,0,0],value:&[104,128,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_31,constraints:&[],},
Encoding{id:"movqq_2808_88",mnemonic:"movqq",syntax:"movqq @{op1}, {op2}",mask:&[255,136],value:&[40,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movqq_2888_88",mnemonic:"movqq",syntax:"movqq @{op1}, @{op2}",mask:&[255,136],value:&[40,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movqq_6808_88",mnemonic:"movqq",syntax:"movqq @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0,0,0,0,0,0,0],value:&[104,8,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_31,constraints:&[],},
Encoding{id:"movqq_6888_88",mnemonic:"movqq",syntax:"movqq @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0,0,0,0,0,0,0],value:&[104,136,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_31,constraints:&[],},
Encoding{id:"movqq_a808_88",mnemonic:"movqq",syntax:"movqq @{op1}({op1_offset}), {op2}",mask:&[255,136,0,0,0,0,0,0,0,0],value:&[168,8,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_32,constraints:&[],},
Encoding{id:"movqq_a888_88",mnemonic:"movqq",syntax:"movqq @{op1}({op1_offset}), @{op2}",mask:&[255,136,0,0,0,0,0,0,0,0],value:&[168,136,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_32,constraints:&[],},
Encoding{id:"movqq_e808_88",mnemonic:"movqq",syntax:"movqq @{op1}({op1_offset}), {op2}({op2_offset})",mask:&[255,136,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],value:&[232,8,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_33,constraints:&[],},
Encoding{id:"movqq_e888_88",mnemonic:"movqq",syntax:"movqq @{op1}({op1_offset}), @{op2}({op2_offset})",mask:&[255,136,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],value:&[232,136,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_33,constraints:&[],},
Encoding{id:"loadsp_2900_8f",mnemonic:"loadsp",syntax:"loadsp [flags], {op2}",mask:&[255,143],value:&[41,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_34,constraints:&[],},
Encoding{id:"storesp_2a00_88",mnemonic:"storesp",syntax:"storesp {op1}, {special}",mask:&[255,136],value:&[42,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_35,constraints:&[],},
Encoding{id:"push32_2b00_f8",mnemonic:"push32",syntax:"push32 {op1}",mask:&[255,248],value:&[43,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"push32_2b08_f8",mnemonic:"push32",syntax:"push32 @{op1}",mask:&[255,248],value:&[43,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"push32_ab00_f8",mnemonic:"push32",syntax:"push32 {op1}({op1_offset})",mask:&[255,248,0,0],value:&[171,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_36,constraints:&[],},
Encoding{id:"push32_ab08_f8",mnemonic:"push32",syntax:"push32 @{op1}({op1_offset})",mask:&[255,248,0,0],value:&[171,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_37,constraints:&[],},
Encoding{id:"push64_6b00_f8",mnemonic:"push64",syntax:"push64 {op1}",mask:&[255,248],value:&[107,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"push64_6b08_f8",mnemonic:"push64",syntax:"push64 @{op1}",mask:&[255,248],value:&[107,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"push64_eb00_f8",mnemonic:"push64",syntax:"push64 {op1}({op1_offset})",mask:&[255,248,0,0],value:&[235,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_36,constraints:&[],},
Encoding{id:"push64_eb08_f8",mnemonic:"push64",syntax:"push64 @{op1}({op1_offset})",mask:&[255,248,0,0],value:&[235,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_37,constraints:&[],},
Encoding{id:"pop32_2c00_f8",mnemonic:"pop32",syntax:"pop32 {op1}",mask:&[255,248],value:&[44,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pop32_2c08_f8",mnemonic:"pop32",syntax:"pop32 @{op1}",mask:&[255,248],value:&[44,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pop32_ac00_f8",mnemonic:"pop32",syntax:"pop32 {op1}({op1_offset})",mask:&[255,248,0,0],value:&[172,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_36,constraints:&[],},
Encoding{id:"pop32_ac08_f8",mnemonic:"pop32",syntax:"pop32 @{op1}({op1_offset})",mask:&[255,248,0,0],value:&[172,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_37,constraints:&[],},
Encoding{id:"pop64_6c00_f8",mnemonic:"pop64",syntax:"pop64 {op1}",mask:&[255,248],value:&[108,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pop64_6c08_f8",mnemonic:"pop64",syntax:"pop64 @{op1}",mask:&[255,248],value:&[108,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pop64_ec00_f8",mnemonic:"pop64",syntax:"pop64 {op1}({op1_offset})",mask:&[255,248,0,0],value:&[236,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_36,constraints:&[],},
Encoding{id:"pop64_ec08_f8",mnemonic:"pop64",syntax:"pop64 @{op1}({op1_offset})",mask:&[255,248,0,0],value:&[236,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_37,constraints:&[],},
Encoding{id:"cmpi32weq_2d00_f8",mnemonic:"cmpi32weq",syntax:"cmpi32weq {op1}, {value}",mask:&[255,248,0,0],value:&[45,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_38,constraints:&[],},
Encoding{id:"cmpi32weq_2d08_f8",mnemonic:"cmpi32weq",syntax:"cmpi32weq @{op1}, {value}",mask:&[255,248,0,0],value:&[45,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_38,constraints:&[],},
Encoding{id:"cmpi32weq_2d18_f8",mnemonic:"cmpi32weq",syntax:"cmpi32weq @{op1}({op1_offset}), {value}",mask:&[255,248,0,0,0,0],value:&[45,24,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_39,constraints:&[],},
Encoding{id:"cmpi32deq_ad00_f8",mnemonic:"cmpi32deq",syntax:"cmpi32deq {op1}, {value}",mask:&[255,248,0,0,0,0],value:&[173,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_40,constraints:&[],},
Encoding{id:"cmpi32deq_ad08_f8",mnemonic:"cmpi32deq",syntax:"cmpi32deq @{op1}, {value}",mask:&[255,248,0,0,0,0],value:&[173,8,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_40,constraints:&[],},
Encoding{id:"cmpi32deq_ad18_f8",mnemonic:"cmpi32deq",syntax:"cmpi32deq @{op1}({op1_offset}), {value}",mask:&[255,248,0,0,0,0,0,0],value:&[173,24,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_41,constraints:&[],},
Encoding{id:"cmpi64weq_6d00_f8",mnemonic:"cmpi64weq",syntax:"cmpi64weq {op1}, {value}",mask:&[255,248,0,0],value:&[109,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_38,constraints:&[],},
Encoding{id:"cmpi64weq_6d08_f8",mnemonic:"cmpi64weq",syntax:"cmpi64weq @{op1}, {value}",mask:&[255,248,0,0],value:&[109,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_38,constraints:&[],},
Encoding{id:"cmpi64weq_6d18_f8",mnemonic:"cmpi64weq",syntax:"cmpi64weq @{op1}({op1_offset}), {value}",mask:&[255,248,0,0,0,0],value:&[109,24,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_39,constraints:&[],},
Encoding{id:"cmpi64deq_ed00_f8",mnemonic:"cmpi64deq",syntax:"cmpi64deq {op1}, {value}",mask:&[255,248,0,0,0,0],value:&[237,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_40,constraints:&[],},
Encoding{id:"cmpi64deq_ed08_f8",mnemonic:"cmpi64deq",syntax:"cmpi64deq @{op1}, {value}",mask:&[255,248,0,0,0,0],value:&[237,8,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_40,constraints:&[],},
Encoding{id:"cmpi64deq_ed18_f8",mnemonic:"cmpi64deq",syntax:"cmpi64deq @{op1}({op1_offset}), {value}",mask:&[255,248,0,0,0,0,0,0],value:&[237,24,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_41,constraints:&[],},
Encoding{id:"cmpi32wlte_2e00_f8",mnemonic:"cmpi32wlte",syntax:"cmpi32wlte {op1}, {value}",mask:&[255,248,0,0],value:&[46,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_38,constraints:&[],},
Encoding{id:"cmpi32wlte_2e08_f8",mnemonic:"cmpi32wlte",syntax:"cmpi32wlte @{op1}, {value}",mask:&[255,248,0,0],value:&[46,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_38,constraints:&[],},
Encoding{id:"cmpi32wlte_2e18_f8",mnemonic:"cmpi32wlte",syntax:"cmpi32wlte @{op1}({op1_offset}), {value}",mask:&[255,248,0,0,0,0],value:&[46,24,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_39,constraints:&[],},
Encoding{id:"cmpi32dlte_ae00_f8",mnemonic:"cmpi32dlte",syntax:"cmpi32dlte {op1}, {value}",mask:&[255,248,0,0,0,0],value:&[174,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_40,constraints:&[],},
Encoding{id:"cmpi32dlte_ae08_f8",mnemonic:"cmpi32dlte",syntax:"cmpi32dlte @{op1}, {value}",mask:&[255,248,0,0,0,0],value:&[174,8,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_40,constraints:&[],},
Encoding{id:"cmpi32dlte_ae18_f8",mnemonic:"cmpi32dlte",syntax:"cmpi32dlte @{op1}({op1_offset}), {value}",mask:&[255,248,0,0,0,0,0,0],value:&[174,24,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_41,constraints:&[],},
Encoding{id:"cmpi64wlte_6e00_f8",mnemonic:"cmpi64wlte",syntax:"cmpi64wlte {op1}, {value}",mask:&[255,248,0,0],value:&[110,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_38,constraints:&[],},
Encoding{id:"cmpi64wlte_6e08_f8",mnemonic:"cmpi64wlte",syntax:"cmpi64wlte @{op1}, {value}",mask:&[255,248,0,0],value:&[110,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_38,constraints:&[],},
Encoding{id:"cmpi64wlte_6e18_f8",mnemonic:"cmpi64wlte",syntax:"cmpi64wlte @{op1}({op1_offset}), {value}",mask:&[255,248,0,0,0,0],value:&[110,24,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_39,constraints:&[],},
Encoding{id:"cmpi64dlte_ee00_f8",mnemonic:"cmpi64dlte",syntax:"cmpi64dlte {op1}, {value}",mask:&[255,248,0,0,0,0],value:&[238,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_40,constraints:&[],},
Encoding{id:"cmpi64dlte_ee08_f8",mnemonic:"cmpi64dlte",syntax:"cmpi64dlte @{op1}, {value}",mask:&[255,248,0,0,0,0],value:&[238,8,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_40,constraints:&[],},
Encoding{id:"cmpi64dlte_ee18_f8",mnemonic:"cmpi64dlte",syntax:"cmpi64dlte @{op1}({op1_offset}), {value}",mask:&[255,248,0,0,0,0,0,0],value:&[238,24,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_41,constraints:&[],},
Encoding{id:"cmpi32wgte_2f00_f8",mnemonic:"cmpi32wgte",syntax:"cmpi32wgte {op1}, {value}",mask:&[255,248,0,0],value:&[47,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_38,constraints:&[],},
Encoding{id:"cmpi32wgte_2f08_f8",mnemonic:"cmpi32wgte",syntax:"cmpi32wgte @{op1}, {value}",mask:&[255,248,0,0],value:&[47,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_38,constraints:&[],},
Encoding{id:"cmpi32wgte_2f18_f8",mnemonic:"cmpi32wgte",syntax:"cmpi32wgte @{op1}({op1_offset}), {value}",mask:&[255,248,0,0,0,0],value:&[47,24,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_39,constraints:&[],},
Encoding{id:"cmpi32dgte_af00_f8",mnemonic:"cmpi32dgte",syntax:"cmpi32dgte {op1}, {value}",mask:&[255,248,0,0,0,0],value:&[175,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_40,constraints:&[],},
Encoding{id:"cmpi32dgte_af08_f8",mnemonic:"cmpi32dgte",syntax:"cmpi32dgte @{op1}, {value}",mask:&[255,248,0,0,0,0],value:&[175,8,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_40,constraints:&[],},
Encoding{id:"cmpi32dgte_af18_f8",mnemonic:"cmpi32dgte",syntax:"cmpi32dgte @{op1}({op1_offset}), {value}",mask:&[255,248,0,0,0,0,0,0],value:&[175,24,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_41,constraints:&[],},
Encoding{id:"cmpi64wgte_6f00_f8",mnemonic:"cmpi64wgte",syntax:"cmpi64wgte {op1}, {value}",mask:&[255,248,0,0],value:&[111,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_38,constraints:&[],},
Encoding{id:"cmpi64wgte_6f08_f8",mnemonic:"cmpi64wgte",syntax:"cmpi64wgte @{op1}, {value}",mask:&[255,248,0,0],value:&[111,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_38,constraints:&[],},
Encoding{id:"cmpi64wgte_6f18_f8",mnemonic:"cmpi64wgte",syntax:"cmpi64wgte @{op1}({op1_offset}), {value}",mask:&[255,248,0,0,0,0],value:&[111,24,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_39,constraints:&[],},
Encoding{id:"cmpi64dgte_ef00_f8",mnemonic:"cmpi64dgte",syntax:"cmpi64dgte {op1}, {value}",mask:&[255,248,0,0,0,0],value:&[239,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_40,constraints:&[],},
Encoding{id:"cmpi64dgte_ef08_f8",mnemonic:"cmpi64dgte",syntax:"cmpi64dgte @{op1}, {value}",mask:&[255,248,0,0,0,0],value:&[239,8,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_40,constraints:&[],},
Encoding{id:"cmpi64dgte_ef18_f8",mnemonic:"cmpi64dgte",syntax:"cmpi64dgte @{op1}({op1_offset}), {value}",mask:&[255,248,0,0,0,0,0,0],value:&[239,24,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_41,constraints:&[],},
Encoding{id:"cmpi32wulte_3000_f8",mnemonic:"cmpi32wulte",syntax:"cmpi32wulte {op1}, {value}",mask:&[255,248,0,0],value:&[48,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_38,constraints:&[],},
Encoding{id:"cmpi32wulte_3008_f8",mnemonic:"cmpi32wulte",syntax:"cmpi32wulte @{op1}, {value}",mask:&[255,248,0,0],value:&[48,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_38,constraints:&[],},
Encoding{id:"cmpi32wulte_3018_f8",mnemonic:"cmpi32wulte",syntax:"cmpi32wulte @{op1}({op1_offset}), {value}",mask:&[255,248,0,0,0,0],value:&[48,24,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_39,constraints:&[],},
Encoding{id:"cmpi32dulte_b000_f8",mnemonic:"cmpi32dulte",syntax:"cmpi32dulte {op1}, {value}",mask:&[255,248,0,0,0,0],value:&[176,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_40,constraints:&[],},
Encoding{id:"cmpi32dulte_b008_f8",mnemonic:"cmpi32dulte",syntax:"cmpi32dulte @{op1}, {value}",mask:&[255,248,0,0,0,0],value:&[176,8,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_40,constraints:&[],},
Encoding{id:"cmpi32dulte_b018_f8",mnemonic:"cmpi32dulte",syntax:"cmpi32dulte @{op1}({op1_offset}), {value}",mask:&[255,248,0,0,0,0,0,0],value:&[176,24,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_41,constraints:&[],},
Encoding{id:"cmpi64wulte_7000_f8",mnemonic:"cmpi64wulte",syntax:"cmpi64wulte {op1}, {value}",mask:&[255,248,0,0],value:&[112,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_38,constraints:&[],},
Encoding{id:"cmpi64wulte_7008_f8",mnemonic:"cmpi64wulte",syntax:"cmpi64wulte @{op1}, {value}",mask:&[255,248,0,0],value:&[112,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_38,constraints:&[],},
Encoding{id:"cmpi64wulte_7018_f8",mnemonic:"cmpi64wulte",syntax:"cmpi64wulte @{op1}({op1_offset}), {value}",mask:&[255,248,0,0,0,0],value:&[112,24,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_39,constraints:&[],},
Encoding{id:"cmpi64dulte_f000_f8",mnemonic:"cmpi64dulte",syntax:"cmpi64dulte {op1}, {value}",mask:&[255,248,0,0,0,0],value:&[240,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_40,constraints:&[],},
Encoding{id:"cmpi64dulte_f008_f8",mnemonic:"cmpi64dulte",syntax:"cmpi64dulte @{op1}, {value}",mask:&[255,248,0,0,0,0],value:&[240,8,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_40,constraints:&[],},
Encoding{id:"cmpi64dulte_f018_f8",mnemonic:"cmpi64dulte",syntax:"cmpi64dulte @{op1}({op1_offset}), {value}",mask:&[255,248,0,0,0,0,0,0],value:&[240,24,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_41,constraints:&[],},
Encoding{id:"cmpi32wugte_3100_f8",mnemonic:"cmpi32wugte",syntax:"cmpi32wugte {op1}, {value}",mask:&[255,248,0,0],value:&[49,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_38,constraints:&[],},
Encoding{id:"cmpi32wugte_3108_f8",mnemonic:"cmpi32wugte",syntax:"cmpi32wugte @{op1}, {value}",mask:&[255,248,0,0],value:&[49,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_38,constraints:&[],},
Encoding{id:"cmpi32wugte_3118_f8",mnemonic:"cmpi32wugte",syntax:"cmpi32wugte @{op1}({op1_offset}), {value}",mask:&[255,248,0,0,0,0],value:&[49,24,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_39,constraints:&[],},
Encoding{id:"cmpi32dugte_b100_f8",mnemonic:"cmpi32dugte",syntax:"cmpi32dugte {op1}, {value}",mask:&[255,248,0,0,0,0],value:&[177,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_40,constraints:&[],},
Encoding{id:"cmpi32dugte_b108_f8",mnemonic:"cmpi32dugte",syntax:"cmpi32dugte @{op1}, {value}",mask:&[255,248,0,0,0,0],value:&[177,8,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_40,constraints:&[],},
Encoding{id:"cmpi32dugte_b118_f8",mnemonic:"cmpi32dugte",syntax:"cmpi32dugte @{op1}({op1_offset}), {value}",mask:&[255,248,0,0,0,0,0,0],value:&[177,24,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_41,constraints:&[],},
Encoding{id:"cmpi64wugte_7100_f8",mnemonic:"cmpi64wugte",syntax:"cmpi64wugte {op1}, {value}",mask:&[255,248,0,0],value:&[113,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_38,constraints:&[],},
Encoding{id:"cmpi64wugte_7108_f8",mnemonic:"cmpi64wugte",syntax:"cmpi64wugte @{op1}, {value}",mask:&[255,248,0,0],value:&[113,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_38,constraints:&[],},
Encoding{id:"cmpi64wugte_7118_f8",mnemonic:"cmpi64wugte",syntax:"cmpi64wugte @{op1}({op1_offset}), {value}",mask:&[255,248,0,0,0,0],value:&[113,24,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_39,constraints:&[],},
Encoding{id:"cmpi64dugte_f100_f8",mnemonic:"cmpi64dugte",syntax:"cmpi64dugte {op1}, {value}",mask:&[255,248,0,0,0,0],value:&[241,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_40,constraints:&[],},
Encoding{id:"cmpi64dugte_f108_f8",mnemonic:"cmpi64dugte",syntax:"cmpi64dugte @{op1}, {value}",mask:&[255,248,0,0,0,0],value:&[241,8,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_40,constraints:&[],},
Encoding{id:"cmpi64dugte_f118_f8",mnemonic:"cmpi64dugte",syntax:"cmpi64dugte @{op1}({op1_offset}), {value}",mask:&[255,248,0,0,0,0,0,0],value:&[241,24,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_41,constraints:&[],},
Encoding{id:"movnw_3200_88",mnemonic:"movnw",syntax:"movnw {op1}, {op2}",mask:&[255,136],value:&[50,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movnw_3280_88",mnemonic:"movnw",syntax:"movnw {op1}, @{op2}",mask:&[255,136],value:&[50,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movnw_7200_88",mnemonic:"movnw",syntax:"movnw {op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[114,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"movnw_7280_88",mnemonic:"movnw",syntax:"movnw {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[114,128,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"movnw_3208_88",mnemonic:"movnw",syntax:"movnw @{op1}, {op2}",mask:&[255,136],value:&[50,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movnw_3288_88",mnemonic:"movnw",syntax:"movnw @{op1}, @{op2}",mask:&[255,136],value:&[50,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movnw_7208_88",mnemonic:"movnw",syntax:"movnw @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0],value:&[114,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"movnw_7288_88",mnemonic:"movnw",syntax:"movnw @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0],value:&[114,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"movnw_b208_88",mnemonic:"movnw",syntax:"movnw @{op1}({op1_offset}), {op2}",mask:&[255,136,0,0],value:&[178,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_23,constraints:&[],},
Encoding{id:"movnw_b288_88",mnemonic:"movnw",syntax:"movnw @{op1}({op1_offset}), @{op2}",mask:&[255,136,0,0],value:&[178,136,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_23,constraints:&[],},
Encoding{id:"movnw_f208_88",mnemonic:"movnw",syntax:"movnw @{op1}({op1_offset}), {op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[242,8,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_24,constraints:&[],},
Encoding{id:"movnw_f288_88",mnemonic:"movnw",syntax:"movnw @{op1}({op1_offset}), @{op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[242,136,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_24,constraints:&[],},
Encoding{id:"movnd_3300_88",mnemonic:"movnd",syntax:"movnd {op1}, {op2}",mask:&[255,136],value:&[51,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movnd_3380_88",mnemonic:"movnd",syntax:"movnd {op1}, @{op2}",mask:&[255,136],value:&[51,128],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movnd_7300_88",mnemonic:"movnd",syntax:"movnd {op1}, {op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[115,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_25,constraints:&[],},
Encoding{id:"movnd_7380_88",mnemonic:"movnd",syntax:"movnd {op1}, @{op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[115,128,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_25,constraints:&[],},
Encoding{id:"movnd_3308_88",mnemonic:"movnd",syntax:"movnd @{op1}, {op2}",mask:&[255,136],value:&[51,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movnd_3388_88",mnemonic:"movnd",syntax:"movnd @{op1}, @{op2}",mask:&[255,136],value:&[51,136],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"movnd_7308_88",mnemonic:"movnd",syntax:"movnd @{op1}, {op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[115,8,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_25,constraints:&[],},
Encoding{id:"movnd_7388_88",mnemonic:"movnd",syntax:"movnd @{op1}, @{op2}({op2_offset})",mask:&[255,136,0,0,0,0],value:&[115,136,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_25,constraints:&[],},
Encoding{id:"movnd_b308_88",mnemonic:"movnd",syntax:"movnd @{op1}({op1_offset}), {op2}",mask:&[255,136,0,0,0,0],value:&[179,8,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_26,constraints:&[],},
Encoding{id:"movnd_b388_88",mnemonic:"movnd",syntax:"movnd @{op1}({op1_offset}), @{op2}",mask:&[255,136,0,0,0,0],value:&[179,136,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_26,constraints:&[],},
Encoding{id:"movnd_f308_88",mnemonic:"movnd",syntax:"movnd @{op1}({op1_offset}), {op2}({op2_offset})",mask:&[255,136,0,0,0,0,0,0,0,0],value:&[243,8,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_27,constraints:&[],},
Encoding{id:"movnd_f388_88",mnemonic:"movnd",syntax:"movnd @{op1}({op1_offset}), @{op2}({op2_offset})",mask:&[255,136,0,0,0,0,0,0,0,0],value:&[243,136,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_27,constraints:&[],},
Encoding{id:"pushn_3500_f8",mnemonic:"pushn",syntax:"pushn {op1}",mask:&[255,248],value:&[53,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pushn_3508_f8",mnemonic:"pushn",syntax:"pushn @{op1}",mask:&[255,248],value:&[53,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pushn_b500_f8",mnemonic:"pushn",syntax:"pushn {op1}({op1_offset})",mask:&[255,248,0,0],value:&[181,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_36,constraints:&[],},
Encoding{id:"pushn_b508_f8",mnemonic:"pushn",syntax:"pushn @{op1}({op1_offset})",mask:&[255,248,0,0],value:&[181,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_37,constraints:&[],},
Encoding{id:"popn_3600_f8",mnemonic:"popn",syntax:"popn {op1}",mask:&[255,248],value:&[54,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"popn_3608_f8",mnemonic:"popn",syntax:"popn @{op1}",mask:&[255,248],value:&[54,8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"popn_b600_f8",mnemonic:"popn",syntax:"popn {op1}({op1_offset})",mask:&[255,248,0,0],value:&[182,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_36,constraints:&[],},
Encoding{id:"popn_b608_f8",mnemonic:"popn",syntax:"popn @{op1}({op1_offset})",mask:&[255,248,0,0],value:&[182,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_37,constraints:&[],},
Encoding{id:"movibw_7700_f8",mnemonic:"movibw",syntax:"movibw {op1}, {value}",mask:&[255,248,0,0],value:&[119,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_38,constraints:&[],},
Encoding{id:"movibw_7708_f8",mnemonic:"movibw",syntax:"movibw @{op1}, {value}",mask:&[255,248,0,0],value:&[119,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_38,constraints:&[],},
Encoding{id:"movibw_7748_f8",mnemonic:"movibw",syntax:"movibw @{op1}({op1_offset}), {value}",mask:&[255,248,0,0,0,0],value:&[119,72,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_39,constraints:&[],},
Encoding{id:"movibd_b700_f8",mnemonic:"movibd",syntax:"movibd {op1}, {value}",mask:&[255,248,0,0,0,0],value:&[183,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_40,constraints:&[],},
Encoding{id:"movibd_b708_f8",mnemonic:"movibd",syntax:"movibd @{op1}, {value}",mask:&[255,248,0,0,0,0],value:&[183,8,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_40,constraints:&[],},
Encoding{id:"movibd_b748_f8",mnemonic:"movibd",syntax:"movibd @{op1}({op1_offset}), {value}",mask:&[255,248,0,0,0,0,0,0],value:&[183,72,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_41,constraints:&[],},
Encoding{id:"movibq_f700_f8",mnemonic:"movibq",syntax:"movibq {op1}, {value}",mask:&[255,248,0,0,0,0,0,0,0,0],value:&[247,0,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_42,constraints:&[],},
Encoding{id:"movibq_f708_f8",mnemonic:"movibq",syntax:"movibq @{op1}, {value}",mask:&[255,248,0,0,0,0,0,0,0,0],value:&[247,8,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_42,constraints:&[],},
Encoding{id:"movibq_f748_f8",mnemonic:"movibq",syntax:"movibq @{op1}({op1_offset}), {value}",mask:&[255,248,0,0,0,0,0,0,0,0,0,0],value:&[247,72,0,0,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_43,constraints:&[],},
Encoding{id:"moviww_7710_f8",mnemonic:"moviww",syntax:"moviww {op1}, {value}",mask:&[255,248,0,0],value:&[119,16,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_38,constraints:&[],},
Encoding{id:"moviww_7718_f8",mnemonic:"moviww",syntax:"moviww @{op1}, {value}",mask:&[255,248,0,0],value:&[119,24,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_38,constraints:&[],},
Encoding{id:"moviww_7758_f8",mnemonic:"moviww",syntax:"moviww @{op1}({op1_offset}), {value}",mask:&[255,248,0,0,0,0],value:&[119,88,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_39,constraints:&[],},
Encoding{id:"moviwd_b710_f8",mnemonic:"moviwd",syntax:"moviwd {op1}, {value}",mask:&[255,248,0,0,0,0],value:&[183,16,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_40,constraints:&[],},
Encoding{id:"moviwd_b718_f8",mnemonic:"moviwd",syntax:"moviwd @{op1}, {value}",mask:&[255,248,0,0,0,0],value:&[183,24,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_40,constraints:&[],},
Encoding{id:"moviwd_b758_f8",mnemonic:"moviwd",syntax:"moviwd @{op1}({op1_offset}), {value}",mask:&[255,248,0,0,0,0,0,0],value:&[183,88,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_41,constraints:&[],},
Encoding{id:"moviwq_f710_f8",mnemonic:"moviwq",syntax:"moviwq {op1}, {value}",mask:&[255,248,0,0,0,0,0,0,0,0],value:&[247,16,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_42,constraints:&[],},
Encoding{id:"moviwq_f718_f8",mnemonic:"moviwq",syntax:"moviwq @{op1}, {value}",mask:&[255,248,0,0,0,0,0,0,0,0],value:&[247,24,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_42,constraints:&[],},
Encoding{id:"moviwq_f758_f8",mnemonic:"moviwq",syntax:"moviwq @{op1}({op1_offset}), {value}",mask:&[255,248,0,0,0,0,0,0,0,0,0,0],value:&[247,88,0,0,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_43,constraints:&[],},
Encoding{id:"movidw_7720_f8",mnemonic:"movidw",syntax:"movidw {op1}, {value}",mask:&[255,248,0,0],value:&[119,32,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_38,constraints:&[],},
Encoding{id:"movidw_7728_f8",mnemonic:"movidw",syntax:"movidw @{op1}, {value}",mask:&[255,248,0,0],value:&[119,40,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_38,constraints:&[],},
Encoding{id:"movidw_7768_f8",mnemonic:"movidw",syntax:"movidw @{op1}({op1_offset}), {value}",mask:&[255,248,0,0,0,0],value:&[119,104,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_39,constraints:&[],},
Encoding{id:"movidd_b720_f8",mnemonic:"movidd",syntax:"movidd {op1}, {value}",mask:&[255,248,0,0,0,0],value:&[183,32,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_40,constraints:&[],},
Encoding{id:"movidd_b728_f8",mnemonic:"movidd",syntax:"movidd @{op1}, {value}",mask:&[255,248,0,0,0,0],value:&[183,40,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_40,constraints:&[],},
Encoding{id:"movidd_b768_f8",mnemonic:"movidd",syntax:"movidd @{op1}({op1_offset}), {value}",mask:&[255,248,0,0,0,0,0,0],value:&[183,104,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_41,constraints:&[],},
Encoding{id:"movidq_f720_f8",mnemonic:"movidq",syntax:"movidq {op1}, {value}",mask:&[255,248,0,0,0,0,0,0,0,0],value:&[247,32,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_42,constraints:&[],},
Encoding{id:"movidq_f728_f8",mnemonic:"movidq",syntax:"movidq @{op1}, {value}",mask:&[255,248,0,0,0,0,0,0,0,0],value:&[247,40,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_42,constraints:&[],},
Encoding{id:"movidq_f768_f8",mnemonic:"movidq",syntax:"movidq @{op1}({op1_offset}), {value}",mask:&[255,248,0,0,0,0,0,0,0,0,0,0],value:&[247,104,0,0,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_43,constraints:&[],},
Encoding{id:"moviqw_7730_f8",mnemonic:"moviqw",syntax:"moviqw {op1}, {value}",mask:&[255,248,0,0],value:&[119,48,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_38,constraints:&[],},
Encoding{id:"moviqw_7738_f8",mnemonic:"moviqw",syntax:"moviqw @{op1}, {value}",mask:&[255,248,0,0],value:&[119,56,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_38,constraints:&[],},
Encoding{id:"moviqw_7778_f8",mnemonic:"moviqw",syntax:"moviqw @{op1}({op1_offset}), {value}",mask:&[255,248,0,0,0,0],value:&[119,120,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_39,constraints:&[],},
Encoding{id:"moviqd_b730_f8",mnemonic:"moviqd",syntax:"moviqd {op1}, {value}",mask:&[255,248,0,0,0,0],value:&[183,48,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_40,constraints:&[],},
Encoding{id:"moviqd_b738_f8",mnemonic:"moviqd",syntax:"moviqd @{op1}, {value}",mask:&[255,248,0,0,0,0],value:&[183,56,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_40,constraints:&[],},
Encoding{id:"moviqd_b778_f8",mnemonic:"moviqd",syntax:"moviqd @{op1}({op1_offset}), {value}",mask:&[255,248,0,0,0,0,0,0],value:&[183,120,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_41,constraints:&[],},
Encoding{id:"moviqq_f730_f8",mnemonic:"moviqq",syntax:"moviqq {op1}, {value}",mask:&[255,248,0,0,0,0,0,0,0,0],value:&[247,48,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_42,constraints:&[],},
Encoding{id:"moviqq_f738_f8",mnemonic:"moviqq",syntax:"moviqq @{op1}, {value}",mask:&[255,248,0,0,0,0,0,0,0,0],value:&[247,56,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_42,constraints:&[],},
Encoding{id:"moviqq_f778_f8",mnemonic:"moviqq",syntax:"moviqq @{op1}({op1_offset}), {value}",mask:&[255,248,0,0,0,0,0,0,0,0,0,0],value:&[247,120,0,0,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_43,constraints:&[],},
Encoding{id:"movinw_7800_f8",mnemonic:"movinw",syntax:"movinw {op1}, ({index})",mask:&[255,248,0,0],value:&[120,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_44,constraints:&[],},
Encoding{id:"movinw_7808_f8",mnemonic:"movinw",syntax:"movinw @{op1}, ({index})",mask:&[255,248,0,0],value:&[120,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_44,constraints:&[],},
Encoding{id:"movinw_7848_f8",mnemonic:"movinw",syntax:"movinw @{op1}({op1_offset}), ({index})",mask:&[255,248,0,0,0,0],value:&[120,72,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_45,constraints:&[],},
Encoding{id:"movind_b800_f8",mnemonic:"movind",syntax:"movind {op1}, ({index})",mask:&[255,248,0,0,0,0],value:&[184,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_46,constraints:&[],},
Encoding{id:"movind_b808_f8",mnemonic:"movind",syntax:"movind @{op1}, ({index})",mask:&[255,248,0,0,0,0],value:&[184,8,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_46,constraints:&[],},
Encoding{id:"movind_b848_f8",mnemonic:"movind",syntax:"movind @{op1}({op1_offset}), ({index})",mask:&[255,248,0,0,0,0,0,0],value:&[184,72,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_47,constraints:&[],},
Encoding{id:"movinq_f800_f8",mnemonic:"movinq",syntax:"movinq {op1}, ({index})",mask:&[255,248,0,0,0,0,0,0,0,0],value:&[248,0,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_48,constraints:&[],},
Encoding{id:"movinq_f808_f8",mnemonic:"movinq",syntax:"movinq @{op1}, ({index})",mask:&[255,248,0,0,0,0,0,0,0,0],value:&[248,8,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_48,constraints:&[],},
Encoding{id:"movinq_f848_f8",mnemonic:"movinq",syntax:"movinq @{op1}({op1_offset}), ({index})",mask:&[255,248,0,0,0,0,0,0,0,0,0,0],value:&[248,72,0,0,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_49,constraints:&[],},
Encoding{id:"movrelw_7900_f8",mnemonic:"movrelw",syntax:"movrelw {op1}, {target}",mask:&[255,248,0,0],value:&[121,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_50,constraints:&[],},
Encoding{id:"movrelw_7908_f8",mnemonic:"movrelw",syntax:"movrelw @{op1}, {target}",mask:&[255,248,0,0],value:&[121,8,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_50,constraints:&[],},
Encoding{id:"movrelw_7948_f8",mnemonic:"movrelw",syntax:"movrelw @{op1}({op1_offset}), {target}",mask:&[255,248,0,0,0,0],value:&[121,72,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_51,constraints:&[],},
Encoding{id:"movreld_b900_f8",mnemonic:"movreld",syntax:"movreld {op1}, {target}",mask:&[255,248,0,0,0,0],value:&[185,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_52,constraints:&[],},
Encoding{id:"movreld_b908_f8",mnemonic:"movreld",syntax:"movreld @{op1}, {target}",mask:&[255,248,0,0,0,0],value:&[185,8,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_52,constraints:&[],},
Encoding{id:"movreld_b948_f8",mnemonic:"movreld",syntax:"movreld @{op1}({op1_offset}), {target}",mask:&[255,248,0,0,0,0,0,0],value:&[185,72,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_53,constraints:&[],},
Encoding{id:"movrelq_f900_f8",mnemonic:"movrelq",syntax:"movrelq {op1}, {target}",mask:&[255,248,0,0,0,0,0,0,0,0],value:&[249,0,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_54,constraints:&[],},
Encoding{id:"movrelq_f908_f8",mnemonic:"movrelq",syntax:"movrelq @{op1}, {target}",mask:&[255,248,0,0,0,0,0,0,0,0],value:&[249,8,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_54,constraints:&[],},
Encoding{id:"movrelq_f948_f8",mnemonic:"movrelq",syntax:"movrelq @{op1}({op1_offset}), {target}",mask:&[255,248,0,0,0,0,0,0,0,0,0,0],value:&[249,72,0,0,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_55,constraints:&[],},
];
pub const MAX_OPERANDS: usize = 4;
static ENCODING_IDS: &[(&str,usize)] = &[
("add32_0c00_88",154),
("add32_0c08_88",158),
("add32_0c80_88",155),
("add32_0c88_88",159),
("add32_8c00_88",156),
("add32_8c08_88",160),
("add32_8c80_88",157),
("add32_8c88_88",161),
("add64_4c00_88",162),
("add64_4c08_88",166),
("add64_4c80_88",163),
("add64_4c88_88",167),
("add64_cc00_88",164),
("add64_cc08_88",168),
("add64_cc80_88",165),
("add64_cc88_88",169),
("and32_1400_88",282),
("and32_1408_88",286),
("and32_1480_88",283),
("and32_1488_88",287),
("and32_9400_88",284),
("and32_9408_88",288),
("and32_9480_88",285),
("and32_9488_88",289),
("and64_5400_88",290),
("and64_5408_88",294),
("and64_5480_88",291),
("and64_5488_88",295),
("and64_d400_88",292),
("and64_d408_88",296),
("and64_d480_88",293),
("and64_d488_88",297),
("ashr32_1900_88",362),
("ashr32_1908_88",366),
("ashr32_1980_88",363),
("ashr32_1988_88",367),
("ashr32_9900_88",364),
("ashr32_9908_88",368),
("ashr32_9980_88",365),
("ashr32_9988_88",369),
("ashr64_5900_88",370),
("ashr64_5908_88",374),
("ashr64_5980_88",371),
("ashr64_5988_88",375),
("ashr64_d900_88",372),
("ashr64_d908_88",376),
("ashr64_d980_88",373),
("ashr64_d988_88",377),
("break_0000_00",0),
("call32_0300_f8",60),
("call32_0308_f8",61),
("call32_0310_f8",65),
("call32_0318_f8",66),
("call32_8300_f8",62),
("call32_8300_ff",59),
("call32_8308_f8",63),
("call32_8310_f8",67),
("call32_8310_ff",64),
("call32_8318_f8",68),
("call64_c300_ff",57),
("call64_c300_ff_bits",58),
("callex32_0320_f8",72),
("callex32_0328_f8",73),
("callex32_0330_f8",77),
("callex32_0338_f8",78),
("callex32_8320_f8",74),
("callex32_8320_ff",71),
("callex32_8328_f8",75),
("callex32_8330_f8",79),
("callex32_8330_ff",76),
("callex32_8338_f8",80),
("callex64_c320_ff",69),
("callex64_c320_ff_bits",70),
("cmp32eq_0500_88",82),
("cmp32eq_0580_88",83),
("cmp32eq_8500_88",84),
("cmp32eq_8580_88",85),
("cmp32gte_0700_88",98),
("cmp32gte_0780_88",99),
("cmp32gte_8700_88",100),
("cmp32gte_8780_88",101),
("cmp32lte_0600_88",90),
("cmp32lte_0680_88",91),
("cmp32lte_8600_88",92),
("cmp32lte_8680_88",93),
("cmp32ugte_0900_88",114),
("cmp32ugte_0980_88",115),
("cmp32ugte_8900_88",116),
("cmp32ugte_8980_88",117),
("cmp32ulte_0800_88",106),
("cmp32ulte_0880_88",107),
("cmp32ulte_8800_88",108),
("cmp32ulte_8880_88",109),
("cmp64eq_4500_88",86),
("cmp64eq_4580_88",87),
("cmp64eq_c500_88",88),
("cmp64eq_c580_88",89),
("cmp64gte_4700_88",102),
("cmp64gte_4780_88",103),
("cmp64gte_c700_88",104),
("cmp64gte_c780_88",105),
("cmp64lte_4600_88",94),
("cmp64lte_4680_88",95),
("cmp64lte_c600_88",96),
("cmp64lte_c680_88",97),
("cmp64ugte_4900_88",118),
("cmp64ugte_4980_88",119),
("cmp64ugte_c900_88",120),
("cmp64ugte_c980_88",121),
("cmp64ulte_4800_88",110),
("cmp64ulte_4880_88",111),
("cmp64ulte_c800_88",112),
("cmp64ulte_c880_88",113),
("cmpi32deq_ad00_f8",579),
("cmpi32deq_ad08_f8",580),
("cmpi32deq_ad18_f8",581),
("cmpi32dgte_af00_f8",603),
("cmpi32dgte_af08_f8",604),
("cmpi32dgte_af18_f8",605),
("cmpi32dlte_ae00_f8",591),
("cmpi32dlte_ae08_f8",592),
("cmpi32dlte_ae18_f8",593),
("cmpi32dugte_b100_f8",627),
("cmpi32dugte_b108_f8",628),
("cmpi32dugte_b118_f8",629),
("cmpi32dulte_b000_f8",615),
("cmpi32dulte_b008_f8",616),
("cmpi32dulte_b018_f8",617),
("cmpi32weq_2d00_f8",576),
("cmpi32weq_2d08_f8",577),
("cmpi32weq_2d18_f8",578),
("cmpi32wgte_2f00_f8",600),
("cmpi32wgte_2f08_f8",601),
("cmpi32wgte_2f18_f8",602),
("cmpi32wlte_2e00_f8",588),
("cmpi32wlte_2e08_f8",589),
("cmpi32wlte_2e18_f8",590),
("cmpi32wugte_3100_f8",624),
("cmpi32wugte_3108_f8",625),
("cmpi32wugte_3118_f8",626),
("cmpi32wulte_3000_f8",612),
("cmpi32wulte_3008_f8",613),
("cmpi32wulte_3018_f8",614),
("cmpi64deq_ed00_f8",585),
("cmpi64deq_ed08_f8",586),
("cmpi64deq_ed18_f8",587),
("cmpi64dgte_ef00_f8",609),
("cmpi64dgte_ef08_f8",610),
("cmpi64dgte_ef18_f8",611),
("cmpi64dlte_ee00_f8",597),
("cmpi64dlte_ee08_f8",598),
("cmpi64dlte_ee18_f8",599),
("cmpi64dugte_f100_f8",633),
("cmpi64dugte_f108_f8",634),
("cmpi64dugte_f118_f8",635),
("cmpi64dulte_f000_f8",621),
("cmpi64dulte_f008_f8",622),
("cmpi64dulte_f018_f8",623),
("cmpi64weq_6d00_f8",582),
("cmpi64weq_6d08_f8",583),
("cmpi64weq_6d18_f8",584),
("cmpi64wgte_6f00_f8",606),
("cmpi64wgte_6f08_f8",607),
("cmpi64wgte_6f18_f8",608),
("cmpi64wlte_6e00_f8",594),
("cmpi64wlte_6e08_f8",595),
("cmpi64wlte_6e18_f8",596),
("cmpi64wugte_7100_f8",630),
("cmpi64wugte_7108_f8",631),
("cmpi64wugte_7118_f8",632),
("cmpi64wulte_7000_f8",618),
("cmpi64wulte_7008_f8",619),
("cmpi64wulte_7018_f8",620),
("div32_1000_88",218),
("div32_1008_88",222),
("div32_1080_88",219),
("div32_1088_88",223),
("div32_9000_88",220),
("div32_9008_88",224),
("div32_9080_88",221),
("div32_9088_88",225),
("div64_5000_88",226),
("div64_5008_88",230),
("div64_5080_88",227),
("div64_5088_88",231),
("div64_d000_88",228),
("div64_d008_88",232),
("div64_d080_88",229),
("div64_d088_88",233),
("divu32_1100_88",234),
("divu32_1108_88",238),
("divu32_1180_88",235),
("divu32_1188_88",239),
("divu32_9100_88",236),
("divu32_9108_88",240),
("divu32_9180_88",237),
("divu32_9188_88",241),
("divu64_5100_88",242),
("divu64_5108_88",246),
("divu64_5180_88",243),
("divu64_5188_88",247),
("divu64_d100_88",244),
("divu64_d108_88",248),
("divu64_d180_88",245),
("divu64_d188_88",249),
("extndb32_1a00_88",378),
("extndb32_1a08_88",382),
("extndb32_1a80_88",379),
("extndb32_1a88_88",383),
("extndb32_9a00_88",380),
("extndb32_9a08_88",384),
("extndb32_9a80_88",381),
("extndb32_9a88_88",385),
("extndb64_5a00_88",386),
("extndb64_5a08_88",390),
("extndb64_5a80_88",387),
("extndb64_5a88_88",391),
("extndb64_da00_88",388),
("extndb64_da08_88",392),
("extndb64_da80_88",389),
("extndb64_da88_88",393),
("extndd32_1c00_88",410),
("extndd32_1c08_88",414),
("extndd32_1c80_88",411),
("extndd32_1c88_88",415),
("extndd32_9c00_88",412),
("extndd32_9c08_88",416),
("extndd32_9c80_88",413),
("extndd32_9c88_88",417),
("extndd64_5c00_88",418),
("extndd64_5c08_88",422),
("extndd64_5c80_88",419),
("extndd64_5c88_88",423),
("extndd64_dc00_88",420),
("extndd64_dc08_88",424),
("extndd64_dc80_88",421),
("extndd64_dc88_88",425),
("extndw32_1b00_88",394),
("extndw32_1b08_88",398),
("extndw32_1b80_88",395),
("extndw32_1b88_88",399),
("extndw32_9b00_88",396),
("extndw32_9b08_88",400),
("extndw32_9b80_88",397),
("extndw32_9b88_88",401),
("extndw64_5b00_88",402),
("extndw64_5b08_88",406),
("extndw64_5b80_88",403),
("extndw64_5b88_88",407),
("extndw64_db00_88",404),
("extndw64_db08_88",408),
("extndw64_db80_88",405),
("extndw64_db88_88",409),
("jmp32_0100_f8",5),
("jmp32_0100_f8_bits",6),
("jmp32_0108_f8",7),
("jmp32_0108_f8_bits",8),
("jmp32_0110_f8",17),
("jmp32_0110_f8_bits",18),
("jmp32_0118_f8",19),
("jmp32_0118_f8_bits",20),
("jmp32_8100_f8",9),
("jmp32_8100_f8_bits",10),
("jmp32_8100_ff",3),
("jmp32_8100_ff_bits",4),
("jmp32_8108_f8",11),
("jmp32_8108_f8_bits",12),
("jmp32_8110_f8",21),
("jmp32_8110_f8_bits",22),
("jmp32_8110_ff",15),
("jmp32_8110_ff_bits",16),
("jmp32_8118_f8",23),
("jmp32_8118_f8_bits",24),
("jmp32cc_0180_f8",28),
("jmp32cc_0188_f8",29),
("jmp32cc_0190_f8",35),
("jmp32cc_0198_f8",36),
("jmp32cc_8180_f8",30),
("jmp32cc_8180_ff",27),
("jmp32cc_8188_f8",31),
("jmp32cc_8190_f8",37),
("jmp32cc_8190_ff",34),
("jmp32cc_8198_f8",38),
("jmp32cs_01c0_f8",42),
("jmp32cs_01c8_f8",43),
("jmp32cs_01d0_f8",49),
("jmp32cs_01d8_f8",50),
("jmp32cs_81c0_f8",44),
("jmp32cs_81c0_ff",41),
("jmp32cs_81c8_f8",45),
("jmp32cs_81d0_f8",51),
("jmp32cs_81d0_ff",48),
("jmp32cs_81d8_f8",52),
("jmp64_c100_ff",1),
("jmp64_c100_ff_bits",2),
("jmp64_c110_ff",13),
("jmp64_c110_ff_bits",14),
("jmp64cc_c180_ff",25),
("jmp64cc_c180_ff_bits",26),
("jmp64cc_c190_ff",32),
("jmp64cc_c190_ff_bits",33),
("jmp64cs_c1c0_ff",39),
("jmp64cs_c1c0_ff_bits",40),
("jmp64cs_c1d0_ff",46),
("jmp64cs_c1d0_ff_bits",47),
("jmp8_0200_00",53),
("jmp8_0200_00_bits",54),
("jmp8cc_8200_00",55),
("jmp8cs_c200_00",56),
("loadsp_2900_8f",558),
("mod32_1200_88",250),
("mod32_1208_88",254),
("mod32_1280_88",251),
("mod32_1288_88",255),
("mod32_9200_88",252),
("mod32_9208_88",256),
("mod32_9280_88",253),
("mod32_9288_88",257),
("mod64_5200_88",258),
("mod64_5208_88",262),
("mod64_5280_88",259),
("mod64_5288_88",263),
("mod64_d200_88",260),
("mod64_d208_88",264),
("mod64_d280_88",261),
("mod64_d288_88",265),
("modu32_1300_88",266),
("modu32_1308_88",270),
("modu32_1380_88",267),
("modu32_1388_88",271),
("modu32_9300_88",268),
("modu32_9308_88",272),
("modu32_9380_88",269),
("modu32_9388_88",273),
("modu64_5300_88",274),
("modu64_5308_88",278),
("modu64_5380_88",275),
("modu64_5388_88",279),
("modu64_d300_88",276),
("modu64_d308_88",280),
("modu64_d380_88",277),
("modu64_d388_88",281),
("movbd_2100_88",474),
("movbd_2108_88",478),
("movbd_2180_88",475),
("movbd_2188_88",479),
("movbd_6100_88",476),
("movbd_6108_88",480),
("movbd_6180_88",477),
("movbd_6188_88",481),
("movbd_a108_88",482),
("movbd_a188_88",483),
("movbd_e108_88",484),
("movbd_e188_88",485),
("movbw_1d00_88",426),
("movbw_1d08_88",430),
("movbw_1d80_88",427),
("movbw_1d88_88",431),
("movbw_5d00_88",428),
("movbw_5d08_88",432),
("movbw_5d80_88",429),
("movbw_5d88_88",433),
("movbw_9d08_88",434),
("movbw_9d88_88",435),
("movbw_dd08_88",436),
("movbw_dd88_88",437),
("movdd_2300_88",498),
("movdd_2308_88",502),
("movdd_2380_88",499),
("movdd_2388_88",503),
("movdd_6300_88",500),
("movdd_6308_88",504),
("movdd_6380_88",501),
("movdd_6388_88",505),
("movdd_a308_88",506),
("movdd_a388_88",507),
("movdd_e308_88",508),
("movdd_e388_88",509),
("movdw_1f00_88",450),
("movdw_1f08_88",454),
("movdw_1f80_88",451),
("movdw_1f88_88",455),
("movdw_5f00_88",452),
("movdw_5f08_88",456),
("movdw_5f80_88",453),
("movdw_5f88_88",457),
("movdw_9f08_88",458),
("movdw_9f88_88",459),
("movdw_df08_88",460),
("movdw_df88_88",461),
("movibd_b700_f8",671),
("movibd_b708_f8",672),
("movibd_b748_f8",673),
("movibq_f700_f8",674),
("movibq_f708_f8",675),
("movibq_f748_f8",676),
("movibw_7700_f8",668),
("movibw_7708_f8",669),
("movibw_7748_f8",670),
("movidd_b720_f8",689),
("movidd_b728_f8",690),
("movidd_b768_f8",691),
("movidq_f720_f8",692),
("movidq_f728_f8",693),
("movidq_f768_f8",694),
("movidw_7720_f8",686),
("movidw_7728_f8",687),
("movidw_7768_f8",688),
("movind_b800_f8",707),
("movind_b808_f8",708),
("movind_b848_f8",709),
("movinq_f800_f8",710),
("movinq_f808_f8",711),
("movinq_f848_f8",712),
("movinw_7800_f8",704),
("movinw_7808_f8",705),
("movinw_7848_f8",706),
("moviqd_b730_f8",698),
("moviqd_b738_f8",699),
("moviqd_b778_f8",700),
("moviqq_f730_f8",701),
("moviqq_f738_f8",702),
("moviqq_f778_f8",703),
("moviqw_7730_f8",695),
("moviqw_7738_f8",696),
("moviqw_7778_f8",697),
("moviwd_b710_f8",680),
("moviwd_b718_f8",681),
("moviwd_b758_f8",682),
("moviwq_f710_f8",683),
("moviwq_f718_f8",684),
("moviwq_f758_f8",685),
("moviww_7710_f8",677),
("moviww_7718_f8",678),
("moviww_7758_f8",679),
("movnd_3300_88",648),
("movnd_3308_88",652),
("movnd_3380_88",649),
("movnd_3388_88",653),
("movnd_7300_88",650),
("movnd_7308_88",654),
("movnd_7380_88",651),
("movnd_7388_88",655),
("movnd_b308_88",656),
("movnd_b388_88",657),
("movnd_f308_88",658),
("movnd_f388_88",659),
("movnw_3200_88",636),
("movnw_3208_88",640),
("movnw_3280_88",637),
("movnw_3288_88",641),
("movnw_7200_88",638),
("movnw_7208_88",642),
("movnw_7280_88",639),
("movnw_7288_88",643),
("movnw_b208_88",644),
("movnw_b288_88",645),
("movnw_f208_88",646),
("movnw_f288_88",647),
("movqd_2400_88",510),
("movqd_2408_88",514),
("movqd_2480_88",511),
("movqd_2488_88",515),
("movqd_6400_88",512),
("movqd_6408_88",516),
("movqd_6480_88",513),
("movqd_6488_88",517),
("movqd_a408_88",518),
("movqd_a488_88",519),
("movqd_e408_88",520),
("movqd_e488_88",521),
("movqq_2800_88",546),
("movqq_2808_88",550),
("movqq_2880_88",547),
("movqq_2888_88",551),
("movqq_6800_88",548),
("movqq_6808_88",552),
("movqq_6880_88",549),
("movqq_6888_88",553),
("movqq_a808_88",554),
("movqq_a888_88",555),
("movqq_e808_88",556),
("movqq_e888_88",557),
("movqw_2000_88",462),
("movqw_2008_88",466),
("movqw_2080_88",463),
("movqw_2088_88",467),
("movqw_6000_88",464),
("movqw_6008_88",468),
("movqw_6080_88",465),
("movqw_6088_88",469),
("movqw_a008_88",470),
("movqw_a088_88",471),
("movqw_e008_88",472),
("movqw_e088_88",473),
("movreld_b900_f8",716),
("movreld_b908_f8",717),
("movreld_b948_f8",718),
("movrelq_f900_f8",719),
("movrelq_f908_f8",720),
("movrelq_f948_f8",721),
("movrelw_7900_f8",713),
("movrelw_7908_f8",714),
("movrelw_7948_f8",715),
("movsnd_2600_88",534),
("movsnd_2608_88",538),
("movsnd_2680_88",535),
("movsnd_2688_88",539),
("movsnd_6600_88",536),
("movsnd_6608_88",540),
("movsnd_6680_88",537),
("movsnd_6688_88",541),
("movsnd_a608_88",542),
("movsnd_a688_88",543),
("movsnd_e608_88",544),
("movsnd_e688_88",545),
("movsnw_2500_88",522),
("movsnw_2508_88",526),
("movsnw_2580_88",523),
("movsnw_2588_88",527),
("movsnw_6500_88",524),
("movsnw_6508_88",528),
("movsnw_6580_88",525),
("movsnw_6588_88",529),
("movsnw_a508_88",530),
("movsnw_a588_88",531),
("movsnw_e508_88",532),
("movsnw_e588_88",533),
("movwd_2200_88",486),
("movwd_2208_88",490),
("movwd_2280_88",487),
("movwd_2288_88",491),
("movwd_6200_88",488),
("movwd_6208_88",492),
("movwd_6280_88",489),
("movwd_6288_88",493),
("movwd_a208_88",494),
("movwd_a288_88",495),
("movwd_e208_88",496),
("movwd_e288_88",497),
("movww_1e00_88",438),
("movww_1e08_88",442),
("movww_1e80_88",439),
("movww_1e88_88",443),
("movww_5e00_88",440),
("movww_5e08_88",444),
("movww_5e80_88",441),
("movww_5e88_88",445),
("movww_9e08_88",446),
("movww_9e88_88",447),
("movww_de08_88",448),
("movww_de88_88",449),
("mul32_0e00_88",186),
("mul32_0e08_88",190),
("mul32_0e80_88",187),
("mul32_0e88_88",191),
("mul32_8e00_88",188),
("mul32_8e08_88",192),
("mul32_8e80_88",189),
("mul32_8e88_88",193),
("mul64_4e00_88",194),
("mul64_4e08_88",198),
("mul64_4e80_88",195),
("mul64_4e88_88",199),
("mul64_ce00_88",196),
("mul64_ce08_88",200),
("mul64_ce80_88",197),
("mul64_ce88_88",201),
("mulu32_0f00_88",202),
("mulu32_0f08_88",206),
("mulu32_0f80_88",203),
("mulu32_0f88_88",207),
("mulu32_8f00_88",204),
("mulu32_8f08_88",208),
("mulu32_8f80_88",205),
("mulu32_8f88_88",209),
("mulu64_4f00_88",210),
("mulu64_4f08_88",214),
("mulu64_4f80_88",211),
("mulu64_4f88_88",215),
("mulu64_cf00_88",212),
("mulu64_cf08_88",216),
("mulu64_cf80_88",213),
("mulu64_cf88_88",217),
("neg32_0b00_88",138),
("neg32_0b08_88",142),
("neg32_0b80_88",139),
("neg32_0b88_88",143),
("neg32_8b00_88",140),
("neg32_8b08_88",144),
("neg32_8b80_88",141),
("neg32_8b88_88",145),
("neg64_4b00_88",146),
("neg64_4b08_88",150),
("neg64_4b80_88",147),
("neg64_4b88_88",151),
("neg64_cb00_88",148),
("neg64_cb08_88",152),
("neg64_cb80_88",149),
("neg64_cb88_88",153),
("not32_0a00_88",122),
("not32_0a08_88",126),
("not32_0a80_88",123),
("not32_0a88_88",127),
("not32_8a00_88",124),
("not32_8a08_88",128),
("not32_8a80_88",125),
("not32_8a88_88",129),
("not64_4a00_88",130),
("not64_4a08_88",134),
("not64_4a80_88",131),
("not64_4a88_88",135),
("not64_ca00_88",132),
("not64_ca08_88",136),
("not64_ca80_88",133),
("not64_ca88_88",137),
("or32_1500_88",298),
("or32_1508_88",302),
("or32_1580_88",299),
("or32_1588_88",303),
("or32_9500_88",300),
("or32_9508_88",304),
("or32_9580_88",301),
("or32_9588_88",305),
("or64_5500_88",306),
("or64_5508_88",310),
("or64_5580_88",307),
("or64_5588_88",311),
("or64_d500_88",308),
("or64_d508_88",312),
("or64_d580_88",309),
("or64_d588_88",313),
("pop32_2c00_f8",568),
("pop32_2c08_f8",569),
("pop32_ac00_f8",570),
("pop32_ac08_f8",571),
("pop64_6c00_f8",572),
("pop64_6c08_f8",573),
("pop64_ec00_f8",574),
("pop64_ec08_f8",575),
("popn_3600_f8",664),
("popn_3608_f8",665),
("popn_b600_f8",666),
("popn_b608_f8",667),
("push32_2b00_f8",560),
("push32_2b08_f8",561),
("push32_ab00_f8",562),
("push32_ab08_f8",563),
("push64_6b00_f8",564),
("push64_6b08_f8",565),
("push64_eb00_f8",566),
("push64_eb08_f8",567),
("pushn_3500_f8",660),
("pushn_3508_f8",661),
("pushn_b500_f8",662),
("pushn_b508_f8",663),
("ret_0400_ff",81),
("shl32_1700_88",330),
("shl32_1708_88",334),
("shl32_1780_88",331),
("shl32_1788_88",335),
("shl32_9700_88",332),
("shl32_9708_88",336),
("shl32_9780_88",333),
("shl32_9788_88",337),
("shl64_5700_88",338),
("shl64_5708_88",342),
("shl64_5780_88",339),
("shl64_5788_88",343),
("shl64_d700_88",340),
("shl64_d708_88",344),
("shl64_d780_88",341),
("shl64_d788_88",345),
("shr32_1800_88",346),
("shr32_1808_88",350),
("shr32_1880_88",347),
("shr32_1888_88",351),
("shr32_9800_88",348),
("shr32_9808_88",352),
("shr32_9880_88",349),
("shr32_9888_88",353),
("shr64_5800_88",354),
("shr64_5808_88",358),
("shr64_5880_88",355),
("shr64_5888_88",359),
("shr64_d800_88",356),
("shr64_d808_88",360),
("shr64_d880_88",357),
("shr64_d888_88",361),
("storesp_2a00_88",559),
("sub32_0d00_88",170),
("sub32_0d08_88",174),
("sub32_0d80_88",171),
("sub32_0d88_88",175),
("sub32_8d00_88",172),
("sub32_8d08_88",176),
("sub32_8d80_88",173),
("sub32_8d88_88",177),
("sub64_4d00_88",178),
("sub64_4d08_88",182),
("sub64_4d80_88",179),
("sub64_4d88_88",183),
("sub64_cd00_88",180),
("sub64_cd08_88",184),
("sub64_cd80_88",181),
("sub64_cd88_88",185),
("xor32_1600_88",314),
("xor32_1608_88",318),
("xor32_1680_88",315),
("xor32_1688_88",319),
("xor32_9600_88",316),
("xor32_9608_88",320),
("xor32_9680_88",317),
("xor32_9688_88",321),
("xor64_5600_88",322),
("xor64_5608_88",326),
("xor64_5680_88",323),
("xor64_5688_88",327),
("xor64_d600_88",324),
("xor64_d608_88",328),
("xor64_d680_88",325),
("xor64_d688_88",329),
];
pub static UNSUPPORTED: &[(&str,&str)] = &[
];
pub const DISPATCH_BYTE: usize = 0;
static ENCODING_FAULTS: &[EncodingFaultPattern] = &[
];
// (instruction bit, zero child/start, one child/count); u32::MAX marks a leaf.
static DECODE_TREE:&[(u32,u32,u32)]=&[
(1,1,135),
(7,2,67),
(11,3,36),
(0,4,19),
(6,5,12),
(3,6,9),
(2,7,8),
(4294967295,0,6),
(4294967295,6,5),
(2,10,11),
(4294967295,11,6),
(4294967295,17,5),
(4,13,16),
(2,14,15),
(4294967295,22,6),
(4294967295,28,5),
(3,17,18),
(4294967295,33,5),
(4294967295,38,5),
(2,20,29),
(15,21,26),
(4,22,25),
(3,23,24),
(4294967295,43,6),
(4294967295,49,3),
(4294967295,52,7),
(3,27,28),
(4294967295,59,8),
(4294967295,67,4),
(6,30,33),
(3,31,32),
(4294967295,71,7),
(4294967295,78,5),
(3,34,35),
(4294967295,83,6),
(4294967295,89,5),
(4,37,52),
(2,38,45),
(15,39,42),
(0,40,41),
(4294967295,94,5),
(4294967295,99,6),
(0,43,44),
(4294967295,105,5),
(4294967295,110,6),
(6,46,49),
(0,47,48),
(4294967295,116,5),
(4294967295,121,6),
(0,50,51),
(4294967295,127,5),
(4294967295,132,6),
(0,53,60),
(3,54,57),
(6,55,56),
(4294967295,138,6),
(4294967295,144,6),
(2,58,59),
(4294967295,150,6),
(4294967295,156,4),
(6,61,64),
(2,62,63),
(4294967295,160,6),
(4294967295,166,5),
(3,65,66),
(4294967295,171,6),
(4294967295,177,6),
(4,68,104),
(15,69,86),
(2,70,79),
(11,71,76),
(6,72,75),
(12,73,74),
(4294967295,183,6),
(4294967295,189,6),
(4294967295,195,6),
(5,77,78),
(4294967295,201,6),
(4294967295,207,6),
(6,80,83),
(0,81,82),
(4294967295,213,5),
(4294967295,218,7),
(0,84,85),
(4294967295,225,5),
(4294967295,230,7),
(6,87,96),
(11,88,93),
(3,89,92),
(12,90,91),
(4294967295,237,5),
(4294967295,242,5),
(4294967295,247,4),
(5,94,95),
(4294967295,251,6),
(4294967295,257,5),
(2,97,103),
(12,98,101),
(0,99,100),
(4294967295,262,3),
(4294967295,265,6),
(0,99,102),
(4294967295,271,6),
(4294967295,277,7),
(0,105,120),
(3,106,113),
(6,107,110),
(11,108,109),
(4294967295,284,5),
(4294967295,289,6),
(11,111,112),
(4294967295,295,5),
(4294967295,300,6),
(6,114,117),
(11,115,116),
(4294967295,306,5),
(4294967295,311,6),
(11,118,119),
(4294967295,317,5),
(4294967295,322,6),
(6,121,128),
(3,122,125),
(2,123,124),
(4294967295,328,7),
(4294967295,335,6),
(5,126,127),
(4294967295,341,6),
(4294967295,347,3),
(3,129,132),
(11,130,131),
(4294967295,350,5),
(4294967295,355,6),
(5,133,134),
(4294967295,361,6),
(4294967295,367,3),
(2,136,199),
(4,137,168),
(7,138,153),
(11,139,146),
(0,140,143),
(3,141,142),
(4294967295,370,6),
(4294967295,376,5),
(3,144,145),
(4294967295,381,8),
(4294967295,389,6),
(0,147,150),
(3,148,149),
(4294967295,395,6),
(4294967295,401,4),
(3,151,152),
(4294967295,405,8),
(4294967295,413,6),
(3,154,161),
(11,155,158),
(13,156,157),
(4294967295,419,8),
(4294967295,427,8),
(5,159,160),
(4294967295,435,8),
(4294967295,443,8),
(6,162,165),
(11,163,164),
(4294967295,451,5),
(4294967295,456,5),
(11,166,167),
(4294967295,461,5),
(4294967295,466,5),
(0,169,184),
(6,170,177),
(15,171,174),
(7,172,173),
(4294967295,471,6),
(4294967295,477,5),
(7,175,176),
(4294967295,482,6),
(4294967295,488,5),
(15,178,181),
(7,179,180),
(4294967295,493,6),
(4294967295,499,5),
(7,182,183),
(4294967295,504,6),
(4294967295,510,5),
(6,185,192),
(15,186,189),
(7,187,188),
(4294967295,515,6),
(4294967295,521,5),
(7,190,191),
(4294967295,526,6),
(4294967295,532,5),
(15,193,196),
(7,194,195),
(4294967295,537,6),
(4294967295,543,5),
(7,197,198),
(4294967295,548,6),
(4294967295,554,5),
(7,200,231),
(11,201,216),
(0,202,209),
(6,203,206),
(3,204,205),
(4294967295,559,7),
(4294967295,566,5),
(3,207,208),
(4294967295,571,6),
(4294967295,577,5),
(3,210,213),
(4,211,212),
(4294967295,582,4),
(4294967295,586,8),
(6,214,215),
(4294967295,594,5),
(4294967295,599,5),
(0,217,224),
(6,218,221),
(3,219,220),
(4294967295,604,5),
(4294967295,609,6),
(3,222,223),
(4294967295,615,4),
(4294967295,619,6),
(3,225,228),
(5,226,227),
(4294967295,625,4),
(4294967295,629,8),
(6,229,230),
(4294967295,637,6),
(4294967295,643,6),
(6,232,245),
(5,233,240),
(0,234,237),
(3,235,236),
(4294967295,649,6),
(4294967295,655,6),
(3,238,239),
(4294967295,661,6),
(4294967295,667,6),
(4,241,242),
(4294967295,673,8),
(12,243,244),
(4294967295,681,8),
(4294967295,689,6),
(4,246,253),
(11,247,250),
(0,248,249),
(4294967295,695,5),
(4294967295,700,5),
(0,251,252),
(4294967295,705,6),
(4294967295,711,4),
(5,254,257),
(0,255,256),
(4294967295,715,6),
(4294967295,721,6),
(12,258,259),
(4294967295,727,6),
(4294967295,733,6),
];
static DECODE_CANDIDATES:&[u32]=&[612,218,219,462,463,0,81,282,283,510,511,106,107,346,347,546,547,568,154,155,410,411,110,111,464,465,548,549,572,162,163,512,513,618,226,227,290,291,704,354,355,418,419,5,17,6,18,474,476,558,114,118,624,630,713,234,242,362,370,28,35,42,49,235,243,475,477,115,119,363,371,660,82,83,298,299,522,523,576,170,171,426,427,86,87,306,307,524,525,582,178,179,428,429,466,468,550,552,0,7,19,8,20,478,480,467,469,551,553,0,29,36,43,50,479,481,569,158,159,514,515,577,578,174,175,526,527,573,166,167,516,517,583,584,182,183,528,529,613,614,222,223,286,287,619,620,230,231,294,295,705,706,350,351,358,359,414,415,422,423,625,626,238,239,366,367,661,302,303,430,431,631,632,246,247,310,311,714,715,374,375,432,433,3,4,9,10,108,116,15,16,21,22,108,116,1,13,2,14,112,120,11,23,12,24,2,14,470,472,482,484,554,556,570,571,156,160,518,579,580,581,84,172,176,530,574,575,164,168,520,585,586,587,88,180,184,532,27,41,30,44,85,34,48,37,51,85,109,117,157,173,31,38,45,52,161,177,471,483,519,531,555,113,473,557,25,39,26,40,121,485,32,46,33,47,121,485,89,165,169,181,185,521,533,615,220,221,284,285,616,617,224,225,288,289,621,228,229,292,293,622,623,232,233,296,297,707,348,349,412,413,708,709,352,353,416,417,710,356,357,420,421,711,712,360,361,424,425,627,628,629,236,237,240,241,662,663,300,301,304,305,364,365,368,369,434,435,716,717,718,633,244,245,308,309,634,635,248,249,312,313,372,373,376,377,436,437,719,720,721,486,487,488,489,53,54,122,123,130,131,559,60,65,72,77,498,499,500,501,560,564,138,139,146,147,490,491,492,493,53,54,126,127,134,135,61,66,73,78,502,503,504,505,561,565,142,143,150,151,57,59,64,62,67,58,55,56,69,71,76,74,79,70,55,56,63,68,75,80,58,70,55,56,494,495,496,497,506,507,508,509,562,124,125,140,141,563,128,129,144,145,566,132,133,148,149,567,136,137,152,153,250,254,378,382,636,640,252,256,380,384,644,251,255,379,383,637,641,253,257,381,385,645,258,262,386,390,638,642,260,264,388,392,646,259,263,387,391,639,643,261,265,389,393,647,266,270,394,398,648,652,268,272,396,400,656,267,271,395,399,649,653,269,273,397,401,657,274,278,402,406,650,654,276,280,404,408,658,275,279,403,407,651,655,277,281,405,409,659,664,90,91,314,315,534,535,588,186,187,438,439,94,95,322,323,536,537,594,194,195,440,441,98,99,102,103,668,677,686,695,330,331,338,339,600,202,203,450,451,606,210,211,452,453,665,318,319,538,539,589,590,190,191,442,443,326,327,540,541,595,596,198,199,444,445,334,335,342,343,669,670,678,679,687,688,696,697,601,602,206,207,454,455,607,608,214,215,456,457,92,93,316,317,320,321,188,189,192,193,446,447,100,101,332,333,336,337,204,205,208,209,458,459,591,592,593,603,604,605,542,543,666,667,671,672,673,689,690,691,680,681,682,698,699,700,597,96,97,196,197,609,104,105,212,213,598,599,200,201,544,545,610,611,216,217,324,325,328,329,448,449,340,341,344,345,460,461,674,675,676,692,693,694,683,684,685,701,702,703,];
static DECODE_ORDER:&[u32]=&[1,3,13,15,25,27,32,34,39,41,46,48,57,59,64,69,71,76,81,4,16,5,7,9,11,17,19,21,23,28,29,30,31,35,36,37,38,42,43,44,45,49,50,51,52,60,61,62,63,65,66,67,68,72,73,74,75,77,78,79,80,558,560,561,562,563,564,565,566,567,568,569,570,571,572,573,574,575,576,577,578,579,580,581,582,583,584,585,586,587,588,589,590,591,592,593,594,595,596,597,598,599,600,601,602,603,604,605,606,607,608,609,610,611,612,613,614,615,616,617,618,619,620,621,622,623,624,625,626,627,628,629,630,631,632,633,634,635,660,661,662,663,664,665,666,667,668,669,670,671,672,673,674,675,676,677,678,679,680,681,682,683,684,685,686,687,688,689,690,691,692,693,694,695,696,697,698,699,700,701,702,703,704,705,706,707,708,709,710,711,712,713,714,715,716,717,718,719,720,721,6,8,10,12,18,20,22,24,26,33,40,47,2,14,58,70,82,83,84,85,86,87,88,89,90,91,92,93,94,95,96,97,98,99,100,101,102,103,104,105,106,107,108,109,110,111,112,113,114,115,116,117,118,119,120,121,122,123,124,125,126,127,128,129,130,131,132,133,134,135,136,137,138,139,140,141,142,143,144,145,146,147,148,149,150,151,152,153,154,155,156,157,158,159,160,161,162,163,164,165,166,167,168,169,170,171,172,173,174,175,176,177,178,179,180,181,182,183,184,185,186,187,188,189,190,191,192,193,194,195,196,197,198,199,200,201,202,203,204,205,206,207,208,209,210,211,212,213,214,215,216,217,218,219,220,221,222,223,224,225,226,227,228,229,230,231,232,233,234,235,236,237,238,239,240,241,242,243,244,245,246,247,248,249,250,251,252,253,254,255,256,257,258,259,260,261,262,263,264,265,266,267,268,269,270,271,272,273,274,275,276,277,278,279,280,281,282,283,284,285,286,287,288,289,290,291,292,293,294,295,296,297,298,299,300,301,302,303,304,305,306,307,308,309,310,311,312,313,314,315,316,317,318,319,320,321,322,323,324,325,326,327,328,329,330,331,332,333,334,335,336,337,338,339,340,341,342,343,344,345,346,347,348,349,350,351,352,353,354,355,356,357,358,359,360,361,362,363,364,365,366,367,368,369,370,371,372,373,374,375,376,377,378,379,380,381,382,383,384,385,386,387,388,389,390,391,392,393,394,395,396,397,398,399,400,401,402,403,404,405,406,407,408,409,410,411,412,413,414,415,416,417,418,419,420,421,422,423,424,425,426,427,428,429,430,431,432,433,434,435,436,437,438,439,440,441,442,443,444,445,446,447,448,449,450,451,452,453,454,455,456,457,458,459,460,461,462,463,464,465,466,467,468,469,470,471,472,473,474,475,476,477,478,479,480,481,482,483,484,485,486,487,488,489,490,491,492,493,494,495,496,497,498,499,500,501,502,503,504,505,506,507,508,509,510,511,512,513,514,515,516,517,518,519,520,521,522,523,524,525,526,527,528,529,530,531,532,533,534,535,536,537,538,539,540,541,542,543,544,545,546,547,548,549,550,551,552,553,554,555,556,557,559,636,637,638,639,640,641,642,643,644,645,646,647,648,649,650,651,652,653,654,655,656,657,658,659,0,53,55,56,54,];
static ASSEMBLY_LITERALS:&[u64]=&[];
const MAX_INSTRUCTION_BYTES:usize=18;
const MAX_SYNTAX_OPERANDS:usize=4;
struct Syntax{pattern:&'static[u8],display:&'static str,parts:&'static[(u32,u32)]}
static SYNTAXES:&[Syntax]=&[
Syntax{pattern:b"break\xff\x00",display:"break {code}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"jmp64\xff\x00",display:"jmp64 {target}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"jmp64\xff\x00bits(\xff\x01)",display:"jmp64 {target} bits({encoding_bits})",parts:&[(0,6),(0,u32::MAX),(14,20),(1,u32::MAX),(35,36),]},
Syntax{pattern:b"jmp32\xff\x00",display:"jmp32 {target}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"jmp32\xff\x00bits(\xff\x01)",display:"jmp32 {target} bits({encoding_bits})",parts:&[(0,6),(0,u32::MAX),(14,20),(1,u32::MAX),(35,36),]},
Syntax{pattern:b"jmp32\xff\x00",display:"jmp32 {op1}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"jmp32\xff\x00bits(\xff\x01)",display:"jmp32 {op1} bits({encoding_bits})",parts:&[(0,6),(0,u32::MAX),(11,17),(1,u32::MAX),(32,33),]},
Syntax{pattern:b"jmp32@\xff\x00",display:"jmp32 @{op1}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"jmp32@\xff\x00bits(\xff\x01)",display:"jmp32 @{op1} bits({encoding_bits})",parts:&[(0,7),(0,u32::MAX),(12,18),(1,u32::MAX),(33,34),]},
Syntax{pattern:b"jmp32\xff\x00(\xff\x01)",display:"jmp32 {op1}({op1_offset})",parts:&[(0,6),(0,u32::MAX),(11,12),(1,u32::MAX),(24,25),]},
Syntax{pattern:b"jmp32\xff\x00(\xff\x01)bits(\xff\x02)",display:"jmp32 {op1}({op1_offset}) bits({encoding_bits})",parts:&[(0,6),(0,u32::MAX),(11,12),(1,u32::MAX),(24,31),(2,u32::MAX),(46,47),]},
Syntax{pattern:b"jmp32@\xff\x00(\xff\x01)",display:"jmp32 @{op1}({op1_offset})",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,26),]},
Syntax{pattern:b"jmp32@\xff\x00(\xff\x01)bits(\xff\x02)",display:"jmp32 @{op1}({op1_offset}) bits({encoding_bits})",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,32),(2,u32::MAX),(47,48),]},
Syntax{pattern:b"jmp64rel\xff\x00",display:"jmp64 rel {target}",parts:&[(0,10),(0,u32::MAX),]},
Syntax{pattern:b"jmp64rel\xff\x00bits(\xff\x01)",display:"jmp64 rel {target} bits({encoding_bits})",parts:&[(0,10),(0,u32::MAX),(18,24),(1,u32::MAX),(39,40),]},
Syntax{pattern:b"jmp32rel\xff\x00",display:"jmp32 rel {target}",parts:&[(0,10),(0,u32::MAX),]},
Syntax{pattern:b"jmp32rel\xff\x00bits(\xff\x01)",display:"jmp32 rel {target} bits({encoding_bits})",parts:&[(0,10),(0,u32::MAX),(18,24),(1,u32::MAX),(39,40),]},
Syntax{pattern:b"jmp32rel\xff\x00",display:"jmp32 rel {op1}",parts:&[(0,10),(0,u32::MAX),]},
Syntax{pattern:b"jmp32rel\xff\x00bits(\xff\x01)",display:"jmp32 rel {op1} bits({encoding_bits})",parts:&[(0,10),(0,u32::MAX),(15,21),(1,u32::MAX),(36,37),]},
Syntax{pattern:b"jmp32rel@\xff\x00",display:"jmp32 rel @{op1}",parts:&[(0,11),(0,u32::MAX),]},
Syntax{pattern:b"jmp32rel@\xff\x00bits(\xff\x01)",display:"jmp32 rel @{op1} bits({encoding_bits})",parts:&[(0,11),(0,u32::MAX),(16,22),(1,u32::MAX),(37,38),]},
Syntax{pattern:b"jmp32rel\xff\x00(\xff\x01)",display:"jmp32 rel {op1}({op1_offset})",parts:&[(0,10),(0,u32::MAX),(15,16),(1,u32::MAX),(28,29),]},
Syntax{pattern:b"jmp32rel\xff\x00(\xff\x01)bits(\xff\x02)",display:"jmp32 rel {op1}({op1_offset}) bits({encoding_bits})",parts:&[(0,10),(0,u32::MAX),(15,16),(1,u32::MAX),(28,35),(2,u32::MAX),(50,51),]},
Syntax{pattern:b"jmp32rel@\xff\x00(\xff\x01)",display:"jmp32 rel @{op1}({op1_offset})",parts:&[(0,11),(0,u32::MAX),(16,17),(1,u32::MAX),(29,30),]},
Syntax{pattern:b"jmp32rel@\xff\x00(\xff\x01)bits(\xff\x02)",display:"jmp32 rel @{op1}({op1_offset}) bits({encoding_bits})",parts:&[(0,11),(0,u32::MAX),(16,17),(1,u32::MAX),(29,36),(2,u32::MAX),(51,52),]},
Syntax{pattern:b"jmp64cc\xff\x00",display:"jmp64cc {target}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"jmp64cc\xff\x00bits(\xff\x01)",display:"jmp64cc {target} bits({encoding_bits})",parts:&[(0,8),(0,u32::MAX),(16,22),(1,u32::MAX),(37,38),]},
Syntax{pattern:b"jmp32cc\xff\x00",display:"jmp32cc {target}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"jmp32cc\xff\x00",display:"jmp32cc {op1}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"jmp32cc@\xff\x00",display:"jmp32cc @{op1}",parts:&[(0,9),(0,u32::MAX),]},
Syntax{pattern:b"jmp32cc\xff\x00(\xff\x01)",display:"jmp32cc {op1}({op1_offset})",parts:&[(0,8),(0,u32::MAX),(13,14),(1,u32::MAX),(26,27),]},
Syntax{pattern:b"jmp32cc@\xff\x00(\xff\x01)",display:"jmp32cc @{op1}({op1_offset})",parts:&[(0,9),(0,u32::MAX),(14,15),(1,u32::MAX),(27,28),]},
Syntax{pattern:b"jmp64ccrel\xff\x00",display:"jmp64cc rel {target}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"jmp64ccrel\xff\x00bits(\xff\x01)",display:"jmp64cc rel {target} bits({encoding_bits})",parts:&[(0,12),(0,u32::MAX),(20,26),(1,u32::MAX),(41,42),]},
Syntax{pattern:b"jmp32ccrel\xff\x00",display:"jmp32cc rel {target}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"jmp32ccrel\xff\x00",display:"jmp32cc rel {op1}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"jmp32ccrel@\xff\x00",display:"jmp32cc rel @{op1}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"jmp32ccrel\xff\x00(\xff\x01)",display:"jmp32cc rel {op1}({op1_offset})",parts:&[(0,12),(0,u32::MAX),(17,18),(1,u32::MAX),(30,31),]},
Syntax{pattern:b"jmp32ccrel@\xff\x00(\xff\x01)",display:"jmp32cc rel @{op1}({op1_offset})",parts:&[(0,13),(0,u32::MAX),(18,19),(1,u32::MAX),(31,32),]},
Syntax{pattern:b"jmp64cs\xff\x00",display:"jmp64cs {target}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"jmp64cs\xff\x00bits(\xff\x01)",display:"jmp64cs {target} bits({encoding_bits})",parts:&[(0,8),(0,u32::MAX),(16,22),(1,u32::MAX),(37,38),]},
Syntax{pattern:b"jmp32cs\xff\x00",display:"jmp32cs {target}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"jmp32cs\xff\x00",display:"jmp32cs {op1}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"jmp32cs@\xff\x00",display:"jmp32cs @{op1}",parts:&[(0,9),(0,u32::MAX),]},
Syntax{pattern:b"jmp32cs\xff\x00(\xff\x01)",display:"jmp32cs {op1}({op1_offset})",parts:&[(0,8),(0,u32::MAX),(13,14),(1,u32::MAX),(26,27),]},
Syntax{pattern:b"jmp32cs@\xff\x00(\xff\x01)",display:"jmp32cs @{op1}({op1_offset})",parts:&[(0,9),(0,u32::MAX),(14,15),(1,u32::MAX),(27,28),]},
Syntax{pattern:b"jmp64csrel\xff\x00",display:"jmp64cs rel {target}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"jmp64csrel\xff\x00bits(\xff\x01)",display:"jmp64cs rel {target} bits({encoding_bits})",parts:&[(0,12),(0,u32::MAX),(20,26),(1,u32::MAX),(41,42),]},
Syntax{pattern:b"jmp32csrel\xff\x00",display:"jmp32cs rel {target}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"jmp32csrel\xff\x00",display:"jmp32cs rel {op1}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"jmp32csrel@\xff\x00",display:"jmp32cs rel @{op1}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"jmp32csrel\xff\x00(\xff\x01)",display:"jmp32cs rel {op1}({op1_offset})",parts:&[(0,12),(0,u32::MAX),(17,18),(1,u32::MAX),(30,31),]},
Syntax{pattern:b"jmp32csrel@\xff\x00(\xff\x01)",display:"jmp32cs rel @{op1}({op1_offset})",parts:&[(0,13),(0,u32::MAX),(18,19),(1,u32::MAX),(31,32),]},
Syntax{pattern:b"jmp8\xff\x00",display:"jmp8 {target}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"jmp8\xff\x00bits(\xff\x01)",display:"jmp8 {target} bits({encoding_bits})",parts:&[(0,5),(0,u32::MAX),(13,19),(1,u32::MAX),(34,35),]},
Syntax{pattern:b"jmp8cc\xff\x00",display:"jmp8cc {target}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"jmp8cs\xff\x00",display:"jmp8cs {target}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"call64\xff\x00",display:"call64 {target}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"call64\xff\x00bits(\xff\x01)",display:"call64 {target} bits({encoding_bits})",parts:&[(0,7),(0,u32::MAX),(15,21),(1,u32::MAX),(36,37),]},
Syntax{pattern:b"call32\xff\x00",display:"call32 {target}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"call32\xff\x00",display:"call32 {op1}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"call32@\xff\x00",display:"call32 @{op1}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"call32\xff\x00(\xff\x01)",display:"call32 {op1}({op1_offset})",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,26),]},
Syntax{pattern:b"call32@\xff\x00(\xff\x01)",display:"call32 @{op1}({op1_offset})",parts:&[(0,8),(0,u32::MAX),(13,14),(1,u32::MAX),(26,27),]},
Syntax{pattern:b"call32rel\xff\x00",display:"call32 rel {target}",parts:&[(0,11),(0,u32::MAX),]},
Syntax{pattern:b"call32rel\xff\x00",display:"call32 rel {op1}",parts:&[(0,11),(0,u32::MAX),]},
Syntax{pattern:b"call32rel@\xff\x00",display:"call32 rel @{op1}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"call32rel\xff\x00(\xff\x01)",display:"call32 rel {op1}({op1_offset})",parts:&[(0,11),(0,u32::MAX),(16,17),(1,u32::MAX),(29,30),]},
Syntax{pattern:b"call32rel@\xff\x00(\xff\x01)",display:"call32 rel @{op1}({op1_offset})",parts:&[(0,12),(0,u32::MAX),(17,18),(1,u32::MAX),(30,31),]},
Syntax{pattern:b"callex64\xff\x00",display:"callex64 {target}",parts:&[(0,9),(0,u32::MAX),]},
Syntax{pattern:b"callex64\xff\x00bits(\xff\x01)",display:"callex64 {target} bits({encoding_bits})",parts:&[(0,9),(0,u32::MAX),(17,23),(1,u32::MAX),(38,39),]},
Syntax{pattern:b"callex32\xff\x00",display:"callex32 {target}",parts:&[(0,9),(0,u32::MAX),]},
Syntax{pattern:b"callex32\xff\x00",display:"callex32 {op1}",parts:&[(0,9),(0,u32::MAX),]},
Syntax{pattern:b"callex32@\xff\x00",display:"callex32 @{op1}",parts:&[(0,10),(0,u32::MAX),]},
Syntax{pattern:b"callex32\xff\x00(\xff\x01)",display:"callex32 {op1}({op1_offset})",parts:&[(0,9),(0,u32::MAX),(14,15),(1,u32::MAX),(27,28),]},
Syntax{pattern:b"callex32@\xff\x00(\xff\x01)",display:"callex32 @{op1}({op1_offset})",parts:&[(0,10),(0,u32::MAX),(15,16),(1,u32::MAX),(28,29),]},
Syntax{pattern:b"callex32rel\xff\x00",display:"callex32 rel {target}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"callex32rel\xff\x00",display:"callex32 rel {op1}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"callex32rel@\xff\x00",display:"callex32 rel @{op1}",parts:&[(0,14),(0,u32::MAX),]},
Syntax{pattern:b"callex32rel\xff\x00(\xff\x01)",display:"callex32 rel {op1}({op1_offset})",parts:&[(0,13),(0,u32::MAX),(18,19),(1,u32::MAX),(31,32),]},
Syntax{pattern:b"callex32rel@\xff\x00(\xff\x01)",display:"callex32 rel @{op1}({op1_offset})",parts:&[(0,14),(0,u32::MAX),(19,20),(1,u32::MAX),(32,33),]},
Syntax{pattern:b"ret",display:"ret",parts:&[(0,3),]},
Syntax{pattern:b"cmp32eq\xff\x00,\xff\x01",display:"cmp32eq {op1}, {op2}",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"cmp32eq\xff\x00,@\xff\x01",display:"cmp32eq {op1}, @{op2}",parts:&[(0,8),(0,u32::MAX),(13,16),(1,u32::MAX),]},
Syntax{pattern:b"cmp32eq\xff\x00,\xff\x01(\xff\x02)",display:"cmp32eq {op1}, {op2}({op2_offset})",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"cmp32eq\xff\x00,@\xff\x01(\xff\x02)",display:"cmp32eq {op1}, @{op2}({op2_offset})",parts:&[(0,8),(0,u32::MAX),(13,16),(1,u32::MAX),(21,22),(2,u32::MAX),(34,35),]},
Syntax{pattern:b"cmp64eq\xff\x00,\xff\x01",display:"cmp64eq {op1}, {op2}",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"cmp64eq\xff\x00,@\xff\x01",display:"cmp64eq {op1}, @{op2}",parts:&[(0,8),(0,u32::MAX),(13,16),(1,u32::MAX),]},
Syntax{pattern:b"cmp64eq\xff\x00,\xff\x01(\xff\x02)",display:"cmp64eq {op1}, {op2}({op2_offset})",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"cmp64eq\xff\x00,@\xff\x01(\xff\x02)",display:"cmp64eq {op1}, @{op2}({op2_offset})",parts:&[(0,8),(0,u32::MAX),(13,16),(1,u32::MAX),(21,22),(2,u32::MAX),(34,35),]},
Syntax{pattern:b"cmp32lte\xff\x00,\xff\x01",display:"cmp32lte {op1}, {op2}",parts:&[(0,9),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"cmp32lte\xff\x00,@\xff\x01",display:"cmp32lte {op1}, @{op2}",parts:&[(0,9),(0,u32::MAX),(14,17),(1,u32::MAX),]},
Syntax{pattern:b"cmp32lte\xff\x00,\xff\x01(\xff\x02)",display:"cmp32lte {op1}, {op2}({op2_offset})",parts:&[(0,9),(0,u32::MAX),(14,16),(1,u32::MAX),(21,22),(2,u32::MAX),(34,35),]},
Syntax{pattern:b"cmp32lte\xff\x00,@\xff\x01(\xff\x02)",display:"cmp32lte {op1}, @{op2}({op2_offset})",parts:&[(0,9),(0,u32::MAX),(14,17),(1,u32::MAX),(22,23),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"cmp64lte\xff\x00,\xff\x01",display:"cmp64lte {op1}, {op2}",parts:&[(0,9),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"cmp64lte\xff\x00,@\xff\x01",display:"cmp64lte {op1}, @{op2}",parts:&[(0,9),(0,u32::MAX),(14,17),(1,u32::MAX),]},
Syntax{pattern:b"cmp64lte\xff\x00,\xff\x01(\xff\x02)",display:"cmp64lte {op1}, {op2}({op2_offset})",parts:&[(0,9),(0,u32::MAX),(14,16),(1,u32::MAX),(21,22),(2,u32::MAX),(34,35),]},
Syntax{pattern:b"cmp64lte\xff\x00,@\xff\x01(\xff\x02)",display:"cmp64lte {op1}, @{op2}({op2_offset})",parts:&[(0,9),(0,u32::MAX),(14,17),(1,u32::MAX),(22,23),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"cmp32gte\xff\x00,\xff\x01",display:"cmp32gte {op1}, {op2}",parts:&[(0,9),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"cmp32gte\xff\x00,@\xff\x01",display:"cmp32gte {op1}, @{op2}",parts:&[(0,9),(0,u32::MAX),(14,17),(1,u32::MAX),]},
Syntax{pattern:b"cmp32gte\xff\x00,\xff\x01(\xff\x02)",display:"cmp32gte {op1}, {op2}({op2_offset})",parts:&[(0,9),(0,u32::MAX),(14,16),(1,u32::MAX),(21,22),(2,u32::MAX),(34,35),]},
Syntax{pattern:b"cmp32gte\xff\x00,@\xff\x01(\xff\x02)",display:"cmp32gte {op1}, @{op2}({op2_offset})",parts:&[(0,9),(0,u32::MAX),(14,17),(1,u32::MAX),(22,23),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"cmp64gte\xff\x00,\xff\x01",display:"cmp64gte {op1}, {op2}",parts:&[(0,9),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"cmp64gte\xff\x00,@\xff\x01",display:"cmp64gte {op1}, @{op2}",parts:&[(0,9),(0,u32::MAX),(14,17),(1,u32::MAX),]},
Syntax{pattern:b"cmp64gte\xff\x00,\xff\x01(\xff\x02)",display:"cmp64gte {op1}, {op2}({op2_offset})",parts:&[(0,9),(0,u32::MAX),(14,16),(1,u32::MAX),(21,22),(2,u32::MAX),(34,35),]},
Syntax{pattern:b"cmp64gte\xff\x00,@\xff\x01(\xff\x02)",display:"cmp64gte {op1}, @{op2}({op2_offset})",parts:&[(0,9),(0,u32::MAX),(14,17),(1,u32::MAX),(22,23),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"cmp32ulte\xff\x00,\xff\x01",display:"cmp32ulte {op1}, {op2}",parts:&[(0,10),(0,u32::MAX),(15,17),(1,u32::MAX),]},
Syntax{pattern:b"cmp32ulte\xff\x00,@\xff\x01",display:"cmp32ulte {op1}, @{op2}",parts:&[(0,10),(0,u32::MAX),(15,18),(1,u32::MAX),]},
Syntax{pattern:b"cmp32ulte\xff\x00,\xff\x01(\xff\x02)",display:"cmp32ulte {op1}, {op2}({op2_offset})",parts:&[(0,10),(0,u32::MAX),(15,17),(1,u32::MAX),(22,23),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"cmp32ulte\xff\x00,@\xff\x01(\xff\x02)",display:"cmp32ulte {op1}, @{op2}({op2_offset})",parts:&[(0,10),(0,u32::MAX),(15,18),(1,u32::MAX),(23,24),(2,u32::MAX),(36,37),]},
Syntax{pattern:b"cmp64ulte\xff\x00,\xff\x01",display:"cmp64ulte {op1}, {op2}",parts:&[(0,10),(0,u32::MAX),(15,17),(1,u32::MAX),]},
Syntax{pattern:b"cmp64ulte\xff\x00,@\xff\x01",display:"cmp64ulte {op1}, @{op2}",parts:&[(0,10),(0,u32::MAX),(15,18),(1,u32::MAX),]},
Syntax{pattern:b"cmp64ulte\xff\x00,\xff\x01(\xff\x02)",display:"cmp64ulte {op1}, {op2}({op2_offset})",parts:&[(0,10),(0,u32::MAX),(15,17),(1,u32::MAX),(22,23),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"cmp64ulte\xff\x00,@\xff\x01(\xff\x02)",display:"cmp64ulte {op1}, @{op2}({op2_offset})",parts:&[(0,10),(0,u32::MAX),(15,18),(1,u32::MAX),(23,24),(2,u32::MAX),(36,37),]},
Syntax{pattern:b"cmp32ugte\xff\x00,\xff\x01",display:"cmp32ugte {op1}, {op2}",parts:&[(0,10),(0,u32::MAX),(15,17),(1,u32::MAX),]},
Syntax{pattern:b"cmp32ugte\xff\x00,@\xff\x01",display:"cmp32ugte {op1}, @{op2}",parts:&[(0,10),(0,u32::MAX),(15,18),(1,u32::MAX),]},
Syntax{pattern:b"cmp32ugte\xff\x00,\xff\x01(\xff\x02)",display:"cmp32ugte {op1}, {op2}({op2_offset})",parts:&[(0,10),(0,u32::MAX),(15,17),(1,u32::MAX),(22,23),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"cmp32ugte\xff\x00,@\xff\x01(\xff\x02)",display:"cmp32ugte {op1}, @{op2}({op2_offset})",parts:&[(0,10),(0,u32::MAX),(15,18),(1,u32::MAX),(23,24),(2,u32::MAX),(36,37),]},
Syntax{pattern:b"cmp64ugte\xff\x00,\xff\x01",display:"cmp64ugte {op1}, {op2}",parts:&[(0,10),(0,u32::MAX),(15,17),(1,u32::MAX),]},
Syntax{pattern:b"cmp64ugte\xff\x00,@\xff\x01",display:"cmp64ugte {op1}, @{op2}",parts:&[(0,10),(0,u32::MAX),(15,18),(1,u32::MAX),]},
Syntax{pattern:b"cmp64ugte\xff\x00,\xff\x01(\xff\x02)",display:"cmp64ugte {op1}, {op2}({op2_offset})",parts:&[(0,10),(0,u32::MAX),(15,17),(1,u32::MAX),(22,23),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"cmp64ugte\xff\x00,@\xff\x01(\xff\x02)",display:"cmp64ugte {op1}, @{op2}({op2_offset})",parts:&[(0,10),(0,u32::MAX),(15,18),(1,u32::MAX),(23,24),(2,u32::MAX),(36,37),]},
Syntax{pattern:b"not32\xff\x00,\xff\x01",display:"not32 {op1}, {op2}",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"not32\xff\x00,@\xff\x01",display:"not32 {op1}, @{op2}",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),]},
Syntax{pattern:b"not32\xff\x00,\xff\x01(\xff\x02)",display:"not32 {op1}, {op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"not32\xff\x00,@\xff\x01(\xff\x02)",display:"not32 {op1}, @{op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"not32@\xff\x00,\xff\x01",display:"not32 @{op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"not32@\xff\x00,@\xff\x01",display:"not32 @{op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"not32@\xff\x00,\xff\x01(\xff\x02)",display:"not32 @{op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"not32@\xff\x00,@\xff\x01(\xff\x02)",display:"not32 @{op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"not64\xff\x00,\xff\x01",display:"not64 {op1}, {op2}",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"not64\xff\x00,@\xff\x01",display:"not64 {op1}, @{op2}",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),]},
Syntax{pattern:b"not64\xff\x00,\xff\x01(\xff\x02)",display:"not64 {op1}, {op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"not64\xff\x00,@\xff\x01(\xff\x02)",display:"not64 {op1}, @{op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"not64@\xff\x00,\xff\x01",display:"not64 @{op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"not64@\xff\x00,@\xff\x01",display:"not64 @{op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"not64@\xff\x00,\xff\x01(\xff\x02)",display:"not64 @{op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"not64@\xff\x00,@\xff\x01(\xff\x02)",display:"not64 @{op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"neg32\xff\x00,\xff\x01",display:"neg32 {op1}, {op2}",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"neg32\xff\x00,@\xff\x01",display:"neg32 {op1}, @{op2}",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),]},
Syntax{pattern:b"neg32\xff\x00,\xff\x01(\xff\x02)",display:"neg32 {op1}, {op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"neg32\xff\x00,@\xff\x01(\xff\x02)",display:"neg32 {op1}, @{op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"neg32@\xff\x00,\xff\x01",display:"neg32 @{op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"neg32@\xff\x00,@\xff\x01",display:"neg32 @{op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"neg32@\xff\x00,\xff\x01(\xff\x02)",display:"neg32 @{op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"neg32@\xff\x00,@\xff\x01(\xff\x02)",display:"neg32 @{op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"neg64\xff\x00,\xff\x01",display:"neg64 {op1}, {op2}",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"neg64\xff\x00,@\xff\x01",display:"neg64 {op1}, @{op2}",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),]},
Syntax{pattern:b"neg64\xff\x00,\xff\x01(\xff\x02)",display:"neg64 {op1}, {op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"neg64\xff\x00,@\xff\x01(\xff\x02)",display:"neg64 {op1}, @{op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"neg64@\xff\x00,\xff\x01",display:"neg64 @{op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"neg64@\xff\x00,@\xff\x01",display:"neg64 @{op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"neg64@\xff\x00,\xff\x01(\xff\x02)",display:"neg64 @{op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"neg64@\xff\x00,@\xff\x01(\xff\x02)",display:"neg64 @{op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"add32\xff\x00,\xff\x01",display:"add32 {op1}, {op2}",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"add32\xff\x00,@\xff\x01",display:"add32 {op1}, @{op2}",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),]},
Syntax{pattern:b"add32\xff\x00,\xff\x01(\xff\x02)",display:"add32 {op1}, {op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"add32\xff\x00,@\xff\x01(\xff\x02)",display:"add32 {op1}, @{op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"add32@\xff\x00,\xff\x01",display:"add32 @{op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"add32@\xff\x00,@\xff\x01",display:"add32 @{op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"add32@\xff\x00,\xff\x01(\xff\x02)",display:"add32 @{op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"add32@\xff\x00,@\xff\x01(\xff\x02)",display:"add32 @{op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"add64\xff\x00,\xff\x01",display:"add64 {op1}, {op2}",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"add64\xff\x00,@\xff\x01",display:"add64 {op1}, @{op2}",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),]},
Syntax{pattern:b"add64\xff\x00,\xff\x01(\xff\x02)",display:"add64 {op1}, {op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"add64\xff\x00,@\xff\x01(\xff\x02)",display:"add64 {op1}, @{op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"add64@\xff\x00,\xff\x01",display:"add64 @{op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"add64@\xff\x00,@\xff\x01",display:"add64 @{op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"add64@\xff\x00,\xff\x01(\xff\x02)",display:"add64 @{op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"add64@\xff\x00,@\xff\x01(\xff\x02)",display:"add64 @{op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"sub32\xff\x00,\xff\x01",display:"sub32 {op1}, {op2}",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"sub32\xff\x00,@\xff\x01",display:"sub32 {op1}, @{op2}",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),]},
Syntax{pattern:b"sub32\xff\x00,\xff\x01(\xff\x02)",display:"sub32 {op1}, {op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"sub32\xff\x00,@\xff\x01(\xff\x02)",display:"sub32 {op1}, @{op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"sub32@\xff\x00,\xff\x01",display:"sub32 @{op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"sub32@\xff\x00,@\xff\x01",display:"sub32 @{op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"sub32@\xff\x00,\xff\x01(\xff\x02)",display:"sub32 @{op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"sub32@\xff\x00,@\xff\x01(\xff\x02)",display:"sub32 @{op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"sub64\xff\x00,\xff\x01",display:"sub64 {op1}, {op2}",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"sub64\xff\x00,@\xff\x01",display:"sub64 {op1}, @{op2}",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),]},
Syntax{pattern:b"sub64\xff\x00,\xff\x01(\xff\x02)",display:"sub64 {op1}, {op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"sub64\xff\x00,@\xff\x01(\xff\x02)",display:"sub64 {op1}, @{op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"sub64@\xff\x00,\xff\x01",display:"sub64 @{op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"sub64@\xff\x00,@\xff\x01",display:"sub64 @{op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"sub64@\xff\x00,\xff\x01(\xff\x02)",display:"sub64 @{op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"sub64@\xff\x00,@\xff\x01(\xff\x02)",display:"sub64 @{op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"mul32\xff\x00,\xff\x01",display:"mul32 {op1}, {op2}",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"mul32\xff\x00,@\xff\x01",display:"mul32 {op1}, @{op2}",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),]},
Syntax{pattern:b"mul32\xff\x00,\xff\x01(\xff\x02)",display:"mul32 {op1}, {op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"mul32\xff\x00,@\xff\x01(\xff\x02)",display:"mul32 {op1}, @{op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"mul32@\xff\x00,\xff\x01",display:"mul32 @{op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"mul32@\xff\x00,@\xff\x01",display:"mul32 @{op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"mul32@\xff\x00,\xff\x01(\xff\x02)",display:"mul32 @{op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"mul32@\xff\x00,@\xff\x01(\xff\x02)",display:"mul32 @{op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"mul64\xff\x00,\xff\x01",display:"mul64 {op1}, {op2}",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"mul64\xff\x00,@\xff\x01",display:"mul64 {op1}, @{op2}",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),]},
Syntax{pattern:b"mul64\xff\x00,\xff\x01(\xff\x02)",display:"mul64 {op1}, {op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"mul64\xff\x00,@\xff\x01(\xff\x02)",display:"mul64 {op1}, @{op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"mul64@\xff\x00,\xff\x01",display:"mul64 @{op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"mul64@\xff\x00,@\xff\x01",display:"mul64 @{op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"mul64@\xff\x00,\xff\x01(\xff\x02)",display:"mul64 @{op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"mul64@\xff\x00,@\xff\x01(\xff\x02)",display:"mul64 @{op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"mulu32\xff\x00,\xff\x01",display:"mulu32 {op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"mulu32\xff\x00,@\xff\x01",display:"mulu32 {op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"mulu32\xff\x00,\xff\x01(\xff\x02)",display:"mulu32 {op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"mulu32\xff\x00,@\xff\x01(\xff\x02)",display:"mulu32 {op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"mulu32@\xff\x00,\xff\x01",display:"mulu32 @{op1}, {op2}",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"mulu32@\xff\x00,@\xff\x01",display:"mulu32 @{op1}, @{op2}",parts:&[(0,8),(0,u32::MAX),(13,16),(1,u32::MAX),]},
Syntax{pattern:b"mulu32@\xff\x00,\xff\x01(\xff\x02)",display:"mulu32 @{op1}, {op2}({op2_offset})",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"mulu32@\xff\x00,@\xff\x01(\xff\x02)",display:"mulu32 @{op1}, @{op2}({op2_offset})",parts:&[(0,8),(0,u32::MAX),(13,16),(1,u32::MAX),(21,22),(2,u32::MAX),(34,35),]},
Syntax{pattern:b"mulu64\xff\x00,\xff\x01",display:"mulu64 {op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"mulu64\xff\x00,@\xff\x01",display:"mulu64 {op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"mulu64\xff\x00,\xff\x01(\xff\x02)",display:"mulu64 {op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"mulu64\xff\x00,@\xff\x01(\xff\x02)",display:"mulu64 {op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"mulu64@\xff\x00,\xff\x01",display:"mulu64 @{op1}, {op2}",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"mulu64@\xff\x00,@\xff\x01",display:"mulu64 @{op1}, @{op2}",parts:&[(0,8),(0,u32::MAX),(13,16),(1,u32::MAX),]},
Syntax{pattern:b"mulu64@\xff\x00,\xff\x01(\xff\x02)",display:"mulu64 @{op1}, {op2}({op2_offset})",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"mulu64@\xff\x00,@\xff\x01(\xff\x02)",display:"mulu64 @{op1}, @{op2}({op2_offset})",parts:&[(0,8),(0,u32::MAX),(13,16),(1,u32::MAX),(21,22),(2,u32::MAX),(34,35),]},
Syntax{pattern:b"div32\xff\x00,\xff\x01",display:"div32 {op1}, {op2}",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"div32\xff\x00,@\xff\x01",display:"div32 {op1}, @{op2}",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),]},
Syntax{pattern:b"div32\xff\x00,\xff\x01(\xff\x02)",display:"div32 {op1}, {op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"div32\xff\x00,@\xff\x01(\xff\x02)",display:"div32 {op1}, @{op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"div32@\xff\x00,\xff\x01",display:"div32 @{op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"div32@\xff\x00,@\xff\x01",display:"div32 @{op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"div32@\xff\x00,\xff\x01(\xff\x02)",display:"div32 @{op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"div32@\xff\x00,@\xff\x01(\xff\x02)",display:"div32 @{op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"div64\xff\x00,\xff\x01",display:"div64 {op1}, {op2}",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"div64\xff\x00,@\xff\x01",display:"div64 {op1}, @{op2}",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),]},
Syntax{pattern:b"div64\xff\x00,\xff\x01(\xff\x02)",display:"div64 {op1}, {op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"div64\xff\x00,@\xff\x01(\xff\x02)",display:"div64 {op1}, @{op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"div64@\xff\x00,\xff\x01",display:"div64 @{op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"div64@\xff\x00,@\xff\x01",display:"div64 @{op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"div64@\xff\x00,\xff\x01(\xff\x02)",display:"div64 @{op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"div64@\xff\x00,@\xff\x01(\xff\x02)",display:"div64 @{op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"divu32\xff\x00,\xff\x01",display:"divu32 {op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"divu32\xff\x00,@\xff\x01",display:"divu32 {op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"divu32\xff\x00,\xff\x01(\xff\x02)",display:"divu32 {op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"divu32\xff\x00,@\xff\x01(\xff\x02)",display:"divu32 {op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"divu32@\xff\x00,\xff\x01",display:"divu32 @{op1}, {op2}",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"divu32@\xff\x00,@\xff\x01",display:"divu32 @{op1}, @{op2}",parts:&[(0,8),(0,u32::MAX),(13,16),(1,u32::MAX),]},
Syntax{pattern:b"divu32@\xff\x00,\xff\x01(\xff\x02)",display:"divu32 @{op1}, {op2}({op2_offset})",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"divu32@\xff\x00,@\xff\x01(\xff\x02)",display:"divu32 @{op1}, @{op2}({op2_offset})",parts:&[(0,8),(0,u32::MAX),(13,16),(1,u32::MAX),(21,22),(2,u32::MAX),(34,35),]},
Syntax{pattern:b"divu64\xff\x00,\xff\x01",display:"divu64 {op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"divu64\xff\x00,@\xff\x01",display:"divu64 {op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"divu64\xff\x00,\xff\x01(\xff\x02)",display:"divu64 {op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"divu64\xff\x00,@\xff\x01(\xff\x02)",display:"divu64 {op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"divu64@\xff\x00,\xff\x01",display:"divu64 @{op1}, {op2}",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"divu64@\xff\x00,@\xff\x01",display:"divu64 @{op1}, @{op2}",parts:&[(0,8),(0,u32::MAX),(13,16),(1,u32::MAX),]},
Syntax{pattern:b"divu64@\xff\x00,\xff\x01(\xff\x02)",display:"divu64 @{op1}, {op2}({op2_offset})",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"divu64@\xff\x00,@\xff\x01(\xff\x02)",display:"divu64 @{op1}, @{op2}({op2_offset})",parts:&[(0,8),(0,u32::MAX),(13,16),(1,u32::MAX),(21,22),(2,u32::MAX),(34,35),]},
Syntax{pattern:b"mod32\xff\x00,\xff\x01",display:"mod32 {op1}, {op2}",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"mod32\xff\x00,@\xff\x01",display:"mod32 {op1}, @{op2}",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),]},
Syntax{pattern:b"mod32\xff\x00,\xff\x01(\xff\x02)",display:"mod32 {op1}, {op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"mod32\xff\x00,@\xff\x01(\xff\x02)",display:"mod32 {op1}, @{op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"mod32@\xff\x00,\xff\x01",display:"mod32 @{op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"mod32@\xff\x00,@\xff\x01",display:"mod32 @{op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"mod32@\xff\x00,\xff\x01(\xff\x02)",display:"mod32 @{op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"mod32@\xff\x00,@\xff\x01(\xff\x02)",display:"mod32 @{op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"mod64\xff\x00,\xff\x01",display:"mod64 {op1}, {op2}",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"mod64\xff\x00,@\xff\x01",display:"mod64 {op1}, @{op2}",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),]},
Syntax{pattern:b"mod64\xff\x00,\xff\x01(\xff\x02)",display:"mod64 {op1}, {op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"mod64\xff\x00,@\xff\x01(\xff\x02)",display:"mod64 {op1}, @{op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"mod64@\xff\x00,\xff\x01",display:"mod64 @{op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"mod64@\xff\x00,@\xff\x01",display:"mod64 @{op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"mod64@\xff\x00,\xff\x01(\xff\x02)",display:"mod64 @{op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"mod64@\xff\x00,@\xff\x01(\xff\x02)",display:"mod64 @{op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"modu32\xff\x00,\xff\x01",display:"modu32 {op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"modu32\xff\x00,@\xff\x01",display:"modu32 {op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"modu32\xff\x00,\xff\x01(\xff\x02)",display:"modu32 {op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"modu32\xff\x00,@\xff\x01(\xff\x02)",display:"modu32 {op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"modu32@\xff\x00,\xff\x01",display:"modu32 @{op1}, {op2}",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"modu32@\xff\x00,@\xff\x01",display:"modu32 @{op1}, @{op2}",parts:&[(0,8),(0,u32::MAX),(13,16),(1,u32::MAX),]},
Syntax{pattern:b"modu32@\xff\x00,\xff\x01(\xff\x02)",display:"modu32 @{op1}, {op2}({op2_offset})",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"modu32@\xff\x00,@\xff\x01(\xff\x02)",display:"modu32 @{op1}, @{op2}({op2_offset})",parts:&[(0,8),(0,u32::MAX),(13,16),(1,u32::MAX),(21,22),(2,u32::MAX),(34,35),]},
Syntax{pattern:b"modu64\xff\x00,\xff\x01",display:"modu64 {op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"modu64\xff\x00,@\xff\x01",display:"modu64 {op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"modu64\xff\x00,\xff\x01(\xff\x02)",display:"modu64 {op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"modu64\xff\x00,@\xff\x01(\xff\x02)",display:"modu64 {op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"modu64@\xff\x00,\xff\x01",display:"modu64 @{op1}, {op2}",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"modu64@\xff\x00,@\xff\x01",display:"modu64 @{op1}, @{op2}",parts:&[(0,8),(0,u32::MAX),(13,16),(1,u32::MAX),]},
Syntax{pattern:b"modu64@\xff\x00,\xff\x01(\xff\x02)",display:"modu64 @{op1}, {op2}({op2_offset})",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"modu64@\xff\x00,@\xff\x01(\xff\x02)",display:"modu64 @{op1}, @{op2}({op2_offset})",parts:&[(0,8),(0,u32::MAX),(13,16),(1,u32::MAX),(21,22),(2,u32::MAX),(34,35),]},
Syntax{pattern:b"and32\xff\x00,\xff\x01",display:"and32 {op1}, {op2}",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"and32\xff\x00,@\xff\x01",display:"and32 {op1}, @{op2}",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),]},
Syntax{pattern:b"and32\xff\x00,\xff\x01(\xff\x02)",display:"and32 {op1}, {op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"and32\xff\x00,@\xff\x01(\xff\x02)",display:"and32 {op1}, @{op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"and32@\xff\x00,\xff\x01",display:"and32 @{op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"and32@\xff\x00,@\xff\x01",display:"and32 @{op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"and32@\xff\x00,\xff\x01(\xff\x02)",display:"and32 @{op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"and32@\xff\x00,@\xff\x01(\xff\x02)",display:"and32 @{op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"and64\xff\x00,\xff\x01",display:"and64 {op1}, {op2}",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"and64\xff\x00,@\xff\x01",display:"and64 {op1}, @{op2}",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),]},
Syntax{pattern:b"and64\xff\x00,\xff\x01(\xff\x02)",display:"and64 {op1}, {op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"and64\xff\x00,@\xff\x01(\xff\x02)",display:"and64 {op1}, @{op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"and64@\xff\x00,\xff\x01",display:"and64 @{op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"and64@\xff\x00,@\xff\x01",display:"and64 @{op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"and64@\xff\x00,\xff\x01(\xff\x02)",display:"and64 @{op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"and64@\xff\x00,@\xff\x01(\xff\x02)",display:"and64 @{op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"or32\xff\x00,\xff\x01",display:"or32 {op1}, {op2}",parts:&[(0,5),(0,u32::MAX),(10,12),(1,u32::MAX),]},
Syntax{pattern:b"or32\xff\x00,@\xff\x01",display:"or32 {op1}, @{op2}",parts:&[(0,5),(0,u32::MAX),(10,13),(1,u32::MAX),]},
Syntax{pattern:b"or32\xff\x00,\xff\x01(\xff\x02)",display:"or32 {op1}, {op2}({op2_offset})",parts:&[(0,5),(0,u32::MAX),(10,12),(1,u32::MAX),(17,18),(2,u32::MAX),(30,31),]},
Syntax{pattern:b"or32\xff\x00,@\xff\x01(\xff\x02)",display:"or32 {op1}, @{op2}({op2_offset})",parts:&[(0,5),(0,u32::MAX),(10,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"or32@\xff\x00,\xff\x01",display:"or32 @{op1}, {op2}",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"or32@\xff\x00,@\xff\x01",display:"or32 @{op1}, @{op2}",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),]},
Syntax{pattern:b"or32@\xff\x00,\xff\x01(\xff\x02)",display:"or32 @{op1}, {op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"or32@\xff\x00,@\xff\x01(\xff\x02)",display:"or32 @{op1}, @{op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"or64\xff\x00,\xff\x01",display:"or64 {op1}, {op2}",parts:&[(0,5),(0,u32::MAX),(10,12),(1,u32::MAX),]},
Syntax{pattern:b"or64\xff\x00,@\xff\x01",display:"or64 {op1}, @{op2}",parts:&[(0,5),(0,u32::MAX),(10,13),(1,u32::MAX),]},
Syntax{pattern:b"or64\xff\x00,\xff\x01(\xff\x02)",display:"or64 {op1}, {op2}({op2_offset})",parts:&[(0,5),(0,u32::MAX),(10,12),(1,u32::MAX),(17,18),(2,u32::MAX),(30,31),]},
Syntax{pattern:b"or64\xff\x00,@\xff\x01(\xff\x02)",display:"or64 {op1}, @{op2}({op2_offset})",parts:&[(0,5),(0,u32::MAX),(10,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"or64@\xff\x00,\xff\x01",display:"or64 @{op1}, {op2}",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"or64@\xff\x00,@\xff\x01",display:"or64 @{op1}, @{op2}",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),]},
Syntax{pattern:b"or64@\xff\x00,\xff\x01(\xff\x02)",display:"or64 @{op1}, {op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"or64@\xff\x00,@\xff\x01(\xff\x02)",display:"or64 @{op1}, @{op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"xor32\xff\x00,\xff\x01",display:"xor32 {op1}, {op2}",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"xor32\xff\x00,@\xff\x01",display:"xor32 {op1}, @{op2}",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),]},
Syntax{pattern:b"xor32\xff\x00,\xff\x01(\xff\x02)",display:"xor32 {op1}, {op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"xor32\xff\x00,@\xff\x01(\xff\x02)",display:"xor32 {op1}, @{op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"xor32@\xff\x00,\xff\x01",display:"xor32 @{op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"xor32@\xff\x00,@\xff\x01",display:"xor32 @{op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"xor32@\xff\x00,\xff\x01(\xff\x02)",display:"xor32 @{op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"xor32@\xff\x00,@\xff\x01(\xff\x02)",display:"xor32 @{op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"xor64\xff\x00,\xff\x01",display:"xor64 {op1}, {op2}",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"xor64\xff\x00,@\xff\x01",display:"xor64 {op1}, @{op2}",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),]},
Syntax{pattern:b"xor64\xff\x00,\xff\x01(\xff\x02)",display:"xor64 {op1}, {op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"xor64\xff\x00,@\xff\x01(\xff\x02)",display:"xor64 {op1}, @{op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"xor64@\xff\x00,\xff\x01",display:"xor64 @{op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"xor64@\xff\x00,@\xff\x01",display:"xor64 @{op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"xor64@\xff\x00,\xff\x01(\xff\x02)",display:"xor64 @{op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"xor64@\xff\x00,@\xff\x01(\xff\x02)",display:"xor64 @{op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"shl32\xff\x00,\xff\x01",display:"shl32 {op1}, {op2}",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"shl32\xff\x00,@\xff\x01",display:"shl32 {op1}, @{op2}",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),]},
Syntax{pattern:b"shl32\xff\x00,\xff\x01(\xff\x02)",display:"shl32 {op1}, {op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"shl32\xff\x00,@\xff\x01(\xff\x02)",display:"shl32 {op1}, @{op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"shl32@\xff\x00,\xff\x01",display:"shl32 @{op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"shl32@\xff\x00,@\xff\x01",display:"shl32 @{op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"shl32@\xff\x00,\xff\x01(\xff\x02)",display:"shl32 @{op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"shl32@\xff\x00,@\xff\x01(\xff\x02)",display:"shl32 @{op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"shl64\xff\x00,\xff\x01",display:"shl64 {op1}, {op2}",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"shl64\xff\x00,@\xff\x01",display:"shl64 {op1}, @{op2}",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),]},
Syntax{pattern:b"shl64\xff\x00,\xff\x01(\xff\x02)",display:"shl64 {op1}, {op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"shl64\xff\x00,@\xff\x01(\xff\x02)",display:"shl64 {op1}, @{op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"shl64@\xff\x00,\xff\x01",display:"shl64 @{op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"shl64@\xff\x00,@\xff\x01",display:"shl64 @{op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"shl64@\xff\x00,\xff\x01(\xff\x02)",display:"shl64 @{op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"shl64@\xff\x00,@\xff\x01(\xff\x02)",display:"shl64 @{op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"shr32\xff\x00,\xff\x01",display:"shr32 {op1}, {op2}",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"shr32\xff\x00,@\xff\x01",display:"shr32 {op1}, @{op2}",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),]},
Syntax{pattern:b"shr32\xff\x00,\xff\x01(\xff\x02)",display:"shr32 {op1}, {op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"shr32\xff\x00,@\xff\x01(\xff\x02)",display:"shr32 {op1}, @{op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"shr32@\xff\x00,\xff\x01",display:"shr32 @{op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"shr32@\xff\x00,@\xff\x01",display:"shr32 @{op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"shr32@\xff\x00,\xff\x01(\xff\x02)",display:"shr32 @{op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"shr32@\xff\x00,@\xff\x01(\xff\x02)",display:"shr32 @{op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"shr64\xff\x00,\xff\x01",display:"shr64 {op1}, {op2}",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"shr64\xff\x00,@\xff\x01",display:"shr64 {op1}, @{op2}",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),]},
Syntax{pattern:b"shr64\xff\x00,\xff\x01(\xff\x02)",display:"shr64 {op1}, {op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"shr64\xff\x00,@\xff\x01(\xff\x02)",display:"shr64 {op1}, @{op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"shr64@\xff\x00,\xff\x01",display:"shr64 @{op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"shr64@\xff\x00,@\xff\x01",display:"shr64 @{op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"shr64@\xff\x00,\xff\x01(\xff\x02)",display:"shr64 @{op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"shr64@\xff\x00,@\xff\x01(\xff\x02)",display:"shr64 @{op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"ashr32\xff\x00,\xff\x01",display:"ashr32 {op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"ashr32\xff\x00,@\xff\x01",display:"ashr32 {op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"ashr32\xff\x00,\xff\x01(\xff\x02)",display:"ashr32 {op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"ashr32\xff\x00,@\xff\x01(\xff\x02)",display:"ashr32 {op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"ashr32@\xff\x00,\xff\x01",display:"ashr32 @{op1}, {op2}",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"ashr32@\xff\x00,@\xff\x01",display:"ashr32 @{op1}, @{op2}",parts:&[(0,8),(0,u32::MAX),(13,16),(1,u32::MAX),]},
Syntax{pattern:b"ashr32@\xff\x00,\xff\x01(\xff\x02)",display:"ashr32 @{op1}, {op2}({op2_offset})",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"ashr32@\xff\x00,@\xff\x01(\xff\x02)",display:"ashr32 @{op1}, @{op2}({op2_offset})",parts:&[(0,8),(0,u32::MAX),(13,16),(1,u32::MAX),(21,22),(2,u32::MAX),(34,35),]},
Syntax{pattern:b"ashr64\xff\x00,\xff\x01",display:"ashr64 {op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"ashr64\xff\x00,@\xff\x01",display:"ashr64 {op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"ashr64\xff\x00,\xff\x01(\xff\x02)",display:"ashr64 {op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"ashr64\xff\x00,@\xff\x01(\xff\x02)",display:"ashr64 {op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"ashr64@\xff\x00,\xff\x01",display:"ashr64 @{op1}, {op2}",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"ashr64@\xff\x00,@\xff\x01",display:"ashr64 @{op1}, @{op2}",parts:&[(0,8),(0,u32::MAX),(13,16),(1,u32::MAX),]},
Syntax{pattern:b"ashr64@\xff\x00,\xff\x01(\xff\x02)",display:"ashr64 @{op1}, {op2}({op2_offset})",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"ashr64@\xff\x00,@\xff\x01(\xff\x02)",display:"ashr64 @{op1}, @{op2}({op2_offset})",parts:&[(0,8),(0,u32::MAX),(13,16),(1,u32::MAX),(21,22),(2,u32::MAX),(34,35),]},
Syntax{pattern:b"extndb32\xff\x00,\xff\x01",display:"extndb32 {op1}, {op2}",parts:&[(0,9),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"extndb32\xff\x00,@\xff\x01",display:"extndb32 {op1}, @{op2}",parts:&[(0,9),(0,u32::MAX),(14,17),(1,u32::MAX),]},
Syntax{pattern:b"extndb32\xff\x00,\xff\x01(\xff\x02)",display:"extndb32 {op1}, {op2}({op2_offset})",parts:&[(0,9),(0,u32::MAX),(14,16),(1,u32::MAX),(21,22),(2,u32::MAX),(34,35),]},
Syntax{pattern:b"extndb32\xff\x00,@\xff\x01(\xff\x02)",display:"extndb32 {op1}, @{op2}({op2_offset})",parts:&[(0,9),(0,u32::MAX),(14,17),(1,u32::MAX),(22,23),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"extndb32@\xff\x00,\xff\x01",display:"extndb32 @{op1}, {op2}",parts:&[(0,10),(0,u32::MAX),(15,17),(1,u32::MAX),]},
Syntax{pattern:b"extndb32@\xff\x00,@\xff\x01",display:"extndb32 @{op1}, @{op2}",parts:&[(0,10),(0,u32::MAX),(15,18),(1,u32::MAX),]},
Syntax{pattern:b"extndb32@\xff\x00,\xff\x01(\xff\x02)",display:"extndb32 @{op1}, {op2}({op2_offset})",parts:&[(0,10),(0,u32::MAX),(15,17),(1,u32::MAX),(22,23),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"extndb32@\xff\x00,@\xff\x01(\xff\x02)",display:"extndb32 @{op1}, @{op2}({op2_offset})",parts:&[(0,10),(0,u32::MAX),(15,18),(1,u32::MAX),(23,24),(2,u32::MAX),(36,37),]},
Syntax{pattern:b"extndb64\xff\x00,\xff\x01",display:"extndb64 {op1}, {op2}",parts:&[(0,9),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"extndb64\xff\x00,@\xff\x01",display:"extndb64 {op1}, @{op2}",parts:&[(0,9),(0,u32::MAX),(14,17),(1,u32::MAX),]},
Syntax{pattern:b"extndb64\xff\x00,\xff\x01(\xff\x02)",display:"extndb64 {op1}, {op2}({op2_offset})",parts:&[(0,9),(0,u32::MAX),(14,16),(1,u32::MAX),(21,22),(2,u32::MAX),(34,35),]},
Syntax{pattern:b"extndb64\xff\x00,@\xff\x01(\xff\x02)",display:"extndb64 {op1}, @{op2}({op2_offset})",parts:&[(0,9),(0,u32::MAX),(14,17),(1,u32::MAX),(22,23),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"extndb64@\xff\x00,\xff\x01",display:"extndb64 @{op1}, {op2}",parts:&[(0,10),(0,u32::MAX),(15,17),(1,u32::MAX),]},
Syntax{pattern:b"extndb64@\xff\x00,@\xff\x01",display:"extndb64 @{op1}, @{op2}",parts:&[(0,10),(0,u32::MAX),(15,18),(1,u32::MAX),]},
Syntax{pattern:b"extndb64@\xff\x00,\xff\x01(\xff\x02)",display:"extndb64 @{op1}, {op2}({op2_offset})",parts:&[(0,10),(0,u32::MAX),(15,17),(1,u32::MAX),(22,23),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"extndb64@\xff\x00,@\xff\x01(\xff\x02)",display:"extndb64 @{op1}, @{op2}({op2_offset})",parts:&[(0,10),(0,u32::MAX),(15,18),(1,u32::MAX),(23,24),(2,u32::MAX),(36,37),]},
Syntax{pattern:b"extndw32\xff\x00,\xff\x01",display:"extndw32 {op1}, {op2}",parts:&[(0,9),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"extndw32\xff\x00,@\xff\x01",display:"extndw32 {op1}, @{op2}",parts:&[(0,9),(0,u32::MAX),(14,17),(1,u32::MAX),]},
Syntax{pattern:b"extndw32\xff\x00,\xff\x01(\xff\x02)",display:"extndw32 {op1}, {op2}({op2_offset})",parts:&[(0,9),(0,u32::MAX),(14,16),(1,u32::MAX),(21,22),(2,u32::MAX),(34,35),]},
Syntax{pattern:b"extndw32\xff\x00,@\xff\x01(\xff\x02)",display:"extndw32 {op1}, @{op2}({op2_offset})",parts:&[(0,9),(0,u32::MAX),(14,17),(1,u32::MAX),(22,23),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"extndw32@\xff\x00,\xff\x01",display:"extndw32 @{op1}, {op2}",parts:&[(0,10),(0,u32::MAX),(15,17),(1,u32::MAX),]},
Syntax{pattern:b"extndw32@\xff\x00,@\xff\x01",display:"extndw32 @{op1}, @{op2}",parts:&[(0,10),(0,u32::MAX),(15,18),(1,u32::MAX),]},
Syntax{pattern:b"extndw32@\xff\x00,\xff\x01(\xff\x02)",display:"extndw32 @{op1}, {op2}({op2_offset})",parts:&[(0,10),(0,u32::MAX),(15,17),(1,u32::MAX),(22,23),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"extndw32@\xff\x00,@\xff\x01(\xff\x02)",display:"extndw32 @{op1}, @{op2}({op2_offset})",parts:&[(0,10),(0,u32::MAX),(15,18),(1,u32::MAX),(23,24),(2,u32::MAX),(36,37),]},
Syntax{pattern:b"extndw64\xff\x00,\xff\x01",display:"extndw64 {op1}, {op2}",parts:&[(0,9),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"extndw64\xff\x00,@\xff\x01",display:"extndw64 {op1}, @{op2}",parts:&[(0,9),(0,u32::MAX),(14,17),(1,u32::MAX),]},
Syntax{pattern:b"extndw64\xff\x00,\xff\x01(\xff\x02)",display:"extndw64 {op1}, {op2}({op2_offset})",parts:&[(0,9),(0,u32::MAX),(14,16),(1,u32::MAX),(21,22),(2,u32::MAX),(34,35),]},
Syntax{pattern:b"extndw64\xff\x00,@\xff\x01(\xff\x02)",display:"extndw64 {op1}, @{op2}({op2_offset})",parts:&[(0,9),(0,u32::MAX),(14,17),(1,u32::MAX),(22,23),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"extndw64@\xff\x00,\xff\x01",display:"extndw64 @{op1}, {op2}",parts:&[(0,10),(0,u32::MAX),(15,17),(1,u32::MAX),]},
Syntax{pattern:b"extndw64@\xff\x00,@\xff\x01",display:"extndw64 @{op1}, @{op2}",parts:&[(0,10),(0,u32::MAX),(15,18),(1,u32::MAX),]},
Syntax{pattern:b"extndw64@\xff\x00,\xff\x01(\xff\x02)",display:"extndw64 @{op1}, {op2}({op2_offset})",parts:&[(0,10),(0,u32::MAX),(15,17),(1,u32::MAX),(22,23),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"extndw64@\xff\x00,@\xff\x01(\xff\x02)",display:"extndw64 @{op1}, @{op2}({op2_offset})",parts:&[(0,10),(0,u32::MAX),(15,18),(1,u32::MAX),(23,24),(2,u32::MAX),(36,37),]},
Syntax{pattern:b"extndd32\xff\x00,\xff\x01",display:"extndd32 {op1}, {op2}",parts:&[(0,9),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"extndd32\xff\x00,@\xff\x01",display:"extndd32 {op1}, @{op2}",parts:&[(0,9),(0,u32::MAX),(14,17),(1,u32::MAX),]},
Syntax{pattern:b"extndd32\xff\x00,\xff\x01(\xff\x02)",display:"extndd32 {op1}, {op2}({op2_offset})",parts:&[(0,9),(0,u32::MAX),(14,16),(1,u32::MAX),(21,22),(2,u32::MAX),(34,35),]},
Syntax{pattern:b"extndd32\xff\x00,@\xff\x01(\xff\x02)",display:"extndd32 {op1}, @{op2}({op2_offset})",parts:&[(0,9),(0,u32::MAX),(14,17),(1,u32::MAX),(22,23),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"extndd32@\xff\x00,\xff\x01",display:"extndd32 @{op1}, {op2}",parts:&[(0,10),(0,u32::MAX),(15,17),(1,u32::MAX),]},
Syntax{pattern:b"extndd32@\xff\x00,@\xff\x01",display:"extndd32 @{op1}, @{op2}",parts:&[(0,10),(0,u32::MAX),(15,18),(1,u32::MAX),]},
Syntax{pattern:b"extndd32@\xff\x00,\xff\x01(\xff\x02)",display:"extndd32 @{op1}, {op2}({op2_offset})",parts:&[(0,10),(0,u32::MAX),(15,17),(1,u32::MAX),(22,23),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"extndd32@\xff\x00,@\xff\x01(\xff\x02)",display:"extndd32 @{op1}, @{op2}({op2_offset})",parts:&[(0,10),(0,u32::MAX),(15,18),(1,u32::MAX),(23,24),(2,u32::MAX),(36,37),]},
Syntax{pattern:b"extndd64\xff\x00,\xff\x01",display:"extndd64 {op1}, {op2}",parts:&[(0,9),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"extndd64\xff\x00,@\xff\x01",display:"extndd64 {op1}, @{op2}",parts:&[(0,9),(0,u32::MAX),(14,17),(1,u32::MAX),]},
Syntax{pattern:b"extndd64\xff\x00,\xff\x01(\xff\x02)",display:"extndd64 {op1}, {op2}({op2_offset})",parts:&[(0,9),(0,u32::MAX),(14,16),(1,u32::MAX),(21,22),(2,u32::MAX),(34,35),]},
Syntax{pattern:b"extndd64\xff\x00,@\xff\x01(\xff\x02)",display:"extndd64 {op1}, @{op2}({op2_offset})",parts:&[(0,9),(0,u32::MAX),(14,17),(1,u32::MAX),(22,23),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"extndd64@\xff\x00,\xff\x01",display:"extndd64 @{op1}, {op2}",parts:&[(0,10),(0,u32::MAX),(15,17),(1,u32::MAX),]},
Syntax{pattern:b"extndd64@\xff\x00,@\xff\x01",display:"extndd64 @{op1}, @{op2}",parts:&[(0,10),(0,u32::MAX),(15,18),(1,u32::MAX),]},
Syntax{pattern:b"extndd64@\xff\x00,\xff\x01(\xff\x02)",display:"extndd64 @{op1}, {op2}({op2_offset})",parts:&[(0,10),(0,u32::MAX),(15,17),(1,u32::MAX),(22,23),(2,u32::MAX),(35,36),]},
Syntax{pattern:b"extndd64@\xff\x00,@\xff\x01(\xff\x02)",display:"extndd64 @{op1}, @{op2}({op2_offset})",parts:&[(0,10),(0,u32::MAX),(15,18),(1,u32::MAX),(23,24),(2,u32::MAX),(36,37),]},
Syntax{pattern:b"movbw\xff\x00,\xff\x01",display:"movbw {op1}, {op2}",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"movbw\xff\x00,@\xff\x01",display:"movbw {op1}, @{op2}",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),]},
Syntax{pattern:b"movbw\xff\x00,\xff\x01(\xff\x02)",display:"movbw {op1}, {op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"movbw\xff\x00,@\xff\x01(\xff\x02)",display:"movbw {op1}, @{op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"movbw@\xff\x00,\xff\x01",display:"movbw @{op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"movbw@\xff\x00,@\xff\x01",display:"movbw @{op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"movbw@\xff\x00,\xff\x01(\xff\x02)",display:"movbw @{op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"movbw@\xff\x00,@\xff\x01(\xff\x02)",display:"movbw @{op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"movbw@\xff\x00(\xff\x01),\xff\x02",display:"movbw @{op1}({op1_offset}), {op2}",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,28),(2,u32::MAX),]},
Syntax{pattern:b"movbw@\xff\x00(\xff\x01),@\xff\x02",display:"movbw @{op1}({op1_offset}), @{op2}",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,29),(2,u32::MAX),]},
Syntax{pattern:b"movbw@\xff\x00(\xff\x01),\xff\x02(\xff\x03)",display:"movbw @{op1}({op1_offset}), {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,28),(2,u32::MAX),(33,34),(3,u32::MAX),(46,47),]},
Syntax{pattern:b"movbw@\xff\x00(\xff\x01),@\xff\x02(\xff\x03)",display:"movbw @{op1}({op1_offset}), @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,29),(2,u32::MAX),(34,35),(3,u32::MAX),(47,48),]},
Syntax{pattern:b"movww\xff\x00,\xff\x01",display:"movww {op1}, {op2}",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"movww\xff\x00,@\xff\x01",display:"movww {op1}, @{op2}",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),]},
Syntax{pattern:b"movww\xff\x00,\xff\x01(\xff\x02)",display:"movww {op1}, {op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"movww\xff\x00,@\xff\x01(\xff\x02)",display:"movww {op1}, @{op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"movww@\xff\x00,\xff\x01",display:"movww @{op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"movww@\xff\x00,@\xff\x01",display:"movww @{op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"movww@\xff\x00,\xff\x01(\xff\x02)",display:"movww @{op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"movww@\xff\x00,@\xff\x01(\xff\x02)",display:"movww @{op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"movww@\xff\x00(\xff\x01),\xff\x02",display:"movww @{op1}({op1_offset}), {op2}",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,28),(2,u32::MAX),]},
Syntax{pattern:b"movww@\xff\x00(\xff\x01),@\xff\x02",display:"movww @{op1}({op1_offset}), @{op2}",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,29),(2,u32::MAX),]},
Syntax{pattern:b"movww@\xff\x00(\xff\x01),\xff\x02(\xff\x03)",display:"movww @{op1}({op1_offset}), {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,28),(2,u32::MAX),(33,34),(3,u32::MAX),(46,47),]},
Syntax{pattern:b"movww@\xff\x00(\xff\x01),@\xff\x02(\xff\x03)",display:"movww @{op1}({op1_offset}), @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,29),(2,u32::MAX),(34,35),(3,u32::MAX),(47,48),]},
Syntax{pattern:b"movdw\xff\x00,\xff\x01",display:"movdw {op1}, {op2}",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"movdw\xff\x00,@\xff\x01",display:"movdw {op1}, @{op2}",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),]},
Syntax{pattern:b"movdw\xff\x00,\xff\x01(\xff\x02)",display:"movdw {op1}, {op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"movdw\xff\x00,@\xff\x01(\xff\x02)",display:"movdw {op1}, @{op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"movdw@\xff\x00,\xff\x01",display:"movdw @{op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"movdw@\xff\x00,@\xff\x01",display:"movdw @{op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"movdw@\xff\x00,\xff\x01(\xff\x02)",display:"movdw @{op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"movdw@\xff\x00,@\xff\x01(\xff\x02)",display:"movdw @{op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"movdw@\xff\x00(\xff\x01),\xff\x02",display:"movdw @{op1}({op1_offset}), {op2}",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,28),(2,u32::MAX),]},
Syntax{pattern:b"movdw@\xff\x00(\xff\x01),@\xff\x02",display:"movdw @{op1}({op1_offset}), @{op2}",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,29),(2,u32::MAX),]},
Syntax{pattern:b"movdw@\xff\x00(\xff\x01),\xff\x02(\xff\x03)",display:"movdw @{op1}({op1_offset}), {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,28),(2,u32::MAX),(33,34),(3,u32::MAX),(46,47),]},
Syntax{pattern:b"movdw@\xff\x00(\xff\x01),@\xff\x02(\xff\x03)",display:"movdw @{op1}({op1_offset}), @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,29),(2,u32::MAX),(34,35),(3,u32::MAX),(47,48),]},
Syntax{pattern:b"movqw\xff\x00,\xff\x01",display:"movqw {op1}, {op2}",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"movqw\xff\x00,@\xff\x01",display:"movqw {op1}, @{op2}",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),]},
Syntax{pattern:b"movqw\xff\x00,\xff\x01(\xff\x02)",display:"movqw {op1}, {op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"movqw\xff\x00,@\xff\x01(\xff\x02)",display:"movqw {op1}, @{op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"movqw@\xff\x00,\xff\x01",display:"movqw @{op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"movqw@\xff\x00,@\xff\x01",display:"movqw @{op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"movqw@\xff\x00,\xff\x01(\xff\x02)",display:"movqw @{op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"movqw@\xff\x00,@\xff\x01(\xff\x02)",display:"movqw @{op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"movqw@\xff\x00(\xff\x01),\xff\x02",display:"movqw @{op1}({op1_offset}), {op2}",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,28),(2,u32::MAX),]},
Syntax{pattern:b"movqw@\xff\x00(\xff\x01),@\xff\x02",display:"movqw @{op1}({op1_offset}), @{op2}",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,29),(2,u32::MAX),]},
Syntax{pattern:b"movqw@\xff\x00(\xff\x01),\xff\x02(\xff\x03)",display:"movqw @{op1}({op1_offset}), {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,28),(2,u32::MAX),(33,34),(3,u32::MAX),(46,47),]},
Syntax{pattern:b"movqw@\xff\x00(\xff\x01),@\xff\x02(\xff\x03)",display:"movqw @{op1}({op1_offset}), @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,29),(2,u32::MAX),(34,35),(3,u32::MAX),(47,48),]},
Syntax{pattern:b"movbd\xff\x00,\xff\x01",display:"movbd {op1}, {op2}",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"movbd\xff\x00,@\xff\x01",display:"movbd {op1}, @{op2}",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),]},
Syntax{pattern:b"movbd\xff\x00,\xff\x01(\xff\x02)",display:"movbd {op1}, {op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"movbd\xff\x00,@\xff\x01(\xff\x02)",display:"movbd {op1}, @{op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"movbd@\xff\x00,\xff\x01",display:"movbd @{op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"movbd@\xff\x00,@\xff\x01",display:"movbd @{op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"movbd@\xff\x00,\xff\x01(\xff\x02)",display:"movbd @{op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"movbd@\xff\x00,@\xff\x01(\xff\x02)",display:"movbd @{op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"movbd@\xff\x00(\xff\x01),\xff\x02",display:"movbd @{op1}({op1_offset}), {op2}",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,28),(2,u32::MAX),]},
Syntax{pattern:b"movbd@\xff\x00(\xff\x01),@\xff\x02",display:"movbd @{op1}({op1_offset}), @{op2}",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,29),(2,u32::MAX),]},
Syntax{pattern:b"movbd@\xff\x00(\xff\x01),\xff\x02(\xff\x03)",display:"movbd @{op1}({op1_offset}), {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,28),(2,u32::MAX),(33,34),(3,u32::MAX),(46,47),]},
Syntax{pattern:b"movbd@\xff\x00(\xff\x01),@\xff\x02(\xff\x03)",display:"movbd @{op1}({op1_offset}), @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,29),(2,u32::MAX),(34,35),(3,u32::MAX),(47,48),]},
Syntax{pattern:b"movwd\xff\x00,\xff\x01",display:"movwd {op1}, {op2}",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"movwd\xff\x00,@\xff\x01",display:"movwd {op1}, @{op2}",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),]},
Syntax{pattern:b"movwd\xff\x00,\xff\x01(\xff\x02)",display:"movwd {op1}, {op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"movwd\xff\x00,@\xff\x01(\xff\x02)",display:"movwd {op1}, @{op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"movwd@\xff\x00,\xff\x01",display:"movwd @{op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"movwd@\xff\x00,@\xff\x01",display:"movwd @{op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"movwd@\xff\x00,\xff\x01(\xff\x02)",display:"movwd @{op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"movwd@\xff\x00,@\xff\x01(\xff\x02)",display:"movwd @{op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"movwd@\xff\x00(\xff\x01),\xff\x02",display:"movwd @{op1}({op1_offset}), {op2}",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,28),(2,u32::MAX),]},
Syntax{pattern:b"movwd@\xff\x00(\xff\x01),@\xff\x02",display:"movwd @{op1}({op1_offset}), @{op2}",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,29),(2,u32::MAX),]},
Syntax{pattern:b"movwd@\xff\x00(\xff\x01),\xff\x02(\xff\x03)",display:"movwd @{op1}({op1_offset}), {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,28),(2,u32::MAX),(33,34),(3,u32::MAX),(46,47),]},
Syntax{pattern:b"movwd@\xff\x00(\xff\x01),@\xff\x02(\xff\x03)",display:"movwd @{op1}({op1_offset}), @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,29),(2,u32::MAX),(34,35),(3,u32::MAX),(47,48),]},
Syntax{pattern:b"movdd\xff\x00,\xff\x01",display:"movdd {op1}, {op2}",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"movdd\xff\x00,@\xff\x01",display:"movdd {op1}, @{op2}",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),]},
Syntax{pattern:b"movdd\xff\x00,\xff\x01(\xff\x02)",display:"movdd {op1}, {op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"movdd\xff\x00,@\xff\x01(\xff\x02)",display:"movdd {op1}, @{op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"movdd@\xff\x00,\xff\x01",display:"movdd @{op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"movdd@\xff\x00,@\xff\x01",display:"movdd @{op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"movdd@\xff\x00,\xff\x01(\xff\x02)",display:"movdd @{op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"movdd@\xff\x00,@\xff\x01(\xff\x02)",display:"movdd @{op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"movdd@\xff\x00(\xff\x01),\xff\x02",display:"movdd @{op1}({op1_offset}), {op2}",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,28),(2,u32::MAX),]},
Syntax{pattern:b"movdd@\xff\x00(\xff\x01),@\xff\x02",display:"movdd @{op1}({op1_offset}), @{op2}",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,29),(2,u32::MAX),]},
Syntax{pattern:b"movdd@\xff\x00(\xff\x01),\xff\x02(\xff\x03)",display:"movdd @{op1}({op1_offset}), {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,28),(2,u32::MAX),(33,34),(3,u32::MAX),(46,47),]},
Syntax{pattern:b"movdd@\xff\x00(\xff\x01),@\xff\x02(\xff\x03)",display:"movdd @{op1}({op1_offset}), @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,29),(2,u32::MAX),(34,35),(3,u32::MAX),(47,48),]},
Syntax{pattern:b"movqd\xff\x00,\xff\x01",display:"movqd {op1}, {op2}",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"movqd\xff\x00,@\xff\x01",display:"movqd {op1}, @{op2}",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),]},
Syntax{pattern:b"movqd\xff\x00,\xff\x01(\xff\x02)",display:"movqd {op1}, {op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"movqd\xff\x00,@\xff\x01(\xff\x02)",display:"movqd {op1}, @{op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"movqd@\xff\x00,\xff\x01",display:"movqd @{op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"movqd@\xff\x00,@\xff\x01",display:"movqd @{op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"movqd@\xff\x00,\xff\x01(\xff\x02)",display:"movqd @{op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"movqd@\xff\x00,@\xff\x01(\xff\x02)",display:"movqd @{op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"movqd@\xff\x00(\xff\x01),\xff\x02",display:"movqd @{op1}({op1_offset}), {op2}",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,28),(2,u32::MAX),]},
Syntax{pattern:b"movqd@\xff\x00(\xff\x01),@\xff\x02",display:"movqd @{op1}({op1_offset}), @{op2}",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,29),(2,u32::MAX),]},
Syntax{pattern:b"movqd@\xff\x00(\xff\x01),\xff\x02(\xff\x03)",display:"movqd @{op1}({op1_offset}), {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,28),(2,u32::MAX),(33,34),(3,u32::MAX),(46,47),]},
Syntax{pattern:b"movqd@\xff\x00(\xff\x01),@\xff\x02(\xff\x03)",display:"movqd @{op1}({op1_offset}), @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,29),(2,u32::MAX),(34,35),(3,u32::MAX),(47,48),]},
Syntax{pattern:b"movsnw\xff\x00,\xff\x01",display:"movsnw {op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"movsnw\xff\x00,@\xff\x01",display:"movsnw {op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"movsnw\xff\x00,\xff\x01(\xff\x02)",display:"movsnw {op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"movsnw\xff\x00,@\xff\x01(\xff\x02)",display:"movsnw {op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"movsnw@\xff\x00,\xff\x01",display:"movsnw @{op1}, {op2}",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"movsnw@\xff\x00,@\xff\x01",display:"movsnw @{op1}, @{op2}",parts:&[(0,8),(0,u32::MAX),(13,16),(1,u32::MAX),]},
Syntax{pattern:b"movsnw@\xff\x00,\xff\x01(\xff\x02)",display:"movsnw @{op1}, {op2}({op2_offset})",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"movsnw@\xff\x00,@\xff\x01(\xff\x02)",display:"movsnw @{op1}, @{op2}({op2_offset})",parts:&[(0,8),(0,u32::MAX),(13,16),(1,u32::MAX),(21,22),(2,u32::MAX),(34,35),]},
Syntax{pattern:b"movsnw@\xff\x00(\xff\x01),\xff\x02",display:"movsnw @{op1}({op1_offset}), {op2}",parts:&[(0,8),(0,u32::MAX),(13,14),(1,u32::MAX),(26,29),(2,u32::MAX),]},
Syntax{pattern:b"movsnw@\xff\x00(\xff\x01),@\xff\x02",display:"movsnw @{op1}({op1_offset}), @{op2}",parts:&[(0,8),(0,u32::MAX),(13,14),(1,u32::MAX),(26,30),(2,u32::MAX),]},
Syntax{pattern:b"movsnw@\xff\x00(\xff\x01),\xff\x02(\xff\x03)",display:"movsnw @{op1}({op1_offset}), {op2}({op2_offset})",parts:&[(0,8),(0,u32::MAX),(13,14),(1,u32::MAX),(26,29),(2,u32::MAX),(34,35),(3,u32::MAX),(47,48),]},
Syntax{pattern:b"movsnw@\xff\x00(\xff\x01),@\xff\x02(\xff\x03)",display:"movsnw @{op1}({op1_offset}), @{op2}({op2_offset})",parts:&[(0,8),(0,u32::MAX),(13,14),(1,u32::MAX),(26,30),(2,u32::MAX),(35,36),(3,u32::MAX),(48,49),]},
Syntax{pattern:b"movsnd\xff\x00,\xff\x01",display:"movsnd {op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"movsnd\xff\x00,@\xff\x01",display:"movsnd {op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"movsnd\xff\x00,\xff\x01(\xff\x02)",display:"movsnd {op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"movsnd\xff\x00,@\xff\x01(\xff\x02)",display:"movsnd {op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"movsnd@\xff\x00,\xff\x01",display:"movsnd @{op1}, {op2}",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"movsnd@\xff\x00,@\xff\x01",display:"movsnd @{op1}, @{op2}",parts:&[(0,8),(0,u32::MAX),(13,16),(1,u32::MAX),]},
Syntax{pattern:b"movsnd@\xff\x00,\xff\x01(\xff\x02)",display:"movsnd @{op1}, {op2}({op2_offset})",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"movsnd@\xff\x00,@\xff\x01(\xff\x02)",display:"movsnd @{op1}, @{op2}({op2_offset})",parts:&[(0,8),(0,u32::MAX),(13,16),(1,u32::MAX),(21,22),(2,u32::MAX),(34,35),]},
Syntax{pattern:b"movsnd@\xff\x00(\xff\x01),\xff\x02",display:"movsnd @{op1}({op1_offset}), {op2}",parts:&[(0,8),(0,u32::MAX),(13,14),(1,u32::MAX),(26,29),(2,u32::MAX),]},
Syntax{pattern:b"movsnd@\xff\x00(\xff\x01),@\xff\x02",display:"movsnd @{op1}({op1_offset}), @{op2}",parts:&[(0,8),(0,u32::MAX),(13,14),(1,u32::MAX),(26,30),(2,u32::MAX),]},
Syntax{pattern:b"movsnd@\xff\x00(\xff\x01),\xff\x02(\xff\x03)",display:"movsnd @{op1}({op1_offset}), {op2}({op2_offset})",parts:&[(0,8),(0,u32::MAX),(13,14),(1,u32::MAX),(26,29),(2,u32::MAX),(34,35),(3,u32::MAX),(47,48),]},
Syntax{pattern:b"movsnd@\xff\x00(\xff\x01),@\xff\x02(\xff\x03)",display:"movsnd @{op1}({op1_offset}), @{op2}({op2_offset})",parts:&[(0,8),(0,u32::MAX),(13,14),(1,u32::MAX),(26,30),(2,u32::MAX),(35,36),(3,u32::MAX),(48,49),]},
Syntax{pattern:b"movqq\xff\x00,\xff\x01",display:"movqq {op1}, {op2}",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"movqq\xff\x00,@\xff\x01",display:"movqq {op1}, @{op2}",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),]},
Syntax{pattern:b"movqq\xff\x00,\xff\x01(\xff\x02)",display:"movqq {op1}, {op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"movqq\xff\x00,@\xff\x01(\xff\x02)",display:"movqq {op1}, @{op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"movqq@\xff\x00,\xff\x01",display:"movqq @{op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"movqq@\xff\x00,@\xff\x01",display:"movqq @{op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"movqq@\xff\x00,\xff\x01(\xff\x02)",display:"movqq @{op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"movqq@\xff\x00,@\xff\x01(\xff\x02)",display:"movqq @{op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"movqq@\xff\x00(\xff\x01),\xff\x02",display:"movqq @{op1}({op1_offset}), {op2}",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,28),(2,u32::MAX),]},
Syntax{pattern:b"movqq@\xff\x00(\xff\x01),@\xff\x02",display:"movqq @{op1}({op1_offset}), @{op2}",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,29),(2,u32::MAX),]},
Syntax{pattern:b"movqq@\xff\x00(\xff\x01),\xff\x02(\xff\x03)",display:"movqq @{op1}({op1_offset}), {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,28),(2,u32::MAX),(33,34),(3,u32::MAX),(46,47),]},
Syntax{pattern:b"movqq@\xff\x00(\xff\x01),@\xff\x02(\xff\x03)",display:"movqq @{op1}({op1_offset}), @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,29),(2,u32::MAX),(34,35),(3,u32::MAX),(47,48),]},
Syntax{pattern:b"loadsp[flags],\xff\x00",display:"loadsp [flags], {op2}",parts:&[(0,16),(0,u32::MAX),]},
Syntax{pattern:b"storesp\xff\x00,\xff\x01",display:"storesp {op1}, {special}",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"push32\xff\x00",display:"push32 {op1}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"push32@\xff\x00",display:"push32 @{op1}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"push32\xff\x00(\xff\x01)",display:"push32 {op1}({op1_offset})",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,26),]},
Syntax{pattern:b"push32@\xff\x00(\xff\x01)",display:"push32 @{op1}({op1_offset})",parts:&[(0,8),(0,u32::MAX),(13,14),(1,u32::MAX),(26,27),]},
Syntax{pattern:b"push64\xff\x00",display:"push64 {op1}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"push64@\xff\x00",display:"push64 @{op1}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"push64\xff\x00(\xff\x01)",display:"push64 {op1}({op1_offset})",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,26),]},
Syntax{pattern:b"push64@\xff\x00(\xff\x01)",display:"push64 @{op1}({op1_offset})",parts:&[(0,8),(0,u32::MAX),(13,14),(1,u32::MAX),(26,27),]},
Syntax{pattern:b"pop32\xff\x00",display:"pop32 {op1}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"pop32@\xff\x00",display:"pop32 @{op1}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"pop32\xff\x00(\xff\x01)",display:"pop32 {op1}({op1_offset})",parts:&[(0,6),(0,u32::MAX),(11,12),(1,u32::MAX),(24,25),]},
Syntax{pattern:b"pop32@\xff\x00(\xff\x01)",display:"pop32 @{op1}({op1_offset})",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,26),]},
Syntax{pattern:b"pop64\xff\x00",display:"pop64 {op1}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"pop64@\xff\x00",display:"pop64 @{op1}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"pop64\xff\x00(\xff\x01)",display:"pop64 {op1}({op1_offset})",parts:&[(0,6),(0,u32::MAX),(11,12),(1,u32::MAX),(24,25),]},
Syntax{pattern:b"pop64@\xff\x00(\xff\x01)",display:"pop64 @{op1}({op1_offset})",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,26),]},
Syntax{pattern:b"cmpi32weq\xff\x00,\xff\x01",display:"cmpi32weq {op1}, {value}",parts:&[(0,10),(0,u32::MAX),(15,17),(1,u32::MAX),]},
Syntax{pattern:b"cmpi32weq@\xff\x00,\xff\x01",display:"cmpi32weq @{op1}, {value}",parts:&[(0,11),(0,u32::MAX),(16,18),(1,u32::MAX),]},
Syntax{pattern:b"cmpi32weq@\xff\x00(\xff\x01),\xff\x02",display:"cmpi32weq @{op1}({op1_offset}), {value}",parts:&[(0,11),(0,u32::MAX),(16,17),(1,u32::MAX),(29,32),(2,u32::MAX),]},
Syntax{pattern:b"cmpi32deq\xff\x00,\xff\x01",display:"cmpi32deq {op1}, {value}",parts:&[(0,10),(0,u32::MAX),(15,17),(1,u32::MAX),]},
Syntax{pattern:b"cmpi32deq@\xff\x00,\xff\x01",display:"cmpi32deq @{op1}, {value}",parts:&[(0,11),(0,u32::MAX),(16,18),(1,u32::MAX),]},
Syntax{pattern:b"cmpi32deq@\xff\x00(\xff\x01),\xff\x02",display:"cmpi32deq @{op1}({op1_offset}), {value}",parts:&[(0,11),(0,u32::MAX),(16,17),(1,u32::MAX),(29,32),(2,u32::MAX),]},
Syntax{pattern:b"cmpi64weq\xff\x00,\xff\x01",display:"cmpi64weq {op1}, {value}",parts:&[(0,10),(0,u32::MAX),(15,17),(1,u32::MAX),]},
Syntax{pattern:b"cmpi64weq@\xff\x00,\xff\x01",display:"cmpi64weq @{op1}, {value}",parts:&[(0,11),(0,u32::MAX),(16,18),(1,u32::MAX),]},
Syntax{pattern:b"cmpi64weq@\xff\x00(\xff\x01),\xff\x02",display:"cmpi64weq @{op1}({op1_offset}), {value}",parts:&[(0,11),(0,u32::MAX),(16,17),(1,u32::MAX),(29,32),(2,u32::MAX),]},
Syntax{pattern:b"cmpi64deq\xff\x00,\xff\x01",display:"cmpi64deq {op1}, {value}",parts:&[(0,10),(0,u32::MAX),(15,17),(1,u32::MAX),]},
Syntax{pattern:b"cmpi64deq@\xff\x00,\xff\x01",display:"cmpi64deq @{op1}, {value}",parts:&[(0,11),(0,u32::MAX),(16,18),(1,u32::MAX),]},
Syntax{pattern:b"cmpi64deq@\xff\x00(\xff\x01),\xff\x02",display:"cmpi64deq @{op1}({op1_offset}), {value}",parts:&[(0,11),(0,u32::MAX),(16,17),(1,u32::MAX),(29,32),(2,u32::MAX),]},
Syntax{pattern:b"cmpi32wlte\xff\x00,\xff\x01",display:"cmpi32wlte {op1}, {value}",parts:&[(0,11),(0,u32::MAX),(16,18),(1,u32::MAX),]},
Syntax{pattern:b"cmpi32wlte@\xff\x00,\xff\x01",display:"cmpi32wlte @{op1}, {value}",parts:&[(0,12),(0,u32::MAX),(17,19),(1,u32::MAX),]},
Syntax{pattern:b"cmpi32wlte@\xff\x00(\xff\x01),\xff\x02",display:"cmpi32wlte @{op1}({op1_offset}), {value}",parts:&[(0,12),(0,u32::MAX),(17,18),(1,u32::MAX),(30,33),(2,u32::MAX),]},
Syntax{pattern:b"cmpi32dlte\xff\x00,\xff\x01",display:"cmpi32dlte {op1}, {value}",parts:&[(0,11),(0,u32::MAX),(16,18),(1,u32::MAX),]},
Syntax{pattern:b"cmpi32dlte@\xff\x00,\xff\x01",display:"cmpi32dlte @{op1}, {value}",parts:&[(0,12),(0,u32::MAX),(17,19),(1,u32::MAX),]},
Syntax{pattern:b"cmpi32dlte@\xff\x00(\xff\x01),\xff\x02",display:"cmpi32dlte @{op1}({op1_offset}), {value}",parts:&[(0,12),(0,u32::MAX),(17,18),(1,u32::MAX),(30,33),(2,u32::MAX),]},
Syntax{pattern:b"cmpi64wlte\xff\x00,\xff\x01",display:"cmpi64wlte {op1}, {value}",parts:&[(0,11),(0,u32::MAX),(16,18),(1,u32::MAX),]},
Syntax{pattern:b"cmpi64wlte@\xff\x00,\xff\x01",display:"cmpi64wlte @{op1}, {value}",parts:&[(0,12),(0,u32::MAX),(17,19),(1,u32::MAX),]},
Syntax{pattern:b"cmpi64wlte@\xff\x00(\xff\x01),\xff\x02",display:"cmpi64wlte @{op1}({op1_offset}), {value}",parts:&[(0,12),(0,u32::MAX),(17,18),(1,u32::MAX),(30,33),(2,u32::MAX),]},
Syntax{pattern:b"cmpi64dlte\xff\x00,\xff\x01",display:"cmpi64dlte {op1}, {value}",parts:&[(0,11),(0,u32::MAX),(16,18),(1,u32::MAX),]},
Syntax{pattern:b"cmpi64dlte@\xff\x00,\xff\x01",display:"cmpi64dlte @{op1}, {value}",parts:&[(0,12),(0,u32::MAX),(17,19),(1,u32::MAX),]},
Syntax{pattern:b"cmpi64dlte@\xff\x00(\xff\x01),\xff\x02",display:"cmpi64dlte @{op1}({op1_offset}), {value}",parts:&[(0,12),(0,u32::MAX),(17,18),(1,u32::MAX),(30,33),(2,u32::MAX),]},
Syntax{pattern:b"cmpi32wgte\xff\x00,\xff\x01",display:"cmpi32wgte {op1}, {value}",parts:&[(0,11),(0,u32::MAX),(16,18),(1,u32::MAX),]},
Syntax{pattern:b"cmpi32wgte@\xff\x00,\xff\x01",display:"cmpi32wgte @{op1}, {value}",parts:&[(0,12),(0,u32::MAX),(17,19),(1,u32::MAX),]},
Syntax{pattern:b"cmpi32wgte@\xff\x00(\xff\x01),\xff\x02",display:"cmpi32wgte @{op1}({op1_offset}), {value}",parts:&[(0,12),(0,u32::MAX),(17,18),(1,u32::MAX),(30,33),(2,u32::MAX),]},
Syntax{pattern:b"cmpi32dgte\xff\x00,\xff\x01",display:"cmpi32dgte {op1}, {value}",parts:&[(0,11),(0,u32::MAX),(16,18),(1,u32::MAX),]},
Syntax{pattern:b"cmpi32dgte@\xff\x00,\xff\x01",display:"cmpi32dgte @{op1}, {value}",parts:&[(0,12),(0,u32::MAX),(17,19),(1,u32::MAX),]},
Syntax{pattern:b"cmpi32dgte@\xff\x00(\xff\x01),\xff\x02",display:"cmpi32dgte @{op1}({op1_offset}), {value}",parts:&[(0,12),(0,u32::MAX),(17,18),(1,u32::MAX),(30,33),(2,u32::MAX),]},
Syntax{pattern:b"cmpi64wgte\xff\x00,\xff\x01",display:"cmpi64wgte {op1}, {value}",parts:&[(0,11),(0,u32::MAX),(16,18),(1,u32::MAX),]},
Syntax{pattern:b"cmpi64wgte@\xff\x00,\xff\x01",display:"cmpi64wgte @{op1}, {value}",parts:&[(0,12),(0,u32::MAX),(17,19),(1,u32::MAX),]},
Syntax{pattern:b"cmpi64wgte@\xff\x00(\xff\x01),\xff\x02",display:"cmpi64wgte @{op1}({op1_offset}), {value}",parts:&[(0,12),(0,u32::MAX),(17,18),(1,u32::MAX),(30,33),(2,u32::MAX),]},
Syntax{pattern:b"cmpi64dgte\xff\x00,\xff\x01",display:"cmpi64dgte {op1}, {value}",parts:&[(0,11),(0,u32::MAX),(16,18),(1,u32::MAX),]},
Syntax{pattern:b"cmpi64dgte@\xff\x00,\xff\x01",display:"cmpi64dgte @{op1}, {value}",parts:&[(0,12),(0,u32::MAX),(17,19),(1,u32::MAX),]},
Syntax{pattern:b"cmpi64dgte@\xff\x00(\xff\x01),\xff\x02",display:"cmpi64dgte @{op1}({op1_offset}), {value}",parts:&[(0,12),(0,u32::MAX),(17,18),(1,u32::MAX),(30,33),(2,u32::MAX),]},
Syntax{pattern:b"cmpi32wulte\xff\x00,\xff\x01",display:"cmpi32wulte {op1}, {value}",parts:&[(0,12),(0,u32::MAX),(17,19),(1,u32::MAX),]},
Syntax{pattern:b"cmpi32wulte@\xff\x00,\xff\x01",display:"cmpi32wulte @{op1}, {value}",parts:&[(0,13),(0,u32::MAX),(18,20),(1,u32::MAX),]},
Syntax{pattern:b"cmpi32wulte@\xff\x00(\xff\x01),\xff\x02",display:"cmpi32wulte @{op1}({op1_offset}), {value}",parts:&[(0,13),(0,u32::MAX),(18,19),(1,u32::MAX),(31,34),(2,u32::MAX),]},
Syntax{pattern:b"cmpi32dulte\xff\x00,\xff\x01",display:"cmpi32dulte {op1}, {value}",parts:&[(0,12),(0,u32::MAX),(17,19),(1,u32::MAX),]},
Syntax{pattern:b"cmpi32dulte@\xff\x00,\xff\x01",display:"cmpi32dulte @{op1}, {value}",parts:&[(0,13),(0,u32::MAX),(18,20),(1,u32::MAX),]},
Syntax{pattern:b"cmpi32dulte@\xff\x00(\xff\x01),\xff\x02",display:"cmpi32dulte @{op1}({op1_offset}), {value}",parts:&[(0,13),(0,u32::MAX),(18,19),(1,u32::MAX),(31,34),(2,u32::MAX),]},
Syntax{pattern:b"cmpi64wulte\xff\x00,\xff\x01",display:"cmpi64wulte {op1}, {value}",parts:&[(0,12),(0,u32::MAX),(17,19),(1,u32::MAX),]},
Syntax{pattern:b"cmpi64wulte@\xff\x00,\xff\x01",display:"cmpi64wulte @{op1}, {value}",parts:&[(0,13),(0,u32::MAX),(18,20),(1,u32::MAX),]},
Syntax{pattern:b"cmpi64wulte@\xff\x00(\xff\x01),\xff\x02",display:"cmpi64wulte @{op1}({op1_offset}), {value}",parts:&[(0,13),(0,u32::MAX),(18,19),(1,u32::MAX),(31,34),(2,u32::MAX),]},
Syntax{pattern:b"cmpi64dulte\xff\x00,\xff\x01",display:"cmpi64dulte {op1}, {value}",parts:&[(0,12),(0,u32::MAX),(17,19),(1,u32::MAX),]},
Syntax{pattern:b"cmpi64dulte@\xff\x00,\xff\x01",display:"cmpi64dulte @{op1}, {value}",parts:&[(0,13),(0,u32::MAX),(18,20),(1,u32::MAX),]},
Syntax{pattern:b"cmpi64dulte@\xff\x00(\xff\x01),\xff\x02",display:"cmpi64dulte @{op1}({op1_offset}), {value}",parts:&[(0,13),(0,u32::MAX),(18,19),(1,u32::MAX),(31,34),(2,u32::MAX),]},
Syntax{pattern:b"cmpi32wugte\xff\x00,\xff\x01",display:"cmpi32wugte {op1}, {value}",parts:&[(0,12),(0,u32::MAX),(17,19),(1,u32::MAX),]},
Syntax{pattern:b"cmpi32wugte@\xff\x00,\xff\x01",display:"cmpi32wugte @{op1}, {value}",parts:&[(0,13),(0,u32::MAX),(18,20),(1,u32::MAX),]},
Syntax{pattern:b"cmpi32wugte@\xff\x00(\xff\x01),\xff\x02",display:"cmpi32wugte @{op1}({op1_offset}), {value}",parts:&[(0,13),(0,u32::MAX),(18,19),(1,u32::MAX),(31,34),(2,u32::MAX),]},
Syntax{pattern:b"cmpi32dugte\xff\x00,\xff\x01",display:"cmpi32dugte {op1}, {value}",parts:&[(0,12),(0,u32::MAX),(17,19),(1,u32::MAX),]},
Syntax{pattern:b"cmpi32dugte@\xff\x00,\xff\x01",display:"cmpi32dugte @{op1}, {value}",parts:&[(0,13),(0,u32::MAX),(18,20),(1,u32::MAX),]},
Syntax{pattern:b"cmpi32dugte@\xff\x00(\xff\x01),\xff\x02",display:"cmpi32dugte @{op1}({op1_offset}), {value}",parts:&[(0,13),(0,u32::MAX),(18,19),(1,u32::MAX),(31,34),(2,u32::MAX),]},
Syntax{pattern:b"cmpi64wugte\xff\x00,\xff\x01",display:"cmpi64wugte {op1}, {value}",parts:&[(0,12),(0,u32::MAX),(17,19),(1,u32::MAX),]},
Syntax{pattern:b"cmpi64wugte@\xff\x00,\xff\x01",display:"cmpi64wugte @{op1}, {value}",parts:&[(0,13),(0,u32::MAX),(18,20),(1,u32::MAX),]},
Syntax{pattern:b"cmpi64wugte@\xff\x00(\xff\x01),\xff\x02",display:"cmpi64wugte @{op1}({op1_offset}), {value}",parts:&[(0,13),(0,u32::MAX),(18,19),(1,u32::MAX),(31,34),(2,u32::MAX),]},
Syntax{pattern:b"cmpi64dugte\xff\x00,\xff\x01",display:"cmpi64dugte {op1}, {value}",parts:&[(0,12),(0,u32::MAX),(17,19),(1,u32::MAX),]},
Syntax{pattern:b"cmpi64dugte@\xff\x00,\xff\x01",display:"cmpi64dugte @{op1}, {value}",parts:&[(0,13),(0,u32::MAX),(18,20),(1,u32::MAX),]},
Syntax{pattern:b"cmpi64dugte@\xff\x00(\xff\x01),\xff\x02",display:"cmpi64dugte @{op1}({op1_offset}), {value}",parts:&[(0,13),(0,u32::MAX),(18,19),(1,u32::MAX),(31,34),(2,u32::MAX),]},
Syntax{pattern:b"movnw\xff\x00,\xff\x01",display:"movnw {op1}, {op2}",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"movnw\xff\x00,@\xff\x01",display:"movnw {op1}, @{op2}",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),]},
Syntax{pattern:b"movnw\xff\x00,\xff\x01(\xff\x02)",display:"movnw {op1}, {op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"movnw\xff\x00,@\xff\x01(\xff\x02)",display:"movnw {op1}, @{op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"movnw@\xff\x00,\xff\x01",display:"movnw @{op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"movnw@\xff\x00,@\xff\x01",display:"movnw @{op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"movnw@\xff\x00,\xff\x01(\xff\x02)",display:"movnw @{op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"movnw@\xff\x00,@\xff\x01(\xff\x02)",display:"movnw @{op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"movnw@\xff\x00(\xff\x01),\xff\x02",display:"movnw @{op1}({op1_offset}), {op2}",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,28),(2,u32::MAX),]},
Syntax{pattern:b"movnw@\xff\x00(\xff\x01),@\xff\x02",display:"movnw @{op1}({op1_offset}), @{op2}",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,29),(2,u32::MAX),]},
Syntax{pattern:b"movnw@\xff\x00(\xff\x01),\xff\x02(\xff\x03)",display:"movnw @{op1}({op1_offset}), {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,28),(2,u32::MAX),(33,34),(3,u32::MAX),(46,47),]},
Syntax{pattern:b"movnw@\xff\x00(\xff\x01),@\xff\x02(\xff\x03)",display:"movnw @{op1}({op1_offset}), @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,29),(2,u32::MAX),(34,35),(3,u32::MAX),(47,48),]},
Syntax{pattern:b"movnd\xff\x00,\xff\x01",display:"movnd {op1}, {op2}",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"movnd\xff\x00,@\xff\x01",display:"movnd {op1}, @{op2}",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),]},
Syntax{pattern:b"movnd\xff\x00,\xff\x01(\xff\x02)",display:"movnd {op1}, {op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,13),(1,u32::MAX),(18,19),(2,u32::MAX),(31,32),]},
Syntax{pattern:b"movnd\xff\x00,@\xff\x01(\xff\x02)",display:"movnd {op1}, @{op2}({op2_offset})",parts:&[(0,6),(0,u32::MAX),(11,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"movnd@\xff\x00,\xff\x01",display:"movnd @{op1}, {op2}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"movnd@\xff\x00,@\xff\x01",display:"movnd @{op1}, @{op2}",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),]},
Syntax{pattern:b"movnd@\xff\x00,\xff\x01(\xff\x02)",display:"movnd @{op1}, {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),(19,20),(2,u32::MAX),(32,33),]},
Syntax{pattern:b"movnd@\xff\x00,@\xff\x01(\xff\x02)",display:"movnd @{op1}, @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(20,21),(2,u32::MAX),(33,34),]},
Syntax{pattern:b"movnd@\xff\x00(\xff\x01),\xff\x02",display:"movnd @{op1}({op1_offset}), {op2}",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,28),(2,u32::MAX),]},
Syntax{pattern:b"movnd@\xff\x00(\xff\x01),@\xff\x02",display:"movnd @{op1}({op1_offset}), @{op2}",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,29),(2,u32::MAX),]},
Syntax{pattern:b"movnd@\xff\x00(\xff\x01),\xff\x02(\xff\x03)",display:"movnd @{op1}({op1_offset}), {op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,28),(2,u32::MAX),(33,34),(3,u32::MAX),(46,47),]},
Syntax{pattern:b"movnd@\xff\x00(\xff\x01),@\xff\x02(\xff\x03)",display:"movnd @{op1}({op1_offset}), @{op2}({op2_offset})",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,29),(2,u32::MAX),(34,35),(3,u32::MAX),(47,48),]},
Syntax{pattern:b"pushn\xff\x00",display:"pushn {op1}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"pushn@\xff\x00",display:"pushn @{op1}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"pushn\xff\x00(\xff\x01)",display:"pushn {op1}({op1_offset})",parts:&[(0,6),(0,u32::MAX),(11,12),(1,u32::MAX),(24,25),]},
Syntax{pattern:b"pushn@\xff\x00(\xff\x01)",display:"pushn @{op1}({op1_offset})",parts:&[(0,7),(0,u32::MAX),(12,13),(1,u32::MAX),(25,26),]},
Syntax{pattern:b"popn\xff\x00",display:"popn {op1}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"popn@\xff\x00",display:"popn @{op1}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"popn\xff\x00(\xff\x01)",display:"popn {op1}({op1_offset})",parts:&[(0,5),(0,u32::MAX),(10,11),(1,u32::MAX),(23,24),]},
Syntax{pattern:b"popn@\xff\x00(\xff\x01)",display:"popn @{op1}({op1_offset})",parts:&[(0,6),(0,u32::MAX),(11,12),(1,u32::MAX),(24,25),]},
Syntax{pattern:b"movibw\xff\x00,\xff\x01",display:"movibw {op1}, {value}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"movibw@\xff\x00,\xff\x01",display:"movibw @{op1}, {value}",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"movibw@\xff\x00(\xff\x01),\xff\x02",display:"movibw @{op1}({op1_offset}), {value}",parts:&[(0,8),(0,u32::MAX),(13,14),(1,u32::MAX),(26,29),(2,u32::MAX),]},
Syntax{pattern:b"movibd\xff\x00,\xff\x01",display:"movibd {op1}, {value}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"movibd@\xff\x00,\xff\x01",display:"movibd @{op1}, {value}",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"movibd@\xff\x00(\xff\x01),\xff\x02",display:"movibd @{op1}({op1_offset}), {value}",parts:&[(0,8),(0,u32::MAX),(13,14),(1,u32::MAX),(26,29),(2,u32::MAX),]},
Syntax{pattern:b"movibq\xff\x00,\xff\x01",display:"movibq {op1}, {value}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"movibq@\xff\x00,\xff\x01",display:"movibq @{op1}, {value}",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"movibq@\xff\x00(\xff\x01),\xff\x02",display:"movibq @{op1}({op1_offset}), {value}",parts:&[(0,8),(0,u32::MAX),(13,14),(1,u32::MAX),(26,29),(2,u32::MAX),]},
Syntax{pattern:b"moviww\xff\x00,\xff\x01",display:"moviww {op1}, {value}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"moviww@\xff\x00,\xff\x01",display:"moviww @{op1}, {value}",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"moviww@\xff\x00(\xff\x01),\xff\x02",display:"moviww @{op1}({op1_offset}), {value}",parts:&[(0,8),(0,u32::MAX),(13,14),(1,u32::MAX),(26,29),(2,u32::MAX),]},
Syntax{pattern:b"moviwd\xff\x00,\xff\x01",display:"moviwd {op1}, {value}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"moviwd@\xff\x00,\xff\x01",display:"moviwd @{op1}, {value}",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"moviwd@\xff\x00(\xff\x01),\xff\x02",display:"moviwd @{op1}({op1_offset}), {value}",parts:&[(0,8),(0,u32::MAX),(13,14),(1,u32::MAX),(26,29),(2,u32::MAX),]},
Syntax{pattern:b"moviwq\xff\x00,\xff\x01",display:"moviwq {op1}, {value}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"moviwq@\xff\x00,\xff\x01",display:"moviwq @{op1}, {value}",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"moviwq@\xff\x00(\xff\x01),\xff\x02",display:"moviwq @{op1}({op1_offset}), {value}",parts:&[(0,8),(0,u32::MAX),(13,14),(1,u32::MAX),(26,29),(2,u32::MAX),]},
Syntax{pattern:b"movidw\xff\x00,\xff\x01",display:"movidw {op1}, {value}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"movidw@\xff\x00,\xff\x01",display:"movidw @{op1}, {value}",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"movidw@\xff\x00(\xff\x01),\xff\x02",display:"movidw @{op1}({op1_offset}), {value}",parts:&[(0,8),(0,u32::MAX),(13,14),(1,u32::MAX),(26,29),(2,u32::MAX),]},
Syntax{pattern:b"movidd\xff\x00,\xff\x01",display:"movidd {op1}, {value}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"movidd@\xff\x00,\xff\x01",display:"movidd @{op1}, {value}",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"movidd@\xff\x00(\xff\x01),\xff\x02",display:"movidd @{op1}({op1_offset}), {value}",parts:&[(0,8),(0,u32::MAX),(13,14),(1,u32::MAX),(26,29),(2,u32::MAX),]},
Syntax{pattern:b"movidq\xff\x00,\xff\x01",display:"movidq {op1}, {value}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"movidq@\xff\x00,\xff\x01",display:"movidq @{op1}, {value}",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"movidq@\xff\x00(\xff\x01),\xff\x02",display:"movidq @{op1}({op1_offset}), {value}",parts:&[(0,8),(0,u32::MAX),(13,14),(1,u32::MAX),(26,29),(2,u32::MAX),]},
Syntax{pattern:b"moviqw\xff\x00,\xff\x01",display:"moviqw {op1}, {value}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"moviqw@\xff\x00,\xff\x01",display:"moviqw @{op1}, {value}",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"moviqw@\xff\x00(\xff\x01),\xff\x02",display:"moviqw @{op1}({op1_offset}), {value}",parts:&[(0,8),(0,u32::MAX),(13,14),(1,u32::MAX),(26,29),(2,u32::MAX),]},
Syntax{pattern:b"moviqd\xff\x00,\xff\x01",display:"moviqd {op1}, {value}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"moviqd@\xff\x00,\xff\x01",display:"moviqd @{op1}, {value}",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"moviqd@\xff\x00(\xff\x01),\xff\x02",display:"moviqd @{op1}({op1_offset}), {value}",parts:&[(0,8),(0,u32::MAX),(13,14),(1,u32::MAX),(26,29),(2,u32::MAX),]},
Syntax{pattern:b"moviqq\xff\x00,\xff\x01",display:"moviqq {op1}, {value}",parts:&[(0,7),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"moviqq@\xff\x00,\xff\x01",display:"moviqq @{op1}, {value}",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"moviqq@\xff\x00(\xff\x01),\xff\x02",display:"moviqq @{op1}({op1_offset}), {value}",parts:&[(0,8),(0,u32::MAX),(13,14),(1,u32::MAX),(26,29),(2,u32::MAX),]},
Syntax{pattern:b"movinw\xff\x00,(\xff\x01)",display:"movinw {op1}, ({index})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(22,23),]},
Syntax{pattern:b"movinw@\xff\x00,(\xff\x01)",display:"movinw @{op1}, ({index})",parts:&[(0,8),(0,u32::MAX),(13,16),(1,u32::MAX),(23,24),]},
Syntax{pattern:b"movinw@\xff\x00(\xff\x01),(\xff\x02)",display:"movinw @{op1}({op1_offset}), ({index})",parts:&[(0,8),(0,u32::MAX),(13,14),(1,u32::MAX),(26,30),(2,u32::MAX),(37,38),]},
Syntax{pattern:b"movind\xff\x00,(\xff\x01)",display:"movind {op1}, ({index})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(22,23),]},
Syntax{pattern:b"movind@\xff\x00,(\xff\x01)",display:"movind @{op1}, ({index})",parts:&[(0,8),(0,u32::MAX),(13,16),(1,u32::MAX),(23,24),]},
Syntax{pattern:b"movind@\xff\x00(\xff\x01),(\xff\x02)",display:"movind @{op1}({op1_offset}), ({index})",parts:&[(0,8),(0,u32::MAX),(13,14),(1,u32::MAX),(26,30),(2,u32::MAX),(37,38),]},
Syntax{pattern:b"movinq\xff\x00,(\xff\x01)",display:"movinq {op1}, ({index})",parts:&[(0,7),(0,u32::MAX),(12,15),(1,u32::MAX),(22,23),]},
Syntax{pattern:b"movinq@\xff\x00,(\xff\x01)",display:"movinq @{op1}, ({index})",parts:&[(0,8),(0,u32::MAX),(13,16),(1,u32::MAX),(23,24),]},
Syntax{pattern:b"movinq@\xff\x00(\xff\x01),(\xff\x02)",display:"movinq @{op1}({op1_offset}), ({index})",parts:&[(0,8),(0,u32::MAX),(13,14),(1,u32::MAX),(26,30),(2,u32::MAX),(37,38),]},
Syntax{pattern:b"movrelw\xff\x00,\xff\x01",display:"movrelw {op1}, {target}",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"movrelw@\xff\x00,\xff\x01",display:"movrelw @{op1}, {target}",parts:&[(0,9),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"movrelw@\xff\x00(\xff\x01),\xff\x02",display:"movrelw @{op1}({op1_offset}), {target}",parts:&[(0,9),(0,u32::MAX),(14,15),(1,u32::MAX),(27,30),(2,u32::MAX),]},
Syntax{pattern:b"movreld\xff\x00,\xff\x01",display:"movreld {op1}, {target}",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"movreld@\xff\x00,\xff\x01",display:"movreld @{op1}, {target}",parts:&[(0,9),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"movreld@\xff\x00(\xff\x01),\xff\x02",display:"movreld @{op1}({op1_offset}), {target}",parts:&[(0,9),(0,u32::MAX),(14,15),(1,u32::MAX),(27,30),(2,u32::MAX),]},
Syntax{pattern:b"movrelq\xff\x00,\xff\x01",display:"movrelq {op1}, {target}",parts:&[(0,8),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"movrelq@\xff\x00,\xff\x01",display:"movrelq @{op1}, {target}",parts:&[(0,9),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"movrelq@\xff\x00(\xff\x01),\xff\x02",display:"movrelq @{op1}({op1_offset}), {target}",parts:&[(0,9),(0,u32::MAX),(14,15),(1,u32::MAX),(27,30),(2,u32::MAX),]},
];
static SYNTAX_INDEX:&[u32]=&[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32,33,34,35,36,37,38,39,40,41,42,43,44,45,46,47,48,49,50,51,52,53,54,55,56,57,58,59,60,61,62,63,64,65,66,67,68,69,70,71,72,73,74,75,76,77,78,79,80,81,82,83,84,85,86,87,88,89,90,91,92,93,94,95,96,97,98,99,100,101,102,103,104,105,106,107,108,109,110,111,112,113,114,115,116,117,118,119,120,121,122,123,124,125,126,127,128,129,130,131,132,133,134,135,136,137,138,139,140,141,142,143,144,145,146,147,148,149,150,151,152,153,154,155,156,157,158,159,160,161,162,163,164,165,166,167,168,169,170,171,172,173,174,175,176,177,178,179,180,181,182,183,184,185,186,187,188,189,190,191,192,193,194,195,196,197,198,199,200,201,202,203,204,205,206,207,208,209,210,211,212,213,214,215,216,217,218,219,220,221,222,223,224,225,226,227,228,229,230,231,232,233,234,235,236,237,238,239,240,241,242,243,244,245,246,247,248,249,250,251,252,253,254,255,256,257,258,259,260,261,262,263,264,265,266,267,268,269,270,271,272,273,274,275,276,277,278,279,280,281,282,283,284,285,286,287,288,289,290,291,292,293,294,295,296,297,298,299,300,301,302,303,304,305,306,307,308,309,310,311,312,313,314,315,316,317,318,319,320,321,322,323,324,325,326,327,328,329,330,331,332,333,334,335,336,337,338,339,340,341,342,343,344,345,346,347,348,349,350,351,352,353,354,355,356,357,358,359,360,361,362,363,364,365,366,367,368,369,370,371,372,373,374,375,376,377,378,379,380,381,382,383,384,385,386,387,388,389,390,391,392,393,394,395,396,397,398,399,400,401,402,403,404,405,406,407,408,409,410,411,412,413,414,415,416,417,418,419,420,421,422,423,424,425,426,427,428,429,430,431,432,433,434,435,436,437,438,439,440,441,442,443,444,445,446,447,448,449,450,451,452,453,454,455,456,457,458,459,460,461,462,463,464,465,466,467,468,469,470,471,472,473,474,475,476,477,478,479,480,481,482,483,484,485,486,487,488,489,490,491,492,493,494,495,496,497,498,499,500,501,502,503,504,505,506,507,508,509,510,511,512,513,514,515,516,517,518,519,520,521,522,523,524,525,526,527,528,529,530,531,532,533,534,535,536,537,538,539,540,541,542,543,544,545,546,547,548,549,550,551,552,553,554,555,556,557,558,559,560,561,562,563,564,565,566,567,568,569,570,571,572,573,574,575,576,577,578,579,580,581,582,583,584,585,586,587,588,589,590,591,592,593,594,595,596,597,598,599,600,601,602,603,604,605,606,607,608,609,610,611,612,613,614,615,616,617,618,619,620,621,622,623,624,625,626,627,628,629,630,631,632,633,634,635,636,637,638,639,640,641,642,643,644,645,646,647,648,649,650,651,652,653,654,655,656,657,658,659,660,661,662,663,664,665,666,667,668,669,670,671,672,673,674,675,676,677,678,679,680,681,682,683,684,685,686,687,688,689,690,691,692,693,694,695,696,697,698,699,700,701,702,703,704,705,706,707,708,709,710,711,712,713,714,715,716,717,718,719,720,721,];
static MNEMONICS: &[(&str,&[u32],&[u32])] = &[
("add32",&[154,155,156,157,158,159,160,161,],&[154,155,158,159,156,157,160,161,]),
("add64",&[162,163,164,165,166,167,168,169,],&[162,163,166,167,164,165,168,169,]),
("and32",&[282,283,284,285,286,287,288,289,],&[282,283,286,287,284,285,288,289,]),
("and64",&[290,291,292,293,294,295,296,297,],&[290,291,294,295,292,293,296,297,]),
("ashr32",&[362,363,364,365,366,367,368,369,],&[362,363,366,367,364,365,368,369,]),
("ashr64",&[370,371,372,373,374,375,376,377,],&[370,371,374,375,372,373,376,377,]),
("break",&[0,],&[]),
("call32",&[59,60,61,62,63,64,65,66,67,68,],&[60,61,65,66,59,62,63,64,67,68,]),
("call64",&[57,58,],&[]),
("callex32",&[71,72,73,74,75,76,77,78,79,80,],&[72,73,77,78,71,74,75,76,79,80,]),
("callex64",&[69,70,],&[]),
("cmp32eq",&[82,83,84,85,],&[]),
("cmp32gte",&[98,99,100,101,],&[]),
("cmp32lte",&[90,91,92,93,],&[]),
("cmp32ugte",&[114,115,116,117,],&[]),
("cmp32ulte",&[106,107,108,109,],&[]),
("cmp64eq",&[86,87,88,89,],&[]),
("cmp64gte",&[102,103,104,105,],&[]),
("cmp64lte",&[94,95,96,97,],&[]),
("cmp64ugte",&[118,119,120,121,],&[]),
("cmp64ulte",&[110,111,112,113,],&[]),
("cmpi32deq",&[579,580,581,],&[]),
("cmpi32dgte",&[603,604,605,],&[]),
("cmpi32dlte",&[591,592,593,],&[]),
("cmpi32dugte",&[627,628,629,],&[]),
("cmpi32dulte",&[615,616,617,],&[]),
("cmpi32weq",&[576,577,578,],&[]),
("cmpi32wgte",&[600,601,602,],&[]),
("cmpi32wlte",&[588,589,590,],&[]),
("cmpi32wugte",&[624,625,626,],&[]),
("cmpi32wulte",&[612,613,614,],&[]),
("cmpi64deq",&[585,586,587,],&[]),
("cmpi64dgte",&[609,610,611,],&[]),
("cmpi64dlte",&[597,598,599,],&[]),
("cmpi64dugte",&[633,634,635,],&[]),
("cmpi64dulte",&[621,622,623,],&[]),
("cmpi64weq",&[582,583,584,],&[]),
("cmpi64wgte",&[606,607,608,],&[]),
("cmpi64wlte",&[594,595,596,],&[]),
("cmpi64wugte",&[630,631,632,],&[]),
("cmpi64wulte",&[618,619,620,],&[]),
("div32",&[218,219,220,221,222,223,224,225,],&[218,219,222,223,220,221,224,225,]),
("div64",&[226,227,228,229,230,231,232,233,],&[226,227,230,231,228,229,232,233,]),
("divu32",&[234,235,236,237,238,239,240,241,],&[234,235,238,239,236,237,240,241,]),
("divu64",&[242,243,244,245,246,247,248,249,],&[242,243,246,247,244,245,248,249,]),
("extndb32",&[378,379,380,381,382,383,384,385,],&[378,379,382,383,380,381,384,385,]),
("extndb64",&[386,387,388,389,390,391,392,393,],&[386,387,390,391,388,389,392,393,]),
("extndd32",&[410,411,412,413,414,415,416,417,],&[410,411,414,415,412,413,416,417,]),
("extndd64",&[418,419,420,421,422,423,424,425,],&[418,419,422,423,420,421,424,425,]),
("extndw32",&[394,395,396,397,398,399,400,401,],&[394,395,398,399,396,397,400,401,]),
("extndw64",&[402,403,404,405,406,407,408,409,],&[402,403,406,407,404,405,408,409,]),
("jmp32",&[3,4,5,6,7,8,9,10,11,12,15,16,17,18,19,20,21,22,23,24,],&[5,6,7,8,17,18,19,20,3,4,9,10,11,12,15,16,21,22,23,24,]),
("jmp32cc",&[27,28,29,30,31,34,35,36,37,38,],&[28,29,35,36,27,30,31,34,37,38,]),
("jmp32cs",&[41,42,43,44,45,48,49,50,51,52,],&[42,43,49,50,41,44,45,48,51,52,]),
("jmp64",&[1,2,13,14,],&[]),
("jmp64cc",&[25,26,32,33,],&[]),
("jmp64cs",&[39,40,46,47,],&[]),
("jmp8",&[53,54,],&[]),
("jmp8cc",&[55,],&[]),
("jmp8cs",&[56,],&[]),
("loadsp",&[558,],&[]),
("mod32",&[250,251,252,253,254,255,256,257,],&[250,251,254,255,252,253,256,257,]),
("mod64",&[258,259,260,261,262,263,264,265,],&[258,259,262,263,260,261,264,265,]),
("modu32",&[266,267,268,269,270,271,272,273,],&[266,267,270,271,268,269,272,273,]),
("modu64",&[274,275,276,277,278,279,280,281,],&[274,275,278,279,276,277,280,281,]),
("movbd",&[474,475,476,477,478,479,480,481,482,483,484,485,],&[474,475,478,479,476,477,480,481,482,483,484,485,]),
("movbw",&[426,427,428,429,430,431,432,433,434,435,436,437,],&[426,427,430,431,428,429,432,433,434,435,436,437,]),
("movdd",&[498,499,500,501,502,503,504,505,506,507,508,509,],&[498,499,502,503,500,501,504,505,506,507,508,509,]),
("movdw",&[450,451,452,453,454,455,456,457,458,459,460,461,],&[450,451,454,455,452,453,456,457,458,459,460,461,]),
("movibd",&[671,672,673,],&[]),
("movibq",&[674,675,676,],&[]),
("movibw",&[668,669,670,],&[]),
("movidd",&[689,690,691,],&[]),
("movidq",&[692,693,694,],&[]),
("movidw",&[686,687,688,],&[]),
("movind",&[707,708,709,],&[]),
("movinq",&[710,711,712,],&[]),
("movinw",&[704,705,706,],&[]),
("moviqd",&[698,699,700,],&[]),
("moviqq",&[701,702,703,],&[]),
("moviqw",&[695,696,697,],&[]),
("moviwd",&[680,681,682,],&[]),
("moviwq",&[683,684,685,],&[]),
("moviww",&[677,678,679,],&[]),
("movnd",&[648,649,650,651,652,653,654,655,656,657,658,659,],&[648,649,652,653,650,651,654,655,656,657,658,659,]),
("movnw",&[636,637,638,639,640,641,642,643,644,645,646,647,],&[636,637,640,641,638,639,642,643,644,645,646,647,]),
("movqd",&[510,511,512,513,514,515,516,517,518,519,520,521,],&[510,511,514,515,512,513,516,517,518,519,520,521,]),
("movqq",&[546,547,548,549,550,551,552,553,554,555,556,557,],&[546,547,550,551,548,549,552,553,554,555,556,557,]),
("movqw",&[462,463,464,465,466,467,468,469,470,471,472,473,],&[462,463,466,467,464,465,468,469,470,471,472,473,]),
("movreld",&[716,717,718,],&[]),
("movrelq",&[719,720,721,],&[]),
("movrelw",&[713,714,715,],&[]),
("movsnd",&[534,535,536,537,538,539,540,541,542,543,544,545,],&[534,535,538,539,536,537,540,541,542,543,544,545,]),
("movsnw",&[522,523,524,525,526,527,528,529,530,531,532,533,],&[522,523,526,527,524,525,528,529,530,531,532,533,]),
("movwd",&[486,487,488,489,490,491,492,493,494,495,496,497,],&[486,487,490,491,488,489,492,493,494,495,496,497,]),
("movww",&[438,439,440,441,442,443,444,445,446,447,448,449,],&[438,439,442,443,440,441,444,445,446,447,448,449,]),
("mul32",&[186,187,188,189,190,191,192,193,],&[186,187,190,191,188,189,192,193,]),
("mul64",&[194,195,196,197,198,199,200,201,],&[194,195,198,199,196,197,200,201,]),
("mulu32",&[202,203,204,205,206,207,208,209,],&[202,203,206,207,204,205,208,209,]),
("mulu64",&[210,211,212,213,214,215,216,217,],&[210,211,214,215,212,213,216,217,]),
("neg32",&[138,139,140,141,142,143,144,145,],&[138,139,142,143,140,141,144,145,]),
("neg64",&[146,147,148,149,150,151,152,153,],&[146,147,150,151,148,149,152,153,]),
("not32",&[122,123,124,125,126,127,128,129,],&[122,123,126,127,124,125,128,129,]),
("not64",&[130,131,132,133,134,135,136,137,],&[130,131,134,135,132,133,136,137,]),
("or32",&[298,299,300,301,302,303,304,305,],&[298,299,302,303,300,301,304,305,]),
("or64",&[306,307,308,309,310,311,312,313,],&[306,307,310,311,308,309,312,313,]),
("pop32",&[568,569,570,571,],&[]),
("pop64",&[572,573,574,575,],&[]),
("popn",&[664,665,666,667,],&[]),
("push32",&[560,561,562,563,],&[]),
("push64",&[564,565,566,567,],&[]),
("pushn",&[660,661,662,663,],&[]),
("ret",&[81,],&[]),
("shl32",&[330,331,332,333,334,335,336,337,],&[330,331,334,335,332,333,336,337,]),
("shl64",&[338,339,340,341,342,343,344,345,],&[338,339,342,343,340,341,344,345,]),
("shr32",&[346,347,348,349,350,351,352,353,],&[346,347,350,351,348,349,352,353,]),
("shr64",&[354,355,356,357,358,359,360,361,],&[354,355,358,359,356,357,360,361,]),
("storesp",&[559,],&[]),
("sub32",&[170,171,172,173,174,175,176,177,],&[170,171,174,175,172,173,176,177,]),
("sub64",&[178,179,180,181,182,183,184,185,],&[178,179,182,183,180,181,184,185,]),
("xor32",&[314,315,316,317,318,319,320,321,],&[314,315,318,319,316,317,320,321,]),
("xor64",&[322,323,324,325,326,327,328,329,],&[322,323,326,327,324,325,328,329,]),
];
static DYNAMIC_MNEMONICS:&[u32]=&[];
static DYNAMIC_MNEMONICS_SHORTEST:&[u32]=&[];
pub static FEATURE_SETS: &[(&str,&[&str])] = &[
];
static PROGRAM_ADDRESS_WIDTHS: &[(&str,u8)] = &[
];
// UEFI 2.11 section 22.4. The catalog retains the packed index for exact edits.
fn pack_ebc_index(width: u32, n: i128, c: i128) -> Option<u64> {
    if n.signum() * c.signum() < 0 { return None; }
    let negative = n < 0 || c < 0;
    let n = u64::try_from(n.unsigned_abs()).ok()?;
    let c = u64::try_from(c.unsigned_abs()).ok()?;
    let unit = width / 8;
    let split = (64 - n.leading_zeros()).div_ceil(unit);
    let natural_bits = split * unit;
    if split > 7 || natural_bits + (64 - c.leading_zeros()) > width - 4 { return None; }
    Some((u64::from(negative) << (width-1)) | (u64::from(split) << (width-4)) | (c << natural_bits) | n)
}
fn parse_ebc_index(width: u32, text: &str) -> Option<i128> {
    if let Some(raw) = text.strip_prefix("raw:") {
        let value = integer(raw)?;
        return (0..=i128::from(mask(width))).contains(&value).then_some(value);
    }
    let (n,c) = text.split_once(',')?;
    pack_ebc_index(width, integer(n)?, integer(c)?).map(i128::from)
}
fn write_ebc_index(out: &mut impl fmt::Write, width: u32, raw: u64) -> fmt::Result {
    let split = (((raw >> (width-4)) & 7) as u32) * (width/8);
    let payload = raw & mask(width-4);
    let sign: i128 = if raw >> (width-1) == 0 { 1 } else { -1 };
    let n = sign * i128::from(payload & mask(split));
    let c = sign * i128::from(payload >> split);
    if pack_ebc_index(width,n,c) == Some(raw) { write!(out,"{n},{c}") }
    else { write!(out,"raw:0x{raw:x}") }
}

/// Assemble an EBC instruction stream at its load address. Labels name
/// absolute destinations, including for instructions with relative encodings.
pub fn assemble_stream(source: &str, base: u64) -> Result<Vec<u8>, (usize, String)> {
    use std::collections::BTreeMap;
    fn identifier(name: &str) -> bool {
        let mut bytes = name.bytes();
        bytes.next().is_some_and(|c| c == b'_' || c.is_ascii_alphabetic())
            && bytes.all(|c| c == b'_' || c.is_ascii_alphanumeric())
    }
    fn encode_line(text: &str, address: u64) -> Option<Vec<u8>> {
        assemble_at(text, address).ok()?.into_iter().next()
    }
    if base & 1 != 0 { return Err((1, "EBC code must be word aligned".into())); }
    let mut labels = BTreeMap::new();
    let mut fixups = Vec::new();
    let mut output = Vec::new();
    for (index, source_line) in source.lines().enumerate() {
        let line = index + 1;
        let address = base.checked_add(output.len() as u64)
            .ok_or_else(|| (line, "EBC address overflow".into()))?;
        let mut text = source_line.split(';').next().unwrap_or_default().trim();
        if let Some((label, rest)) = text.split_once(':') {
            if !identifier(label) || labels.insert(label, address).is_some() {
                return Err((line, format!("invalid or duplicate label {label}")));
            }
            text = rest.trim();
        }
        if text.is_empty() { continue; }
        let bytes = match encode_line(text, address) {
            Some(bytes) => bytes,
            None => {
                let end = text.trim_end_matches(|c: char| c.is_ascii_alphanumeric() || c == '_').len();
                let (prefix, label) = text.split_at(end);
                if prefix.is_empty() || !identifier(label) { return Err((line, format!("invalid EBC instruction: {text}"))); }
                let bytes = [address.wrapping_add(2), 0].into_iter().find_map(|probe| {
                    let bytes = encode_line(&format!("{prefix}{probe}"), address)?;
                    decode(&bytes).ok()?.operand("target")?;
                    Some(bytes)
                }).ok_or_else(|| (line, format!("invalid EBC label operand: {text}")))?;
                fixups.push((line, output.len(), bytes.len(), address, prefix, label));
                bytes
            }
        };
        output.extend_from_slice(&bytes);
    }
    for (line, offset, length, address, prefix, label) in fixups {
        let target = labels.get(label).ok_or_else(|| (line, format!("unresolved EBC label {label}")))?;
        let bytes = encode_line(&format!("{prefix}{target}"), address)
            .filter(|bytes| bytes.len() == length)
            .ok_or_else(|| (line, format!("EBC label {label} out of range")))?;
        output[offset..offset+length].copy_from_slice(&bytes);
    }
    Ok(output)
}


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
    if o.kind=="ebc_index"{return parse_ebc_index(width(o),s);}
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
    if o.kind=="ebc_index"{return write_ebc_index(out,width(o),value as u64);}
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
