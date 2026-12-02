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
Domain{min:0,max:7,step:1,exact:true},
Domain{min:0,max:63,step:1,exact:true},
Domain{min:0,max:3,step:1,exact:true},
Domain{min:0,max:31,step:1,exact:true},
Domain{min:0,max:1,step:1,exact:true},
Domain{min:0,max:65535,step:1,exact:true},
Domain{min:0,max:1023,step:1,exact:true},
];
static OPERAND_NAMES:&[&[(&str,u64)]]=&[
&[],
&[("r0",0),("r1",1),("r2",2),("r3",3),("r4",4),("r5",5),("r6",6),("r7",7),],
];
static COMMA_NAMES:&[&[&str]]=&[
&[],
&["R0, ","R1, ","R2, ","R3, ","R4, ","R5, ","R6, ","R7, ",],
];
static REGISTER_NAMES_0:&[&str]=&["R0","R1","R2","R3","R4","R5","R6","R7",];
static FEATURES_0:&[&str]=&["tricore-pcp",];
static OPERANDS_0:&[Operand]=&[Operand{name:"R0305",kind:"register",class:"R0305",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:3,domain_index:0},Operand{name:"R0608",kind:"register",class:"R0608",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:6,value:0,width:2},BitSlice{instruction:8,value:2,width:1},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:3,domain_index:0},];
static OPERANDS_1:&[Operand]=&[Operand{name:"pcp_op0005",kind:"immediate",class:"pcp_op0005",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:6},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:6,domain_index:1},Operand{name:"R0608",kind:"register",class:"R0608",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:6,value:0,width:2},BitSlice{instruction:8,value:2,width:1},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:3,domain_index:0},];
static OPERANDS_2:&[Operand]=&[Operand{name:"pcp_op0203",kind:"immediate",class:"pcp_op0203",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:2,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:2},Operand{name:"pcp_op0506",kind:"immediate",class:"pcp_op0506",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:5,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:2},];
static OPERANDS_3:&[Operand]=&[Operand{name:"pcp_op0004",kind:"immediate",class:"pcp_op0004",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:5},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:3},Operand{name:"R0608",kind:"register",class:"R0608",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:6,value:0,width:2},BitSlice{instruction:8,value:2,width:1},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:3,domain_index:0},];
static OPERANDS_4:&[Operand]=&[Operand{name:"pcp_op0204",kind:"immediate",class:"pcp_op0204",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:2,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:0},Operand{name:"pcp_op0506",kind:"immediate",class:"pcp_op0506",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:5,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:2},];
static OPERANDS_5:&[Operand]=&[Operand{name:"pcp_op0000",kind:"immediate",class:"pcp_op0000",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:1},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:1,domain_index:4},Operand{name:"pcp_op0101",kind:"immediate",class:"pcp_op0101",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:1,value:0,width:1},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:1,domain_index:4},Operand{name:"pcp_op0202",kind:"immediate",class:"pcp_op0202",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:2,value:0,width:1},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:1,domain_index:4},Operand{name:"pcp_op0303",kind:"immediate",class:"pcp_op0303",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:3,value:0,width:1},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:1,domain_index:4},];
static OPERANDS_6:&[Operand]=&[Operand{name:"pcp_op0707",kind:"immediate",class:"pcp_op0707",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:7,value:0,width:1},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:1,domain_index:4},Operand{name:"pcp_op0808",kind:"immediate",class:"pcp_op0808",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:1},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:1,domain_index:4},Operand{name:"pcp_op0909",kind:"immediate",class:"pcp_op0909",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:9,value:0,width:1},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:1,domain_index:4},Operand{name:"pcp_op1010",kind:"immediate",class:"pcp_op1010",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:10,value:0,width:1},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:1,domain_index:4},];
static OPERANDS_7:&[Operand]=&[Operand{name:"imm6pc",kind:"displacement",class:"imm6pc",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:32,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:6},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:6,domain_index:1},];
static OPERANDS_8:&[Operand]=&[Operand{name:"pcp_op1631",kind:"immediate",class:"pcp_op1631",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:5},];
static OPERANDS_9:&[Operand]=&[Operand{name:"R0305",kind:"register",class:"R0305",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:3,domain_index:0},];
static OPERANDS_10:&[Operand]=&[Operand{name:"imm10pc",kind:"displacement",class:"imm10pc",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:32,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:8},BitSlice{instruction:8,value:8,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:10,domain_index:6},];
static OPERANDS_11:&[Operand]=&[Operand{name:"R0608",kind:"register",class:"R0608",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:6,value:0,width:2},BitSlice{instruction:8,value:2,width:1},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:3,domain_index:0},Operand{name:"pcp_op1631",kind:"immediate",class:"pcp_op1631",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:5},];
pub const ARCHITECTURE: &str = "tricore-pcp";
pub static ENCODINGS: &[Encoding] = &[
Encoding{id:"pcp_L8753_0",mnemonic:"add",syntax:"add {R0608}, {R0305}, cc_UC",mask:&[7,254],value:&[0,96],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8753_1",mnemonic:"add",syntax:"add {R0608}, {R0305}, cc_Z",mask:&[7,254],value:&[1,96],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8753_2",mnemonic:"add",syntax:"add {R0608}, {R0305}, cc_NZ",mask:&[7,254],value:&[2,96],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8753_3",mnemonic:"add",syntax:"add {R0608}, {R0305}, cc_V",mask:&[7,254],value:&[3,96],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8753_4",mnemonic:"add",syntax:"add {R0608}, {R0305}, cc_ULT",mask:&[7,254],value:&[4,96],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8753_5",mnemonic:"add",syntax:"add {R0608}, {R0305}, cc_UGT",mask:&[7,254],value:&[5,96],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8753_6",mnemonic:"add",syntax:"add {R0608}, {R0305}, cc_SLT",mask:&[7,254],value:&[6,96],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8753_7",mnemonic:"add",syntax:"add {R0608}, {R0305}, cc_SGT",mask:&[7,254],value:&[7,96],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8763_0",mnemonic:"add.f",syntax:"add.f {R0608}, [{R0305}], 8",mask:&[7,254],value:&[0,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8763_1",mnemonic:"add.f",syntax:"add.f {R0608}, [{R0305}], 16",mask:&[7,254],value:&[1,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8763_2",mnemonic:"add.f",syntax:"add.f {R0608}, [{R0305}], 32",mask:&[7,254],value:&[2,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8773_0",mnemonic:"add.i",syntax:"add.i {R0608}, #{pcp_op0005}",mask:&[0,254],value:&[0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pcp_L8782_0",mnemonic:"add.pi",syntax:"add.pi {R0608}, [#{pcp_op0005}]",mask:&[0,254],value:&[0,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pcp_L8792_0",mnemonic:"and",syntax:"and {R0608}, {R0305}, cc_UC",mask:&[7,254],value:&[0,106],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8792_1",mnemonic:"and",syntax:"and {R0608}, {R0305}, cc_Z",mask:&[7,254],value:&[1,106],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8792_2",mnemonic:"and",syntax:"and {R0608}, {R0305}, cc_NZ",mask:&[7,254],value:&[2,106],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8792_3",mnemonic:"and",syntax:"and {R0608}, {R0305}, cc_V",mask:&[7,254],value:&[3,106],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8792_4",mnemonic:"and",syntax:"and {R0608}, {R0305}, cc_ULT",mask:&[7,254],value:&[4,106],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8792_5",mnemonic:"and",syntax:"and {R0608}, {R0305}, cc_UGT",mask:&[7,254],value:&[5,106],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8792_6",mnemonic:"and",syntax:"and {R0608}, {R0305}, cc_SLT",mask:&[7,254],value:&[6,106],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8792_7",mnemonic:"and",syntax:"and {R0608}, {R0305}, cc_SGT",mask:&[7,254],value:&[7,106],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8802_0",mnemonic:"and.f",syntax:"and.f {R0608}, [{R0305}], 8",mask:&[7,254],value:&[0,42],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8802_1",mnemonic:"and.f",syntax:"and.f {R0608}, [{R0305}], 16",mask:&[7,254],value:&[1,42],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8802_2",mnemonic:"and.f",syntax:"and.f {R0608}, [{R0305}], 32",mask:&[7,254],value:&[2,42],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8812_0",mnemonic:"and.pi",syntax:"and.pi {R0608}, [#{pcp_op0005}]",mask:&[0,254],value:&[0,74],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pcp_L8822_0",mnemonic:"bcopy",syntax:"bcopy R5, R4, {pcp_op0506}, {pcp_op0203}",mask:&[147,255],value:&[0,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pcp_L8822_1",mnemonic:"bcopy",syntax:"bcopy R5, R4+, {pcp_op0506}, {pcp_op0203}",mask:&[147,255],value:&[128,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pcp_L8822_2",mnemonic:"bcopy",syntax:"bcopy R5, R4-, {pcp_op0506}, {pcp_op0203}",mask:&[147,255],value:&[0,25],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pcp_L8822_3",mnemonic:"bcopy",syntax:"bcopy R5+, R4, {pcp_op0506}, {pcp_op0203}",mask:&[147,255],value:&[0,26],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pcp_L8822_4",mnemonic:"bcopy",syntax:"bcopy R5+, R4+, {pcp_op0506}, {pcp_op0203}",mask:&[147,255],value:&[128,26],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pcp_L8822_5",mnemonic:"bcopy",syntax:"bcopy R5+, R4-, {pcp_op0506}, {pcp_op0203}",mask:&[147,255],value:&[0,27],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pcp_L8822_6",mnemonic:"bcopy",syntax:"bcopy R5-, R4, {pcp_op0506}, {pcp_op0203}",mask:&[147,255],value:&[0,28],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pcp_L8822_7",mnemonic:"bcopy",syntax:"bcopy R5-, R4+, {pcp_op0506}, {pcp_op0203}",mask:&[147,255],value:&[128,28],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pcp_L8822_8",mnemonic:"bcopy",syntax:"bcopy R5-, R4-, {pcp_op0506}, {pcp_op0203}",mask:&[147,255],value:&[0,29],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pcp_L8829_0",mnemonic:"chkb",syntax:"chkb {R0608}, #{pcp_op0004}, SET",mask:&[32,254],value:&[32,156],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pcp_L8829_1",mnemonic:"chkb",syntax:"chkb {R0608}, #{pcp_op0004}, CLR",mask:&[32,254],value:&[0,156],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pcp_L8837_0",mnemonic:"clr",syntax:"clr {R0608}, #{pcp_op0004}",mask:&[32,254],value:&[0,150],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pcp_L8845_0",mnemonic:"clr.f",syntax:"clr.f [{R0608}], #{pcp_op0004}, 8",mask:&[32,254],value:&[0,176],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pcp_L8845_1",mnemonic:"clr.f",syntax:"clr.f [{R0608}], #{pcp_op0004}, 16",mask:&[32,254],value:&[32,176],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pcp_L8845_2",mnemonic:"clr.f",syntax:"clr.f [{R0608}], #{pcp_op0004}, 32",mask:&[32,254],value:&[0,178],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pcp_L8867_0",mnemonic:"comp",syntax:"comp {R0608}, {R0305}, cc_UC",mask:&[7,254],value:&[0,100],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8867_1",mnemonic:"comp",syntax:"comp {R0608}, {R0305}, cc_Z",mask:&[7,254],value:&[1,100],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8867_2",mnemonic:"comp",syntax:"comp {R0608}, {R0305}, cc_NZ",mask:&[7,254],value:&[2,100],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8867_3",mnemonic:"comp",syntax:"comp {R0608}, {R0305}, cc_V",mask:&[7,254],value:&[3,100],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8867_4",mnemonic:"comp",syntax:"comp {R0608}, {R0305}, cc_ULT",mask:&[7,254],value:&[4,100],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8867_5",mnemonic:"comp",syntax:"comp {R0608}, {R0305}, cc_UGT",mask:&[7,254],value:&[5,100],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8867_6",mnemonic:"comp",syntax:"comp {R0608}, {R0305}, cc_SLT",mask:&[7,254],value:&[6,100],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8867_7",mnemonic:"comp",syntax:"comp {R0608}, {R0305}, cc_SGT",mask:&[7,254],value:&[7,100],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8876_0",mnemonic:"comp.f",syntax:"comp.f {R0608}, [{R0305}], 8",mask:&[7,254],value:&[0,36],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8876_1",mnemonic:"comp.f",syntax:"comp.f {R0608}, [{R0305}], 16",mask:&[7,254],value:&[1,36],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8876_2",mnemonic:"comp.f",syntax:"comp.f {R0608}, [{R0305}], 32",mask:&[7,254],value:&[2,36],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8885_0",mnemonic:"comp.i",syntax:"comp.i {R0608}, #{pcp_op0005}",mask:&[0,254],value:&[0,132],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pcp_L8893_0",mnemonic:"comp.pi",syntax:"comp.pi {R0608}, [#{pcp_op0005}]",mask:&[0,254],value:&[0,68],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pcp_L8902_0",mnemonic:"copy",syntax:"copy R5, R4, {pcp_op0506}, {pcp_op0204}, 8",mask:&[131,255],value:&[0,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pcp_L8902_1",mnemonic:"copy",syntax:"copy R5, R4, {pcp_op0506}, {pcp_op0204}, 16",mask:&[131,255],value:&[1,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pcp_L8902_2",mnemonic:"copy",syntax:"copy R5, R4, {pcp_op0506}, {pcp_op0204}, 32",mask:&[131,255],value:&[2,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pcp_L8902_3",mnemonic:"copy",syntax:"copy R5, R4+, {pcp_op0506}, {pcp_op0204}, 8",mask:&[131,255],value:&[128,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pcp_L8902_4",mnemonic:"copy",syntax:"copy R5, R4+, {pcp_op0506}, {pcp_op0204}, 16",mask:&[131,255],value:&[129,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pcp_L8902_5",mnemonic:"copy",syntax:"copy R5, R4+, {pcp_op0506}, {pcp_op0204}, 32",mask:&[131,255],value:&[130,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pcp_L8902_6",mnemonic:"copy",syntax:"copy R5, R4-, {pcp_op0506}, {pcp_op0204}, 8",mask:&[131,255],value:&[0,9],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pcp_L8902_7",mnemonic:"copy",syntax:"copy R5, R4-, {pcp_op0506}, {pcp_op0204}, 16",mask:&[131,255],value:&[1,9],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pcp_L8902_8",mnemonic:"copy",syntax:"copy R5, R4-, {pcp_op0506}, {pcp_op0204}, 32",mask:&[131,255],value:&[2,9],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pcp_L8902_9",mnemonic:"copy",syntax:"copy R5+, R4, {pcp_op0506}, {pcp_op0204}, 8",mask:&[131,255],value:&[0,10],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pcp_L8902_10",mnemonic:"copy",syntax:"copy R5+, R4, {pcp_op0506}, {pcp_op0204}, 16",mask:&[131,255],value:&[1,10],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pcp_L8902_11",mnemonic:"copy",syntax:"copy R5+, R4, {pcp_op0506}, {pcp_op0204}, 32",mask:&[131,255],value:&[2,10],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pcp_L8902_12",mnemonic:"copy",syntax:"copy R5+, R4+, {pcp_op0506}, {pcp_op0204}, 8",mask:&[131,255],value:&[128,10],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pcp_L8902_13",mnemonic:"copy",syntax:"copy R5+, R4+, {pcp_op0506}, {pcp_op0204}, 16",mask:&[131,255],value:&[129,10],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pcp_L8902_14",mnemonic:"copy",syntax:"copy R5+, R4+, {pcp_op0506}, {pcp_op0204}, 32",mask:&[131,255],value:&[130,10],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pcp_L8902_15",mnemonic:"copy",syntax:"copy R5+, R4-, {pcp_op0506}, {pcp_op0204}, 8",mask:&[131,255],value:&[0,11],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pcp_L8902_16",mnemonic:"copy",syntax:"copy R5+, R4-, {pcp_op0506}, {pcp_op0204}, 16",mask:&[131,255],value:&[1,11],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pcp_L8902_17",mnemonic:"copy",syntax:"copy R5+, R4-, {pcp_op0506}, {pcp_op0204}, 32",mask:&[131,255],value:&[2,11],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pcp_L8902_18",mnemonic:"copy",syntax:"copy R5-, R4, {pcp_op0506}, {pcp_op0204}, 8",mask:&[131,255],value:&[0,12],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pcp_L8902_19",mnemonic:"copy",syntax:"copy R5-, R4, {pcp_op0506}, {pcp_op0204}, 16",mask:&[131,255],value:&[1,12],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pcp_L8902_20",mnemonic:"copy",syntax:"copy R5-, R4, {pcp_op0506}, {pcp_op0204}, 32",mask:&[131,255],value:&[2,12],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pcp_L8902_21",mnemonic:"copy",syntax:"copy R5-, R4+, {pcp_op0506}, {pcp_op0204}, 8",mask:&[131,255],value:&[128,12],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pcp_L8902_22",mnemonic:"copy",syntax:"copy R5-, R4+, {pcp_op0506}, {pcp_op0204}, 16",mask:&[131,255],value:&[129,12],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pcp_L8902_23",mnemonic:"copy",syntax:"copy R5-, R4+, {pcp_op0506}, {pcp_op0204}, 32",mask:&[131,255],value:&[130,12],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pcp_L8902_24",mnemonic:"copy",syntax:"copy R5-, R4-, {pcp_op0506}, {pcp_op0204}, 8",mask:&[131,255],value:&[0,13],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pcp_L8902_25",mnemonic:"copy",syntax:"copy R5-, R4-, {pcp_op0506}, {pcp_op0204}, 16",mask:&[131,255],value:&[1,13],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pcp_L8902_26",mnemonic:"copy",syntax:"copy R5-, R4-, {pcp_op0506}, {pcp_op0204}, 32",mask:&[131,255],value:&[2,13],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pcp_L8911_0",mnemonic:"debug",syntax:"debug {pcp_op0303}, {pcp_op0202}, {pcp_op0101}, {pcp_op0000}, cc_UC",mask:&[240,255],value:&[0,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pcp_L8911_1",mnemonic:"debug",syntax:"debug {pcp_op0303}, {pcp_op0202}, {pcp_op0101}, {pcp_op0000}, cc_Z",mask:&[240,255],value:&[64,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pcp_L8911_2",mnemonic:"debug",syntax:"debug {pcp_op0303}, {pcp_op0202}, {pcp_op0101}, {pcp_op0000}, cc_NZ",mask:&[240,255],value:&[128,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pcp_L8911_3",mnemonic:"debug",syntax:"debug {pcp_op0303}, {pcp_op0202}, {pcp_op0101}, {pcp_op0000}, cc_V",mask:&[240,255],value:&[192,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pcp_L8911_4",mnemonic:"debug",syntax:"debug {pcp_op0303}, {pcp_op0202}, {pcp_op0101}, {pcp_op0000}, cc_ULT",mask:&[240,255],value:&[0,253],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pcp_L8911_5",mnemonic:"debug",syntax:"debug {pcp_op0303}, {pcp_op0202}, {pcp_op0101}, {pcp_op0000}, cc_UGT",mask:&[240,255],value:&[64,253],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pcp_L8911_6",mnemonic:"debug",syntax:"debug {pcp_op0303}, {pcp_op0202}, {pcp_op0101}, {pcp_op0000}, cc_SLT",mask:&[240,255],value:&[128,253],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pcp_L8911_7",mnemonic:"debug",syntax:"debug {pcp_op0303}, {pcp_op0202}, {pcp_op0101}, {pcp_op0000}, cc_SGT",mask:&[240,255],value:&[192,253],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pcp_L8911_8",mnemonic:"debug",syntax:"debug {pcp_op0303}, {pcp_op0202}, {pcp_op0101}, {pcp_op0000}, cc_N",mask:&[240,255],value:&[0,254],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pcp_L8911_9",mnemonic:"debug",syntax:"debug {pcp_op0303}, {pcp_op0202}, {pcp_op0101}, {pcp_op0000}, cc_NN",mask:&[240,255],value:&[64,254],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pcp_L8911_10",mnemonic:"debug",syntax:"debug {pcp_op0303}, {pcp_op0202}, {pcp_op0101}, {pcp_op0000}, cc_NV",mask:&[240,255],value:&[128,254],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pcp_L8911_11",mnemonic:"debug",syntax:"debug {pcp_op0303}, {pcp_op0202}, {pcp_op0101}, {pcp_op0000}, cc_UGE",mask:&[240,255],value:&[192,254],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pcp_L8911_12",mnemonic:"debug",syntax:"debug {pcp_op0303}, {pcp_op0202}, {pcp_op0101}, {pcp_op0000}, cc_SGE",mask:&[240,255],value:&[0,255],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pcp_L8911_13",mnemonic:"debug",syntax:"debug {pcp_op0303}, {pcp_op0202}, {pcp_op0101}, {pcp_op0000}, cc_SLE",mask:&[240,255],value:&[64,255],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pcp_L8911_14",mnemonic:"debug",syntax:"debug {pcp_op0303}, {pcp_op0202}, {pcp_op0101}, {pcp_op0000}, cc_CNZ",mask:&[240,255],value:&[128,255],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pcp_L8911_15",mnemonic:"debug",syntax:"debug {pcp_op0303}, {pcp_op0202}, {pcp_op0101}, {pcp_op0000}, cc_CNN",mask:&[240,255],value:&[192,255],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pcp_L8920_0",mnemonic:"dinit",syntax:"dinit <R0>, {R0608}, {R0305}",mask:&[7,254],value:&[0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8930_0",mnemonic:"dstep",syntax:"dstep <R0>, {R0608}, {R0305}",mask:&[7,254],value:&[0,194],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8942_0",mnemonic:"exit",syntax:"exit {pcp_op1010}, {pcp_op0707}, {pcp_op0909}, {pcp_op0808}, cc_UC",mask:&[127,248],value:&[0,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"pcp_L8942_1",mnemonic:"exit",syntax:"exit {pcp_op1010}, {pcp_op0707}, {pcp_op0909}, {pcp_op0808}, cc_Z",mask:&[127,248],value:&[1,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"pcp_L8942_2",mnemonic:"exit",syntax:"exit {pcp_op1010}, {pcp_op0707}, {pcp_op0909}, {pcp_op0808}, cc_NZ",mask:&[127,248],value:&[2,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"pcp_L8942_3",mnemonic:"exit",syntax:"exit {pcp_op1010}, {pcp_op0707}, {pcp_op0909}, {pcp_op0808}, cc_V",mask:&[127,248],value:&[3,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"pcp_L8942_4",mnemonic:"exit",syntax:"exit {pcp_op1010}, {pcp_op0707}, {pcp_op0909}, {pcp_op0808}, cc_ULT",mask:&[127,248],value:&[4,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"pcp_L8942_5",mnemonic:"exit",syntax:"exit {pcp_op1010}, {pcp_op0707}, {pcp_op0909}, {pcp_op0808}, cc_UGT",mask:&[127,248],value:&[5,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"pcp_L8942_6",mnemonic:"exit",syntax:"exit {pcp_op1010}, {pcp_op0707}, {pcp_op0909}, {pcp_op0808}, cc_SLT",mask:&[127,248],value:&[6,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"pcp_L8942_7",mnemonic:"exit",syntax:"exit {pcp_op1010}, {pcp_op0707}, {pcp_op0909}, {pcp_op0808}, cc_SGT",mask:&[127,248],value:&[7,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"pcp_L8942_8",mnemonic:"exit",syntax:"exit {pcp_op1010}, {pcp_op0707}, {pcp_op0909}, {pcp_op0808}, cc_N",mask:&[127,248],value:&[8,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"pcp_L8942_9",mnemonic:"exit",syntax:"exit {pcp_op1010}, {pcp_op0707}, {pcp_op0909}, {pcp_op0808}, cc_NN",mask:&[127,248],value:&[9,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"pcp_L8942_10",mnemonic:"exit",syntax:"exit {pcp_op1010}, {pcp_op0707}, {pcp_op0909}, {pcp_op0808}, cc_NV",mask:&[127,248],value:&[10,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"pcp_L8942_11",mnemonic:"exit",syntax:"exit {pcp_op1010}, {pcp_op0707}, {pcp_op0909}, {pcp_op0808}, cc_UGE",mask:&[127,248],value:&[11,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"pcp_L8942_12",mnemonic:"exit",syntax:"exit {pcp_op1010}, {pcp_op0707}, {pcp_op0909}, {pcp_op0808}, cc_SGE",mask:&[127,248],value:&[12,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"pcp_L8942_13",mnemonic:"exit",syntax:"exit {pcp_op1010}, {pcp_op0707}, {pcp_op0909}, {pcp_op0808}, cc_SLE",mask:&[127,248],value:&[13,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"pcp_L8942_14",mnemonic:"exit",syntax:"exit {pcp_op1010}, {pcp_op0707}, {pcp_op0909}, {pcp_op0808}, cc_CNZ",mask:&[127,248],value:&[14,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"pcp_L8942_15",mnemonic:"exit",syntax:"exit {pcp_op1010}, {pcp_op0707}, {pcp_op0909}, {pcp_op0808}, cc_CNN",mask:&[127,248],value:&[15,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"pcp_L8949_0",mnemonic:"inb",syntax:"inb {R0608}, {R0305}, cc_UC",mask:&[7,254],value:&[0,122],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8949_1",mnemonic:"inb",syntax:"inb {R0608}, {R0305}, cc_Z",mask:&[7,254],value:&[1,122],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8949_2",mnemonic:"inb",syntax:"inb {R0608}, {R0305}, cc_NZ",mask:&[7,254],value:&[2,122],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8949_3",mnemonic:"inb",syntax:"inb {R0608}, {R0305}, cc_V",mask:&[7,254],value:&[3,122],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8949_4",mnemonic:"inb",syntax:"inb {R0608}, {R0305}, cc_ULT",mask:&[7,254],value:&[4,122],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8949_5",mnemonic:"inb",syntax:"inb {R0608}, {R0305}, cc_UGT",mask:&[7,254],value:&[5,122],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8949_6",mnemonic:"inb",syntax:"inb {R0608}, {R0305}, cc_SLT",mask:&[7,254],value:&[6,122],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8949_7",mnemonic:"inb",syntax:"inb {R0608}, {R0305}, cc_SGT",mask:&[7,254],value:&[7,122],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L8958_0",mnemonic:"inb.i",syntax:"inb.i {R0608}, #{pcp_op0004}",mask:&[32,254],value:&[0,154],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pcp_L8969_0",mnemonic:"jc",syntax:"jc {imm6pc}, cc_UC",mask:&[192,255],value:&[0,228],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"pcp_L8969_1",mnemonic:"jc",syntax:"jc {imm6pc}, cc_Z",mask:&[192,255],value:&[64,228],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"pcp_L8969_2",mnemonic:"jc",syntax:"jc {imm6pc}, cc_NZ",mask:&[192,255],value:&[128,228],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"pcp_L8969_3",mnemonic:"jc",syntax:"jc {imm6pc}, cc_V",mask:&[192,255],value:&[192,228],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"pcp_L8969_4",mnemonic:"jc",syntax:"jc {imm6pc}, cc_ULT",mask:&[192,255],value:&[0,229],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"pcp_L8969_5",mnemonic:"jc",syntax:"jc {imm6pc}, cc_UGT",mask:&[192,255],value:&[64,229],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"pcp_L8969_6",mnemonic:"jc",syntax:"jc {imm6pc}, cc_SLT",mask:&[192,255],value:&[128,229],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"pcp_L8969_7",mnemonic:"jc",syntax:"jc {imm6pc}, cc_SGT",mask:&[192,255],value:&[192,229],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"pcp_L8969_8",mnemonic:"jc",syntax:"jc {imm6pc}, cc_N",mask:&[192,255],value:&[0,230],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"pcp_L8969_9",mnemonic:"jc",syntax:"jc {imm6pc}, cc_NN",mask:&[192,255],value:&[64,230],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"pcp_L8969_10",mnemonic:"jc",syntax:"jc {imm6pc}, cc_NV",mask:&[192,255],value:&[128,230],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"pcp_L8969_11",mnemonic:"jc",syntax:"jc {imm6pc}, cc_UGE",mask:&[192,255],value:&[192,230],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"pcp_L8969_12",mnemonic:"jc",syntax:"jc {imm6pc}, cc_SGE",mask:&[192,255],value:&[0,231],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"pcp_L8969_13",mnemonic:"jc",syntax:"jc {imm6pc}, cc_SLE",mask:&[192,255],value:&[64,231],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"pcp_L8969_14",mnemonic:"jc",syntax:"jc {imm6pc}, cc_CNZ",mask:&[192,255],value:&[128,231],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"pcp_L8969_15",mnemonic:"jc",syntax:"jc {imm6pc}, cc_CNN",mask:&[192,255],value:&[192,231],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"pcp_L8978_0",mnemonic:"jc.a",syntax:"jc.a {pcp_op1631}, cc_UC",mask:&[255,255,0,0],value:&[0,232,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pcp_L8978_1",mnemonic:"jc.a",syntax:"jc.a {pcp_op1631}, cc_Z",mask:&[255,255,0,0],value:&[64,232,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pcp_L8978_2",mnemonic:"jc.a",syntax:"jc.a {pcp_op1631}, cc_NZ",mask:&[255,255,0,0],value:&[128,232,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pcp_L8978_3",mnemonic:"jc.a",syntax:"jc.a {pcp_op1631}, cc_V",mask:&[255,255,0,0],value:&[192,232,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pcp_L8978_4",mnemonic:"jc.a",syntax:"jc.a {pcp_op1631}, cc_ULT",mask:&[255,255,0,0],value:&[0,233,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pcp_L8978_5",mnemonic:"jc.a",syntax:"jc.a {pcp_op1631}, cc_UGT",mask:&[255,255,0,0],value:&[64,233,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pcp_L8978_6",mnemonic:"jc.a",syntax:"jc.a {pcp_op1631}, cc_SLT",mask:&[255,255,0,0],value:&[128,233,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pcp_L8978_7",mnemonic:"jc.a",syntax:"jc.a {pcp_op1631}, cc_SGT",mask:&[255,255,0,0],value:&[192,233,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pcp_L8978_8",mnemonic:"jc.a",syntax:"jc.a {pcp_op1631}, cc_N",mask:&[255,255,0,0],value:&[0,234,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pcp_L8978_9",mnemonic:"jc.a",syntax:"jc.a {pcp_op1631}, cc_NN",mask:&[255,255,0,0],value:&[64,234,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pcp_L8978_10",mnemonic:"jc.a",syntax:"jc.a {pcp_op1631}, cc_NV",mask:&[255,255,0,0],value:&[128,234,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pcp_L8978_11",mnemonic:"jc.a",syntax:"jc.a {pcp_op1631}, cc_UGE",mask:&[255,255,0,0],value:&[192,234,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pcp_L8978_12",mnemonic:"jc.a",syntax:"jc.a {pcp_op1631}, cc_SGE",mask:&[255,255,0,0],value:&[0,235,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pcp_L8978_13",mnemonic:"jc.a",syntax:"jc.a {pcp_op1631}, cc_SLE",mask:&[255,255,0,0],value:&[64,235,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pcp_L8978_14",mnemonic:"jc.a",syntax:"jc.a {pcp_op1631}, cc_CNZ",mask:&[255,255,0,0],value:&[128,235,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pcp_L8978_15",mnemonic:"jc.a",syntax:"jc.a {pcp_op1631}, cc_CNN",mask:&[255,255,0,0],value:&[192,235,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pcp_L8987_0",mnemonic:"jc.i",syntax:"jc.i [{R0305}], cc_UC",mask:&[199,255],value:&[0,240],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pcp_L8987_1",mnemonic:"jc.i",syntax:"jc.i [{R0305}], cc_Z",mask:&[199,255],value:&[64,240],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pcp_L8987_2",mnemonic:"jc.i",syntax:"jc.i [{R0305}], cc_NZ",mask:&[199,255],value:&[128,240],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pcp_L8987_3",mnemonic:"jc.i",syntax:"jc.i [{R0305}], cc_V",mask:&[199,255],value:&[192,240],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pcp_L8987_4",mnemonic:"jc.i",syntax:"jc.i [{R0305}], cc_ULT",mask:&[199,255],value:&[0,241],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pcp_L8987_5",mnemonic:"jc.i",syntax:"jc.i [{R0305}], cc_UGT",mask:&[199,255],value:&[64,241],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pcp_L8987_6",mnemonic:"jc.i",syntax:"jc.i [{R0305}], cc_SLT",mask:&[199,255],value:&[128,241],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pcp_L8987_7",mnemonic:"jc.i",syntax:"jc.i [{R0305}], cc_SGT",mask:&[199,255],value:&[192,241],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pcp_L8987_8",mnemonic:"jc.i",syntax:"jc.i [{R0305}], cc_N",mask:&[199,255],value:&[0,242],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pcp_L8987_9",mnemonic:"jc.i",syntax:"jc.i [{R0305}], cc_NN",mask:&[199,255],value:&[64,242],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pcp_L8987_10",mnemonic:"jc.i",syntax:"jc.i [{R0305}], cc_NV",mask:&[199,255],value:&[128,242],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pcp_L8987_11",mnemonic:"jc.i",syntax:"jc.i [{R0305}], cc_UGE",mask:&[199,255],value:&[192,242],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pcp_L8987_12",mnemonic:"jc.i",syntax:"jc.i [{R0305}], cc_SGE",mask:&[199,255],value:&[0,243],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pcp_L8987_13",mnemonic:"jc.i",syntax:"jc.i [{R0305}], cc_SLE",mask:&[199,255],value:&[64,243],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pcp_L8987_14",mnemonic:"jc.i",syntax:"jc.i [{R0305}], cc_CNZ",mask:&[199,255],value:&[128,243],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pcp_L8987_15",mnemonic:"jc.i",syntax:"jc.i [{R0305}], cc_CNN",mask:&[199,255],value:&[192,243],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pcp_L8997_0",mnemonic:"jc.ia",syntax:"jc.ia [{R0305}], cc_UC",mask:&[199,255],value:&[0,244],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pcp_L8997_1",mnemonic:"jc.ia",syntax:"jc.ia [{R0305}], cc_Z",mask:&[199,255],value:&[64,244],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pcp_L8997_2",mnemonic:"jc.ia",syntax:"jc.ia [{R0305}], cc_NZ",mask:&[199,255],value:&[128,244],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pcp_L8997_3",mnemonic:"jc.ia",syntax:"jc.ia [{R0305}], cc_V",mask:&[199,255],value:&[192,244],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pcp_L8997_4",mnemonic:"jc.ia",syntax:"jc.ia [{R0305}], cc_ULT",mask:&[199,255],value:&[0,245],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pcp_L8997_5",mnemonic:"jc.ia",syntax:"jc.ia [{R0305}], cc_UGT",mask:&[199,255],value:&[64,245],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pcp_L8997_6",mnemonic:"jc.ia",syntax:"jc.ia [{R0305}], cc_SLT",mask:&[199,255],value:&[128,245],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pcp_L8997_7",mnemonic:"jc.ia",syntax:"jc.ia [{R0305}], cc_SGT",mask:&[199,255],value:&[192,245],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pcp_L8997_8",mnemonic:"jc.ia",syntax:"jc.ia [{R0305}], cc_N",mask:&[199,255],value:&[0,246],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pcp_L8997_9",mnemonic:"jc.ia",syntax:"jc.ia [{R0305}], cc_NN",mask:&[199,255],value:&[64,246],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pcp_L8997_10",mnemonic:"jc.ia",syntax:"jc.ia [{R0305}], cc_NV",mask:&[199,255],value:&[128,246],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pcp_L8997_11",mnemonic:"jc.ia",syntax:"jc.ia [{R0305}], cc_UGE",mask:&[199,255],value:&[192,246],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pcp_L8997_12",mnemonic:"jc.ia",syntax:"jc.ia [{R0305}], cc_SGE",mask:&[199,255],value:&[0,247],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pcp_L8997_13",mnemonic:"jc.ia",syntax:"jc.ia [{R0305}], cc_SLE",mask:&[199,255],value:&[64,247],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pcp_L8997_14",mnemonic:"jc.ia",syntax:"jc.ia [{R0305}], cc_CNZ",mask:&[199,255],value:&[128,247],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pcp_L8997_15",mnemonic:"jc.ia",syntax:"jc.ia [{R0305}], cc_CNN",mask:&[199,255],value:&[192,247],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pcp_L9007_0",mnemonic:"jl",syntax:"jl {imm10pc}",mask:&[0,252],value:&[0,224],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"pcp_L9015_0",mnemonic:"ld.f",syntax:"ld.f {R0608}, [{R0305}], 8",mask:&[7,254],value:&[0,50],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9015_1",mnemonic:"ld.f",syntax:"ld.f {R0608}, [{R0305}], 16",mask:&[7,254],value:&[1,50],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9015_2",mnemonic:"ld.f",syntax:"ld.f {R0608}, [{R0305}], 32",mask:&[7,254],value:&[2,50],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9025_0",mnemonic:"ld.i",syntax:"ld.i {R0608}, #{pcp_op0005}",mask:&[0,254],value:&[0,152],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pcp_L9035_0",mnemonic:"ld.if",syntax:"ld.if [{R0608}], #{pcp_op0004}, 8",mask:&[32,254],value:&[0,180],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pcp_L9035_1",mnemonic:"ld.if",syntax:"ld.if [{R0608}], #{pcp_op0004}, 16",mask:&[32,254],value:&[32,180],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pcp_L9035_2",mnemonic:"ld.if",syntax:"ld.if [{R0608}], #{pcp_op0004}, 32",mask:&[32,254],value:&[0,182],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pcp_L9045_0",mnemonic:"ld.p",syntax:"ld.p {R0608}, [{R0305}], cc_UC",mask:&[7,254],value:&[0,114],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9045_1",mnemonic:"ld.p",syntax:"ld.p {R0608}, [{R0305}], cc_Z",mask:&[7,254],value:&[1,114],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9045_2",mnemonic:"ld.p",syntax:"ld.p {R0608}, [{R0305}], cc_NZ",mask:&[7,254],value:&[2,114],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9045_3",mnemonic:"ld.p",syntax:"ld.p {R0608}, [{R0305}], cc_V",mask:&[7,254],value:&[3,114],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9045_4",mnemonic:"ld.p",syntax:"ld.p {R0608}, [{R0305}], cc_ULT",mask:&[7,254],value:&[4,114],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9045_5",mnemonic:"ld.p",syntax:"ld.p {R0608}, [{R0305}], cc_UGT",mask:&[7,254],value:&[5,114],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9045_6",mnemonic:"ld.p",syntax:"ld.p {R0608}, [{R0305}], cc_SLT",mask:&[7,254],value:&[6,114],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9045_7",mnemonic:"ld.p",syntax:"ld.p {R0608}, [{R0305}], cc_SGT",mask:&[7,254],value:&[7,114],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9057_0",mnemonic:"ld.pi",syntax:"ld.pi {R0608}, [#{pcp_op0005}]",mask:&[0,254],value:&[0,82],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pcp_L9067_0",mnemonic:"ldl.il",syntax:"ldl.il {R0608}, #{pcp_op1631}",mask:&[63,254,0,0],value:&[0,146,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_11,constraints:&[],},
Encoding{id:"pcp_L9078_0",mnemonic:"ldl.iu",syntax:"ldl.iu {R0608}, #{pcp_op1631}",mask:&[63,254,0,0],value:&[0,144,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_11,constraints:&[],},
Encoding{id:"pcp_L9089_0",mnemonic:"mclr.pi",syntax:"mclr.pi {R0608}, [#{pcp_op0005}]",mask:&[0,254],value:&[0,72],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pcp_L9101_0",mnemonic:"minit",syntax:"minit <R0>, {R0608}, {R0305}",mask:&[7,254],value:&[0,196],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9110_0",mnemonic:"mov",syntax:"mov {R0608}, {R0305}, cc_UC",mask:&[7,254],value:&[0,120],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9110_1",mnemonic:"mov",syntax:"mov {R0608}, {R0305}, cc_Z",mask:&[7,254],value:&[1,120],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9110_2",mnemonic:"mov",syntax:"mov {R0608}, {R0305}, cc_NZ",mask:&[7,254],value:&[2,120],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9110_3",mnemonic:"mov",syntax:"mov {R0608}, {R0305}, cc_V",mask:&[7,254],value:&[3,120],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9110_4",mnemonic:"mov",syntax:"mov {R0608}, {R0305}, cc_ULT",mask:&[7,254],value:&[4,120],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9110_5",mnemonic:"mov",syntax:"mov {R0608}, {R0305}, cc_UGT",mask:&[7,254],value:&[5,120],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9110_6",mnemonic:"mov",syntax:"mov {R0608}, {R0305}, cc_SLT",mask:&[7,254],value:&[6,120],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9110_7",mnemonic:"mov",syntax:"mov {R0608}, {R0305}, cc_SGT",mask:&[7,254],value:&[7,120],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9121_0",mnemonic:"mset.pi",syntax:"mset.pi {R0608}, [#{pcp_op0005}]",mask:&[0,254],value:&[0,76],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pcp_L9133_0",mnemonic:"mstep.l",syntax:"mstep.l {R0608}, {R0305}",mask:&[7,254],value:&[0,198],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9140_0",mnemonic:"mstep.u",syntax:"mstep.u {R0608}, {R0305}",mask:&[7,254],value:&[0,200],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9147_0",mnemonic:"neg",syntax:"neg {R0608}, {R0305}, cc_UC",mask:&[7,254],value:&[0,102],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9147_1",mnemonic:"neg",syntax:"neg {R0608}, {R0305}, cc_Z",mask:&[7,254],value:&[1,102],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9147_2",mnemonic:"neg",syntax:"neg {R0608}, {R0305}, cc_NZ",mask:&[7,254],value:&[2,102],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9147_3",mnemonic:"neg",syntax:"neg {R0608}, {R0305}, cc_V",mask:&[7,254],value:&[3,102],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9147_4",mnemonic:"neg",syntax:"neg {R0608}, {R0305}, cc_ULT",mask:&[7,254],value:&[4,102],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9147_5",mnemonic:"neg",syntax:"neg {R0608}, {R0305}, cc_UGT",mask:&[7,254],value:&[5,102],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9147_6",mnemonic:"neg",syntax:"neg {R0608}, {R0305}, cc_SLT",mask:&[7,254],value:&[6,102],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9147_7",mnemonic:"neg",syntax:"neg {R0608}, {R0305}, cc_SGT",mask:&[7,254],value:&[7,102],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9161_0",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pcp_L9170_0",mnemonic:"not",syntax:"not {R0608}, {R0305}, cc_UC",mask:&[7,254],value:&[0,104],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9170_1",mnemonic:"not",syntax:"not {R0608}, {R0305}, cc_Z",mask:&[7,254],value:&[1,104],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9170_2",mnemonic:"not",syntax:"not {R0608}, {R0305}, cc_NZ",mask:&[7,254],value:&[2,104],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9170_3",mnemonic:"not",syntax:"not {R0608}, {R0305}, cc_V",mask:&[7,254],value:&[3,104],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9170_4",mnemonic:"not",syntax:"not {R0608}, {R0305}, cc_ULT",mask:&[7,254],value:&[4,104],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9170_5",mnemonic:"not",syntax:"not {R0608}, {R0305}, cc_UGT",mask:&[7,254],value:&[5,104],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9170_6",mnemonic:"not",syntax:"not {R0608}, {R0305}, cc_SLT",mask:&[7,254],value:&[6,104],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9170_7",mnemonic:"not",syntax:"not {R0608}, {R0305}, cc_SGT",mask:&[7,254],value:&[7,104],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9181_0",mnemonic:"or",syntax:"or {R0608}, {R0305}, cc_UC",mask:&[7,254],value:&[0,110],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9181_1",mnemonic:"or",syntax:"or {R0608}, {R0305}, cc_Z",mask:&[7,254],value:&[1,110],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9181_2",mnemonic:"or",syntax:"or {R0608}, {R0305}, cc_NZ",mask:&[7,254],value:&[2,110],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9181_3",mnemonic:"or",syntax:"or {R0608}, {R0305}, cc_V",mask:&[7,254],value:&[3,110],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9181_4",mnemonic:"or",syntax:"or {R0608}, {R0305}, cc_ULT",mask:&[7,254],value:&[4,110],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9181_5",mnemonic:"or",syntax:"or {R0608}, {R0305}, cc_UGT",mask:&[7,254],value:&[5,110],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9181_6",mnemonic:"or",syntax:"or {R0608}, {R0305}, cc_SLT",mask:&[7,254],value:&[6,110],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9181_7",mnemonic:"or",syntax:"or {R0608}, {R0305}, cc_SGT",mask:&[7,254],value:&[7,110],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9192_0",mnemonic:"or.f",syntax:"or.f {R0608}, [{R0305}], 8",mask:&[7,254],value:&[0,46],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9192_1",mnemonic:"or.f",syntax:"or.f {R0608}, [{R0305}], 16",mask:&[7,254],value:&[1,46],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9192_2",mnemonic:"or.f",syntax:"or.f {R0608}, [{R0305}], 32",mask:&[7,254],value:&[2,46],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9202_0",mnemonic:"or.pi",syntax:"or.pi {R0608}, [#{pcp_op0005}]",mask:&[0,254],value:&[0,78],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pcp_L9212_0",mnemonic:"pri",syntax:"pri {R0608}, {R0305}, cc_UC",mask:&[7,254],value:&[0,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9212_1",mnemonic:"pri",syntax:"pri {R0608}, {R0305}, cc_Z",mask:&[7,254],value:&[1,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9212_2",mnemonic:"pri",syntax:"pri {R0608}, {R0305}, cc_NZ",mask:&[7,254],value:&[2,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9212_3",mnemonic:"pri",syntax:"pri {R0608}, {R0305}, cc_V",mask:&[7,254],value:&[3,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9212_4",mnemonic:"pri",syntax:"pri {R0608}, {R0305}, cc_ULT",mask:&[7,254],value:&[4,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9212_5",mnemonic:"pri",syntax:"pri {R0608}, {R0305}, cc_UGT",mask:&[7,254],value:&[5,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9212_6",mnemonic:"pri",syntax:"pri {R0608}, {R0305}, cc_SLT",mask:&[7,254],value:&[6,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9212_7",mnemonic:"pri",syntax:"pri {R0608}, {R0305}, cc_SGT",mask:&[7,254],value:&[7,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9232_0",mnemonic:"rl",syntax:"rl {R0608}, #{pcp_op0004}",mask:&[32,254],value:&[0,142],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pcp_L9247_0",mnemonic:"rr",syntax:"rr {R0608}, #{pcp_op0004}",mask:&[32,254],value:&[0,140],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pcp_L9261_0",mnemonic:"set",syntax:"set {R0608}, #{pcp_op0004}",mask:&[32,254],value:&[0,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pcp_L9269_0",mnemonic:"set.f",syntax:"set.f [{R0608}], #{pcp_op0004}, 8",mask:&[32,254],value:&[0,172],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pcp_L9269_1",mnemonic:"set.f",syntax:"set.f [{R0608}], #{pcp_op0004}, 16",mask:&[32,254],value:&[32,172],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pcp_L9269_2",mnemonic:"set.f",syntax:"set.f [{R0608}], #{pcp_op0004}, 32",mask:&[32,254],value:&[0,174],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pcp_L9278_0",mnemonic:"shl",syntax:"shl {R0608}, #{pcp_op0004}",mask:&[32,254],value:&[0,138],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pcp_L9289_0",mnemonic:"shr",syntax:"shr {R0608}, #{pcp_op0004}",mask:&[32,254],value:&[0,136],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pcp_L9299_0",mnemonic:"st.f",syntax:"st.f {R0608}, [{R0305}], 8",mask:&[7,254],value:&[0,52],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9299_1",mnemonic:"st.f",syntax:"st.f {R0608}, [{R0305}], 16",mask:&[7,254],value:&[1,52],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9299_2",mnemonic:"st.f",syntax:"st.f {R0608}, [{R0305}], 32",mask:&[7,254],value:&[2,52],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9307_0",mnemonic:"st.if",syntax:"st.if [{R0608}], #{pcp_op0004}, 8",mask:&[32,254],value:&[0,184],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pcp_L9307_1",mnemonic:"st.if",syntax:"st.if [{R0608}], #{pcp_op0004}, 16",mask:&[32,254],value:&[32,184],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pcp_L9307_2",mnemonic:"st.if",syntax:"st.if [{R0608}], #{pcp_op0004}, 32",mask:&[32,254],value:&[0,186],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pcp_L9315_0",mnemonic:"st.p",syntax:"st.p {R0608}, [{R0305}], cc_UC",mask:&[7,254],value:&[0,116],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9315_1",mnemonic:"st.p",syntax:"st.p {R0608}, [{R0305}], cc_Z",mask:&[7,254],value:&[1,116],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9315_2",mnemonic:"st.p",syntax:"st.p {R0608}, [{R0305}], cc_NZ",mask:&[7,254],value:&[2,116],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9315_3",mnemonic:"st.p",syntax:"st.p {R0608}, [{R0305}], cc_V",mask:&[7,254],value:&[3,116],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9315_4",mnemonic:"st.p",syntax:"st.p {R0608}, [{R0305}], cc_ULT",mask:&[7,254],value:&[4,116],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9315_5",mnemonic:"st.p",syntax:"st.p {R0608}, [{R0305}], cc_UGT",mask:&[7,254],value:&[5,116],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9315_6",mnemonic:"st.p",syntax:"st.p {R0608}, [{R0305}], cc_SLT",mask:&[7,254],value:&[6,116],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9315_7",mnemonic:"st.p",syntax:"st.p {R0608}, [{R0305}], cc_SGT",mask:&[7,254],value:&[7,116],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9325_0",mnemonic:"st.pi",syntax:"st.pi {R0608}, [#{pcp_op0005}]",mask:&[0,254],value:&[0,84],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pcp_L9333_0",mnemonic:"sub",syntax:"sub {R0608}, {R0305}, cc_UC",mask:&[7,254],value:&[0,98],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9333_1",mnemonic:"sub",syntax:"sub {R0608}, {R0305}, cc_Z",mask:&[7,254],value:&[1,98],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9333_2",mnemonic:"sub",syntax:"sub {R0608}, {R0305}, cc_NZ",mask:&[7,254],value:&[2,98],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9333_3",mnemonic:"sub",syntax:"sub {R0608}, {R0305}, cc_V",mask:&[7,254],value:&[3,98],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9333_4",mnemonic:"sub",syntax:"sub {R0608}, {R0305}, cc_ULT",mask:&[7,254],value:&[4,98],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9333_5",mnemonic:"sub",syntax:"sub {R0608}, {R0305}, cc_UGT",mask:&[7,254],value:&[5,98],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9333_6",mnemonic:"sub",syntax:"sub {R0608}, {R0305}, cc_SLT",mask:&[7,254],value:&[6,98],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9333_7",mnemonic:"sub",syntax:"sub {R0608}, {R0305}, cc_SGT",mask:&[7,254],value:&[7,98],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9343_0",mnemonic:"sub.f",syntax:"sub.f {R0608}, [{R0305}], 8",mask:&[7,254],value:&[0,34],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9343_1",mnemonic:"sub.f",syntax:"sub.f {R0608}, [{R0305}], 16",mask:&[7,254],value:&[1,34],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9343_2",mnemonic:"sub.f",syntax:"sub.f {R0608}, [{R0305}], 32",mask:&[7,254],value:&[2,34],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9354_0",mnemonic:"sub.i",syntax:"sub.i {R0608}, #{pcp_op0005}",mask:&[0,254],value:&[0,130],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pcp_L9363_0",mnemonic:"sub.pi",syntax:"sub.pi {R0608}, [#{pcp_op0005}]",mask:&[0,254],value:&[0,66],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pcp_L9372_0",mnemonic:"xch.f",syntax:"xch.f {R0608}, [{R0305}], 8",mask:&[7,254],value:&[0,54],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9372_1",mnemonic:"xch.f",syntax:"xch.f {R0608}, [{R0305}], 16",mask:&[7,254],value:&[1,54],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9372_2",mnemonic:"xch.f",syntax:"xch.f {R0608}, [{R0305}], 32",mask:&[7,254],value:&[2,54],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9382_0",mnemonic:"xch.pi",syntax:"xch.pi {R0608}, [#{pcp_op0005}]",mask:&[0,254],value:&[0,86],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pcp_L9392_0",mnemonic:"xor",syntax:"xor {R0608}, {R0305}, cc_UC",mask:&[7,254],value:&[0,112],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9392_1",mnemonic:"xor",syntax:"xor {R0608}, {R0305}, cc_Z",mask:&[7,254],value:&[1,112],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9392_2",mnemonic:"xor",syntax:"xor {R0608}, {R0305}, cc_NZ",mask:&[7,254],value:&[2,112],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9392_3",mnemonic:"xor",syntax:"xor {R0608}, {R0305}, cc_V",mask:&[7,254],value:&[3,112],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9392_4",mnemonic:"xor",syntax:"xor {R0608}, {R0305}, cc_ULT",mask:&[7,254],value:&[4,112],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9392_5",mnemonic:"xor",syntax:"xor {R0608}, {R0305}, cc_UGT",mask:&[7,254],value:&[5,112],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9392_6",mnemonic:"xor",syntax:"xor {R0608}, {R0305}, cc_SLT",mask:&[7,254],value:&[6,112],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9392_7",mnemonic:"xor",syntax:"xor {R0608}, {R0305}, cc_SGT",mask:&[7,254],value:&[7,112],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9403_0",mnemonic:"xor.f",syntax:"xor.f {R0608}, [{R0305}], 8",mask:&[7,254],value:&[0,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9403_1",mnemonic:"xor.f",syntax:"xor.f {R0608}, [{R0305}], 16",mask:&[7,254],value:&[1,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9403_2",mnemonic:"xor.f",syntax:"xor.f {R0608}, [{R0305}], 32",mask:&[7,254],value:&[2,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pcp_L9413_0",mnemonic:"xor.pi",syntax:"xor.pi {R0608}, [#{pcp_op0005}]",mask:&[0,254],value:&[0,80],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
];
pub const MAX_OPERANDS: usize = 4;
static ENCODING_IDS: &[(&str,usize)] = &[
("pcp_L8753_0",0),
("pcp_L8753_1",1),
("pcp_L8753_2",2),
("pcp_L8753_3",3),
("pcp_L8753_4",4),
("pcp_L8753_5",5),
("pcp_L8753_6",6),
("pcp_L8753_7",7),
("pcp_L8763_0",8),
("pcp_L8763_1",9),
("pcp_L8763_2",10),
("pcp_L8773_0",11),
("pcp_L8782_0",12),
("pcp_L8792_0",13),
("pcp_L8792_1",14),
("pcp_L8792_2",15),
("pcp_L8792_3",16),
("pcp_L8792_4",17),
("pcp_L8792_5",18),
("pcp_L8792_6",19),
("pcp_L8792_7",20),
("pcp_L8802_0",21),
("pcp_L8802_1",22),
("pcp_L8802_2",23),
("pcp_L8812_0",24),
("pcp_L8822_0",25),
("pcp_L8822_1",26),
("pcp_L8822_2",27),
("pcp_L8822_3",28),
("pcp_L8822_4",29),
("pcp_L8822_5",30),
("pcp_L8822_6",31),
("pcp_L8822_7",32),
("pcp_L8822_8",33),
("pcp_L8829_0",34),
("pcp_L8829_1",35),
("pcp_L8837_0",36),
("pcp_L8845_0",37),
("pcp_L8845_1",38),
("pcp_L8845_2",39),
("pcp_L8867_0",40),
("pcp_L8867_1",41),
("pcp_L8867_2",42),
("pcp_L8867_3",43),
("pcp_L8867_4",44),
("pcp_L8867_5",45),
("pcp_L8867_6",46),
("pcp_L8867_7",47),
("pcp_L8876_0",48),
("pcp_L8876_1",49),
("pcp_L8876_2",50),
("pcp_L8885_0",51),
("pcp_L8893_0",52),
("pcp_L8902_0",53),
("pcp_L8902_1",54),
("pcp_L8902_10",63),
("pcp_L8902_11",64),
("pcp_L8902_12",65),
("pcp_L8902_13",66),
("pcp_L8902_14",67),
("pcp_L8902_15",68),
("pcp_L8902_16",69),
("pcp_L8902_17",70),
("pcp_L8902_18",71),
("pcp_L8902_19",72),
("pcp_L8902_2",55),
("pcp_L8902_20",73),
("pcp_L8902_21",74),
("pcp_L8902_22",75),
("pcp_L8902_23",76),
("pcp_L8902_24",77),
("pcp_L8902_25",78),
("pcp_L8902_26",79),
("pcp_L8902_3",56),
("pcp_L8902_4",57),
("pcp_L8902_5",58),
("pcp_L8902_6",59),
("pcp_L8902_7",60),
("pcp_L8902_8",61),
("pcp_L8902_9",62),
("pcp_L8911_0",80),
("pcp_L8911_1",81),
("pcp_L8911_10",90),
("pcp_L8911_11",91),
("pcp_L8911_12",92),
("pcp_L8911_13",93),
("pcp_L8911_14",94),
("pcp_L8911_15",95),
("pcp_L8911_2",82),
("pcp_L8911_3",83),
("pcp_L8911_4",84),
("pcp_L8911_5",85),
("pcp_L8911_6",86),
("pcp_L8911_7",87),
("pcp_L8911_8",88),
("pcp_L8911_9",89),
("pcp_L8920_0",96),
("pcp_L8930_0",97),
("pcp_L8942_0",98),
("pcp_L8942_1",99),
("pcp_L8942_10",108),
("pcp_L8942_11",109),
("pcp_L8942_12",110),
("pcp_L8942_13",111),
("pcp_L8942_14",112),
("pcp_L8942_15",113),
("pcp_L8942_2",100),
("pcp_L8942_3",101),
("pcp_L8942_4",102),
("pcp_L8942_5",103),
("pcp_L8942_6",104),
("pcp_L8942_7",105),
("pcp_L8942_8",106),
("pcp_L8942_9",107),
("pcp_L8949_0",114),
("pcp_L8949_1",115),
("pcp_L8949_2",116),
("pcp_L8949_3",117),
("pcp_L8949_4",118),
("pcp_L8949_5",119),
("pcp_L8949_6",120),
("pcp_L8949_7",121),
("pcp_L8958_0",122),
("pcp_L8969_0",123),
("pcp_L8969_1",124),
("pcp_L8969_10",133),
("pcp_L8969_11",134),
("pcp_L8969_12",135),
("pcp_L8969_13",136),
("pcp_L8969_14",137),
("pcp_L8969_15",138),
("pcp_L8969_2",125),
("pcp_L8969_3",126),
("pcp_L8969_4",127),
("pcp_L8969_5",128),
("pcp_L8969_6",129),
("pcp_L8969_7",130),
("pcp_L8969_8",131),
("pcp_L8969_9",132),
("pcp_L8978_0",139),
("pcp_L8978_1",140),
("pcp_L8978_10",149),
("pcp_L8978_11",150),
("pcp_L8978_12",151),
("pcp_L8978_13",152),
("pcp_L8978_14",153),
("pcp_L8978_15",154),
("pcp_L8978_2",141),
("pcp_L8978_3",142),
("pcp_L8978_4",143),
("pcp_L8978_5",144),
("pcp_L8978_6",145),
("pcp_L8978_7",146),
("pcp_L8978_8",147),
("pcp_L8978_9",148),
("pcp_L8987_0",155),
("pcp_L8987_1",156),
("pcp_L8987_10",165),
("pcp_L8987_11",166),
("pcp_L8987_12",167),
("pcp_L8987_13",168),
("pcp_L8987_14",169),
("pcp_L8987_15",170),
("pcp_L8987_2",157),
("pcp_L8987_3",158),
("pcp_L8987_4",159),
("pcp_L8987_5",160),
("pcp_L8987_6",161),
("pcp_L8987_7",162),
("pcp_L8987_8",163),
("pcp_L8987_9",164),
("pcp_L8997_0",171),
("pcp_L8997_1",172),
("pcp_L8997_10",181),
("pcp_L8997_11",182),
("pcp_L8997_12",183),
("pcp_L8997_13",184),
("pcp_L8997_14",185),
("pcp_L8997_15",186),
("pcp_L8997_2",173),
("pcp_L8997_3",174),
("pcp_L8997_4",175),
("pcp_L8997_5",176),
("pcp_L8997_6",177),
("pcp_L8997_7",178),
("pcp_L8997_8",179),
("pcp_L8997_9",180),
("pcp_L9007_0",187),
("pcp_L9015_0",188),
("pcp_L9015_1",189),
("pcp_L9015_2",190),
("pcp_L9025_0",191),
("pcp_L9035_0",192),
("pcp_L9035_1",193),
("pcp_L9035_2",194),
("pcp_L9045_0",195),
("pcp_L9045_1",196),
("pcp_L9045_2",197),
("pcp_L9045_3",198),
("pcp_L9045_4",199),
("pcp_L9045_5",200),
("pcp_L9045_6",201),
("pcp_L9045_7",202),
("pcp_L9057_0",203),
("pcp_L9067_0",204),
("pcp_L9078_0",205),
("pcp_L9089_0",206),
("pcp_L9101_0",207),
("pcp_L9110_0",208),
("pcp_L9110_1",209),
("pcp_L9110_2",210),
("pcp_L9110_3",211),
("pcp_L9110_4",212),
("pcp_L9110_5",213),
("pcp_L9110_6",214),
("pcp_L9110_7",215),
("pcp_L9121_0",216),
("pcp_L9133_0",217),
("pcp_L9140_0",218),
("pcp_L9147_0",219),
("pcp_L9147_1",220),
("pcp_L9147_2",221),
("pcp_L9147_3",222),
("pcp_L9147_4",223),
("pcp_L9147_5",224),
("pcp_L9147_6",225),
("pcp_L9147_7",226),
("pcp_L9161_0",227),
("pcp_L9170_0",228),
("pcp_L9170_1",229),
("pcp_L9170_2",230),
("pcp_L9170_3",231),
("pcp_L9170_4",232),
("pcp_L9170_5",233),
("pcp_L9170_6",234),
("pcp_L9170_7",235),
("pcp_L9181_0",236),
("pcp_L9181_1",237),
("pcp_L9181_2",238),
("pcp_L9181_3",239),
("pcp_L9181_4",240),
("pcp_L9181_5",241),
("pcp_L9181_6",242),
("pcp_L9181_7",243),
("pcp_L9192_0",244),
("pcp_L9192_1",245),
("pcp_L9192_2",246),
("pcp_L9202_0",247),
("pcp_L9212_0",248),
("pcp_L9212_1",249),
("pcp_L9212_2",250),
("pcp_L9212_3",251),
("pcp_L9212_4",252),
("pcp_L9212_5",253),
("pcp_L9212_6",254),
("pcp_L9212_7",255),
("pcp_L9232_0",256),
("pcp_L9247_0",257),
("pcp_L9261_0",258),
("pcp_L9269_0",259),
("pcp_L9269_1",260),
("pcp_L9269_2",261),
("pcp_L9278_0",262),
("pcp_L9289_0",263),
("pcp_L9299_0",264),
("pcp_L9299_1",265),
("pcp_L9299_2",266),
("pcp_L9307_0",267),
("pcp_L9307_1",268),
("pcp_L9307_2",269),
("pcp_L9315_0",270),
("pcp_L9315_1",271),
("pcp_L9315_2",272),
("pcp_L9315_3",273),
("pcp_L9315_4",274),
("pcp_L9315_5",275),
("pcp_L9315_6",276),
("pcp_L9315_7",277),
("pcp_L9325_0",278),
("pcp_L9333_0",279),
("pcp_L9333_1",280),
("pcp_L9333_2",281),
("pcp_L9333_3",282),
("pcp_L9333_4",283),
("pcp_L9333_5",284),
("pcp_L9333_6",285),
("pcp_L9333_7",286),
("pcp_L9343_0",287),
("pcp_L9343_1",288),
("pcp_L9343_2",289),
("pcp_L9354_0",290),
("pcp_L9363_0",291),
("pcp_L9372_0",292),
("pcp_L9372_1",293),
("pcp_L9372_2",294),
("pcp_L9382_0",295),
("pcp_L9392_0",296),
("pcp_L9392_1",297),
("pcp_L9392_2",298),
("pcp_L9392_3",299),
("pcp_L9392_4",300),
("pcp_L9392_5",301),
("pcp_L9392_6",302),
("pcp_L9392_7",303),
("pcp_L9403_0",304),
("pcp_L9403_1",305),
("pcp_L9403_2",306),
("pcp_L9413_0",307),
];
pub static UNSUPPORTED: &[(&str,&str)] = &[
];
pub const DISPATCH_BYTE: usize = 1;
static ENCODING_FAULTS: &[EncodingFaultPattern] = &[
];
// (instruction bit, zero child/start, one child/count); u32::MAX marks a leaf.
static DECODE_TREE:&[(u32,u32,u32)]=&[
(12,1,60),
(9,2,33),
(11,3,16),
(10,4,9),
(14,5,6),
(4294967295,0,5),
(0,7,8),
(4294967295,5,7),
(4294967295,12,6),
(15,10,13),
(0,11,12),
(4294967295,18,7),
(4294967295,25,6),
(6,14,15),
(4294967295,31,6),
(4294967295,37,6),
(14,17,26),
(10,18,21),
(0,19,20),
(4294967295,43,7),
(4294967295,50,4),
(15,22,25),
(0,23,24),
(4294967295,54,6),
(4294967295,60,3),
(4294967295,63,3),
(15,27,30),
(0,28,29),
(4294967295,66,6),
(4294967295,72,6),
(6,31,32),
(4294967295,78,5),
(4294967295,83,5),
(11,34,45),
(10,35,40),
(0,36,39),
(13,37,38),
(4294967295,88,3),
(4294967295,91,7),
(4294967295,98,8),
(15,41,42),
(4294967295,106,8),
(6,43,44),
(4294967295,114,5),
(4294967295,119,5),
(14,46,51),
(13,47,50),
(0,48,49),
(4294967295,124,8),
(4294967295,132,5),
(4294967295,137,7),
(10,52,57),
(15,53,56),
(0,54,55),
(4294967295,144,5),
(4294967295,149,5),
(4294967295,154,8),
(0,58,59),
(4294967295,162,5),
(4294967295,167,5),
(10,61,88),
(14,62,73),
(13,63,70),
(11,64,69),
(0,65,68),
(1,66,67),
(4294967295,172,6),
(4294967295,178,4),
(4294967295,182,8),
(4294967295,190,8),
(15,71,72),
(4294967295,198,6),
(4294967295,204,6),
(9,74,81),
(11,75,80),
(15,76,79),
(0,77,78),
(4294967295,210,5),
(4294967295,215,5),
(4294967295,220,8),
(4294967295,228,8),
(11,82,87),
(15,83,86),
(0,84,85),
(4294967295,236,5),
(4294967295,241,5),
(4294967295,246,8),
(4294967295,254,8),
(15,89,106),
(13,90,99),
(0,91,96),
(1,92,95),
(11,93,94),
(4294967295,262,6),
(4294967295,268,3),
(4294967295,271,6),
(1,97,98),
(4294967295,277,6),
(4294967295,283,6),
(0,100,103),
(1,101,102),
(4294967295,289,6),
(4294967295,295,6),
(1,104,105),
(4294967295,301,6),
(4294967295,307,4),
(9,107,114),
(11,108,111),
(6,109,110),
(4294967295,311,7),
(4294967295,318,7),
(6,112,113),
(4294967295,325,6),
(4294967295,331,6),
(11,115,118),
(6,116,117),
(4294967295,337,6),
(4294967295,343,6),
(4294967295,349,8),
];
static DECODE_CANDIDATES:&[u32]=&[227,8,9,10,11,0,2,4,6,96,12,187,1,3,5,7,12,187,40,42,44,46,48,50,52,41,43,45,47,49,52,123,125,127,129,207,51,124,126,128,130,207,51,53,55,56,58,59,61,263,54,57,60,263,71,73,74,76,77,79,72,75,78,257,259,260,228,230,232,234,206,216,229,231,233,235,206,216,139,141,143,145,218,140,142,144,146,218,97,290,291,279,281,283,285,287,289,187,280,282,284,286,288,290,291,187,219,220,221,222,223,224,225,226,131,133,135,137,217,132,134,136,138,217,62,64,65,67,68,70,256,262,63,66,69,256,262,21,22,23,244,245,246,261,13,15,17,19,24,14,16,18,20,24,147,148,149,150,151,152,153,154,236,238,240,242,247,237,239,241,243,247,204,205,98,102,106,110,100,104,108,112,99,101,103,105,107,109,111,113,25,26,27,28,29,30,122,191,188,189,190,304,305,306,37,38,39,267,268,269,296,298,300,302,307,297,299,301,303,307,155,156,157,158,159,160,161,162,208,209,210,211,212,213,214,215,195,197,199,201,203,196,198,200,202,203,163,164,165,166,167,168,169,170,114,115,116,117,118,119,120,121,98,102,106,110,278,295,31,32,33,100,104,108,112,278,295,99,103,107,111,278,295,101,105,109,113,278,295,248,252,264,270,274,292,250,254,266,272,276,294,249,253,265,271,275,293,251,255,273,277,171,173,175,177,192,193,258,172,174,176,178,192,193,258,80,82,84,86,34,35,81,83,85,87,34,35,179,181,183,185,36,194,180,182,184,186,36,194,88,89,90,91,92,93,94,95,];
static DECODE_ORDER:&[u32]=&[139,140,141,142,143,144,145,146,147,148,149,150,151,152,153,154,227,155,156,157,158,159,160,161,162,163,164,165,166,167,168,169,170,171,172,173,174,175,176,177,178,179,180,181,182,183,184,185,186,204,205,25,26,27,28,29,30,31,32,33,80,81,82,83,84,85,86,87,88,89,90,91,92,93,94,95,98,99,100,101,102,103,104,105,106,107,108,109,110,111,112,113,53,54,55,56,57,58,59,60,61,62,63,64,65,66,67,68,69,70,71,72,73,74,75,76,77,78,79,0,1,2,3,4,5,6,7,8,9,10,13,14,15,16,17,18,19,20,21,22,23,40,41,42,43,44,45,46,47,48,49,50,96,97,114,115,116,117,118,119,120,121,123,124,125,126,127,128,129,130,131,132,133,134,135,136,137,138,188,189,190,195,196,197,198,199,200,201,202,207,208,209,210,211,212,213,214,215,217,218,219,220,221,222,223,224,225,226,228,229,230,231,232,233,234,235,236,237,238,239,240,241,242,243,244,245,246,248,249,250,251,252,253,254,255,264,265,266,270,271,272,273,274,275,276,277,279,280,281,282,283,284,285,286,287,288,289,292,293,294,296,297,298,299,300,301,302,303,304,305,306,34,35,36,37,38,39,122,192,193,194,256,257,258,259,260,261,262,263,267,268,269,11,12,24,51,52,191,203,206,216,247,278,290,291,295,307,187,];
static ASSEMBLY_LITERALS:&[u64]=&[];
const MAX_INSTRUCTION_BYTES:usize=4;
const MAX_SYNTAX_OPERANDS:usize=4;
struct Syntax{pattern:&'static[u8],display:&'static str,parts:&'static[(u32,u32)]}
static SYNTAXES:&[Syntax]=&[
Syntax{pattern:b"add\xff\x01,\xff\x00,cc_uc",display:"add {R0608}, {R0305}, cc_UC",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,27),]},
Syntax{pattern:b"add\xff\x01,\xff\x00,cc_z",display:"add {R0608}, {R0305}, cc_Z",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,26),]},
Syntax{pattern:b"add\xff\x01,\xff\x00,cc_nz",display:"add {R0608}, {R0305}, cc_NZ",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,27),]},
Syntax{pattern:b"add\xff\x01,\xff\x00,cc_v",display:"add {R0608}, {R0305}, cc_V",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,26),]},
Syntax{pattern:b"add\xff\x01,\xff\x00,cc_ult",display:"add {R0608}, {R0305}, cc_ULT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"add\xff\x01,\xff\x00,cc_ugt",display:"add {R0608}, {R0305}, cc_UGT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"add\xff\x01,\xff\x00,cc_slt",display:"add {R0608}, {R0305}, cc_SLT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"add\xff\x01,\xff\x00,cc_sgt",display:"add {R0608}, {R0305}, cc_SGT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"add.f\xff\x01,[\xff\x00],8",display:"add.f {R0608}, [{R0305}], 8",parts:&[(0,6),(1,u32::MAX),(13,16),(0,u32::MAX),(23,27),]},
Syntax{pattern:b"add.f\xff\x01,[\xff\x00],16",display:"add.f {R0608}, [{R0305}], 16",parts:&[(0,6),(1,u32::MAX),(13,16),(0,u32::MAX),(23,28),]},
Syntax{pattern:b"add.f\xff\x01,[\xff\x00],32",display:"add.f {R0608}, [{R0305}], 32",parts:&[(0,6),(1,u32::MAX),(13,16),(0,u32::MAX),(23,28),]},
Syntax{pattern:b"add.i\xff\x01,#\xff\x00",display:"add.i {R0608}, #{pcp_op0005}",parts:&[(0,6),(1,u32::MAX),(13,16),(0,u32::MAX),]},
Syntax{pattern:b"add.pi\xff\x01,[#\xff\x00]",display:"add.pi {R0608}, [#{pcp_op0005}]",parts:&[(0,7),(1,u32::MAX),(14,18),(0,u32::MAX),(30,31),]},
Syntax{pattern:b"and\xff\x01,\xff\x00,cc_uc",display:"and {R0608}, {R0305}, cc_UC",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,27),]},
Syntax{pattern:b"and\xff\x01,\xff\x00,cc_z",display:"and {R0608}, {R0305}, cc_Z",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,26),]},
Syntax{pattern:b"and\xff\x01,\xff\x00,cc_nz",display:"and {R0608}, {R0305}, cc_NZ",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,27),]},
Syntax{pattern:b"and\xff\x01,\xff\x00,cc_v",display:"and {R0608}, {R0305}, cc_V",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,26),]},
Syntax{pattern:b"and\xff\x01,\xff\x00,cc_ult",display:"and {R0608}, {R0305}, cc_ULT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"and\xff\x01,\xff\x00,cc_ugt",display:"and {R0608}, {R0305}, cc_UGT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"and\xff\x01,\xff\x00,cc_slt",display:"and {R0608}, {R0305}, cc_SLT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"and\xff\x01,\xff\x00,cc_sgt",display:"and {R0608}, {R0305}, cc_SGT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"and.f\xff\x01,[\xff\x00],8",display:"and.f {R0608}, [{R0305}], 8",parts:&[(0,6),(1,u32::MAX),(13,16),(0,u32::MAX),(23,27),]},
Syntax{pattern:b"and.f\xff\x01,[\xff\x00],16",display:"and.f {R0608}, [{R0305}], 16",parts:&[(0,6),(1,u32::MAX),(13,16),(0,u32::MAX),(23,28),]},
Syntax{pattern:b"and.f\xff\x01,[\xff\x00],32",display:"and.f {R0608}, [{R0305}], 32",parts:&[(0,6),(1,u32::MAX),(13,16),(0,u32::MAX),(23,28),]},
Syntax{pattern:b"and.pi\xff\x01,[#\xff\x00]",display:"and.pi {R0608}, [#{pcp_op0005}]",parts:&[(0,7),(1,u32::MAX),(14,18),(0,u32::MAX),(30,31),]},
Syntax{pattern:b"bcopyr5,r4,\xff\x01,\xff\x00",display:"bcopy R5, R4, {pcp_op0506}, {pcp_op0203}",parts:&[(0,14),(1,u32::MAX),(26,28),(0,u32::MAX),]},
Syntax{pattern:b"bcopyr5,r4+,\xff\x01,\xff\x00",display:"bcopy R5, R4+, {pcp_op0506}, {pcp_op0203}",parts:&[(0,15),(1,u32::MAX),(27,29),(0,u32::MAX),]},
Syntax{pattern:b"bcopyr5,r4-,\xff\x01,\xff\x00",display:"bcopy R5, R4-, {pcp_op0506}, {pcp_op0203}",parts:&[(0,15),(1,u32::MAX),(27,29),(0,u32::MAX),]},
Syntax{pattern:b"bcopyr5+,r4,\xff\x01,\xff\x00",display:"bcopy R5+, R4, {pcp_op0506}, {pcp_op0203}",parts:&[(0,15),(1,u32::MAX),(27,29),(0,u32::MAX),]},
Syntax{pattern:b"bcopyr5+,r4+,\xff\x01,\xff\x00",display:"bcopy R5+, R4+, {pcp_op0506}, {pcp_op0203}",parts:&[(0,16),(1,u32::MAX),(28,30),(0,u32::MAX),]},
Syntax{pattern:b"bcopyr5+,r4-,\xff\x01,\xff\x00",display:"bcopy R5+, R4-, {pcp_op0506}, {pcp_op0203}",parts:&[(0,16),(1,u32::MAX),(28,30),(0,u32::MAX),]},
Syntax{pattern:b"bcopyr5-,r4,\xff\x01,\xff\x00",display:"bcopy R5-, R4, {pcp_op0506}, {pcp_op0203}",parts:&[(0,15),(1,u32::MAX),(27,29),(0,u32::MAX),]},
Syntax{pattern:b"bcopyr5-,r4+,\xff\x01,\xff\x00",display:"bcopy R5-, R4+, {pcp_op0506}, {pcp_op0203}",parts:&[(0,16),(1,u32::MAX),(28,30),(0,u32::MAX),]},
Syntax{pattern:b"bcopyr5-,r4-,\xff\x01,\xff\x00",display:"bcopy R5-, R4-, {pcp_op0506}, {pcp_op0203}",parts:&[(0,16),(1,u32::MAX),(28,30),(0,u32::MAX),]},
Syntax{pattern:b"chkb\xff\x01,#\xff\x00,set",display:"chkb {R0608}, #{pcp_op0004}, SET",parts:&[(0,5),(1,u32::MAX),(12,15),(0,u32::MAX),(27,32),]},
Syntax{pattern:b"chkb\xff\x01,#\xff\x00,clr",display:"chkb {R0608}, #{pcp_op0004}, CLR",parts:&[(0,5),(1,u32::MAX),(12,15),(0,u32::MAX),(27,32),]},
Syntax{pattern:b"clr\xff\x01,#\xff\x00",display:"clr {R0608}, #{pcp_op0004}",parts:&[(0,4),(1,u32::MAX),(11,14),(0,u32::MAX),]},
Syntax{pattern:b"clr.f[\xff\x01],#\xff\x00,8",display:"clr.f [{R0608}], #{pcp_op0004}, 8",parts:&[(0,7),(1,u32::MAX),(14,18),(0,u32::MAX),(30,33),]},
Syntax{pattern:b"clr.f[\xff\x01],#\xff\x00,16",display:"clr.f [{R0608}], #{pcp_op0004}, 16",parts:&[(0,7),(1,u32::MAX),(14,18),(0,u32::MAX),(30,34),]},
Syntax{pattern:b"clr.f[\xff\x01],#\xff\x00,32",display:"clr.f [{R0608}], #{pcp_op0004}, 32",parts:&[(0,7),(1,u32::MAX),(14,18),(0,u32::MAX),(30,34),]},
Syntax{pattern:b"comp\xff\x01,\xff\x00,cc_uc",display:"comp {R0608}, {R0305}, cc_UC",parts:&[(0,5),(1,u32::MAX-1),(0,u32::MAX),(21,28),]},
Syntax{pattern:b"comp\xff\x01,\xff\x00,cc_z",display:"comp {R0608}, {R0305}, cc_Z",parts:&[(0,5),(1,u32::MAX-1),(0,u32::MAX),(21,27),]},
Syntax{pattern:b"comp\xff\x01,\xff\x00,cc_nz",display:"comp {R0608}, {R0305}, cc_NZ",parts:&[(0,5),(1,u32::MAX-1),(0,u32::MAX),(21,28),]},
Syntax{pattern:b"comp\xff\x01,\xff\x00,cc_v",display:"comp {R0608}, {R0305}, cc_V",parts:&[(0,5),(1,u32::MAX-1),(0,u32::MAX),(21,27),]},
Syntax{pattern:b"comp\xff\x01,\xff\x00,cc_ult",display:"comp {R0608}, {R0305}, cc_ULT",parts:&[(0,5),(1,u32::MAX-1),(0,u32::MAX),(21,29),]},
Syntax{pattern:b"comp\xff\x01,\xff\x00,cc_ugt",display:"comp {R0608}, {R0305}, cc_UGT",parts:&[(0,5),(1,u32::MAX-1),(0,u32::MAX),(21,29),]},
Syntax{pattern:b"comp\xff\x01,\xff\x00,cc_slt",display:"comp {R0608}, {R0305}, cc_SLT",parts:&[(0,5),(1,u32::MAX-1),(0,u32::MAX),(21,29),]},
Syntax{pattern:b"comp\xff\x01,\xff\x00,cc_sgt",display:"comp {R0608}, {R0305}, cc_SGT",parts:&[(0,5),(1,u32::MAX-1),(0,u32::MAX),(21,29),]},
Syntax{pattern:b"comp.f\xff\x01,[\xff\x00],8",display:"comp.f {R0608}, [{R0305}], 8",parts:&[(0,7),(1,u32::MAX),(14,17),(0,u32::MAX),(24,28),]},
Syntax{pattern:b"comp.f\xff\x01,[\xff\x00],16",display:"comp.f {R0608}, [{R0305}], 16",parts:&[(0,7),(1,u32::MAX),(14,17),(0,u32::MAX),(24,29),]},
Syntax{pattern:b"comp.f\xff\x01,[\xff\x00],32",display:"comp.f {R0608}, [{R0305}], 32",parts:&[(0,7),(1,u32::MAX),(14,17),(0,u32::MAX),(24,29),]},
Syntax{pattern:b"comp.i\xff\x01,#\xff\x00",display:"comp.i {R0608}, #{pcp_op0005}",parts:&[(0,7),(1,u32::MAX),(14,17),(0,u32::MAX),]},
Syntax{pattern:b"comp.pi\xff\x01,[#\xff\x00]",display:"comp.pi {R0608}, [#{pcp_op0005}]",parts:&[(0,8),(1,u32::MAX),(15,19),(0,u32::MAX),(31,32),]},
Syntax{pattern:b"copyr5,r4,\xff\x01,\xff\x00,8",display:"copy R5, R4, {pcp_op0506}, {pcp_op0204}, 8",parts:&[(0,13),(1,u32::MAX),(25,27),(0,u32::MAX),(39,42),]},
Syntax{pattern:b"copyr5,r4,\xff\x01,\xff\x00,16",display:"copy R5, R4, {pcp_op0506}, {pcp_op0204}, 16",parts:&[(0,13),(1,u32::MAX),(25,27),(0,u32::MAX),(39,43),]},
Syntax{pattern:b"copyr5,r4,\xff\x01,\xff\x00,32",display:"copy R5, R4, {pcp_op0506}, {pcp_op0204}, 32",parts:&[(0,13),(1,u32::MAX),(25,27),(0,u32::MAX),(39,43),]},
Syntax{pattern:b"copyr5,r4+,\xff\x01,\xff\x00,8",display:"copy R5, R4+, {pcp_op0506}, {pcp_op0204}, 8",parts:&[(0,14),(1,u32::MAX),(26,28),(0,u32::MAX),(40,43),]},
Syntax{pattern:b"copyr5,r4+,\xff\x01,\xff\x00,16",display:"copy R5, R4+, {pcp_op0506}, {pcp_op0204}, 16",parts:&[(0,14),(1,u32::MAX),(26,28),(0,u32::MAX),(40,44),]},
Syntax{pattern:b"copyr5,r4+,\xff\x01,\xff\x00,32",display:"copy R5, R4+, {pcp_op0506}, {pcp_op0204}, 32",parts:&[(0,14),(1,u32::MAX),(26,28),(0,u32::MAX),(40,44),]},
Syntax{pattern:b"copyr5,r4-,\xff\x01,\xff\x00,8",display:"copy R5, R4-, {pcp_op0506}, {pcp_op0204}, 8",parts:&[(0,14),(1,u32::MAX),(26,28),(0,u32::MAX),(40,43),]},
Syntax{pattern:b"copyr5,r4-,\xff\x01,\xff\x00,16",display:"copy R5, R4-, {pcp_op0506}, {pcp_op0204}, 16",parts:&[(0,14),(1,u32::MAX),(26,28),(0,u32::MAX),(40,44),]},
Syntax{pattern:b"copyr5,r4-,\xff\x01,\xff\x00,32",display:"copy R5, R4-, {pcp_op0506}, {pcp_op0204}, 32",parts:&[(0,14),(1,u32::MAX),(26,28),(0,u32::MAX),(40,44),]},
Syntax{pattern:b"copyr5+,r4,\xff\x01,\xff\x00,8",display:"copy R5+, R4, {pcp_op0506}, {pcp_op0204}, 8",parts:&[(0,14),(1,u32::MAX),(26,28),(0,u32::MAX),(40,43),]},
Syntax{pattern:b"copyr5+,r4,\xff\x01,\xff\x00,16",display:"copy R5+, R4, {pcp_op0506}, {pcp_op0204}, 16",parts:&[(0,14),(1,u32::MAX),(26,28),(0,u32::MAX),(40,44),]},
Syntax{pattern:b"copyr5+,r4,\xff\x01,\xff\x00,32",display:"copy R5+, R4, {pcp_op0506}, {pcp_op0204}, 32",parts:&[(0,14),(1,u32::MAX),(26,28),(0,u32::MAX),(40,44),]},
Syntax{pattern:b"copyr5+,r4+,\xff\x01,\xff\x00,8",display:"copy R5+, R4+, {pcp_op0506}, {pcp_op0204}, 8",parts:&[(0,15),(1,u32::MAX),(27,29),(0,u32::MAX),(41,44),]},
Syntax{pattern:b"copyr5+,r4+,\xff\x01,\xff\x00,16",display:"copy R5+, R4+, {pcp_op0506}, {pcp_op0204}, 16",parts:&[(0,15),(1,u32::MAX),(27,29),(0,u32::MAX),(41,45),]},
Syntax{pattern:b"copyr5+,r4+,\xff\x01,\xff\x00,32",display:"copy R5+, R4+, {pcp_op0506}, {pcp_op0204}, 32",parts:&[(0,15),(1,u32::MAX),(27,29),(0,u32::MAX),(41,45),]},
Syntax{pattern:b"copyr5+,r4-,\xff\x01,\xff\x00,8",display:"copy R5+, R4-, {pcp_op0506}, {pcp_op0204}, 8",parts:&[(0,15),(1,u32::MAX),(27,29),(0,u32::MAX),(41,44),]},
Syntax{pattern:b"copyr5+,r4-,\xff\x01,\xff\x00,16",display:"copy R5+, R4-, {pcp_op0506}, {pcp_op0204}, 16",parts:&[(0,15),(1,u32::MAX),(27,29),(0,u32::MAX),(41,45),]},
Syntax{pattern:b"copyr5+,r4-,\xff\x01,\xff\x00,32",display:"copy R5+, R4-, {pcp_op0506}, {pcp_op0204}, 32",parts:&[(0,15),(1,u32::MAX),(27,29),(0,u32::MAX),(41,45),]},
Syntax{pattern:b"copyr5-,r4,\xff\x01,\xff\x00,8",display:"copy R5-, R4, {pcp_op0506}, {pcp_op0204}, 8",parts:&[(0,14),(1,u32::MAX),(26,28),(0,u32::MAX),(40,43),]},
Syntax{pattern:b"copyr5-,r4,\xff\x01,\xff\x00,16",display:"copy R5-, R4, {pcp_op0506}, {pcp_op0204}, 16",parts:&[(0,14),(1,u32::MAX),(26,28),(0,u32::MAX),(40,44),]},
Syntax{pattern:b"copyr5-,r4,\xff\x01,\xff\x00,32",display:"copy R5-, R4, {pcp_op0506}, {pcp_op0204}, 32",parts:&[(0,14),(1,u32::MAX),(26,28),(0,u32::MAX),(40,44),]},
Syntax{pattern:b"copyr5-,r4+,\xff\x01,\xff\x00,8",display:"copy R5-, R4+, {pcp_op0506}, {pcp_op0204}, 8",parts:&[(0,15),(1,u32::MAX),(27,29),(0,u32::MAX),(41,44),]},
Syntax{pattern:b"copyr5-,r4+,\xff\x01,\xff\x00,16",display:"copy R5-, R4+, {pcp_op0506}, {pcp_op0204}, 16",parts:&[(0,15),(1,u32::MAX),(27,29),(0,u32::MAX),(41,45),]},
Syntax{pattern:b"copyr5-,r4+,\xff\x01,\xff\x00,32",display:"copy R5-, R4+, {pcp_op0506}, {pcp_op0204}, 32",parts:&[(0,15),(1,u32::MAX),(27,29),(0,u32::MAX),(41,45),]},
Syntax{pattern:b"copyr5-,r4-,\xff\x01,\xff\x00,8",display:"copy R5-, R4-, {pcp_op0506}, {pcp_op0204}, 8",parts:&[(0,15),(1,u32::MAX),(27,29),(0,u32::MAX),(41,44),]},
Syntax{pattern:b"copyr5-,r4-,\xff\x01,\xff\x00,16",display:"copy R5-, R4-, {pcp_op0506}, {pcp_op0204}, 16",parts:&[(0,15),(1,u32::MAX),(27,29),(0,u32::MAX),(41,45),]},
Syntax{pattern:b"copyr5-,r4-,\xff\x01,\xff\x00,32",display:"copy R5-, R4-, {pcp_op0506}, {pcp_op0204}, 32",parts:&[(0,15),(1,u32::MAX),(27,29),(0,u32::MAX),(41,45),]},
Syntax{pattern:b"debug\xff\x03,\xff\x02,\xff\x01,\xff\x00,cc_uc",display:"debug {pcp_op0303}, {pcp_op0202}, {pcp_op0101}, {pcp_op0000}, cc_UC",parts:&[(0,6),(3,u32::MAX),(18,20),(2,u32::MAX),(32,34),(1,u32::MAX),(46,48),(0,u32::MAX),(60,67),]},
Syntax{pattern:b"debug\xff\x03,\xff\x02,\xff\x01,\xff\x00,cc_z",display:"debug {pcp_op0303}, {pcp_op0202}, {pcp_op0101}, {pcp_op0000}, cc_Z",parts:&[(0,6),(3,u32::MAX),(18,20),(2,u32::MAX),(32,34),(1,u32::MAX),(46,48),(0,u32::MAX),(60,66),]},
Syntax{pattern:b"debug\xff\x03,\xff\x02,\xff\x01,\xff\x00,cc_nz",display:"debug {pcp_op0303}, {pcp_op0202}, {pcp_op0101}, {pcp_op0000}, cc_NZ",parts:&[(0,6),(3,u32::MAX),(18,20),(2,u32::MAX),(32,34),(1,u32::MAX),(46,48),(0,u32::MAX),(60,67),]},
Syntax{pattern:b"debug\xff\x03,\xff\x02,\xff\x01,\xff\x00,cc_v",display:"debug {pcp_op0303}, {pcp_op0202}, {pcp_op0101}, {pcp_op0000}, cc_V",parts:&[(0,6),(3,u32::MAX),(18,20),(2,u32::MAX),(32,34),(1,u32::MAX),(46,48),(0,u32::MAX),(60,66),]},
Syntax{pattern:b"debug\xff\x03,\xff\x02,\xff\x01,\xff\x00,cc_ult",display:"debug {pcp_op0303}, {pcp_op0202}, {pcp_op0101}, {pcp_op0000}, cc_ULT",parts:&[(0,6),(3,u32::MAX),(18,20),(2,u32::MAX),(32,34),(1,u32::MAX),(46,48),(0,u32::MAX),(60,68),]},
Syntax{pattern:b"debug\xff\x03,\xff\x02,\xff\x01,\xff\x00,cc_ugt",display:"debug {pcp_op0303}, {pcp_op0202}, {pcp_op0101}, {pcp_op0000}, cc_UGT",parts:&[(0,6),(3,u32::MAX),(18,20),(2,u32::MAX),(32,34),(1,u32::MAX),(46,48),(0,u32::MAX),(60,68),]},
Syntax{pattern:b"debug\xff\x03,\xff\x02,\xff\x01,\xff\x00,cc_slt",display:"debug {pcp_op0303}, {pcp_op0202}, {pcp_op0101}, {pcp_op0000}, cc_SLT",parts:&[(0,6),(3,u32::MAX),(18,20),(2,u32::MAX),(32,34),(1,u32::MAX),(46,48),(0,u32::MAX),(60,68),]},
Syntax{pattern:b"debug\xff\x03,\xff\x02,\xff\x01,\xff\x00,cc_sgt",display:"debug {pcp_op0303}, {pcp_op0202}, {pcp_op0101}, {pcp_op0000}, cc_SGT",parts:&[(0,6),(3,u32::MAX),(18,20),(2,u32::MAX),(32,34),(1,u32::MAX),(46,48),(0,u32::MAX),(60,68),]},
Syntax{pattern:b"debug\xff\x03,\xff\x02,\xff\x01,\xff\x00,cc_n",display:"debug {pcp_op0303}, {pcp_op0202}, {pcp_op0101}, {pcp_op0000}, cc_N",parts:&[(0,6),(3,u32::MAX),(18,20),(2,u32::MAX),(32,34),(1,u32::MAX),(46,48),(0,u32::MAX),(60,66),]},
Syntax{pattern:b"debug\xff\x03,\xff\x02,\xff\x01,\xff\x00,cc_nn",display:"debug {pcp_op0303}, {pcp_op0202}, {pcp_op0101}, {pcp_op0000}, cc_NN",parts:&[(0,6),(3,u32::MAX),(18,20),(2,u32::MAX),(32,34),(1,u32::MAX),(46,48),(0,u32::MAX),(60,67),]},
Syntax{pattern:b"debug\xff\x03,\xff\x02,\xff\x01,\xff\x00,cc_nv",display:"debug {pcp_op0303}, {pcp_op0202}, {pcp_op0101}, {pcp_op0000}, cc_NV",parts:&[(0,6),(3,u32::MAX),(18,20),(2,u32::MAX),(32,34),(1,u32::MAX),(46,48),(0,u32::MAX),(60,67),]},
Syntax{pattern:b"debug\xff\x03,\xff\x02,\xff\x01,\xff\x00,cc_uge",display:"debug {pcp_op0303}, {pcp_op0202}, {pcp_op0101}, {pcp_op0000}, cc_UGE",parts:&[(0,6),(3,u32::MAX),(18,20),(2,u32::MAX),(32,34),(1,u32::MAX),(46,48),(0,u32::MAX),(60,68),]},
Syntax{pattern:b"debug\xff\x03,\xff\x02,\xff\x01,\xff\x00,cc_sge",display:"debug {pcp_op0303}, {pcp_op0202}, {pcp_op0101}, {pcp_op0000}, cc_SGE",parts:&[(0,6),(3,u32::MAX),(18,20),(2,u32::MAX),(32,34),(1,u32::MAX),(46,48),(0,u32::MAX),(60,68),]},
Syntax{pattern:b"debug\xff\x03,\xff\x02,\xff\x01,\xff\x00,cc_sle",display:"debug {pcp_op0303}, {pcp_op0202}, {pcp_op0101}, {pcp_op0000}, cc_SLE",parts:&[(0,6),(3,u32::MAX),(18,20),(2,u32::MAX),(32,34),(1,u32::MAX),(46,48),(0,u32::MAX),(60,68),]},
Syntax{pattern:b"debug\xff\x03,\xff\x02,\xff\x01,\xff\x00,cc_cnz",display:"debug {pcp_op0303}, {pcp_op0202}, {pcp_op0101}, {pcp_op0000}, cc_CNZ",parts:&[(0,6),(3,u32::MAX),(18,20),(2,u32::MAX),(32,34),(1,u32::MAX),(46,48),(0,u32::MAX),(60,68),]},
Syntax{pattern:b"debug\xff\x03,\xff\x02,\xff\x01,\xff\x00,cc_cnn",display:"debug {pcp_op0303}, {pcp_op0202}, {pcp_op0101}, {pcp_op0000}, cc_CNN",parts:&[(0,6),(3,u32::MAX),(18,20),(2,u32::MAX),(32,34),(1,u32::MAX),(46,48),(0,u32::MAX),(60,68),]},
Syntax{pattern:b"dinit<r0>,\xff\x01,\xff\x00",display:"dinit <R0>, {R0608}, {R0305}",parts:&[(0,12),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"dstep<r0>,\xff\x01,\xff\x00",display:"dstep <R0>, {R0608}, {R0305}",parts:&[(0,12),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"exit\xff\x03,\xff\x00,\xff\x02,\xff\x01,cc_uc",display:"exit {pcp_op1010}, {pcp_op0707}, {pcp_op0909}, {pcp_op0808}, cc_UC",parts:&[(0,5),(3,u32::MAX),(17,19),(0,u32::MAX),(31,33),(2,u32::MAX),(45,47),(1,u32::MAX),(59,66),]},
Syntax{pattern:b"exit\xff\x03,\xff\x00,\xff\x02,\xff\x01,cc_z",display:"exit {pcp_op1010}, {pcp_op0707}, {pcp_op0909}, {pcp_op0808}, cc_Z",parts:&[(0,5),(3,u32::MAX),(17,19),(0,u32::MAX),(31,33),(2,u32::MAX),(45,47),(1,u32::MAX),(59,65),]},
Syntax{pattern:b"exit\xff\x03,\xff\x00,\xff\x02,\xff\x01,cc_nz",display:"exit {pcp_op1010}, {pcp_op0707}, {pcp_op0909}, {pcp_op0808}, cc_NZ",parts:&[(0,5),(3,u32::MAX),(17,19),(0,u32::MAX),(31,33),(2,u32::MAX),(45,47),(1,u32::MAX),(59,66),]},
Syntax{pattern:b"exit\xff\x03,\xff\x00,\xff\x02,\xff\x01,cc_v",display:"exit {pcp_op1010}, {pcp_op0707}, {pcp_op0909}, {pcp_op0808}, cc_V",parts:&[(0,5),(3,u32::MAX),(17,19),(0,u32::MAX),(31,33),(2,u32::MAX),(45,47),(1,u32::MAX),(59,65),]},
Syntax{pattern:b"exit\xff\x03,\xff\x00,\xff\x02,\xff\x01,cc_ult",display:"exit {pcp_op1010}, {pcp_op0707}, {pcp_op0909}, {pcp_op0808}, cc_ULT",parts:&[(0,5),(3,u32::MAX),(17,19),(0,u32::MAX),(31,33),(2,u32::MAX),(45,47),(1,u32::MAX),(59,67),]},
Syntax{pattern:b"exit\xff\x03,\xff\x00,\xff\x02,\xff\x01,cc_ugt",display:"exit {pcp_op1010}, {pcp_op0707}, {pcp_op0909}, {pcp_op0808}, cc_UGT",parts:&[(0,5),(3,u32::MAX),(17,19),(0,u32::MAX),(31,33),(2,u32::MAX),(45,47),(1,u32::MAX),(59,67),]},
Syntax{pattern:b"exit\xff\x03,\xff\x00,\xff\x02,\xff\x01,cc_slt",display:"exit {pcp_op1010}, {pcp_op0707}, {pcp_op0909}, {pcp_op0808}, cc_SLT",parts:&[(0,5),(3,u32::MAX),(17,19),(0,u32::MAX),(31,33),(2,u32::MAX),(45,47),(1,u32::MAX),(59,67),]},
Syntax{pattern:b"exit\xff\x03,\xff\x00,\xff\x02,\xff\x01,cc_sgt",display:"exit {pcp_op1010}, {pcp_op0707}, {pcp_op0909}, {pcp_op0808}, cc_SGT",parts:&[(0,5),(3,u32::MAX),(17,19),(0,u32::MAX),(31,33),(2,u32::MAX),(45,47),(1,u32::MAX),(59,67),]},
Syntax{pattern:b"exit\xff\x03,\xff\x00,\xff\x02,\xff\x01,cc_n",display:"exit {pcp_op1010}, {pcp_op0707}, {pcp_op0909}, {pcp_op0808}, cc_N",parts:&[(0,5),(3,u32::MAX),(17,19),(0,u32::MAX),(31,33),(2,u32::MAX),(45,47),(1,u32::MAX),(59,65),]},
Syntax{pattern:b"exit\xff\x03,\xff\x00,\xff\x02,\xff\x01,cc_nn",display:"exit {pcp_op1010}, {pcp_op0707}, {pcp_op0909}, {pcp_op0808}, cc_NN",parts:&[(0,5),(3,u32::MAX),(17,19),(0,u32::MAX),(31,33),(2,u32::MAX),(45,47),(1,u32::MAX),(59,66),]},
Syntax{pattern:b"exit\xff\x03,\xff\x00,\xff\x02,\xff\x01,cc_nv",display:"exit {pcp_op1010}, {pcp_op0707}, {pcp_op0909}, {pcp_op0808}, cc_NV",parts:&[(0,5),(3,u32::MAX),(17,19),(0,u32::MAX),(31,33),(2,u32::MAX),(45,47),(1,u32::MAX),(59,66),]},
Syntax{pattern:b"exit\xff\x03,\xff\x00,\xff\x02,\xff\x01,cc_uge",display:"exit {pcp_op1010}, {pcp_op0707}, {pcp_op0909}, {pcp_op0808}, cc_UGE",parts:&[(0,5),(3,u32::MAX),(17,19),(0,u32::MAX),(31,33),(2,u32::MAX),(45,47),(1,u32::MAX),(59,67),]},
Syntax{pattern:b"exit\xff\x03,\xff\x00,\xff\x02,\xff\x01,cc_sge",display:"exit {pcp_op1010}, {pcp_op0707}, {pcp_op0909}, {pcp_op0808}, cc_SGE",parts:&[(0,5),(3,u32::MAX),(17,19),(0,u32::MAX),(31,33),(2,u32::MAX),(45,47),(1,u32::MAX),(59,67),]},
Syntax{pattern:b"exit\xff\x03,\xff\x00,\xff\x02,\xff\x01,cc_sle",display:"exit {pcp_op1010}, {pcp_op0707}, {pcp_op0909}, {pcp_op0808}, cc_SLE",parts:&[(0,5),(3,u32::MAX),(17,19),(0,u32::MAX),(31,33),(2,u32::MAX),(45,47),(1,u32::MAX),(59,67),]},
Syntax{pattern:b"exit\xff\x03,\xff\x00,\xff\x02,\xff\x01,cc_cnz",display:"exit {pcp_op1010}, {pcp_op0707}, {pcp_op0909}, {pcp_op0808}, cc_CNZ",parts:&[(0,5),(3,u32::MAX),(17,19),(0,u32::MAX),(31,33),(2,u32::MAX),(45,47),(1,u32::MAX),(59,67),]},
Syntax{pattern:b"exit\xff\x03,\xff\x00,\xff\x02,\xff\x01,cc_cnn",display:"exit {pcp_op1010}, {pcp_op0707}, {pcp_op0909}, {pcp_op0808}, cc_CNN",parts:&[(0,5),(3,u32::MAX),(17,19),(0,u32::MAX),(31,33),(2,u32::MAX),(45,47),(1,u32::MAX),(59,67),]},
Syntax{pattern:b"inb\xff\x01,\xff\x00,cc_uc",display:"inb {R0608}, {R0305}, cc_UC",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,27),]},
Syntax{pattern:b"inb\xff\x01,\xff\x00,cc_z",display:"inb {R0608}, {R0305}, cc_Z",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,26),]},
Syntax{pattern:b"inb\xff\x01,\xff\x00,cc_nz",display:"inb {R0608}, {R0305}, cc_NZ",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,27),]},
Syntax{pattern:b"inb\xff\x01,\xff\x00,cc_v",display:"inb {R0608}, {R0305}, cc_V",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,26),]},
Syntax{pattern:b"inb\xff\x01,\xff\x00,cc_ult",display:"inb {R0608}, {R0305}, cc_ULT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"inb\xff\x01,\xff\x00,cc_ugt",display:"inb {R0608}, {R0305}, cc_UGT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"inb\xff\x01,\xff\x00,cc_slt",display:"inb {R0608}, {R0305}, cc_SLT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"inb\xff\x01,\xff\x00,cc_sgt",display:"inb {R0608}, {R0305}, cc_SGT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"inb.i\xff\x01,#\xff\x00",display:"inb.i {R0608}, #{pcp_op0004}",parts:&[(0,6),(1,u32::MAX),(13,16),(0,u32::MAX),]},
Syntax{pattern:b"jc\xff\x00,cc_uc",display:"jc {imm6pc}, cc_UC",parts:&[(0,3),(0,u32::MAX),(11,18),]},
Syntax{pattern:b"jc\xff\x00,cc_z",display:"jc {imm6pc}, cc_Z",parts:&[(0,3),(0,u32::MAX),(11,17),]},
Syntax{pattern:b"jc\xff\x00,cc_nz",display:"jc {imm6pc}, cc_NZ",parts:&[(0,3),(0,u32::MAX),(11,18),]},
Syntax{pattern:b"jc\xff\x00,cc_v",display:"jc {imm6pc}, cc_V",parts:&[(0,3),(0,u32::MAX),(11,17),]},
Syntax{pattern:b"jc\xff\x00,cc_ult",display:"jc {imm6pc}, cc_ULT",parts:&[(0,3),(0,u32::MAX),(11,19),]},
Syntax{pattern:b"jc\xff\x00,cc_ugt",display:"jc {imm6pc}, cc_UGT",parts:&[(0,3),(0,u32::MAX),(11,19),]},
Syntax{pattern:b"jc\xff\x00,cc_slt",display:"jc {imm6pc}, cc_SLT",parts:&[(0,3),(0,u32::MAX),(11,19),]},
Syntax{pattern:b"jc\xff\x00,cc_sgt",display:"jc {imm6pc}, cc_SGT",parts:&[(0,3),(0,u32::MAX),(11,19),]},
Syntax{pattern:b"jc\xff\x00,cc_n",display:"jc {imm6pc}, cc_N",parts:&[(0,3),(0,u32::MAX),(11,17),]},
Syntax{pattern:b"jc\xff\x00,cc_nn",display:"jc {imm6pc}, cc_NN",parts:&[(0,3),(0,u32::MAX),(11,18),]},
Syntax{pattern:b"jc\xff\x00,cc_nv",display:"jc {imm6pc}, cc_NV",parts:&[(0,3),(0,u32::MAX),(11,18),]},
Syntax{pattern:b"jc\xff\x00,cc_uge",display:"jc {imm6pc}, cc_UGE",parts:&[(0,3),(0,u32::MAX),(11,19),]},
Syntax{pattern:b"jc\xff\x00,cc_sge",display:"jc {imm6pc}, cc_SGE",parts:&[(0,3),(0,u32::MAX),(11,19),]},
Syntax{pattern:b"jc\xff\x00,cc_sle",display:"jc {imm6pc}, cc_SLE",parts:&[(0,3),(0,u32::MAX),(11,19),]},
Syntax{pattern:b"jc\xff\x00,cc_cnz",display:"jc {imm6pc}, cc_CNZ",parts:&[(0,3),(0,u32::MAX),(11,19),]},
Syntax{pattern:b"jc\xff\x00,cc_cnn",display:"jc {imm6pc}, cc_CNN",parts:&[(0,3),(0,u32::MAX),(11,19),]},
Syntax{pattern:b"jc.a\xff\x00,cc_uc",display:"jc.a {pcp_op1631}, cc_UC",parts:&[(0,5),(0,u32::MAX),(17,24),]},
Syntax{pattern:b"jc.a\xff\x00,cc_z",display:"jc.a {pcp_op1631}, cc_Z",parts:&[(0,5),(0,u32::MAX),(17,23),]},
Syntax{pattern:b"jc.a\xff\x00,cc_nz",display:"jc.a {pcp_op1631}, cc_NZ",parts:&[(0,5),(0,u32::MAX),(17,24),]},
Syntax{pattern:b"jc.a\xff\x00,cc_v",display:"jc.a {pcp_op1631}, cc_V",parts:&[(0,5),(0,u32::MAX),(17,23),]},
Syntax{pattern:b"jc.a\xff\x00,cc_ult",display:"jc.a {pcp_op1631}, cc_ULT",parts:&[(0,5),(0,u32::MAX),(17,25),]},
Syntax{pattern:b"jc.a\xff\x00,cc_ugt",display:"jc.a {pcp_op1631}, cc_UGT",parts:&[(0,5),(0,u32::MAX),(17,25),]},
Syntax{pattern:b"jc.a\xff\x00,cc_slt",display:"jc.a {pcp_op1631}, cc_SLT",parts:&[(0,5),(0,u32::MAX),(17,25),]},
Syntax{pattern:b"jc.a\xff\x00,cc_sgt",display:"jc.a {pcp_op1631}, cc_SGT",parts:&[(0,5),(0,u32::MAX),(17,25),]},
Syntax{pattern:b"jc.a\xff\x00,cc_n",display:"jc.a {pcp_op1631}, cc_N",parts:&[(0,5),(0,u32::MAX),(17,23),]},
Syntax{pattern:b"jc.a\xff\x00,cc_nn",display:"jc.a {pcp_op1631}, cc_NN",parts:&[(0,5),(0,u32::MAX),(17,24),]},
Syntax{pattern:b"jc.a\xff\x00,cc_nv",display:"jc.a {pcp_op1631}, cc_NV",parts:&[(0,5),(0,u32::MAX),(17,24),]},
Syntax{pattern:b"jc.a\xff\x00,cc_uge",display:"jc.a {pcp_op1631}, cc_UGE",parts:&[(0,5),(0,u32::MAX),(17,25),]},
Syntax{pattern:b"jc.a\xff\x00,cc_sge",display:"jc.a {pcp_op1631}, cc_SGE",parts:&[(0,5),(0,u32::MAX),(17,25),]},
Syntax{pattern:b"jc.a\xff\x00,cc_sle",display:"jc.a {pcp_op1631}, cc_SLE",parts:&[(0,5),(0,u32::MAX),(17,25),]},
Syntax{pattern:b"jc.a\xff\x00,cc_cnz",display:"jc.a {pcp_op1631}, cc_CNZ",parts:&[(0,5),(0,u32::MAX),(17,25),]},
Syntax{pattern:b"jc.a\xff\x00,cc_cnn",display:"jc.a {pcp_op1631}, cc_CNN",parts:&[(0,5),(0,u32::MAX),(17,25),]},
Syntax{pattern:b"jc.i[\xff\x00],cc_uc",display:"jc.i [{R0305}], cc_UC",parts:&[(0,6),(0,u32::MAX),(13,21),]},
Syntax{pattern:b"jc.i[\xff\x00],cc_z",display:"jc.i [{R0305}], cc_Z",parts:&[(0,6),(0,u32::MAX),(13,20),]},
Syntax{pattern:b"jc.i[\xff\x00],cc_nz",display:"jc.i [{R0305}], cc_NZ",parts:&[(0,6),(0,u32::MAX),(13,21),]},
Syntax{pattern:b"jc.i[\xff\x00],cc_v",display:"jc.i [{R0305}], cc_V",parts:&[(0,6),(0,u32::MAX),(13,20),]},
Syntax{pattern:b"jc.i[\xff\x00],cc_ult",display:"jc.i [{R0305}], cc_ULT",parts:&[(0,6),(0,u32::MAX),(13,22),]},
Syntax{pattern:b"jc.i[\xff\x00],cc_ugt",display:"jc.i [{R0305}], cc_UGT",parts:&[(0,6),(0,u32::MAX),(13,22),]},
Syntax{pattern:b"jc.i[\xff\x00],cc_slt",display:"jc.i [{R0305}], cc_SLT",parts:&[(0,6),(0,u32::MAX),(13,22),]},
Syntax{pattern:b"jc.i[\xff\x00],cc_sgt",display:"jc.i [{R0305}], cc_SGT",parts:&[(0,6),(0,u32::MAX),(13,22),]},
Syntax{pattern:b"jc.i[\xff\x00],cc_n",display:"jc.i [{R0305}], cc_N",parts:&[(0,6),(0,u32::MAX),(13,20),]},
Syntax{pattern:b"jc.i[\xff\x00],cc_nn",display:"jc.i [{R0305}], cc_NN",parts:&[(0,6),(0,u32::MAX),(13,21),]},
Syntax{pattern:b"jc.i[\xff\x00],cc_nv",display:"jc.i [{R0305}], cc_NV",parts:&[(0,6),(0,u32::MAX),(13,21),]},
Syntax{pattern:b"jc.i[\xff\x00],cc_uge",display:"jc.i [{R0305}], cc_UGE",parts:&[(0,6),(0,u32::MAX),(13,22),]},
Syntax{pattern:b"jc.i[\xff\x00],cc_sge",display:"jc.i [{R0305}], cc_SGE",parts:&[(0,6),(0,u32::MAX),(13,22),]},
Syntax{pattern:b"jc.i[\xff\x00],cc_sle",display:"jc.i [{R0305}], cc_SLE",parts:&[(0,6),(0,u32::MAX),(13,22),]},
Syntax{pattern:b"jc.i[\xff\x00],cc_cnz",display:"jc.i [{R0305}], cc_CNZ",parts:&[(0,6),(0,u32::MAX),(13,22),]},
Syntax{pattern:b"jc.i[\xff\x00],cc_cnn",display:"jc.i [{R0305}], cc_CNN",parts:&[(0,6),(0,u32::MAX),(13,22),]},
Syntax{pattern:b"jc.ia[\xff\x00],cc_uc",display:"jc.ia [{R0305}], cc_UC",parts:&[(0,7),(0,u32::MAX),(14,22),]},
Syntax{pattern:b"jc.ia[\xff\x00],cc_z",display:"jc.ia [{R0305}], cc_Z",parts:&[(0,7),(0,u32::MAX),(14,21),]},
Syntax{pattern:b"jc.ia[\xff\x00],cc_nz",display:"jc.ia [{R0305}], cc_NZ",parts:&[(0,7),(0,u32::MAX),(14,22),]},
Syntax{pattern:b"jc.ia[\xff\x00],cc_v",display:"jc.ia [{R0305}], cc_V",parts:&[(0,7),(0,u32::MAX),(14,21),]},
Syntax{pattern:b"jc.ia[\xff\x00],cc_ult",display:"jc.ia [{R0305}], cc_ULT",parts:&[(0,7),(0,u32::MAX),(14,23),]},
Syntax{pattern:b"jc.ia[\xff\x00],cc_ugt",display:"jc.ia [{R0305}], cc_UGT",parts:&[(0,7),(0,u32::MAX),(14,23),]},
Syntax{pattern:b"jc.ia[\xff\x00],cc_slt",display:"jc.ia [{R0305}], cc_SLT",parts:&[(0,7),(0,u32::MAX),(14,23),]},
Syntax{pattern:b"jc.ia[\xff\x00],cc_sgt",display:"jc.ia [{R0305}], cc_SGT",parts:&[(0,7),(0,u32::MAX),(14,23),]},
Syntax{pattern:b"jc.ia[\xff\x00],cc_n",display:"jc.ia [{R0305}], cc_N",parts:&[(0,7),(0,u32::MAX),(14,21),]},
Syntax{pattern:b"jc.ia[\xff\x00],cc_nn",display:"jc.ia [{R0305}], cc_NN",parts:&[(0,7),(0,u32::MAX),(14,22),]},
Syntax{pattern:b"jc.ia[\xff\x00],cc_nv",display:"jc.ia [{R0305}], cc_NV",parts:&[(0,7),(0,u32::MAX),(14,22),]},
Syntax{pattern:b"jc.ia[\xff\x00],cc_uge",display:"jc.ia [{R0305}], cc_UGE",parts:&[(0,7),(0,u32::MAX),(14,23),]},
Syntax{pattern:b"jc.ia[\xff\x00],cc_sge",display:"jc.ia [{R0305}], cc_SGE",parts:&[(0,7),(0,u32::MAX),(14,23),]},
Syntax{pattern:b"jc.ia[\xff\x00],cc_sle",display:"jc.ia [{R0305}], cc_SLE",parts:&[(0,7),(0,u32::MAX),(14,23),]},
Syntax{pattern:b"jc.ia[\xff\x00],cc_cnz",display:"jc.ia [{R0305}], cc_CNZ",parts:&[(0,7),(0,u32::MAX),(14,23),]},
Syntax{pattern:b"jc.ia[\xff\x00],cc_cnn",display:"jc.ia [{R0305}], cc_CNN",parts:&[(0,7),(0,u32::MAX),(14,23),]},
Syntax{pattern:b"jl\xff\x00",display:"jl {imm10pc}",parts:&[(0,3),(0,u32::MAX),]},
Syntax{pattern:b"ld.f\xff\x01,[\xff\x00],8",display:"ld.f {R0608}, [{R0305}], 8",parts:&[(0,5),(1,u32::MAX),(12,15),(0,u32::MAX),(22,26),]},
Syntax{pattern:b"ld.f\xff\x01,[\xff\x00],16",display:"ld.f {R0608}, [{R0305}], 16",parts:&[(0,5),(1,u32::MAX),(12,15),(0,u32::MAX),(22,27),]},
Syntax{pattern:b"ld.f\xff\x01,[\xff\x00],32",display:"ld.f {R0608}, [{R0305}], 32",parts:&[(0,5),(1,u32::MAX),(12,15),(0,u32::MAX),(22,27),]},
Syntax{pattern:b"ld.i\xff\x01,#\xff\x00",display:"ld.i {R0608}, #{pcp_op0005}",parts:&[(0,5),(1,u32::MAX),(12,15),(0,u32::MAX),]},
Syntax{pattern:b"ld.if[\xff\x01],#\xff\x00,8",display:"ld.if [{R0608}], #{pcp_op0004}, 8",parts:&[(0,7),(1,u32::MAX),(14,18),(0,u32::MAX),(30,33),]},
Syntax{pattern:b"ld.if[\xff\x01],#\xff\x00,16",display:"ld.if [{R0608}], #{pcp_op0004}, 16",parts:&[(0,7),(1,u32::MAX),(14,18),(0,u32::MAX),(30,34),]},
Syntax{pattern:b"ld.if[\xff\x01],#\xff\x00,32",display:"ld.if [{R0608}], #{pcp_op0004}, 32",parts:&[(0,7),(1,u32::MAX),(14,18),(0,u32::MAX),(30,34),]},
Syntax{pattern:b"ld.p\xff\x01,[\xff\x00],cc_uc",display:"ld.p {R0608}, [{R0305}], cc_UC",parts:&[(0,5),(1,u32::MAX),(12,15),(0,u32::MAX),(22,30),]},
Syntax{pattern:b"ld.p\xff\x01,[\xff\x00],cc_z",display:"ld.p {R0608}, [{R0305}], cc_Z",parts:&[(0,5),(1,u32::MAX),(12,15),(0,u32::MAX),(22,29),]},
Syntax{pattern:b"ld.p\xff\x01,[\xff\x00],cc_nz",display:"ld.p {R0608}, [{R0305}], cc_NZ",parts:&[(0,5),(1,u32::MAX),(12,15),(0,u32::MAX),(22,30),]},
Syntax{pattern:b"ld.p\xff\x01,[\xff\x00],cc_v",display:"ld.p {R0608}, [{R0305}], cc_V",parts:&[(0,5),(1,u32::MAX),(12,15),(0,u32::MAX),(22,29),]},
Syntax{pattern:b"ld.p\xff\x01,[\xff\x00],cc_ult",display:"ld.p {R0608}, [{R0305}], cc_ULT",parts:&[(0,5),(1,u32::MAX),(12,15),(0,u32::MAX),(22,31),]},
Syntax{pattern:b"ld.p\xff\x01,[\xff\x00],cc_ugt",display:"ld.p {R0608}, [{R0305}], cc_UGT",parts:&[(0,5),(1,u32::MAX),(12,15),(0,u32::MAX),(22,31),]},
Syntax{pattern:b"ld.p\xff\x01,[\xff\x00],cc_slt",display:"ld.p {R0608}, [{R0305}], cc_SLT",parts:&[(0,5),(1,u32::MAX),(12,15),(0,u32::MAX),(22,31),]},
Syntax{pattern:b"ld.p\xff\x01,[\xff\x00],cc_sgt",display:"ld.p {R0608}, [{R0305}], cc_SGT",parts:&[(0,5),(1,u32::MAX),(12,15),(0,u32::MAX),(22,31),]},
Syntax{pattern:b"ld.pi\xff\x01,[#\xff\x00]",display:"ld.pi {R0608}, [#{pcp_op0005}]",parts:&[(0,6),(1,u32::MAX),(13,17),(0,u32::MAX),(29,30),]},
Syntax{pattern:b"ldl.il\xff\x00,#\xff\x01",display:"ldl.il {R0608}, #{pcp_op1631}",parts:&[(0,7),(0,u32::MAX),(14,17),(1,u32::MAX),]},
Syntax{pattern:b"ldl.iu\xff\x00,#\xff\x01",display:"ldl.iu {R0608}, #{pcp_op1631}",parts:&[(0,7),(0,u32::MAX),(14,17),(1,u32::MAX),]},
Syntax{pattern:b"mclr.pi\xff\x01,[#\xff\x00]",display:"mclr.pi {R0608}, [#{pcp_op0005}]",parts:&[(0,8),(1,u32::MAX),(15,19),(0,u32::MAX),(31,32),]},
Syntax{pattern:b"minit<r0>,\xff\x01,\xff\x00",display:"minit <R0>, {R0608}, {R0305}",parts:&[(0,12),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"mov\xff\x01,\xff\x00,cc_uc",display:"mov {R0608}, {R0305}, cc_UC",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,27),]},
Syntax{pattern:b"mov\xff\x01,\xff\x00,cc_z",display:"mov {R0608}, {R0305}, cc_Z",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,26),]},
Syntax{pattern:b"mov\xff\x01,\xff\x00,cc_nz",display:"mov {R0608}, {R0305}, cc_NZ",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,27),]},
Syntax{pattern:b"mov\xff\x01,\xff\x00,cc_v",display:"mov {R0608}, {R0305}, cc_V",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,26),]},
Syntax{pattern:b"mov\xff\x01,\xff\x00,cc_ult",display:"mov {R0608}, {R0305}, cc_ULT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"mov\xff\x01,\xff\x00,cc_ugt",display:"mov {R0608}, {R0305}, cc_UGT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"mov\xff\x01,\xff\x00,cc_slt",display:"mov {R0608}, {R0305}, cc_SLT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"mov\xff\x01,\xff\x00,cc_sgt",display:"mov {R0608}, {R0305}, cc_SGT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"mset.pi\xff\x01,[#\xff\x00]",display:"mset.pi {R0608}, [#{pcp_op0005}]",parts:&[(0,8),(1,u32::MAX),(15,19),(0,u32::MAX),(31,32),]},
Syntax{pattern:b"mstep.l\xff\x01,\xff\x00",display:"mstep.l {R0608}, {R0305}",parts:&[(0,8),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"mstep.u\xff\x01,\xff\x00",display:"mstep.u {R0608}, {R0305}",parts:&[(0,8),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"neg\xff\x01,\xff\x00,cc_uc",display:"neg {R0608}, {R0305}, cc_UC",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,27),]},
Syntax{pattern:b"neg\xff\x01,\xff\x00,cc_z",display:"neg {R0608}, {R0305}, cc_Z",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,26),]},
Syntax{pattern:b"neg\xff\x01,\xff\x00,cc_nz",display:"neg {R0608}, {R0305}, cc_NZ",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,27),]},
Syntax{pattern:b"neg\xff\x01,\xff\x00,cc_v",display:"neg {R0608}, {R0305}, cc_V",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,26),]},
Syntax{pattern:b"neg\xff\x01,\xff\x00,cc_ult",display:"neg {R0608}, {R0305}, cc_ULT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"neg\xff\x01,\xff\x00,cc_ugt",display:"neg {R0608}, {R0305}, cc_UGT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"neg\xff\x01,\xff\x00,cc_slt",display:"neg {R0608}, {R0305}, cc_SLT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"neg\xff\x01,\xff\x00,cc_sgt",display:"neg {R0608}, {R0305}, cc_SGT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"nop",display:"nop",parts:&[(0,3),]},
Syntax{pattern:b"not\xff\x01,\xff\x00,cc_uc",display:"not {R0608}, {R0305}, cc_UC",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,27),]},
Syntax{pattern:b"not\xff\x01,\xff\x00,cc_z",display:"not {R0608}, {R0305}, cc_Z",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,26),]},
Syntax{pattern:b"not\xff\x01,\xff\x00,cc_nz",display:"not {R0608}, {R0305}, cc_NZ",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,27),]},
Syntax{pattern:b"not\xff\x01,\xff\x00,cc_v",display:"not {R0608}, {R0305}, cc_V",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,26),]},
Syntax{pattern:b"not\xff\x01,\xff\x00,cc_ult",display:"not {R0608}, {R0305}, cc_ULT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"not\xff\x01,\xff\x00,cc_ugt",display:"not {R0608}, {R0305}, cc_UGT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"not\xff\x01,\xff\x00,cc_slt",display:"not {R0608}, {R0305}, cc_SLT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"not\xff\x01,\xff\x00,cc_sgt",display:"not {R0608}, {R0305}, cc_SGT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"or\xff\x01,\xff\x00,cc_uc",display:"or {R0608}, {R0305}, cc_UC",parts:&[(0,3),(1,u32::MAX-1),(0,u32::MAX),(19,26),]},
Syntax{pattern:b"or\xff\x01,\xff\x00,cc_z",display:"or {R0608}, {R0305}, cc_Z",parts:&[(0,3),(1,u32::MAX-1),(0,u32::MAX),(19,25),]},
Syntax{pattern:b"or\xff\x01,\xff\x00,cc_nz",display:"or {R0608}, {R0305}, cc_NZ",parts:&[(0,3),(1,u32::MAX-1),(0,u32::MAX),(19,26),]},
Syntax{pattern:b"or\xff\x01,\xff\x00,cc_v",display:"or {R0608}, {R0305}, cc_V",parts:&[(0,3),(1,u32::MAX-1),(0,u32::MAX),(19,25),]},
Syntax{pattern:b"or\xff\x01,\xff\x00,cc_ult",display:"or {R0608}, {R0305}, cc_ULT",parts:&[(0,3),(1,u32::MAX-1),(0,u32::MAX),(19,27),]},
Syntax{pattern:b"or\xff\x01,\xff\x00,cc_ugt",display:"or {R0608}, {R0305}, cc_UGT",parts:&[(0,3),(1,u32::MAX-1),(0,u32::MAX),(19,27),]},
Syntax{pattern:b"or\xff\x01,\xff\x00,cc_slt",display:"or {R0608}, {R0305}, cc_SLT",parts:&[(0,3),(1,u32::MAX-1),(0,u32::MAX),(19,27),]},
Syntax{pattern:b"or\xff\x01,\xff\x00,cc_sgt",display:"or {R0608}, {R0305}, cc_SGT",parts:&[(0,3),(1,u32::MAX-1),(0,u32::MAX),(19,27),]},
Syntax{pattern:b"or.f\xff\x01,[\xff\x00],8",display:"or.f {R0608}, [{R0305}], 8",parts:&[(0,5),(1,u32::MAX),(12,15),(0,u32::MAX),(22,26),]},
Syntax{pattern:b"or.f\xff\x01,[\xff\x00],16",display:"or.f {R0608}, [{R0305}], 16",parts:&[(0,5),(1,u32::MAX),(12,15),(0,u32::MAX),(22,27),]},
Syntax{pattern:b"or.f\xff\x01,[\xff\x00],32",display:"or.f {R0608}, [{R0305}], 32",parts:&[(0,5),(1,u32::MAX),(12,15),(0,u32::MAX),(22,27),]},
Syntax{pattern:b"or.pi\xff\x01,[#\xff\x00]",display:"or.pi {R0608}, [#{pcp_op0005}]",parts:&[(0,6),(1,u32::MAX),(13,17),(0,u32::MAX),(29,30),]},
Syntax{pattern:b"pri\xff\x01,\xff\x00,cc_uc",display:"pri {R0608}, {R0305}, cc_UC",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,27),]},
Syntax{pattern:b"pri\xff\x01,\xff\x00,cc_z",display:"pri {R0608}, {R0305}, cc_Z",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,26),]},
Syntax{pattern:b"pri\xff\x01,\xff\x00,cc_nz",display:"pri {R0608}, {R0305}, cc_NZ",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,27),]},
Syntax{pattern:b"pri\xff\x01,\xff\x00,cc_v",display:"pri {R0608}, {R0305}, cc_V",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,26),]},
Syntax{pattern:b"pri\xff\x01,\xff\x00,cc_ult",display:"pri {R0608}, {R0305}, cc_ULT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"pri\xff\x01,\xff\x00,cc_ugt",display:"pri {R0608}, {R0305}, cc_UGT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"pri\xff\x01,\xff\x00,cc_slt",display:"pri {R0608}, {R0305}, cc_SLT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"pri\xff\x01,\xff\x00,cc_sgt",display:"pri {R0608}, {R0305}, cc_SGT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"rl\xff\x01,#\xff\x00",display:"rl {R0608}, #{pcp_op0004}",parts:&[(0,3),(1,u32::MAX),(10,13),(0,u32::MAX),]},
Syntax{pattern:b"rr\xff\x01,#\xff\x00",display:"rr {R0608}, #{pcp_op0004}",parts:&[(0,3),(1,u32::MAX),(10,13),(0,u32::MAX),]},
Syntax{pattern:b"set\xff\x01,#\xff\x00",display:"set {R0608}, #{pcp_op0004}",parts:&[(0,4),(1,u32::MAX),(11,14),(0,u32::MAX),]},
Syntax{pattern:b"set.f[\xff\x01],#\xff\x00,8",display:"set.f [{R0608}], #{pcp_op0004}, 8",parts:&[(0,7),(1,u32::MAX),(14,18),(0,u32::MAX),(30,33),]},
Syntax{pattern:b"set.f[\xff\x01],#\xff\x00,16",display:"set.f [{R0608}], #{pcp_op0004}, 16",parts:&[(0,7),(1,u32::MAX),(14,18),(0,u32::MAX),(30,34),]},
Syntax{pattern:b"set.f[\xff\x01],#\xff\x00,32",display:"set.f [{R0608}], #{pcp_op0004}, 32",parts:&[(0,7),(1,u32::MAX),(14,18),(0,u32::MAX),(30,34),]},
Syntax{pattern:b"shl\xff\x01,#\xff\x00",display:"shl {R0608}, #{pcp_op0004}",parts:&[(0,4),(1,u32::MAX),(11,14),(0,u32::MAX),]},
Syntax{pattern:b"shr\xff\x01,#\xff\x00",display:"shr {R0608}, #{pcp_op0004}",parts:&[(0,4),(1,u32::MAX),(11,14),(0,u32::MAX),]},
Syntax{pattern:b"st.f\xff\x01,[\xff\x00],8",display:"st.f {R0608}, [{R0305}], 8",parts:&[(0,5),(1,u32::MAX),(12,15),(0,u32::MAX),(22,26),]},
Syntax{pattern:b"st.f\xff\x01,[\xff\x00],16",display:"st.f {R0608}, [{R0305}], 16",parts:&[(0,5),(1,u32::MAX),(12,15),(0,u32::MAX),(22,27),]},
Syntax{pattern:b"st.f\xff\x01,[\xff\x00],32",display:"st.f {R0608}, [{R0305}], 32",parts:&[(0,5),(1,u32::MAX),(12,15),(0,u32::MAX),(22,27),]},
Syntax{pattern:b"st.if[\xff\x01],#\xff\x00,8",display:"st.if [{R0608}], #{pcp_op0004}, 8",parts:&[(0,7),(1,u32::MAX),(14,18),(0,u32::MAX),(30,33),]},
Syntax{pattern:b"st.if[\xff\x01],#\xff\x00,16",display:"st.if [{R0608}], #{pcp_op0004}, 16",parts:&[(0,7),(1,u32::MAX),(14,18),(0,u32::MAX),(30,34),]},
Syntax{pattern:b"st.if[\xff\x01],#\xff\x00,32",display:"st.if [{R0608}], #{pcp_op0004}, 32",parts:&[(0,7),(1,u32::MAX),(14,18),(0,u32::MAX),(30,34),]},
Syntax{pattern:b"st.p\xff\x01,[\xff\x00],cc_uc",display:"st.p {R0608}, [{R0305}], cc_UC",parts:&[(0,5),(1,u32::MAX),(12,15),(0,u32::MAX),(22,30),]},
Syntax{pattern:b"st.p\xff\x01,[\xff\x00],cc_z",display:"st.p {R0608}, [{R0305}], cc_Z",parts:&[(0,5),(1,u32::MAX),(12,15),(0,u32::MAX),(22,29),]},
Syntax{pattern:b"st.p\xff\x01,[\xff\x00],cc_nz",display:"st.p {R0608}, [{R0305}], cc_NZ",parts:&[(0,5),(1,u32::MAX),(12,15),(0,u32::MAX),(22,30),]},
Syntax{pattern:b"st.p\xff\x01,[\xff\x00],cc_v",display:"st.p {R0608}, [{R0305}], cc_V",parts:&[(0,5),(1,u32::MAX),(12,15),(0,u32::MAX),(22,29),]},
Syntax{pattern:b"st.p\xff\x01,[\xff\x00],cc_ult",display:"st.p {R0608}, [{R0305}], cc_ULT",parts:&[(0,5),(1,u32::MAX),(12,15),(0,u32::MAX),(22,31),]},
Syntax{pattern:b"st.p\xff\x01,[\xff\x00],cc_ugt",display:"st.p {R0608}, [{R0305}], cc_UGT",parts:&[(0,5),(1,u32::MAX),(12,15),(0,u32::MAX),(22,31),]},
Syntax{pattern:b"st.p\xff\x01,[\xff\x00],cc_slt",display:"st.p {R0608}, [{R0305}], cc_SLT",parts:&[(0,5),(1,u32::MAX),(12,15),(0,u32::MAX),(22,31),]},
Syntax{pattern:b"st.p\xff\x01,[\xff\x00],cc_sgt",display:"st.p {R0608}, [{R0305}], cc_SGT",parts:&[(0,5),(1,u32::MAX),(12,15),(0,u32::MAX),(22,31),]},
Syntax{pattern:b"st.pi\xff\x01,[#\xff\x00]",display:"st.pi {R0608}, [#{pcp_op0005}]",parts:&[(0,6),(1,u32::MAX),(13,17),(0,u32::MAX),(29,30),]},
Syntax{pattern:b"sub\xff\x01,\xff\x00,cc_uc",display:"sub {R0608}, {R0305}, cc_UC",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,27),]},
Syntax{pattern:b"sub\xff\x01,\xff\x00,cc_z",display:"sub {R0608}, {R0305}, cc_Z",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,26),]},
Syntax{pattern:b"sub\xff\x01,\xff\x00,cc_nz",display:"sub {R0608}, {R0305}, cc_NZ",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,27),]},
Syntax{pattern:b"sub\xff\x01,\xff\x00,cc_v",display:"sub {R0608}, {R0305}, cc_V",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,26),]},
Syntax{pattern:b"sub\xff\x01,\xff\x00,cc_ult",display:"sub {R0608}, {R0305}, cc_ULT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"sub\xff\x01,\xff\x00,cc_ugt",display:"sub {R0608}, {R0305}, cc_UGT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"sub\xff\x01,\xff\x00,cc_slt",display:"sub {R0608}, {R0305}, cc_SLT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"sub\xff\x01,\xff\x00,cc_sgt",display:"sub {R0608}, {R0305}, cc_SGT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"sub.f\xff\x01,[\xff\x00],8",display:"sub.f {R0608}, [{R0305}], 8",parts:&[(0,6),(1,u32::MAX),(13,16),(0,u32::MAX),(23,27),]},
Syntax{pattern:b"sub.f\xff\x01,[\xff\x00],16",display:"sub.f {R0608}, [{R0305}], 16",parts:&[(0,6),(1,u32::MAX),(13,16),(0,u32::MAX),(23,28),]},
Syntax{pattern:b"sub.f\xff\x01,[\xff\x00],32",display:"sub.f {R0608}, [{R0305}], 32",parts:&[(0,6),(1,u32::MAX),(13,16),(0,u32::MAX),(23,28),]},
Syntax{pattern:b"sub.i\xff\x01,#\xff\x00",display:"sub.i {R0608}, #{pcp_op0005}",parts:&[(0,6),(1,u32::MAX),(13,16),(0,u32::MAX),]},
Syntax{pattern:b"sub.pi\xff\x01,[#\xff\x00]",display:"sub.pi {R0608}, [#{pcp_op0005}]",parts:&[(0,7),(1,u32::MAX),(14,18),(0,u32::MAX),(30,31),]},
Syntax{pattern:b"xch.f\xff\x01,[\xff\x00],8",display:"xch.f {R0608}, [{R0305}], 8",parts:&[(0,6),(1,u32::MAX),(13,16),(0,u32::MAX),(23,27),]},
Syntax{pattern:b"xch.f\xff\x01,[\xff\x00],16",display:"xch.f {R0608}, [{R0305}], 16",parts:&[(0,6),(1,u32::MAX),(13,16),(0,u32::MAX),(23,28),]},
Syntax{pattern:b"xch.f\xff\x01,[\xff\x00],32",display:"xch.f {R0608}, [{R0305}], 32",parts:&[(0,6),(1,u32::MAX),(13,16),(0,u32::MAX),(23,28),]},
Syntax{pattern:b"xch.pi\xff\x01,[#\xff\x00]",display:"xch.pi {R0608}, [#{pcp_op0005}]",parts:&[(0,7),(1,u32::MAX),(14,18),(0,u32::MAX),(30,31),]},
Syntax{pattern:b"xor\xff\x01,\xff\x00,cc_uc",display:"xor {R0608}, {R0305}, cc_UC",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,27),]},
Syntax{pattern:b"xor\xff\x01,\xff\x00,cc_z",display:"xor {R0608}, {R0305}, cc_Z",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,26),]},
Syntax{pattern:b"xor\xff\x01,\xff\x00,cc_nz",display:"xor {R0608}, {R0305}, cc_NZ",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,27),]},
Syntax{pattern:b"xor\xff\x01,\xff\x00,cc_v",display:"xor {R0608}, {R0305}, cc_V",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,26),]},
Syntax{pattern:b"xor\xff\x01,\xff\x00,cc_ult",display:"xor {R0608}, {R0305}, cc_ULT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"xor\xff\x01,\xff\x00,cc_ugt",display:"xor {R0608}, {R0305}, cc_UGT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"xor\xff\x01,\xff\x00,cc_slt",display:"xor {R0608}, {R0305}, cc_SLT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"xor\xff\x01,\xff\x00,cc_sgt",display:"xor {R0608}, {R0305}, cc_SGT",parts:&[(0,4),(1,u32::MAX-1),(0,u32::MAX),(20,28),]},
Syntax{pattern:b"xor.f\xff\x01,[\xff\x00],8",display:"xor.f {R0608}, [{R0305}], 8",parts:&[(0,6),(1,u32::MAX),(13,16),(0,u32::MAX),(23,27),]},
Syntax{pattern:b"xor.f\xff\x01,[\xff\x00],16",display:"xor.f {R0608}, [{R0305}], 16",parts:&[(0,6),(1,u32::MAX),(13,16),(0,u32::MAX),(23,28),]},
Syntax{pattern:b"xor.f\xff\x01,[\xff\x00],32",display:"xor.f {R0608}, [{R0305}], 32",parts:&[(0,6),(1,u32::MAX),(13,16),(0,u32::MAX),(23,28),]},
Syntax{pattern:b"xor.pi\xff\x01,[#\xff\x00]",display:"xor.pi {R0608}, [#{pcp_op0005}]",parts:&[(0,7),(1,u32::MAX),(14,18),(0,u32::MAX),(30,31),]},
];
static SYNTAX_INDEX:&[u32]=&[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32,33,34,35,36,37,38,39,40,41,42,43,44,45,46,47,48,49,50,51,52,53,54,55,56,57,58,59,60,61,62,63,64,65,66,67,68,69,70,71,72,73,74,75,76,77,78,79,80,81,82,83,84,85,86,87,88,89,90,91,92,93,94,95,96,97,98,99,100,101,102,103,104,105,106,107,108,109,110,111,112,113,114,115,116,117,118,119,120,121,122,123,124,125,126,127,128,129,130,131,132,133,134,135,136,137,138,139,140,141,142,143,144,145,146,147,148,149,150,151,152,153,154,155,156,157,158,159,160,161,162,163,164,165,166,167,168,169,170,171,172,173,174,175,176,177,178,179,180,181,182,183,184,185,186,187,188,189,190,191,192,193,194,195,196,197,198,199,200,201,202,203,204,205,206,207,208,209,210,211,212,213,214,215,216,217,218,219,220,221,222,223,224,225,226,227,228,229,230,231,232,233,234,235,236,237,238,239,240,241,242,243,244,245,246,247,248,249,250,251,252,253,254,255,256,257,258,259,260,261,262,263,264,265,266,267,268,269,270,271,272,273,274,275,276,277,278,279,280,281,282,283,284,285,286,287,288,289,290,291,292,293,294,295,296,297,298,299,300,301,302,303,304,305,306,307,];
static MNEMONICS: &[(&str,&[u32],&[u32])] = &[
("add",&[0,1,2,3,4,5,6,7,],&[]),
("add.f",&[8,9,10,],&[]),
("add.i",&[11,],&[]),
("add.pi",&[12,],&[]),
("and",&[13,14,15,16,17,18,19,20,],&[]),
("and.f",&[21,22,23,],&[]),
("and.pi",&[24,],&[]),
("bcopy",&[25,26,27,28,29,30,31,32,33,],&[]),
("chkb",&[34,35,],&[]),
("clr",&[36,],&[]),
("clr.f",&[37,38,39,],&[]),
("comp",&[40,41,42,43,44,45,46,47,],&[]),
("comp.f",&[48,49,50,],&[]),
("comp.i",&[51,],&[]),
("comp.pi",&[52,],&[]),
("copy",&[53,54,55,56,57,58,59,60,61,62,63,64,65,66,67,68,69,70,71,72,73,74,75,76,77,78,79,],&[]),
("debug",&[80,81,82,83,84,85,86,87,88,89,90,91,92,93,94,95,],&[]),
("dinit",&[96,],&[]),
("dstep",&[97,],&[]),
("exit",&[98,99,100,101,102,103,104,105,106,107,108,109,110,111,112,113,],&[]),
("inb",&[114,115,116,117,118,119,120,121,],&[]),
("inb.i",&[122,],&[]),
("jc",&[123,124,125,126,127,128,129,130,131,132,133,134,135,136,137,138,],&[]),
("jc.a",&[139,140,141,142,143,144,145,146,147,148,149,150,151,152,153,154,],&[]),
("jc.i",&[155,156,157,158,159,160,161,162,163,164,165,166,167,168,169,170,],&[]),
("jc.ia",&[171,172,173,174,175,176,177,178,179,180,181,182,183,184,185,186,],&[]),
("jl",&[187,],&[]),
("ld.f",&[188,189,190,],&[]),
("ld.i",&[191,],&[]),
("ld.if",&[192,193,194,],&[]),
("ld.p",&[195,196,197,198,199,200,201,202,],&[]),
("ld.pi",&[203,],&[]),
("ldl.il",&[204,],&[]),
("ldl.iu",&[205,],&[]),
("mclr.pi",&[206,],&[]),
("minit",&[207,],&[]),
("mov",&[208,209,210,211,212,213,214,215,],&[]),
("mset.pi",&[216,],&[]),
("mstep.l",&[217,],&[]),
("mstep.u",&[218,],&[]),
("neg",&[219,220,221,222,223,224,225,226,],&[]),
("nop",&[227,],&[]),
("not",&[228,229,230,231,232,233,234,235,],&[]),
("or",&[236,237,238,239,240,241,242,243,],&[]),
("or.f",&[244,245,246,],&[]),
("or.pi",&[247,],&[]),
("pri",&[248,249,250,251,252,253,254,255,],&[]),
("rl",&[256,],&[]),
("rr",&[257,],&[]),
("set",&[258,],&[]),
("set.f",&[259,260,261,],&[]),
("shl",&[262,],&[]),
("shr",&[263,],&[]),
("st.f",&[264,265,266,],&[]),
("st.if",&[267,268,269,],&[]),
("st.p",&[270,271,272,273,274,275,276,277,],&[]),
("st.pi",&[278,],&[]),
("sub",&[279,280,281,282,283,284,285,286,],&[]),
("sub.f",&[287,288,289,],&[]),
("sub.i",&[290,],&[]),
("sub.pi",&[291,],&[]),
("xch.f",&[292,293,294,],&[]),
("xch.pi",&[295,],&[]),
("xor",&[296,297,298,299,300,301,302,303,],&[]),
("xor.f",&[304,305,306,],&[]),
("xor.pi",&[307,],&[]),
];
static DYNAMIC_MNEMONICS:&[u32]=&[];
static DYNAMIC_MNEMONICS_SHORTEST:&[u32]=&[];
pub static FEATURE_SETS: &[(&str,&[&str])] = &[
("default",&["tricore-pcp",]),
("pcp",&["tricore-pcp",]),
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
