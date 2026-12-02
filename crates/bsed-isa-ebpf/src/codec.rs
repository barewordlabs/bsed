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
Domain{min:0,max:10,step:1,exact:true},
Domain{min:-32768,max:32767,step:1,exact:true},
Domain{min:-2147483648,max:2147483647,step:1,exact:true},
Domain{min:-17179869184,max:17179869176,step:8,exact:true},
Domain{min:0,max:4294967295,step:1,exact:true},
Domain{min:-262144,max:262136,step:8,exact:true},
Domain{min:-9223372036854775808,max:9223372036854775807,step:1,exact:true},
];
static OPERAND_NAMES:&[&[(&str,u64)]]=&[
&[],
&[("r0",0),("r1",1),("r10",10),("r2",2),("r3",3),("r4",4),("r5",5),("r6",6),("r7",7),("r8",8),("r9",9),],
&[("w0",0),("w1",1),("w10",10),("w2",2),("w3",3),("w4",4),("w5",5),("w6",6),("w7",7),("w8",8),("w9",9),],
];
static COMMA_NAMES:&[&[&str]]=&[
&[],
&["r0, ","r1, ","r2, ","r3, ","r4, ","r5, ","r6, ","r7, ","r8, ","r9, ","r10, ",],
&["w0, ","w1, ","w2, ","w3, ","w4, ","w5, ","w6, ","w7, ","w8, ","w9, ","w10, ",],
];
static REGISTER_NAMES_0:&[&str]=&["r0","r1","r2","r3","r4","r5","r6","r7","r8","r9","r10",];
static REGISTER_NAMES_1:&[&str]=&["w0","w1","w2","w3","w4","w5","w6","w7","w8","w9","w10",];
static FEATURES_0:&[&str]=&["BPFHasBswap",];
static FEATURES_1:&[&str]=&["BPFHasALU32",];
static FEATURES_2:&[&str]=&["BPFHasGotox",];
static FEATURES_3:&[&str]=&["BPFNoALU32",];
static FEATURES_4:&[&str]=&["BPFHasLoadAcqStoreRel",];
static FEATURES_5:&[&str]=&["BPFHasLdsx",];
static FEATURES_6:&[&str]=&["BPFHasMovsx",];
static FEATURES_7:&[&str]=&["BPFHasSdivSmod",];
static FEATURES_8:&[&str]=&["BPFHasStoreImm",];
static OPERANDS_0:&[Operand]=&[Operand{name:"dst",kind:"register",class:"GPR",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:4},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:4,domain_index:0},Operand{name:"dst_as",kind:"immediate",class:"i64imm",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:48,value:0,width:8},BitSlice{instruction:56,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:1},Operand{name:"src",kind:"register",class:"GPR",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:4},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:4,domain_index:0},Operand{name:"src_as",kind:"immediate",class:"i64imm",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:32,value:0,width:8},BitSlice{instruction:40,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:1},];
static OPERANDS_1:&[Operand]=&[Operand{name:"dst",kind:"register",class:"GPR",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:4},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:4,domain_index:0},Operand{name:"imm",kind:"immediate",class:"i64imm",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:32,value:0,width:8},BitSlice{instruction:40,value:8,width:8},BitSlice{instruction:48,value:16,width:8},BitSlice{instruction:56,value:24,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:32,domain_index:2},];
static OPERANDS_2:&[Operand]=&[Operand{name:"dst",kind:"register",class:"GPR32",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"w",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:0},Operand{name:"imm",kind:"immediate",class:"i32imm",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:32,value:0,width:8},BitSlice{instruction:40,value:8,width:8},BitSlice{instruction:48,value:16,width:8},BitSlice{instruction:56,value:24,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:32,domain_index:2},];
static OPERANDS_3:&[Operand]=&[Operand{name:"dst",kind:"register",class:"GPR",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:4},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:4,domain_index:0},Operand{name:"src",kind:"register",class:"GPR",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:4},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:4,domain_index:0},];
static OPERANDS_4:&[Operand]=&[Operand{name:"dst",kind:"register",class:"GPR32",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"w",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:0},Operand{name:"src",kind:"register",class:"GPR32",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"w",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:0},];
static OPERANDS_5:&[Operand]=&[Operand{name:"dst",kind:"register",class:"GPR",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:4},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:4,domain_index:0},];
static OPERANDS_6:&[Operand]=&[Operand{name:"addr_base",kind:"register",class:"GPR",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:4},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:4,domain_index:0},Operand{name:"addr_offset",kind:"immediate",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:1},Operand{name:"new",kind:"register",class:"GPR",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:4},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:4,domain_index:0},];
static OPERANDS_7:&[Operand]=&[Operand{name:"addr_base",kind:"register",class:"GPR",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:4},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:4,domain_index:0},Operand{name:"addr_offset",kind:"immediate",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:1},Operand{name:"new",kind:"register",class:"GPR32",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"w",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:0},];
static OPERANDS_8:&[Operand]=&[Operand{name:"BrDst",kind:"immediate",class:"calltarget",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:32,value:0,width:8},BitSlice{instruction:40,value:8,width:8},BitSlice{instruction:48,value:16,width:8},BitSlice{instruction:56,value:24,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:32,domain_index:2},];
static OPERANDS_9:&[Operand]=&[Operand{name:"BrDst",kind:"displacement",class:"calltarget",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:8,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:8,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:32,value:0,width:8},BitSlice{instruction:40,value:8,width:8},BitSlice{instruction:48,value:16,width:8},BitSlice{instruction:56,value:24,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:32,domain_index:3},];
static OPERANDS_10:&[Operand]=&[Operand{name:"BrDst",kind:"immediate",class:"calltarget",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:32,value:0,width:8},BitSlice{instruction:40,value:8,width:8},BitSlice{instruction:48,value:16,width:8},BitSlice{instruction:56,value:24,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:32,domain_index:4},];
static OPERANDS_11:&[Operand]=&[Operand{name:"BrDst",kind:"register",class:"GPR",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:4},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:4,domain_index:0},];
static OPERANDS_12:&[Operand]=&[Operand{name:"BrDst",kind:"displacement",class:"brtarget",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:8,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:8,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:5},];
static OPERANDS_13:&[Operand]=&[Operand{name:"BrDst",kind:"displacement",class:"brtarget",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:8,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:8,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:5},Operand{name:"dst",kind:"register",class:"GPR",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:4},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:4,domain_index:0},Operand{name:"imm",kind:"immediate",class:"i64imm",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:32,value:0,width:8},BitSlice{instruction:40,value:8,width:8},BitSlice{instruction:48,value:16,width:8},BitSlice{instruction:56,value:24,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:32,domain_index:2},];
static OPERANDS_14:&[Operand]=&[Operand{name:"BrDst",kind:"displacement",class:"brtarget",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:8,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:8,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:5},Operand{name:"dst",kind:"register",class:"GPR32",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"w",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:0},Operand{name:"imm",kind:"immediate",class:"i32imm",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:32,value:0,width:8},BitSlice{instruction:40,value:8,width:8},BitSlice{instruction:48,value:16,width:8},BitSlice{instruction:56,value:24,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:32,domain_index:2},];
static OPERANDS_15:&[Operand]=&[Operand{name:"BrDst",kind:"displacement",class:"brtarget",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:8,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:8,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:5},Operand{name:"dst",kind:"register",class:"GPR",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:4},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:4,domain_index:0},Operand{name:"src",kind:"register",class:"GPR",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:4},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:4,domain_index:0},];
static OPERANDS_16:&[Operand]=&[Operand{name:"BrDst",kind:"displacement",class:"brtarget",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:8,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:8,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:5},Operand{name:"dst",kind:"register",class:"GPR32",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"w",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:0},Operand{name:"src",kind:"register",class:"GPR32",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"w",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:0},];
static OPERANDS_17:&[Operand]=&[Operand{name:"BrDst",kind:"displacement",class:"brtarget",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:8,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:8,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:32,value:0,width:8},BitSlice{instruction:40,value:8,width:8},BitSlice{instruction:48,value:16,width:8},BitSlice{instruction:56,value:24,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:32,domain_index:3},];
static OPERANDS_18:&[Operand]=&[Operand{name:"addr_base",kind:"register",class:"GPR",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:4},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:4,domain_index:0},Operand{name:"addr_offset",kind:"immediate",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:1},Operand{name:"dst",kind:"register",class:"GPR",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:4},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:4,domain_index:0},];
static OPERANDS_19:&[Operand]=&[Operand{name:"addr_base",kind:"register",class:"GPR",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:4},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:4,domain_index:0},Operand{name:"addr_offset",kind:"immediate",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:1},Operand{name:"dst",kind:"register",class:"GPR32",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"w",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:0},];
static OPERANDS_20:&[Operand]=&[Operand{name:"imm",kind:"immediate",class:"i64imm",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:32,value:0,width:8},BitSlice{instruction:40,value:8,width:8},BitSlice{instruction:48,value:16,width:8},BitSlice{instruction:56,value:24,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:32,domain_index:2},];
static OPERANDS_21:&[Operand]=&[Operand{name:"val",kind:"register",class:"GPR",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:4},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:4,domain_index:0},];
static OPERANDS_22:&[Operand]=&[Operand{name:"dst",kind:"register",class:"GPR",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:4},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:4,domain_index:0},Operand{name:"imm",kind:"immediate",class:"u64imm",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:32,value:0,width:8},BitSlice{instruction:40,value:8,width:8},BitSlice{instruction:48,value:16,width:8},BitSlice{instruction:56,value:24,width:8},BitSlice{instruction:96,value:32,width:8},BitSlice{instruction:104,value:40,width:8},BitSlice{instruction:112,value:48,width:8},BitSlice{instruction:120,value:56,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:64,domain_index:6},];
static OPERANDS_23:&[Operand]=&[Operand{name:"dst",kind:"register",class:"GPR",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:4},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:4,domain_index:0},Operand{name:"imm",kind:"immediate",class:"u64imm",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:32,value:0,width:8},BitSlice{instruction:40,value:8,width:8},BitSlice{instruction:48,value:16,width:8},BitSlice{instruction:56,value:24,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:32,domain_index:4},];
static OPERANDS_24:&[Operand]=&[Operand{name:"dst",kind:"register",class:"GPR",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:4},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:4,domain_index:0},Operand{name:"imm",kind:"immediate",class:"u64imm",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:32,value:0,width:8},BitSlice{instruction:40,value:8,width:8},BitSlice{instruction:48,value:16,width:8},BitSlice{instruction:56,value:24,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:32,domain_index:2},];
static OPERANDS_25:&[Operand]=&[Operand{name:"dst",kind:"register",class:"GPR",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"w",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:0},Operand{name:"src",kind:"register",class:"GPR32",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"w",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:0},];
static OPERANDS_26:&[Operand]=&[Operand{name:"dst",kind:"register",class:"GPR32",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"w",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:0},];
static OPERANDS_27:&[Operand]=&[Operand{name:"addr_base",kind:"register",class:"GPR",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:4},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:4,domain_index:0},Operand{name:"addr_offset",kind:"immediate",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:1},Operand{name:"src",kind:"register",class:"GPR",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:4},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:4,domain_index:0},];
static OPERANDS_28:&[Operand]=&[Operand{name:"addr_base",kind:"register",class:"GPR",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:4},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:4,domain_index:0},Operand{name:"addr_offset",kind:"immediate",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:1},Operand{name:"src",kind:"register",class:"GPR32",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"w",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:0},];
static OPERANDS_29:&[Operand]=&[Operand{name:"addr_base",kind:"register",class:"GPR",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:4},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:4,domain_index:0},Operand{name:"addr_offset",kind:"immediate",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:1},Operand{name:"imm",kind:"immediate",class:"i64imm",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:32,value:0,width:8},BitSlice{instruction:40,value:8,width:8},BitSlice{instruction:48,value:16,width:8},BitSlice{instruction:56,value:24,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:32,domain_index:2},];
static OPERANDS_30:&[Operand]=&[Operand{name:"addr_base",kind:"register",class:"GPR",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:4},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:4,domain_index:0},Operand{name:"addr_offset",kind:"immediate",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:1},Operand{name:"dst",kind:"register",class:"GPR",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:4},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:4,domain_index:0},];
static OPERANDS_31:&[Operand]=&[Operand{name:"addr_base",kind:"register",class:"GPR",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:4},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:4,domain_index:0},Operand{name:"addr_offset",kind:"immediate",class:"",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:1},Operand{name:"dst",kind:"register",class:"GPR32",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"w",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:0},];
pub const ARCHITECTURE: &str = "bpfel";
pub static ENCODINGS: &[Encoding] = &[
Encoding{id:"ADDR_SPACE_CAST",mnemonic:"ADDR_SPACE_CAST",syntax:"{dst} = addr_space_cast({src}, {dst_as}, {src_as})",mask:&[255,0,255,255,0,0,0,0],value:&[191,0,1,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_0,constraints:&[],},
Encoding{id:"ADD_ri",mnemonic:"ADD_ri",syntax:"{dst} += {imm}",mask:&[255,240,255,255,0,0,0,0],value:&[7,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_1,constraints:&[],},
Encoding{id:"ADD_ri_32",mnemonic:"ADD_ri_32",syntax:"{dst} += {imm}",mask:&[255,240,255,255,0,0,0,0],value:&[4,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_2,constraints:&[],},
Encoding{id:"ADD_rr",mnemonic:"ADD_rr",syntax:"{dst} += {src}",mask:&[255,0,255,255,255,255,255,255],value:&[15,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"ADD_rr_32",mnemonic:"ADD_rr_32",syntax:"{dst} += {src}",mask:&[255,0,255,255,255,255,255,255],value:&[12,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_4,constraints:&[],},
Encoding{id:"AND_ri",mnemonic:"AND_ri",syntax:"{dst} &= {imm}",mask:&[255,240,255,255,0,0,0,0],value:&[87,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_1,constraints:&[],},
Encoding{id:"AND_ri_32",mnemonic:"AND_ri_32",syntax:"{dst} &= {imm}",mask:&[255,240,255,255,0,0,0,0],value:&[84,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_2,constraints:&[],},
Encoding{id:"AND_rr",mnemonic:"AND_rr",syntax:"{dst} &= {src}",mask:&[255,0,255,255,255,255,255,255],value:&[95,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"AND_rr_32",mnemonic:"AND_rr_32",syntax:"{dst} &= {src}",mask:&[255,0,255,255,255,255,255,255],value:&[92,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_4,constraints:&[],},
Encoding{id:"BE16",mnemonic:"BE16",syntax:"{dst} = be16 {dst}",mask:&[255,240,255,255,255,255,255,255],value:&[220,0,0,0,16,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"BE32",mnemonic:"BE32",syntax:"{dst} = be32 {dst}",mask:&[255,240,255,255,255,255,255,255],value:&[220,0,0,0,32,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"BE64",mnemonic:"BE64",syntax:"{dst} = be64 {dst}",mask:&[255,240,255,255,255,255,255,255],value:&[220,0,0,0,64,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"BSWAP16",mnemonic:"BSWAP16",syntax:"{dst} = bswap16 {dst}",mask:&[255,240,255,255,255,255,255,255],value:&[215,0,0,0,16,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"BSWAP32",mnemonic:"BSWAP32",syntax:"{dst} = bswap32 {dst}",mask:&[255,240,255,255,255,255,255,255],value:&[215,0,0,0,32,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"BSWAP64",mnemonic:"BSWAP64",syntax:"{dst} = bswap64 {dst}",mask:&[255,240,255,255,255,255,255,255],value:&[215,0,0,0,64,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"CMPXCHGD",mnemonic:"CMPXCHGD",syntax:"r0 = cmpxchg_64({addr_base} + {addr_offset}, r0, {new})",mask:&[255,0,0,0,255,255,255,255],value:&[219,0,0,0,241,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_6,constraints:&[],},
Encoding{id:"CMPXCHGW32",mnemonic:"CMPXCHGW32",syntax:"w0 = cmpxchg32_32({addr_base} + {addr_offset}, w0, {new})",mask:&[255,0,0,0,255,255,255,255],value:&[195,0,0,0,241,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"DIV_ri",mnemonic:"DIV_ri",syntax:"{dst} /= {imm}",mask:&[255,240,255,255,0,0,0,0],value:&[55,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_1,constraints:&[],},
Encoding{id:"DIV_ri_32",mnemonic:"DIV_ri_32",syntax:"{dst} /= {imm}",mask:&[255,240,255,255,0,0,0,0],value:&[52,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_2,constraints:&[],},
Encoding{id:"DIV_rr",mnemonic:"DIV_rr",syntax:"{dst} /= {src}",mask:&[255,0,255,255,255,255,255,255],value:&[63,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"DIV_rr_32",mnemonic:"DIV_rr_32",syntax:"{dst} /= {src}",mask:&[255,0,255,255,255,255,255,255],value:&[60,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_4,constraints:&[],},
Encoding{id:"JAL",mnemonic:"JAL",syntax:"call {BrDst}",mask:&[255,255,255,255,0,0,0,0],value:&[133,0,0,0,0,0,0,0],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_8,constraints:&[],},
Encoding{id:"JAL_REL",mnemonic:"call_rel",syntax:"call_rel {BrDst}",mask:&[255,255,255,255,0,0,0,0],value:&[133,16,0,0,0,0,0,0],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_9,constraints:&[],},
Encoding{id:"JAL_KFUNC",mnemonic:"call_kfunc",syntax:"call_kfunc {BrDst}",mask:&[255,255,255,255,0,0,0,0],value:&[133,32,0,0,0,0,0,0],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_10,constraints:&[],},
Encoding{id:"JALX",mnemonic:"JALX",syntax:"callx {BrDst}",mask:&[255,240,255,255,255,255,255,255],value:&[141,0,0,0,0,0,0,0],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_11,constraints:&[],},
Encoding{id:"JCOND",mnemonic:"JCOND",syntax:"may_goto {BrDst}",mask:&[255,255,0,0,255,255,255,255],value:&[229,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_12,constraints:&[],},
Encoding{id:"JEQ_ri",mnemonic:"JEQ_ri",syntax:"if {dst} == {imm} goto {BrDst}",mask:&[255,240,0,0,0,0,0,0],value:&[21,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_13,constraints:&[],},
Encoding{id:"JEQ_ri_32",mnemonic:"JEQ_ri_32",syntax:"if {dst} == {imm} goto {BrDst}",mask:&[255,240,0,0,0,0,0,0],value:&[22,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_14,constraints:&[],},
Encoding{id:"JEQ_rr",mnemonic:"JEQ_rr",syntax:"if {dst} == {src} goto {BrDst}",mask:&[255,0,0,0,255,255,255,255],value:&[29,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_15,constraints:&[],},
Encoding{id:"JEQ_rr_32",mnemonic:"JEQ_rr_32",syntax:"if {dst} == {src} goto {BrDst}",mask:&[255,0,0,0,255,255,255,255],value:&[30,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_16,constraints:&[],},
Encoding{id:"JMP",mnemonic:"JMP",syntax:"goto {BrDst}",mask:&[255,255,0,0,255,255,255,255],value:&[5,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_12,constraints:&[],},
Encoding{id:"JMPL",mnemonic:"JMPL",syntax:"gotol {BrDst}",mask:&[255,255,255,255,0,0,0,0],value:&[6,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_17,constraints:&[],},
Encoding{id:"JNE_ri",mnemonic:"JNE_ri",syntax:"if {dst} != {imm} goto {BrDst}",mask:&[255,240,0,0,0,0,0,0],value:&[85,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_13,constraints:&[],},
Encoding{id:"JNE_ri_32",mnemonic:"JNE_ri_32",syntax:"if {dst} != {imm} goto {BrDst}",mask:&[255,240,0,0,0,0,0,0],value:&[86,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_14,constraints:&[],},
Encoding{id:"JNE_rr",mnemonic:"JNE_rr",syntax:"if {dst} != {src} goto {BrDst}",mask:&[255,0,0,0,255,255,255,255],value:&[93,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_15,constraints:&[],},
Encoding{id:"JNE_rr_32",mnemonic:"JNE_rr_32",syntax:"if {dst} != {src} goto {BrDst}",mask:&[255,0,0,0,255,255,255,255],value:&[94,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_16,constraints:&[],},
Encoding{id:"JSET_ri",mnemonic:"JSET_ri",syntax:"if {dst} & {imm} goto {BrDst}",mask:&[255,240,0,0,0,0,0,0],value:&[69,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_13,constraints:&[],},
Encoding{id:"JSET_ri_32",mnemonic:"JSET_ri_32",syntax:"if {dst} & {imm} goto {BrDst}",mask:&[255,240,0,0,0,0,0,0],value:&[70,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_14,constraints:&[],},
Encoding{id:"JSET_rr",mnemonic:"JSET_rr",syntax:"if {dst} & {src} goto {BrDst}",mask:&[255,0,0,0,255,255,255,255],value:&[77,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_15,constraints:&[],},
Encoding{id:"JSET_rr_32",mnemonic:"JSET_rr_32",syntax:"if {dst} & {src} goto {BrDst}",mask:&[255,0,0,0,255,255,255,255],value:&[78,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_16,constraints:&[],},
Encoding{id:"JSGE_ri",mnemonic:"JSGE_ri",syntax:"if {dst} s>= {imm} goto {BrDst}",mask:&[255,240,0,0,0,0,0,0],value:&[117,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_13,constraints:&[],},
Encoding{id:"JSGE_ri_32",mnemonic:"JSGE_ri_32",syntax:"if {dst} s>= {imm} goto {BrDst}",mask:&[255,240,0,0,0,0,0,0],value:&[118,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_14,constraints:&[],},
Encoding{id:"JSGE_rr",mnemonic:"JSGE_rr",syntax:"if {dst} s>= {src} goto {BrDst}",mask:&[255,0,0,0,255,255,255,255],value:&[125,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_15,constraints:&[],},
Encoding{id:"JSGE_rr_32",mnemonic:"JSGE_rr_32",syntax:"if {dst} s>= {src} goto {BrDst}",mask:&[255,0,0,0,255,255,255,255],value:&[126,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_16,constraints:&[],},
Encoding{id:"JSGT_ri",mnemonic:"JSGT_ri",syntax:"if {dst} s> {imm} goto {BrDst}",mask:&[255,240,0,0,0,0,0,0],value:&[101,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_13,constraints:&[],},
Encoding{id:"JSGT_ri_32",mnemonic:"JSGT_ri_32",syntax:"if {dst} s> {imm} goto {BrDst}",mask:&[255,240,0,0,0,0,0,0],value:&[102,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_14,constraints:&[],},
Encoding{id:"JSGT_rr",mnemonic:"JSGT_rr",syntax:"if {dst} s> {src} goto {BrDst}",mask:&[255,0,0,0,255,255,255,255],value:&[109,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_15,constraints:&[],},
Encoding{id:"JSGT_rr_32",mnemonic:"JSGT_rr_32",syntax:"if {dst} s> {src} goto {BrDst}",mask:&[255,0,0,0,255,255,255,255],value:&[110,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_16,constraints:&[],},
Encoding{id:"JSLE_ri",mnemonic:"JSLE_ri",syntax:"if {dst} s<= {imm} goto {BrDst}",mask:&[255,240,0,0,0,0,0,0],value:&[213,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_13,constraints:&[],},
Encoding{id:"JSLE_ri_32",mnemonic:"JSLE_ri_32",syntax:"if {dst} s<= {imm} goto {BrDst}",mask:&[255,240,0,0,0,0,0,0],value:&[214,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_14,constraints:&[],},
Encoding{id:"JSLE_rr",mnemonic:"JSLE_rr",syntax:"if {dst} s<= {src} goto {BrDst}",mask:&[255,0,0,0,255,255,255,255],value:&[221,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_15,constraints:&[],},
Encoding{id:"JSLE_rr_32",mnemonic:"JSLE_rr_32",syntax:"if {dst} s<= {src} goto {BrDst}",mask:&[255,0,0,0,255,255,255,255],value:&[222,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_16,constraints:&[],},
Encoding{id:"JSLT_ri",mnemonic:"JSLT_ri",syntax:"if {dst} s< {imm} goto {BrDst}",mask:&[255,240,0,0,0,0,0,0],value:&[197,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_13,constraints:&[],},
Encoding{id:"JSLT_ri_32",mnemonic:"JSLT_ri_32",syntax:"if {dst} s< {imm} goto {BrDst}",mask:&[255,240,0,0,0,0,0,0],value:&[198,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_14,constraints:&[],},
Encoding{id:"JSLT_rr",mnemonic:"JSLT_rr",syntax:"if {dst} s< {src} goto {BrDst}",mask:&[255,0,0,0,255,255,255,255],value:&[205,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_15,constraints:&[],},
Encoding{id:"JSLT_rr_32",mnemonic:"JSLT_rr_32",syntax:"if {dst} s< {src} goto {BrDst}",mask:&[255,0,0,0,255,255,255,255],value:&[206,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_16,constraints:&[],},
Encoding{id:"JUGE_ri",mnemonic:"JUGE_ri",syntax:"if {dst} >= {imm} goto {BrDst}",mask:&[255,240,0,0,0,0,0,0],value:&[53,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_13,constraints:&[],},
Encoding{id:"JUGE_ri_32",mnemonic:"JUGE_ri_32",syntax:"if {dst} >= {imm} goto {BrDst}",mask:&[255,240,0,0,0,0,0,0],value:&[54,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_14,constraints:&[],},
Encoding{id:"JUGE_rr",mnemonic:"JUGE_rr",syntax:"if {dst} >= {src} goto {BrDst}",mask:&[255,0,0,0,255,255,255,255],value:&[61,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_15,constraints:&[],},
Encoding{id:"JUGE_rr_32",mnemonic:"JUGE_rr_32",syntax:"if {dst} >= {src} goto {BrDst}",mask:&[255,0,0,0,255,255,255,255],value:&[62,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_16,constraints:&[],},
Encoding{id:"JUGT_ri",mnemonic:"JUGT_ri",syntax:"if {dst} > {imm} goto {BrDst}",mask:&[255,240,0,0,0,0,0,0],value:&[37,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_13,constraints:&[],},
Encoding{id:"JUGT_ri_32",mnemonic:"JUGT_ri_32",syntax:"if {dst} > {imm} goto {BrDst}",mask:&[255,240,0,0,0,0,0,0],value:&[38,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_14,constraints:&[],},
Encoding{id:"JUGT_rr",mnemonic:"JUGT_rr",syntax:"if {dst} > {src} goto {BrDst}",mask:&[255,0,0,0,255,255,255,255],value:&[45,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_15,constraints:&[],},
Encoding{id:"JUGT_rr_32",mnemonic:"JUGT_rr_32",syntax:"if {dst} > {src} goto {BrDst}",mask:&[255,0,0,0,255,255,255,255],value:&[46,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_16,constraints:&[],},
Encoding{id:"JULE_ri",mnemonic:"JULE_ri",syntax:"if {dst} <= {imm} goto {BrDst}",mask:&[255,240,0,0,0,0,0,0],value:&[181,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_13,constraints:&[],},
Encoding{id:"JULE_ri_32",mnemonic:"JULE_ri_32",syntax:"if {dst} <= {imm} goto {BrDst}",mask:&[255,240,0,0,0,0,0,0],value:&[182,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_14,constraints:&[],},
Encoding{id:"JULE_rr",mnemonic:"JULE_rr",syntax:"if {dst} <= {src} goto {BrDst}",mask:&[255,0,0,0,255,255,255,255],value:&[189,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_15,constraints:&[],},
Encoding{id:"JULE_rr_32",mnemonic:"JULE_rr_32",syntax:"if {dst} <= {src} goto {BrDst}",mask:&[255,0,0,0,255,255,255,255],value:&[190,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_16,constraints:&[],},
Encoding{id:"JULT_ri",mnemonic:"JULT_ri",syntax:"if {dst} < {imm} goto {BrDst}",mask:&[255,240,0,0,0,0,0,0],value:&[165,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_13,constraints:&[],},
Encoding{id:"JULT_ri_32",mnemonic:"JULT_ri_32",syntax:"if {dst} < {imm} goto {BrDst}",mask:&[255,240,0,0,0,0,0,0],value:&[166,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_14,constraints:&[],},
Encoding{id:"JULT_rr",mnemonic:"JULT_rr",syntax:"if {dst} < {src} goto {BrDst}",mask:&[255,0,0,0,255,255,255,255],value:&[173,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_15,constraints:&[],},
Encoding{id:"JULT_rr_32",mnemonic:"JULT_rr_32",syntax:"if {dst} < {src} goto {BrDst}",mask:&[255,0,0,0,255,255,255,255],value:&[174,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_16,constraints:&[],},
Encoding{id:"JX",mnemonic:"JX",syntax:"gotox {dst}",mask:&[255,240,255,255,255,255,255,255],value:&[13,0,0,0,0,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"LDB",mnemonic:"LDB",syntax:"{dst} = *(u8 *)({addr_base} + {addr_offset})",mask:&[255,0,0,0,255,255,255,255],value:&[113,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_18,constraints:&[],},
Encoding{id:"LDB32",mnemonic:"LDB32",syntax:"{dst} = *(u8 *)({addr_base} + {addr_offset})",mask:&[255,0,0,0,255,255,255,255],value:&[113,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_19,constraints:&[],},
Encoding{id:"LDBACQ32",mnemonic:"LDBACQ32",syntax:"{dst} = load_acquire((u8 *)({addr_base} + {addr_offset}))",mask:&[255,0,0,0,255,255,255,255],value:&[211,0,0,0,0,1,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_19,constraints:&[],},
Encoding{id:"LDBSX",mnemonic:"LDBSX",syntax:"{dst} = *(s8 *)({addr_base} + {addr_offset})",mask:&[255,0,0,0,255,255,255,255],value:&[145,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:OPERANDS_18,constraints:&[],},
Encoding{id:"LDD",mnemonic:"LDD",syntax:"{dst} = *(u64 *)({addr_base} + {addr_offset})",mask:&[255,0,0,0,255,255,255,255],value:&[121,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_18,constraints:&[],},
Encoding{id:"LDDACQ",mnemonic:"LDDACQ",syntax:"{dst} = load_acquire((u64 *)({addr_base} + {addr_offset}))",mask:&[255,0,0,0,255,255,255,255],value:&[219,0,0,0,0,1,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_18,constraints:&[],},
Encoding{id:"LDH",mnemonic:"LDH",syntax:"{dst} = *(u16 *)({addr_base} + {addr_offset})",mask:&[255,0,0,0,255,255,255,255],value:&[105,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_18,constraints:&[],},
Encoding{id:"LDH32",mnemonic:"LDH32",syntax:"{dst} = *(u16 *)({addr_base} + {addr_offset})",mask:&[255,0,0,0,255,255,255,255],value:&[105,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_19,constraints:&[],},
Encoding{id:"LDHACQ32",mnemonic:"LDHACQ32",syntax:"{dst} = load_acquire((u16 *)({addr_base} + {addr_offset}))",mask:&[255,0,0,0,255,255,255,255],value:&[203,0,0,0,0,1,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_19,constraints:&[],},
Encoding{id:"LDHSX",mnemonic:"LDHSX",syntax:"{dst} = *(s16 *)({addr_base} + {addr_offset})",mask:&[255,0,0,0,255,255,255,255],value:&[137,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:OPERANDS_18,constraints:&[],},
Encoding{id:"LDW",mnemonic:"LDW",syntax:"{dst} = *(u32 *)({addr_base} + {addr_offset})",mask:&[255,0,0,0,255,255,255,255],value:&[97,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_18,constraints:&[],},
Encoding{id:"LDW32",mnemonic:"LDW32",syntax:"{dst} = *(u32 *)({addr_base} + {addr_offset})",mask:&[255,0,0,0,255,255,255,255],value:&[97,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_19,constraints:&[],},
Encoding{id:"LDWACQ32",mnemonic:"LDWACQ32",syntax:"{dst} = load_acquire((u32 *)({addr_base} + {addr_offset}))",mask:&[255,0,0,0,255,255,255,255],value:&[195,0,0,0,0,1,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_19,constraints:&[],},
Encoding{id:"LDWSX",mnemonic:"LDWSX",syntax:"{dst} = *(s32 *)({addr_base} + {addr_offset})",mask:&[255,0,0,0,255,255,255,255],value:&[129,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:OPERANDS_18,constraints:&[],},
Encoding{id:"LD_ABS_B",mnemonic:"LD_ABS_B",syntax:"r0 = *(u8 *)skb[{imm}]",mask:&[255,255,255,255,0,0,0,0],value:&[48,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"LD_ABS_H",mnemonic:"LD_ABS_H",syntax:"r0 = *(u16 *)skb[{imm}]",mask:&[255,255,255,255,0,0,0,0],value:&[40,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"LD_ABS_W",mnemonic:"LD_ABS_W",syntax:"r0 = *(u32 *)skb[{imm}]",mask:&[255,255,255,255,0,0,0,0],value:&[32,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_20,constraints:&[],},
Encoding{id:"LD_IND_B",mnemonic:"LD_IND_B",syntax:"r0 = *(u8 *)skb[{val}]",mask:&[255,15,255,255,255,255,255,255],value:&[80,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"LD_IND_H",mnemonic:"LD_IND_H",syntax:"r0 = *(u16 *)skb[{val}]",mask:&[255,15,255,255,255,255,255,255],value:&[72,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"LD_IND_W",mnemonic:"LD_IND_W",syntax:"r0 = *(u32 *)skb[{val}]",mask:&[255,15,255,255,255,255,255,255],value:&[64,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_21,constraints:&[],},
Encoding{id:"LD_imm64",mnemonic:"LD_imm64",syntax:"{dst} = {imm} ll",mask:&[255,240,255,255,0,0,0,0,255,255,255,255,0,0,0,0],value:&[24,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"LD_pseudo_0",mnemonic:"ld_pseudo",syntax:"ld_pseudo {dst}, 0, {imm}",mask:&[255,240,255,255,0,0,0,0,255,255,255,255,0,0,0,0],value:&[24,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"LD_pseudo_1",mnemonic:"ld_pseudo",syntax:"ld_pseudo {dst}, 1, {imm}",mask:&[255,240,255,255,0,0,0,0,255,255,255,255,255,255,255,255],value:&[24,16,0,0,0,0,0,0,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_23,constraints:&[],},
Encoding{id:"LD_pseudo_2",mnemonic:"ld_pseudo",syntax:"ld_pseudo {dst}, 2, {imm}",mask:&[255,240,255,255,0,0,0,0,255,255,255,255,0,0,0,0],value:&[24,32,0,0,0,0,0,0,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"LD_pseudo_3",mnemonic:"ld_pseudo",syntax:"ld_pseudo {dst}, 3, {imm}",mask:&[255,240,255,255,0,0,0,0,255,255,255,255,255,255,255,255],value:&[24,48,0,0,0,0,0,0,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_23,constraints:&[],},
Encoding{id:"LD_pseudo_4",mnemonic:"ld_pseudo",syntax:"ld_pseudo {dst}, 4, {imm}",mask:&[255,240,255,255,0,0,0,0,255,255,255,255,255,255,255,255],value:&[24,64,0,0,0,0,0,0,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_24,constraints:&[],},
Encoding{id:"LD_pseudo_5",mnemonic:"ld_pseudo",syntax:"ld_pseudo {dst}, 5, {imm}",mask:&[255,240,255,255,0,0,0,0,255,255,255,255,255,255,255,255],value:&[24,80,0,0,0,0,0,0,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_23,constraints:&[],},
Encoding{id:"LD_pseudo_6",mnemonic:"ld_pseudo",syntax:"ld_pseudo {dst}, 6, {imm}",mask:&[255,240,255,255,0,0,0,0,255,255,255,255,0,0,0,0],value:&[24,96,0,0,0,0,0,0,0,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_22,constraints:&[],},
Encoding{id:"LE16",mnemonic:"LE16",syntax:"{dst} = le16 {dst}",mask:&[255,240,255,255,255,255,255,255],value:&[212,0,0,0,16,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"LE32",mnemonic:"LE32",syntax:"{dst} = le32 {dst}",mask:&[255,240,255,255,255,255,255,255],value:&[212,0,0,0,32,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"LE64",mnemonic:"LE64",syntax:"{dst} = le64 {dst}",mask:&[255,240,255,255,255,255,255,255],value:&[212,0,0,0,64,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"MOD_ri",mnemonic:"MOD_ri",syntax:"{dst} %= {imm}",mask:&[255,240,255,255,0,0,0,0],value:&[151,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_1,constraints:&[],},
Encoding{id:"MOD_ri_32",mnemonic:"MOD_ri_32",syntax:"{dst} %= {imm}",mask:&[255,240,255,255,0,0,0,0],value:&[148,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_2,constraints:&[],},
Encoding{id:"MOD_rr",mnemonic:"MOD_rr",syntax:"{dst} %= {src}",mask:&[255,0,255,255,255,255,255,255],value:&[159,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"MOD_rr_32",mnemonic:"MOD_rr_32",syntax:"{dst} %= {src}",mask:&[255,0,255,255,255,255,255,255],value:&[156,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_4,constraints:&[],},
Encoding{id:"MOVSX_rr_16",mnemonic:"MOVSX_rr_16",syntax:"{dst} = (s16){src}",mask:&[255,0,255,255,255,255,255,255],value:&[191,0,16,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_6,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"MOVSX_rr_32",mnemonic:"MOVSX_rr_32",syntax:"{dst} = (s32){src}",mask:&[255,0,255,255,255,255,255,255],value:&[191,0,32,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_6,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"MOVSX_rr_32_16",mnemonic:"MOVSX_rr_32_16",syntax:"{dst} = (s16){src}",mask:&[255,0,255,255,255,255,255,255],value:&[188,0,16,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_6,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"MOVSX_rr_32_8",mnemonic:"MOVSX_rr_32_8",syntax:"{dst} = (s8){src}",mask:&[255,0,255,255,255,255,255,255],value:&[188,0,8,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_6,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"MOVSX_rr_8",mnemonic:"MOVSX_rr_8",syntax:"{dst} = (s8){src}",mask:&[255,0,255,255,255,255,255,255],value:&[191,0,8,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_6,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"MOV_32_64",mnemonic:"MOV_32_64",syntax:"{dst} = {src}",mask:&[255,0,255,255,255,255,255,255],value:&[188,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_25,constraints:&[],},
Encoding{id:"MOV_ri",mnemonic:"MOV_ri",syntax:"{dst} = {imm}",mask:&[255,240,255,255,0,0,0,0],value:&[183,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_1,constraints:&[],},
Encoding{id:"MOV_ri_32",mnemonic:"MOV_ri_32",syntax:"{dst} = {imm}",mask:&[255,240,255,255,0,0,0,0],value:&[180,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_2,constraints:&[],},
Encoding{id:"MOV_rr",mnemonic:"MOV_rr",syntax:"{dst} = {src}",mask:&[255,0,255,255,255,255,255,255],value:&[191,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"MOV_rr_32",mnemonic:"MOV_rr_32",syntax:"{dst} = {src}",mask:&[255,0,255,255,255,255,255,255],value:&[188,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_4,constraints:&[],},
Encoding{id:"MUL_ri",mnemonic:"MUL_ri",syntax:"{dst} *= {imm}",mask:&[255,240,255,255,0,0,0,0],value:&[39,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_1,constraints:&[],},
Encoding{id:"MUL_ri_32",mnemonic:"MUL_ri_32",syntax:"{dst} *= {imm}",mask:&[255,240,255,255,0,0,0,0],value:&[36,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_2,constraints:&[],},
Encoding{id:"MUL_rr",mnemonic:"MUL_rr",syntax:"{dst} *= {src}",mask:&[255,0,255,255,255,255,255,255],value:&[47,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"MUL_rr_32",mnemonic:"MUL_rr_32",syntax:"{dst} *= {src}",mask:&[255,0,255,255,255,255,255,255],value:&[44,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_4,constraints:&[],},
Encoding{id:"NEG_32",mnemonic:"NEG_32",syntax:"{dst} = -{dst}",mask:&[255,240,255,255,255,255,255,255],value:&[132,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_26,constraints:&[],},
Encoding{id:"NEG_64",mnemonic:"NEG_64",syntax:"{dst} = -{dst}",mask:&[255,240,255,255,255,255,255,255],value:&[135,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_5,constraints:&[],},
Encoding{id:"NOP",mnemonic:"NOP",syntax:"nop",mask:&[255,255,255,255,255,255,255,255],value:&[191,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"OR_ri",mnemonic:"OR_ri",syntax:"{dst} |= {imm}",mask:&[255,240,255,255,0,0,0,0],value:&[71,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_1,constraints:&[],},
Encoding{id:"OR_ri_32",mnemonic:"OR_ri_32",syntax:"{dst} |= {imm}",mask:&[255,240,255,255,0,0,0,0],value:&[68,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_2,constraints:&[],},
Encoding{id:"OR_rr",mnemonic:"OR_rr",syntax:"{dst} |= {src}",mask:&[255,0,255,255,255,255,255,255],value:&[79,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"OR_rr_32",mnemonic:"OR_rr_32",syntax:"{dst} |= {src}",mask:&[255,0,255,255,255,255,255,255],value:&[76,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_4,constraints:&[],},
Encoding{id:"RET",mnemonic:"RET",syntax:"exit",mask:&[255,255,255,255,255,255,255,255],value:&[149,0,0,0,0,0,0,0],flow_control:"return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"SDIV_ri",mnemonic:"SDIV_ri",syntax:"{dst} s/= {imm}",mask:&[255,240,255,255,0,0,0,0],value:&[55,0,1,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"SDIV_ri_32",mnemonic:"SDIV_ri_32",syntax:"{dst} s/= {imm}",mask:&[255,240,255,255,0,0,0,0],value:&[52,0,1,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"SDIV_rr",mnemonic:"SDIV_rr",syntax:"{dst} s/= {src}",mask:&[255,0,255,255,255,255,255,255],value:&[63,0,1,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"SDIV_rr_32",mnemonic:"SDIV_rr_32",syntax:"{dst} s/= {src}",mask:&[255,0,255,255,255,255,255,255],value:&[60,0,1,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"SLL_ri",mnemonic:"SLL_ri",syntax:"{dst} <<= {imm}",mask:&[255,240,255,255,0,0,0,0],value:&[103,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_1,constraints:&[],},
Encoding{id:"SLL_ri_32",mnemonic:"SLL_ri_32",syntax:"{dst} <<= {imm}",mask:&[255,240,255,255,0,0,0,0],value:&[100,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_2,constraints:&[],},
Encoding{id:"SLL_rr",mnemonic:"SLL_rr",syntax:"{dst} <<= {src}",mask:&[255,0,255,255,255,255,255,255],value:&[111,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"SLL_rr_32",mnemonic:"SLL_rr_32",syntax:"{dst} <<= {src}",mask:&[255,0,255,255,255,255,255,255],value:&[108,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_4,constraints:&[],},
Encoding{id:"SMOD_ri",mnemonic:"SMOD_ri",syntax:"{dst} s%= {imm}",mask:&[255,240,255,255,0,0,0,0],value:&[151,0,1,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"SMOD_ri_32",mnemonic:"SMOD_ri_32",syntax:"{dst} s%= {imm}",mask:&[255,240,255,255,0,0,0,0],value:&[148,0,1,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"SMOD_rr",mnemonic:"SMOD_rr",syntax:"{dst} s%= {src}",mask:&[255,0,255,255,255,255,255,255],value:&[159,0,1,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"SMOD_rr_32",mnemonic:"SMOD_rr_32",syntax:"{dst} s%= {src}",mask:&[255,0,255,255,255,255,255,255],value:&[156,0,1,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"SRA_ri",mnemonic:"SRA_ri",syntax:"{dst} s>>= {imm}",mask:&[255,240,255,255,0,0,0,0],value:&[199,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_1,constraints:&[],},
Encoding{id:"SRA_ri_32",mnemonic:"SRA_ri_32",syntax:"{dst} s>>= {imm}",mask:&[255,240,255,255,0,0,0,0],value:&[196,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_2,constraints:&[],},
Encoding{id:"SRA_rr",mnemonic:"SRA_rr",syntax:"{dst} s>>= {src}",mask:&[255,0,255,255,255,255,255,255],value:&[207,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"SRA_rr_32",mnemonic:"SRA_rr_32",syntax:"{dst} s>>= {src}",mask:&[255,0,255,255,255,255,255,255],value:&[204,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_4,constraints:&[],},
Encoding{id:"SRL_ri",mnemonic:"SRL_ri",syntax:"{dst} >>= {imm}",mask:&[255,240,255,255,0,0,0,0],value:&[119,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_1,constraints:&[],},
Encoding{id:"SRL_ri_32",mnemonic:"SRL_ri_32",syntax:"{dst} >>= {imm}",mask:&[255,240,255,255,0,0,0,0],value:&[116,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_2,constraints:&[],},
Encoding{id:"SRL_rr",mnemonic:"SRL_rr",syntax:"{dst} >>= {src}",mask:&[255,0,255,255,255,255,255,255],value:&[127,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"SRL_rr_32",mnemonic:"SRL_rr_32",syntax:"{dst} >>= {src}",mask:&[255,0,255,255,255,255,255,255],value:&[124,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_4,constraints:&[],},
Encoding{id:"STB",mnemonic:"STB",syntax:"*(u8 *)({addr_base} + {addr_offset}) = {src}",mask:&[255,0,0,0,255,255,255,255],value:&[115,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_27,constraints:&[],},
Encoding{id:"STB32",mnemonic:"STB32",syntax:"*(u8 *)({addr_base} + {addr_offset}) = {src}",mask:&[255,0,0,0,255,255,255,255],value:&[115,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_28,constraints:&[],},
Encoding{id:"STBREL32",mnemonic:"STBREL32",syntax:"store_release((u8 *)({addr_base} + {addr_offset}), {src})",mask:&[255,0,0,0,255,255,255,255],value:&[211,0,0,0,16,1,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_28,constraints:&[],},
Encoding{id:"STB_imm",mnemonic:"STB_imm",syntax:"*(u8 *)({addr_base} + {addr_offset}) = {imm}",mask:&[255,240,0,0,0,0,0,0],value:&[114,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_8,operands:OPERANDS_29,constraints:&[],},
Encoding{id:"STD",mnemonic:"STD",syntax:"*(u64 *)({addr_base} + {addr_offset}) = {src}",mask:&[255,0,0,0,255,255,255,255],value:&[123,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_27,constraints:&[],},
Encoding{id:"STDREL",mnemonic:"STDREL",syntax:"store_release((u64 *)({addr_base} + {addr_offset}), {src})",mask:&[255,0,0,0,255,255,255,255],value:&[219,0,0,0,16,1,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_27,constraints:&[],},
Encoding{id:"STD_imm",mnemonic:"STD_imm",syntax:"*(u64 *)({addr_base} + {addr_offset}) = {imm}",mask:&[255,240,0,0,0,0,0,0],value:&[122,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_8,operands:OPERANDS_29,constraints:&[],},
Encoding{id:"STH",mnemonic:"STH",syntax:"*(u16 *)({addr_base} + {addr_offset}) = {src}",mask:&[255,0,0,0,255,255,255,255],value:&[107,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_27,constraints:&[],},
Encoding{id:"STH32",mnemonic:"STH32",syntax:"*(u16 *)({addr_base} + {addr_offset}) = {src}",mask:&[255,0,0,0,255,255,255,255],value:&[107,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_28,constraints:&[],},
Encoding{id:"STHREL32",mnemonic:"STHREL32",syntax:"store_release((u16 *)({addr_base} + {addr_offset}), {src})",mask:&[255,0,0,0,255,255,255,255],value:&[203,0,0,0,16,1,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_28,constraints:&[],},
Encoding{id:"STH_imm",mnemonic:"STH_imm",syntax:"*(u16 *)({addr_base} + {addr_offset}) = {imm}",mask:&[255,240,0,0,0,0,0,0],value:&[106,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_8,operands:OPERANDS_29,constraints:&[],},
Encoding{id:"STW",mnemonic:"STW",syntax:"*(u32 *)({addr_base} + {addr_offset}) = {src}",mask:&[255,0,0,0,255,255,255,255],value:&[99,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_27,constraints:&[],},
Encoding{id:"STW32",mnemonic:"STW32",syntax:"*(u32 *)({addr_base} + {addr_offset}) = {src}",mask:&[255,0,0,0,255,255,255,255],value:&[99,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_28,constraints:&[],},
Encoding{id:"STWREL32",mnemonic:"STWREL32",syntax:"store_release((u32 *)({addr_base} + {addr_offset}), {src})",mask:&[255,0,0,0,255,255,255,255],value:&[195,0,0,0,16,1,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_28,constraints:&[],},
Encoding{id:"STW_imm",mnemonic:"STW_imm",syntax:"*(u32 *)({addr_base} + {addr_offset}) = {imm}",mask:&[255,240,0,0,0,0,0,0],value:&[98,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_8,operands:OPERANDS_29,constraints:&[],},
Encoding{id:"SUB_ri",mnemonic:"SUB_ri",syntax:"{dst} -= {imm}",mask:&[255,240,255,255,0,0,0,0],value:&[23,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_1,constraints:&[],},
Encoding{id:"SUB_ri_32",mnemonic:"SUB_ri_32",syntax:"{dst} -= {imm}",mask:&[255,240,255,255,0,0,0,0],value:&[20,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_2,constraints:&[],},
Encoding{id:"SUB_rr",mnemonic:"SUB_rr",syntax:"{dst} -= {src}",mask:&[255,0,255,255,255,255,255,255],value:&[31,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"SUB_rr_32",mnemonic:"SUB_rr_32",syntax:"{dst} -= {src}",mask:&[255,0,255,255,255,255,255,255],value:&[28,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_4,constraints:&[],},
Encoding{id:"XADDD",mnemonic:"XADDD",syntax:"lock *(u64 *)({addr_base} + {addr_offset}) += {dst}",mask:&[255,0,0,0,255,255,255,255],value:&[219,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_30,constraints:&[],},
Encoding{id:"XADDW",mnemonic:"XADDW",syntax:"lock *(u32 *)({addr_base} + {addr_offset}) += {dst}",mask:&[255,0,0,0,255,255,255,255],value:&[195,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_30,constraints:&[],},
Encoding{id:"XADDW32",mnemonic:"XADDW32",syntax:"lock *(u32 *)({addr_base} + {addr_offset}) += {dst}",mask:&[255,0,0,0,255,255,255,255],value:&[195,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_31,constraints:&[],},
Encoding{id:"XANDD",mnemonic:"XANDD",syntax:"lock *(u64 *)({addr_base} + {addr_offset}) &= {dst}",mask:&[255,0,0,0,255,255,255,255],value:&[219,0,0,0,80,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_30,constraints:&[],},
Encoding{id:"XANDW32",mnemonic:"XANDW32",syntax:"lock *(u32 *)({addr_base} + {addr_offset}) &= {dst}",mask:&[255,0,0,0,255,255,255,255],value:&[195,0,0,0,80,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_31,constraints:&[],},
Encoding{id:"XCHGD",mnemonic:"XCHGD",syntax:"{dst} = xchg_64({addr_base} + {addr_offset}, {dst})",mask:&[255,0,0,0,255,255,255,255],value:&[219,0,0,0,225,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_30,constraints:&[],},
Encoding{id:"XCHGW32",mnemonic:"XCHGW32",syntax:"{dst} = xchg32_32({addr_base} + {addr_offset}, {dst})",mask:&[255,0,0,0,255,255,255,255],value:&[195,0,0,0,225,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_31,constraints:&[],},
Encoding{id:"XFADDD",mnemonic:"XFADDD",syntax:"{dst} = atomic_fetch_add((u64 *)({addr_base} + {addr_offset}), {dst})",mask:&[255,0,0,0,255,255,255,255],value:&[219,0,0,0,1,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_30,constraints:&[],},
Encoding{id:"XFADDW32",mnemonic:"XFADDW32",syntax:"{dst} = atomic_fetch_add((u32 *)({addr_base} + {addr_offset}), {dst})",mask:&[255,0,0,0,255,255,255,255],value:&[195,0,0,0,1,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_31,constraints:&[],},
Encoding{id:"XFANDD",mnemonic:"XFANDD",syntax:"{dst} = atomic_fetch_and((u64 *)({addr_base} + {addr_offset}), {dst})",mask:&[255,0,0,0,255,255,255,255],value:&[219,0,0,0,81,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_30,constraints:&[],},
Encoding{id:"XFANDW32",mnemonic:"XFANDW32",syntax:"{dst} = atomic_fetch_and((u32 *)({addr_base} + {addr_offset}), {dst})",mask:&[255,0,0,0,255,255,255,255],value:&[195,0,0,0,81,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_31,constraints:&[],},
Encoding{id:"XFORD",mnemonic:"XFORD",syntax:"{dst} = atomic_fetch_or((u64 *)({addr_base} + {addr_offset}), {dst})",mask:&[255,0,0,0,255,255,255,255],value:&[219,0,0,0,65,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_30,constraints:&[],},
Encoding{id:"XFORW32",mnemonic:"XFORW32",syntax:"{dst} = atomic_fetch_or((u32 *)({addr_base} + {addr_offset}), {dst})",mask:&[255,0,0,0,255,255,255,255],value:&[195,0,0,0,65,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_31,constraints:&[],},
Encoding{id:"XFXORD",mnemonic:"XFXORD",syntax:"{dst} = atomic_fetch_xor((u64 *)({addr_base} + {addr_offset}), {dst})",mask:&[255,0,0,0,255,255,255,255],value:&[219,0,0,0,161,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_30,constraints:&[],},
Encoding{id:"XFXORW32",mnemonic:"XFXORW32",syntax:"{dst} = atomic_fetch_xor((u32 *)({addr_base} + {addr_offset}), {dst})",mask:&[255,0,0,0,255,255,255,255],value:&[195,0,0,0,161,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_31,constraints:&[],},
Encoding{id:"XORD",mnemonic:"XORD",syntax:"lock *(u64 *)({addr_base} + {addr_offset}) |= {dst}",mask:&[255,0,0,0,255,255,255,255],value:&[219,0,0,0,64,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_30,constraints:&[],},
Encoding{id:"XORW32",mnemonic:"XORW32",syntax:"lock *(u32 *)({addr_base} + {addr_offset}) |= {dst}",mask:&[255,0,0,0,255,255,255,255],value:&[195,0,0,0,64,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_31,constraints:&[],},
Encoding{id:"XOR_ri",mnemonic:"XOR_ri",syntax:"{dst} ^= {imm}",mask:&[255,240,255,255,0,0,0,0],value:&[167,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_1,constraints:&[],},
Encoding{id:"XOR_ri_32",mnemonic:"XOR_ri_32",syntax:"{dst} ^= {imm}",mask:&[255,240,255,255,0,0,0,0],value:&[164,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_2,constraints:&[],},
Encoding{id:"XOR_rr",mnemonic:"XOR_rr",syntax:"{dst} ^= {src}",mask:&[255,0,255,255,255,255,255,255],value:&[175,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"XOR_rr_32",mnemonic:"XOR_rr_32",syntax:"{dst} ^= {src}",mask:&[255,0,255,255,255,255,255,255],value:&[172,0,0,0,0,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_4,constraints:&[],},
Encoding{id:"XXORD",mnemonic:"XXORD",syntax:"lock *(u64 *)({addr_base} + {addr_offset}) ^= {dst}",mask:&[255,0,0,0,255,255,255,255],value:&[219,0,0,0,160,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_30,constraints:&[],},
Encoding{id:"XXORW32",mnemonic:"XXORW32",syntax:"lock *(u32 *)({addr_base} + {addr_offset}) ^= {dst}",mask:&[255,0,0,0,255,255,255,255],value:&[195,0,0,0,160,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_31,constraints:&[],},
];
pub const MAX_OPERANDS: usize = 4;
static ENCODING_IDS: &[(&str,usize)] = &[
("ADDR_SPACE_CAST",0),
("ADD_ri",1),
("ADD_ri_32",2),
("ADD_rr",3),
("ADD_rr_32",4),
("AND_ri",5),
("AND_ri_32",6),
("AND_rr",7),
("AND_rr_32",8),
("BE16",9),
("BE32",10),
("BE64",11),
("BSWAP16",12),
("BSWAP32",13),
("BSWAP64",14),
("CMPXCHGD",15),
("CMPXCHGW32",16),
("DIV_ri",17),
("DIV_ri_32",18),
("DIV_rr",19),
("DIV_rr_32",20),
("JAL",21),
("JALX",24),
("JAL_KFUNC",23),
("JAL_REL",22),
("JCOND",25),
("JEQ_ri",26),
("JEQ_ri_32",27),
("JEQ_rr",28),
("JEQ_rr_32",29),
("JMP",30),
("JMPL",31),
("JNE_ri",32),
("JNE_ri_32",33),
("JNE_rr",34),
("JNE_rr_32",35),
("JSET_ri",36),
("JSET_ri_32",37),
("JSET_rr",38),
("JSET_rr_32",39),
("JSGE_ri",40),
("JSGE_ri_32",41),
("JSGE_rr",42),
("JSGE_rr_32",43),
("JSGT_ri",44),
("JSGT_ri_32",45),
("JSGT_rr",46),
("JSGT_rr_32",47),
("JSLE_ri",48),
("JSLE_ri_32",49),
("JSLE_rr",50),
("JSLE_rr_32",51),
("JSLT_ri",52),
("JSLT_ri_32",53),
("JSLT_rr",54),
("JSLT_rr_32",55),
("JUGE_ri",56),
("JUGE_ri_32",57),
("JUGE_rr",58),
("JUGE_rr_32",59),
("JUGT_ri",60),
("JUGT_ri_32",61),
("JUGT_rr",62),
("JUGT_rr_32",63),
("JULE_ri",64),
("JULE_ri_32",65),
("JULE_rr",66),
("JULE_rr_32",67),
("JULT_ri",68),
("JULT_ri_32",69),
("JULT_rr",70),
("JULT_rr_32",71),
("JX",72),
("LDB",73),
("LDB32",74),
("LDBACQ32",75),
("LDBSX",76),
("LDD",77),
("LDDACQ",78),
("LDH",79),
("LDH32",80),
("LDHACQ32",81),
("LDHSX",82),
("LDW",83),
("LDW32",84),
("LDWACQ32",85),
("LDWSX",86),
("LD_ABS_B",87),
("LD_ABS_H",88),
("LD_ABS_W",89),
("LD_IND_B",90),
("LD_IND_H",91),
("LD_IND_W",92),
("LD_imm64",93),
("LD_pseudo_0",94),
("LD_pseudo_1",95),
("LD_pseudo_2",96),
("LD_pseudo_3",97),
("LD_pseudo_4",98),
("LD_pseudo_5",99),
("LD_pseudo_6",100),
("LE16",101),
("LE32",102),
("LE64",103),
("MOD_ri",104),
("MOD_ri_32",105),
("MOD_rr",106),
("MOD_rr_32",107),
("MOVSX_rr_16",108),
("MOVSX_rr_32",109),
("MOVSX_rr_32_16",110),
("MOVSX_rr_32_8",111),
("MOVSX_rr_8",112),
("MOV_32_64",113),
("MOV_ri",114),
("MOV_ri_32",115),
("MOV_rr",116),
("MOV_rr_32",117),
("MUL_ri",118),
("MUL_ri_32",119),
("MUL_rr",120),
("MUL_rr_32",121),
("NEG_32",122),
("NEG_64",123),
("NOP",124),
("OR_ri",125),
("OR_ri_32",126),
("OR_rr",127),
("OR_rr_32",128),
("RET",129),
("SDIV_ri",130),
("SDIV_ri_32",131),
("SDIV_rr",132),
("SDIV_rr_32",133),
("SLL_ri",134),
("SLL_ri_32",135),
("SLL_rr",136),
("SLL_rr_32",137),
("SMOD_ri",138),
("SMOD_ri_32",139),
("SMOD_rr",140),
("SMOD_rr_32",141),
("SRA_ri",142),
("SRA_ri_32",143),
("SRA_rr",144),
("SRA_rr_32",145),
("SRL_ri",146),
("SRL_ri_32",147),
("SRL_rr",148),
("SRL_rr_32",149),
("STB",150),
("STB32",151),
("STBREL32",152),
("STB_imm",153),
("STD",154),
("STDREL",155),
("STD_imm",156),
("STH",157),
("STH32",158),
("STHREL32",159),
("STH_imm",160),
("STW",161),
("STW32",162),
("STWREL32",163),
("STW_imm",164),
("SUB_ri",165),
("SUB_ri_32",166),
("SUB_rr",167),
("SUB_rr_32",168),
("XADDD",169),
("XADDW",170),
("XADDW32",171),
("XANDD",172),
("XANDW32",173),
("XCHGD",174),
("XCHGW32",175),
("XFADDD",176),
("XFADDW32",177),
("XFANDD",178),
("XFANDW32",179),
("XFORD",180),
("XFORW32",181),
("XFXORD",182),
("XFXORW32",183),
("XORD",184),
("XORW32",185),
("XOR_ri",186),
("XOR_ri_32",187),
("XOR_rr",188),
("XOR_rr_32",189),
("XXORD",190),
("XXORW32",191),
];
pub static UNSUPPORTED: &[(&str,&str)] = &[
("CORE_LD32","LLVM CO-RE relocation pseudo operation; no standalone machine encoding"),
("CORE_LD64","LLVM CO-RE relocation pseudo operation; no standalone machine encoding"),
("CORE_SHIFT","LLVM CO-RE relocation pseudo operation; no standalone machine encoding"),
("CORE_ST","LLVM CO-RE relocation pseudo operation; no standalone machine encoding"),
];
pub const DISPATCH_BYTE: usize = 0;
static ENCODING_FAULTS: &[EncodingFaultPattern] = &[
];
// (instruction bit, zero child/start, one child/count); u32::MAX marks a leaf.
static DECODE_TREE:&[(u32,u32,u32)]=&[
(3,1,34),
(7,2,17),
(0,3,10),
(4,4,7),
(1,5,6),
(4294967295,0,6),
(4294967295,6,5),
(6,8,9),
(4294967295,11,6),
(4294967295,17,6),
(1,11,14),
(4,12,13),
(4294967295,23,6),
(4294967295,29,6),
(4,15,16),
(4294967295,35,6),
(4294967295,41,7),
(1,18,25),
(4,19,22),
(0,20,21),
(4294967295,48,3),
(4294967295,51,7),
(0,23,24),
(4294967295,58,6),
(4294967295,64,4),
(2,26,31),
(32,27,30),
(40,28,29),
(4294967295,68,5),
(4294967295,73,4),
(4294967295,77,6),
(6,32,33),
(4294967295,83,7),
(4294967295,90,6),
(6,35,52),
(0,36,43),
(5,37,40),
(2,38,39),
(4294967295,96,8),
(4294967295,104,5),
(7,41,42),
(4294967295,109,6),
(4294967295,115,7),
(7,44,47),
(1,45,46),
(4294967295,122,4),
(4294967295,126,5),
(1,48,49),
(4294967295,131,4),
(5,50,51),
(4294967295,135,2),
(4294967295,137,7),
(2,53,60),
(7,54,57),
(1,55,56),
(4294967295,144,4),
(4294967295,148,5),
(32,58,59),
(4294967295,153,8),
(4294967295,161,6),
(4,61,64),
(0,62,63),
(4294967295,167,6),
(4294967295,173,6),
(0,65,66),
(4294967295,179,8),
(4294967295,187,5),
];
static DECODE_CANDIDATES:&[u32]=&[92,89,2,119,126,135,31,37,45,61,164,87,18,131,166,27,57,90,6,147,33,41,153,30,83,84,36,44,60,73,74,26,32,40,56,161,162,1,118,125,134,150,151,5,17,130,146,165,122,143,187,25,86,21,22,23,52,68,101,102,103,105,115,139,129,76,48,64,170,171,173,185,191,75,85,152,163,16,175,177,179,181,183,123,104,114,138,186,65,69,12,13,14,142,49,53,95,97,98,99,93,94,96,100,4,107,141,168,29,20,121,133,59,63,88,110,111,113,117,189,67,71,72,28,58,62,3,19,120,132,167,24,66,70,82,106,140,124,108,109,112,116,188,0,91,77,79,80,154,157,158,156,160,78,81,155,159,169,172,184,190,15,174,176,178,180,182,128,137,145,39,47,55,127,136,144,38,46,54,9,10,11,8,149,35,43,51,7,148,34,42,50,];
static DECODE_ORDER:&[u32]=&[95,97,98,99,124,129,9,10,11,12,13,14,24,72,90,91,92,93,94,96,100,101,102,103,122,123,3,4,7,8,19,20,106,107,108,109,110,111,112,113,116,117,120,121,127,128,132,133,136,137,140,141,144,145,148,149,167,168,188,189,25,30,15,16,28,29,34,35,38,39,42,43,46,47,50,51,54,55,58,59,62,63,66,67,70,71,73,74,75,76,77,78,79,80,81,82,83,84,85,86,150,151,152,154,155,157,158,159,161,162,163,169,170,171,172,173,174,175,176,177,178,179,180,181,182,183,184,185,190,191,21,22,23,31,87,88,89,1,2,5,6,17,18,104,105,114,115,118,119,125,126,130,131,134,135,138,139,142,143,146,147,165,166,186,187,0,26,27,32,33,36,37,40,41,44,45,48,49,52,53,56,57,60,61,64,65,68,69,153,156,160,164,];
static ASSEMBLY_LITERALS:&[u64]=&[36068380042281489,0,0,0,0,1153097426467291136,1152939096792924160,1161928703861588096,4613938097413947400,4613938093655851020,4685996786668535816,3765902091923751180,3506131497302360076,0,0,17609365913600,26414183612416,18040803985731584,17609365917696,164381390696087552,18014402804449280,18014402804449280,18014402804449280,18014402804449312,18014402804449280,18014402804449280,18014402804449280,18014402804449280,18014402804449280,18014402804449280,18014402804449280,18014402804449280,18014402804449296,18014402804449296,18014402804449280,18014402804449280,18014402804449280,18014402804449280,18014402804449280,18014402804449280,18014402804449280,18014402804449280,18014402804449280,18014402804449280,19140302711291904,22535590390042624,343980290823492801,22517998137186304,22729379247325184,344173804802868417,3481282786843721728,3802727212399264961,4057743264269467648,22518000285417728,343962698571384257,238690782399430656,22536144440823936,3481283340894503040,22518554336199040,22536144440823936,3481283340894503040,22518554336199040,0,144109038207488,214473487417856,1153065609350087168,144104743241216,144104760017408,144379621147136,2395904556925440,576495936675512448,72057594037960832,9007199255265408,0,0,576460753385553924,234187180623265796,17592186109956,0,0,0,0,0,131072,0,0,2097160,65536,65536,32,32,32,32,4611967493404098560,4611967493404098560,281474976710656,281474976710656,18031990762672128,5287393092797730881,18031990762672128,18225779619954688,5287446144166662209,18225779619954688,3476779187216351232,8746140289251414081,3476779187216351232,18014400658047232,5287375502692061505,18014400658047232,0,0,342487151815983104,342275772854075648,342485021512204288,342273642550296832,288525045267955976,9367861625618440,4742502516728728337,4742291135619336977,4742506914776156435,4742295533665716499,2436660604880095505,2436449225917139217,274931685371480337,274720306408524049,342484952792735744,342273573830828288,0,0,342520137164816384,342308758202908928,];
const MAX_INSTRUCTION_BYTES:usize=16;
const MAX_SYNTAX_OPERANDS:usize=4;
struct Syntax{pattern:&'static[u8],display:&'static str,parts:&'static[(u32,u32)]}
static SYNTAXES:&[Syntax]=&[
Syntax{pattern:b"\xff\x00=addr_space_cast(\xff\x02,\xff\x01,\xff\x03)",display:"{dst} = addr_space_cast({src}, {dst_as}, {src_as})",parts:&[(0,u32::MAX),(5,24),(2,u32::MAX-1),(1,u32::MAX),(39,41),(3,u32::MAX),(49,50),]},
Syntax{pattern:b"\xff\x00+=\xff\x01",display:"{dst} += {imm}",parts:&[(0,u32::MAX),(5,9),(1,u32::MAX),]},
Syntax{pattern:b"\xff\x00+=\xff\x01",display:"{dst} += {src}",parts:&[(0,u32::MAX),(5,9),(1,u32::MAX),]},
Syntax{pattern:b"\xff\x00&=\xff\x01",display:"{dst} &= {imm}",parts:&[(0,u32::MAX),(5,9),(1,u32::MAX),]},
Syntax{pattern:b"\xff\x00&=\xff\x01",display:"{dst} &= {src}",parts:&[(0,u32::MAX),(5,9),(1,u32::MAX),]},
Syntax{pattern:b"\xff\x00=be16\xff\x00",display:"{dst} = be16 {dst}",parts:&[(0,u32::MAX),(5,13),(0,u32::MAX),]},
Syntax{pattern:b"\xff\x00=be32\xff\x00",display:"{dst} = be32 {dst}",parts:&[(0,u32::MAX),(5,13),(0,u32::MAX),]},
Syntax{pattern:b"\xff\x00=be64\xff\x00",display:"{dst} = be64 {dst}",parts:&[(0,u32::MAX),(5,13),(0,u32::MAX),]},
Syntax{pattern:b"\xff\x00=bswap16\xff\x00",display:"{dst} = bswap16 {dst}",parts:&[(0,u32::MAX),(5,16),(0,u32::MAX),]},
Syntax{pattern:b"\xff\x00=bswap32\xff\x00",display:"{dst} = bswap32 {dst}",parts:&[(0,u32::MAX),(5,16),(0,u32::MAX),]},
Syntax{pattern:b"\xff\x00=bswap64\xff\x00",display:"{dst} = bswap64 {dst}",parts:&[(0,u32::MAX),(5,16),(0,u32::MAX),]},
Syntax{pattern:b"r0=cmpxchg_64(\xff\x00+\xff\x01,r0,\xff\x02)",display:"r0 = cmpxchg_64({addr_base} + {addr_offset}, r0, {new})",parts:&[(0,16),(0,u32::MAX),(27,30),(1,u32::MAX),(43,49),(2,u32::MAX),(54,55),]},
Syntax{pattern:b"w0=cmpxchg32_32(\xff\x00+\xff\x01,w0,\xff\x02)",display:"w0 = cmpxchg32_32({addr_base} + {addr_offset}, w0, {new})",parts:&[(0,18),(0,u32::MAX),(29,32),(1,u32::MAX),(45,51),(2,u32::MAX),(56,57),]},
Syntax{pattern:b"\xff\x00/=\xff\x01",display:"{dst} /= {imm}",parts:&[(0,u32::MAX),(5,9),(1,u32::MAX),]},
Syntax{pattern:b"\xff\x00/=\xff\x01",display:"{dst} /= {src}",parts:&[(0,u32::MAX),(5,9),(1,u32::MAX),]},
Syntax{pattern:b"call\xff\x00",display:"call {BrDst}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"call_rel\xff\x00",display:"call_rel {BrDst}",parts:&[(0,9),(0,u32::MAX),]},
Syntax{pattern:b"call_kfunc\xff\x00",display:"call_kfunc {BrDst}",parts:&[(0,11),(0,u32::MAX),]},
Syntax{pattern:b"callx\xff\x00",display:"callx {BrDst}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"may_goto\xff\x00",display:"may_goto {BrDst}",parts:&[(0,9),(0,u32::MAX),]},
Syntax{pattern:b"if\xff\x01==\xff\x02goto\xff\x00",display:"if {dst} == {imm} goto {BrDst}",parts:&[(0,3),(1,u32::MAX),(8,12),(2,u32::MAX),(17,23),(0,u32::MAX),]},
Syntax{pattern:b"if\xff\x01==\xff\x02goto\xff\x00",display:"if {dst} == {src} goto {BrDst}",parts:&[(0,3),(1,u32::MAX),(8,12),(2,u32::MAX),(17,23),(0,u32::MAX),]},
Syntax{pattern:b"goto\xff\x00",display:"goto {BrDst}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"gotol\xff\x00",display:"gotol {BrDst}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"if\xff\x01!=\xff\x02goto\xff\x00",display:"if {dst} != {imm} goto {BrDst}",parts:&[(0,3),(1,u32::MAX),(8,12),(2,u32::MAX),(17,23),(0,u32::MAX),]},
Syntax{pattern:b"if\xff\x01!=\xff\x02goto\xff\x00",display:"if {dst} != {src} goto {BrDst}",parts:&[(0,3),(1,u32::MAX),(8,12),(2,u32::MAX),(17,23),(0,u32::MAX),]},
Syntax{pattern:b"if\xff\x01&\xff\x02goto\xff\x00",display:"if {dst} & {imm} goto {BrDst}",parts:&[(0,3),(1,u32::MAX),(8,11),(2,u32::MAX),(16,22),(0,u32::MAX),]},
Syntax{pattern:b"if\xff\x01&\xff\x02goto\xff\x00",display:"if {dst} & {src} goto {BrDst}",parts:&[(0,3),(1,u32::MAX),(8,11),(2,u32::MAX),(16,22),(0,u32::MAX),]},
Syntax{pattern:b"if\xff\x01s>=\xff\x02goto\xff\x00",display:"if {dst} s>= {imm} goto {BrDst}",parts:&[(0,3),(1,u32::MAX),(8,13),(2,u32::MAX),(18,24),(0,u32::MAX),]},
Syntax{pattern:b"if\xff\x01s>=\xff\x02goto\xff\x00",display:"if {dst} s>= {src} goto {BrDst}",parts:&[(0,3),(1,u32::MAX),(8,13),(2,u32::MAX),(18,24),(0,u32::MAX),]},
Syntax{pattern:b"if\xff\x01s>\xff\x02goto\xff\x00",display:"if {dst} s> {imm} goto {BrDst}",parts:&[(0,3),(1,u32::MAX),(8,12),(2,u32::MAX),(17,23),(0,u32::MAX),]},
Syntax{pattern:b"if\xff\x01s>\xff\x02goto\xff\x00",display:"if {dst} s> {src} goto {BrDst}",parts:&[(0,3),(1,u32::MAX),(8,12),(2,u32::MAX),(17,23),(0,u32::MAX),]},
Syntax{pattern:b"if\xff\x01s<=\xff\x02goto\xff\x00",display:"if {dst} s<= {imm} goto {BrDst}",parts:&[(0,3),(1,u32::MAX),(8,13),(2,u32::MAX),(18,24),(0,u32::MAX),]},
Syntax{pattern:b"if\xff\x01s<=\xff\x02goto\xff\x00",display:"if {dst} s<= {src} goto {BrDst}",parts:&[(0,3),(1,u32::MAX),(8,13),(2,u32::MAX),(18,24),(0,u32::MAX),]},
Syntax{pattern:b"if\xff\x01s<\xff\x02goto\xff\x00",display:"if {dst} s< {imm} goto {BrDst}",parts:&[(0,3),(1,u32::MAX),(8,12),(2,u32::MAX),(17,23),(0,u32::MAX),]},
Syntax{pattern:b"if\xff\x01s<\xff\x02goto\xff\x00",display:"if {dst} s< {src} goto {BrDst}",parts:&[(0,3),(1,u32::MAX),(8,12),(2,u32::MAX),(17,23),(0,u32::MAX),]},
Syntax{pattern:b"if\xff\x01>=\xff\x02goto\xff\x00",display:"if {dst} >= {imm} goto {BrDst}",parts:&[(0,3),(1,u32::MAX),(8,12),(2,u32::MAX),(17,23),(0,u32::MAX),]},
Syntax{pattern:b"if\xff\x01>=\xff\x02goto\xff\x00",display:"if {dst} >= {src} goto {BrDst}",parts:&[(0,3),(1,u32::MAX),(8,12),(2,u32::MAX),(17,23),(0,u32::MAX),]},
Syntax{pattern:b"if\xff\x01>\xff\x02goto\xff\x00",display:"if {dst} > {imm} goto {BrDst}",parts:&[(0,3),(1,u32::MAX),(8,11),(2,u32::MAX),(16,22),(0,u32::MAX),]},
Syntax{pattern:b"if\xff\x01>\xff\x02goto\xff\x00",display:"if {dst} > {src} goto {BrDst}",parts:&[(0,3),(1,u32::MAX),(8,11),(2,u32::MAX),(16,22),(0,u32::MAX),]},
Syntax{pattern:b"if\xff\x01<=\xff\x02goto\xff\x00",display:"if {dst} <= {imm} goto {BrDst}",parts:&[(0,3),(1,u32::MAX),(8,12),(2,u32::MAX),(17,23),(0,u32::MAX),]},
Syntax{pattern:b"if\xff\x01<=\xff\x02goto\xff\x00",display:"if {dst} <= {src} goto {BrDst}",parts:&[(0,3),(1,u32::MAX),(8,12),(2,u32::MAX),(17,23),(0,u32::MAX),]},
Syntax{pattern:b"if\xff\x01<\xff\x02goto\xff\x00",display:"if {dst} < {imm} goto {BrDst}",parts:&[(0,3),(1,u32::MAX),(8,11),(2,u32::MAX),(16,22),(0,u32::MAX),]},
Syntax{pattern:b"if\xff\x01<\xff\x02goto\xff\x00",display:"if {dst} < {src} goto {BrDst}",parts:&[(0,3),(1,u32::MAX),(8,11),(2,u32::MAX),(16,22),(0,u32::MAX),]},
Syntax{pattern:b"gotox\xff\x00",display:"gotox {dst}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"\xff\x02=*(u8*)(\xff\x00+\xff\x01)",display:"{dst} = *(u8 *)({addr_base} + {addr_offset})",parts:&[(2,u32::MAX),(5,16),(0,u32::MAX),(27,30),(1,u32::MAX),(43,44),]},
Syntax{pattern:b"\xff\x02=load_acquire((u8*)(\xff\x00+\xff\x01))",display:"{dst} = load_acquire((u8 *)({addr_base} + {addr_offset}))",parts:&[(2,u32::MAX),(5,28),(0,u32::MAX),(39,42),(1,u32::MAX),(55,57),]},
Syntax{pattern:b"\xff\x02=*(s8*)(\xff\x00+\xff\x01)",display:"{dst} = *(s8 *)({addr_base} + {addr_offset})",parts:&[(2,u32::MAX),(5,16),(0,u32::MAX),(27,30),(1,u32::MAX),(43,44),]},
Syntax{pattern:b"\xff\x02=*(u64*)(\xff\x00+\xff\x01)",display:"{dst} = *(u64 *)({addr_base} + {addr_offset})",parts:&[(2,u32::MAX),(5,17),(0,u32::MAX),(28,31),(1,u32::MAX),(44,45),]},
Syntax{pattern:b"\xff\x02=load_acquire((u64*)(\xff\x00+\xff\x01))",display:"{dst} = load_acquire((u64 *)({addr_base} + {addr_offset}))",parts:&[(2,u32::MAX),(5,29),(0,u32::MAX),(40,43),(1,u32::MAX),(56,58),]},
Syntax{pattern:b"\xff\x02=*(u16*)(\xff\x00+\xff\x01)",display:"{dst} = *(u16 *)({addr_base} + {addr_offset})",parts:&[(2,u32::MAX),(5,17),(0,u32::MAX),(28,31),(1,u32::MAX),(44,45),]},
Syntax{pattern:b"\xff\x02=load_acquire((u16*)(\xff\x00+\xff\x01))",display:"{dst} = load_acquire((u16 *)({addr_base} + {addr_offset}))",parts:&[(2,u32::MAX),(5,29),(0,u32::MAX),(40,43),(1,u32::MAX),(56,58),]},
Syntax{pattern:b"\xff\x02=*(s16*)(\xff\x00+\xff\x01)",display:"{dst} = *(s16 *)({addr_base} + {addr_offset})",parts:&[(2,u32::MAX),(5,17),(0,u32::MAX),(28,31),(1,u32::MAX),(44,45),]},
Syntax{pattern:b"\xff\x02=*(u32*)(\xff\x00+\xff\x01)",display:"{dst} = *(u32 *)({addr_base} + {addr_offset})",parts:&[(2,u32::MAX),(5,17),(0,u32::MAX),(28,31),(1,u32::MAX),(44,45),]},
Syntax{pattern:b"\xff\x02=load_acquire((u32*)(\xff\x00+\xff\x01))",display:"{dst} = load_acquire((u32 *)({addr_base} + {addr_offset}))",parts:&[(2,u32::MAX),(5,29),(0,u32::MAX),(40,43),(1,u32::MAX),(56,58),]},
Syntax{pattern:b"\xff\x02=*(s32*)(\xff\x00+\xff\x01)",display:"{dst} = *(s32 *)({addr_base} + {addr_offset})",parts:&[(2,u32::MAX),(5,17),(0,u32::MAX),(28,31),(1,u32::MAX),(44,45),]},
Syntax{pattern:b"r0=*(u8*)skb[\xff\x00]",display:"r0 = *(u8 *)skb[{imm}]",parts:&[(0,16),(0,u32::MAX),(21,22),]},
Syntax{pattern:b"r0=*(u16*)skb[\xff\x00]",display:"r0 = *(u16 *)skb[{imm}]",parts:&[(0,17),(0,u32::MAX),(22,23),]},
Syntax{pattern:b"r0=*(u32*)skb[\xff\x00]",display:"r0 = *(u32 *)skb[{imm}]",parts:&[(0,17),(0,u32::MAX),(22,23),]},
Syntax{pattern:b"r0=*(u8*)skb[\xff\x00]",display:"r0 = *(u8 *)skb[{val}]",parts:&[(0,16),(0,u32::MAX),(21,22),]},
Syntax{pattern:b"r0=*(u16*)skb[\xff\x00]",display:"r0 = *(u16 *)skb[{val}]",parts:&[(0,17),(0,u32::MAX),(22,23),]},
Syntax{pattern:b"r0=*(u32*)skb[\xff\x00]",display:"r0 = *(u32 *)skb[{val}]",parts:&[(0,17),(0,u32::MAX),(22,23),]},
Syntax{pattern:b"\xff\x00=\xff\x01ll",display:"{dst} = {imm} ll",parts:&[(0,u32::MAX),(5,8),(1,u32::MAX),(13,16),]},
Syntax{pattern:b"ld_pseudo\xff\x00,0,\xff\x01",display:"ld_pseudo {dst}, 0, {imm}",parts:&[(0,10),(0,u32::MAX),(15,20),(1,u32::MAX),]},
Syntax{pattern:b"ld_pseudo\xff\x00,1,\xff\x01",display:"ld_pseudo {dst}, 1, {imm}",parts:&[(0,10),(0,u32::MAX),(15,20),(1,u32::MAX),]},
Syntax{pattern:b"ld_pseudo\xff\x00,2,\xff\x01",display:"ld_pseudo {dst}, 2, {imm}",parts:&[(0,10),(0,u32::MAX),(15,20),(1,u32::MAX),]},
Syntax{pattern:b"ld_pseudo\xff\x00,3,\xff\x01",display:"ld_pseudo {dst}, 3, {imm}",parts:&[(0,10),(0,u32::MAX),(15,20),(1,u32::MAX),]},
Syntax{pattern:b"ld_pseudo\xff\x00,4,\xff\x01",display:"ld_pseudo {dst}, 4, {imm}",parts:&[(0,10),(0,u32::MAX),(15,20),(1,u32::MAX),]},
Syntax{pattern:b"ld_pseudo\xff\x00,5,\xff\x01",display:"ld_pseudo {dst}, 5, {imm}",parts:&[(0,10),(0,u32::MAX),(15,20),(1,u32::MAX),]},
Syntax{pattern:b"ld_pseudo\xff\x00,6,\xff\x01",display:"ld_pseudo {dst}, 6, {imm}",parts:&[(0,10),(0,u32::MAX),(15,20),(1,u32::MAX),]},
Syntax{pattern:b"\xff\x00=le16\xff\x00",display:"{dst} = le16 {dst}",parts:&[(0,u32::MAX),(5,13),(0,u32::MAX),]},
Syntax{pattern:b"\xff\x00=le32\xff\x00",display:"{dst} = le32 {dst}",parts:&[(0,u32::MAX),(5,13),(0,u32::MAX),]},
Syntax{pattern:b"\xff\x00=le64\xff\x00",display:"{dst} = le64 {dst}",parts:&[(0,u32::MAX),(5,13),(0,u32::MAX),]},
Syntax{pattern:b"\xff\x00%=\xff\x01",display:"{dst} %= {imm}",parts:&[(0,u32::MAX),(5,9),(1,u32::MAX),]},
Syntax{pattern:b"\xff\x00%=\xff\x01",display:"{dst} %= {src}",parts:&[(0,u32::MAX),(5,9),(1,u32::MAX),]},
Syntax{pattern:b"\xff\x00=(s16)\xff\x01",display:"{dst} = (s16){src}",parts:&[(0,u32::MAX),(5,13),(1,u32::MAX),]},
Syntax{pattern:b"\xff\x00=(s32)\xff\x01",display:"{dst} = (s32){src}",parts:&[(0,u32::MAX),(5,13),(1,u32::MAX),]},
Syntax{pattern:b"\xff\x00=(s8)\xff\x01",display:"{dst} = (s8){src}",parts:&[(0,u32::MAX),(5,12),(1,u32::MAX),]},
Syntax{pattern:b"\xff\x00=\xff\x01",display:"{dst} = {src}",parts:&[(0,u32::MAX),(5,8),(1,u32::MAX),]},
Syntax{pattern:b"\xff\x00=\xff\x01",display:"{dst} = {imm}",parts:&[(0,u32::MAX),(5,8),(1,u32::MAX),]},
Syntax{pattern:b"\xff\x00*=\xff\x01",display:"{dst} *= {imm}",parts:&[(0,u32::MAX),(5,9),(1,u32::MAX),]},
Syntax{pattern:b"\xff\x00*=\xff\x01",display:"{dst} *= {src}",parts:&[(0,u32::MAX),(5,9),(1,u32::MAX),]},
Syntax{pattern:b"\xff\x00=-\xff\x00",display:"{dst} = -{dst}",parts:&[(0,u32::MAX),(5,9),(0,u32::MAX),]},
Syntax{pattern:b"nop",display:"nop",parts:&[(0,3),]},
Syntax{pattern:b"\xff\x00|=\xff\x01",display:"{dst} |= {imm}",parts:&[(0,u32::MAX),(5,9),(1,u32::MAX),]},
Syntax{pattern:b"\xff\x00|=\xff\x01",display:"{dst} |= {src}",parts:&[(0,u32::MAX),(5,9),(1,u32::MAX),]},
Syntax{pattern:b"exit",display:"exit",parts:&[(0,4),]},
Syntax{pattern:b"\xff\x00s/=\xff\x01",display:"{dst} s/= {imm}",parts:&[(0,u32::MAX),(5,10),(1,u32::MAX),]},
Syntax{pattern:b"\xff\x00s/=\xff\x01",display:"{dst} s/= {src}",parts:&[(0,u32::MAX),(5,10),(1,u32::MAX),]},
Syntax{pattern:b"\xff\x00<<=\xff\x01",display:"{dst} <<= {imm}",parts:&[(0,u32::MAX),(5,10),(1,u32::MAX),]},
Syntax{pattern:b"\xff\x00<<=\xff\x01",display:"{dst} <<= {src}",parts:&[(0,u32::MAX),(5,10),(1,u32::MAX),]},
Syntax{pattern:b"\xff\x00s%=\xff\x01",display:"{dst} s%= {imm}",parts:&[(0,u32::MAX),(5,10),(1,u32::MAX),]},
Syntax{pattern:b"\xff\x00s%=\xff\x01",display:"{dst} s%= {src}",parts:&[(0,u32::MAX),(5,10),(1,u32::MAX),]},
Syntax{pattern:b"\xff\x00s>>=\xff\x01",display:"{dst} s>>= {imm}",parts:&[(0,u32::MAX),(5,11),(1,u32::MAX),]},
Syntax{pattern:b"\xff\x00s>>=\xff\x01",display:"{dst} s>>= {src}",parts:&[(0,u32::MAX),(5,11),(1,u32::MAX),]},
Syntax{pattern:b"\xff\x00>>=\xff\x01",display:"{dst} >>= {imm}",parts:&[(0,u32::MAX),(5,10),(1,u32::MAX),]},
Syntax{pattern:b"\xff\x00>>=\xff\x01",display:"{dst} >>= {src}",parts:&[(0,u32::MAX),(5,10),(1,u32::MAX),]},
Syntax{pattern:b"*(u8*)(\xff\x00+\xff\x01)=\xff\x02",display:"*(u8 *)({addr_base} + {addr_offset}) = {src}",parts:&[(0,8),(0,u32::MAX),(19,22),(1,u32::MAX),(35,39),(2,u32::MAX),]},
Syntax{pattern:b"store_release((u8*)(\xff\x00+\xff\x01),\xff\x02)",display:"store_release((u8 *)({addr_base} + {addr_offset}), {src})",parts:&[(0,21),(0,u32::MAX),(32,35),(1,u32::MAX),(48,51),(2,u32::MAX),(56,57),]},
Syntax{pattern:b"*(u8*)(\xff\x00+\xff\x01)=\xff\x02",display:"*(u8 *)({addr_base} + {addr_offset}) = {imm}",parts:&[(0,8),(0,u32::MAX),(19,22),(1,u32::MAX),(35,39),(2,u32::MAX),]},
Syntax{pattern:b"*(u64*)(\xff\x00+\xff\x01)=\xff\x02",display:"*(u64 *)({addr_base} + {addr_offset}) = {src}",parts:&[(0,9),(0,u32::MAX),(20,23),(1,u32::MAX),(36,40),(2,u32::MAX),]},
Syntax{pattern:b"store_release((u64*)(\xff\x00+\xff\x01),\xff\x02)",display:"store_release((u64 *)({addr_base} + {addr_offset}), {src})",parts:&[(0,22),(0,u32::MAX),(33,36),(1,u32::MAX),(49,52),(2,u32::MAX),(57,58),]},
Syntax{pattern:b"*(u64*)(\xff\x00+\xff\x01)=\xff\x02",display:"*(u64 *)({addr_base} + {addr_offset}) = {imm}",parts:&[(0,9),(0,u32::MAX),(20,23),(1,u32::MAX),(36,40),(2,u32::MAX),]},
Syntax{pattern:b"*(u16*)(\xff\x00+\xff\x01)=\xff\x02",display:"*(u16 *)({addr_base} + {addr_offset}) = {src}",parts:&[(0,9),(0,u32::MAX),(20,23),(1,u32::MAX),(36,40),(2,u32::MAX),]},
Syntax{pattern:b"store_release((u16*)(\xff\x00+\xff\x01),\xff\x02)",display:"store_release((u16 *)({addr_base} + {addr_offset}), {src})",parts:&[(0,22),(0,u32::MAX),(33,36),(1,u32::MAX),(49,52),(2,u32::MAX),(57,58),]},
Syntax{pattern:b"*(u16*)(\xff\x00+\xff\x01)=\xff\x02",display:"*(u16 *)({addr_base} + {addr_offset}) = {imm}",parts:&[(0,9),(0,u32::MAX),(20,23),(1,u32::MAX),(36,40),(2,u32::MAX),]},
Syntax{pattern:b"*(u32*)(\xff\x00+\xff\x01)=\xff\x02",display:"*(u32 *)({addr_base} + {addr_offset}) = {src}",parts:&[(0,9),(0,u32::MAX),(20,23),(1,u32::MAX),(36,40),(2,u32::MAX),]},
Syntax{pattern:b"store_release((u32*)(\xff\x00+\xff\x01),\xff\x02)",display:"store_release((u32 *)({addr_base} + {addr_offset}), {src})",parts:&[(0,22),(0,u32::MAX),(33,36),(1,u32::MAX),(49,52),(2,u32::MAX),(57,58),]},
Syntax{pattern:b"*(u32*)(\xff\x00+\xff\x01)=\xff\x02",display:"*(u32 *)({addr_base} + {addr_offset}) = {imm}",parts:&[(0,9),(0,u32::MAX),(20,23),(1,u32::MAX),(36,40),(2,u32::MAX),]},
Syntax{pattern:b"\xff\x00-=\xff\x01",display:"{dst} -= {imm}",parts:&[(0,u32::MAX),(5,9),(1,u32::MAX),]},
Syntax{pattern:b"\xff\x00-=\xff\x01",display:"{dst} -= {src}",parts:&[(0,u32::MAX),(5,9),(1,u32::MAX),]},
Syntax{pattern:b"lock*(u64*)(\xff\x00+\xff\x01)+=\xff\x02",display:"lock *(u64 *)({addr_base} + {addr_offset}) += {dst}",parts:&[(0,14),(0,u32::MAX),(25,28),(1,u32::MAX),(41,46),(2,u32::MAX),]},
Syntax{pattern:b"lock*(u32*)(\xff\x00+\xff\x01)+=\xff\x02",display:"lock *(u32 *)({addr_base} + {addr_offset}) += {dst}",parts:&[(0,14),(0,u32::MAX),(25,28),(1,u32::MAX),(41,46),(2,u32::MAX),]},
Syntax{pattern:b"lock*(u64*)(\xff\x00+\xff\x01)&=\xff\x02",display:"lock *(u64 *)({addr_base} + {addr_offset}) &= {dst}",parts:&[(0,14),(0,u32::MAX),(25,28),(1,u32::MAX),(41,46),(2,u32::MAX),]},
Syntax{pattern:b"lock*(u32*)(\xff\x00+\xff\x01)&=\xff\x02",display:"lock *(u32 *)({addr_base} + {addr_offset}) &= {dst}",parts:&[(0,14),(0,u32::MAX),(25,28),(1,u32::MAX),(41,46),(2,u32::MAX),]},
Syntax{pattern:b"\xff\x02=xchg_64(\xff\x00+\xff\x01,\xff\x02)",display:"{dst} = xchg_64({addr_base} + {addr_offset}, {dst})",parts:&[(2,u32::MAX),(5,16),(0,u32::MAX),(27,30),(1,u32::MAX),(43,45),(2,u32::MAX),(50,51),]},
Syntax{pattern:b"\xff\x02=xchg32_32(\xff\x00+\xff\x01,\xff\x02)",display:"{dst} = xchg32_32({addr_base} + {addr_offset}, {dst})",parts:&[(2,u32::MAX),(5,18),(0,u32::MAX),(29,32),(1,u32::MAX),(45,47),(2,u32::MAX),(52,53),]},
Syntax{pattern:b"\xff\x02=atomic_fetch_add((u64*)(\xff\x00+\xff\x01),\xff\x02)",display:"{dst} = atomic_fetch_add((u64 *)({addr_base} + {addr_offset}), {dst})",parts:&[(2,u32::MAX),(5,33),(0,u32::MAX),(44,47),(1,u32::MAX),(60,63),(2,u32::MAX),(68,69),]},
Syntax{pattern:b"\xff\x02=atomic_fetch_add((u32*)(\xff\x00+\xff\x01),\xff\x02)",display:"{dst} = atomic_fetch_add((u32 *)({addr_base} + {addr_offset}), {dst})",parts:&[(2,u32::MAX),(5,33),(0,u32::MAX),(44,47),(1,u32::MAX),(60,63),(2,u32::MAX),(68,69),]},
Syntax{pattern:b"\xff\x02=atomic_fetch_and((u64*)(\xff\x00+\xff\x01),\xff\x02)",display:"{dst} = atomic_fetch_and((u64 *)({addr_base} + {addr_offset}), {dst})",parts:&[(2,u32::MAX),(5,33),(0,u32::MAX),(44,47),(1,u32::MAX),(60,63),(2,u32::MAX),(68,69),]},
Syntax{pattern:b"\xff\x02=atomic_fetch_and((u32*)(\xff\x00+\xff\x01),\xff\x02)",display:"{dst} = atomic_fetch_and((u32 *)({addr_base} + {addr_offset}), {dst})",parts:&[(2,u32::MAX),(5,33),(0,u32::MAX),(44,47),(1,u32::MAX),(60,63),(2,u32::MAX),(68,69),]},
Syntax{pattern:b"\xff\x02=atomic_fetch_or((u64*)(\xff\x00+\xff\x01),\xff\x02)",display:"{dst} = atomic_fetch_or((u64 *)({addr_base} + {addr_offset}), {dst})",parts:&[(2,u32::MAX),(5,32),(0,u32::MAX),(43,46),(1,u32::MAX),(59,62),(2,u32::MAX),(67,68),]},
Syntax{pattern:b"\xff\x02=atomic_fetch_or((u32*)(\xff\x00+\xff\x01),\xff\x02)",display:"{dst} = atomic_fetch_or((u32 *)({addr_base} + {addr_offset}), {dst})",parts:&[(2,u32::MAX),(5,32),(0,u32::MAX),(43,46),(1,u32::MAX),(59,62),(2,u32::MAX),(67,68),]},
Syntax{pattern:b"\xff\x02=atomic_fetch_xor((u64*)(\xff\x00+\xff\x01),\xff\x02)",display:"{dst} = atomic_fetch_xor((u64 *)({addr_base} + {addr_offset}), {dst})",parts:&[(2,u32::MAX),(5,33),(0,u32::MAX),(44,47),(1,u32::MAX),(60,63),(2,u32::MAX),(68,69),]},
Syntax{pattern:b"\xff\x02=atomic_fetch_xor((u32*)(\xff\x00+\xff\x01),\xff\x02)",display:"{dst} = atomic_fetch_xor((u32 *)({addr_base} + {addr_offset}), {dst})",parts:&[(2,u32::MAX),(5,33),(0,u32::MAX),(44,47),(1,u32::MAX),(60,63),(2,u32::MAX),(68,69),]},
Syntax{pattern:b"lock*(u64*)(\xff\x00+\xff\x01)|=\xff\x02",display:"lock *(u64 *)({addr_base} + {addr_offset}) |= {dst}",parts:&[(0,14),(0,u32::MAX),(25,28),(1,u32::MAX),(41,46),(2,u32::MAX),]},
Syntax{pattern:b"lock*(u32*)(\xff\x00+\xff\x01)|=\xff\x02",display:"lock *(u32 *)({addr_base} + {addr_offset}) |= {dst}",parts:&[(0,14),(0,u32::MAX),(25,28),(1,u32::MAX),(41,46),(2,u32::MAX),]},
Syntax{pattern:b"\xff\x00^=\xff\x01",display:"{dst} ^= {imm}",parts:&[(0,u32::MAX),(5,9),(1,u32::MAX),]},
Syntax{pattern:b"\xff\x00^=\xff\x01",display:"{dst} ^= {src}",parts:&[(0,u32::MAX),(5,9),(1,u32::MAX),]},
Syntax{pattern:b"lock*(u64*)(\xff\x00+\xff\x01)^=\xff\x02",display:"lock *(u64 *)({addr_base} + {addr_offset}) ^= {dst}",parts:&[(0,14),(0,u32::MAX),(25,28),(1,u32::MAX),(41,46),(2,u32::MAX),]},
Syntax{pattern:b"lock*(u32*)(\xff\x00+\xff\x01)^=\xff\x02",display:"lock *(u32 *)({addr_base} + {addr_offset}) ^= {dst}",parts:&[(0,14),(0,u32::MAX),(25,28),(1,u32::MAX),(41,46),(2,u32::MAX),]},
];
static SYNTAX_INDEX:&[u32]=&[0,1,1,2,2,3,3,4,4,5,6,7,8,9,10,11,12,13,13,14,14,15,16,17,18,19,20,20,21,21,22,23,24,24,25,25,26,26,27,27,28,28,29,29,30,30,31,31,32,32,33,33,34,34,35,35,36,36,37,37,38,38,39,39,40,40,41,41,42,42,43,43,44,45,45,46,47,48,49,50,50,51,52,53,53,54,55,56,57,58,59,60,61,62,63,64,65,66,67,68,69,70,71,72,73,73,74,74,75,76,75,77,77,78,79,79,78,78,80,80,81,81,82,82,83,84,84,85,85,86,87,87,88,88,89,89,90,90,91,91,92,92,93,93,94,94,95,95,96,96,97,97,98,99,100,101,102,103,103,104,105,106,106,107,108,109,109,110,110,111,112,112,113,114,115,116,117,118,119,120,121,122,123,124,125,126,127,127,128,128,129,130,];
static MNEMONICS: &[(&str,&[u32],&[u32])] = &[
("*(u16",&[157,158,160,],&[]),
("*(u32",&[161,162,164,],&[]),
("*(u64",&[154,156,],&[]),
("*(u8",&[150,151,153,],&[]),
("call",&[21,],&[]),
("call_kfunc",&[23,],&[]),
("call_rel",&[22,],&[]),
("callx",&[24,],&[]),
("exit",&[129,],&[]),
("goto",&[30,],&[]),
("gotol",&[31,],&[]),
("gotox",&[72,],&[]),
("if",&[26,27,28,29,32,33,34,35,36,37,38,39,40,41,42,43,44,45,46,47,48,49,50,51,52,53,54,55,56,57,58,59,60,61,62,63,64,65,66,67,68,69,70,71,],&[]),
("ld_pseudo",&[94,95,96,97,98,99,100,],&[]),
("lock",&[169,170,171,172,173,184,185,190,191,],&[]),
("may_goto",&[25,],&[]),
("nop",&[124,],&[]),
("r0",&[15,87,88,89,90,91,92,],&[]),
("store_release((u16",&[159,],&[]),
("store_release((u32",&[163,],&[]),
("store_release((u64",&[155,],&[]),
("store_release((u8",&[152,],&[]),
("w0",&[16,],&[]),
];
static DYNAMIC_MNEMONICS:&[u32]=&[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,17,18,19,20,73,74,75,76,77,78,79,80,81,82,83,84,85,86,93,101,102,103,104,105,106,107,108,109,110,111,112,113,114,115,116,117,118,119,120,121,122,123,125,126,127,128,130,131,132,133,134,135,136,137,138,139,140,141,142,143,144,145,146,147,148,149,165,166,167,168,174,175,176,177,178,179,180,181,182,183,186,187,188,189,];
static DYNAMIC_MNEMONICS_SHORTEST:&[u32]=&[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,17,18,19,20,73,74,75,76,77,78,79,80,81,82,83,84,85,86,101,102,103,104,105,106,107,108,109,110,111,112,113,114,115,116,117,118,119,120,121,122,123,125,126,127,128,130,131,132,133,134,135,136,137,138,139,140,141,142,143,144,145,146,147,148,149,165,166,167,168,174,175,176,177,178,179,180,181,182,183,186,187,188,189,93,];
pub static FEATURE_SETS: &[(&str,&[&str])] = &[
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
