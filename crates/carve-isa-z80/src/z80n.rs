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
Domain{min:0,max:65535,step:1,exact:true},
Domain{min:0,max:0,step:1,exact:true},
Domain{min:0,max:255,step:1,exact:true},
Domain{min:1,max:1,step:1,exact:true},
Domain{min:-128,max:127,step:1,exact:true},
Domain{min:2,max:2,step:1,exact:true},
Domain{min:3,max:3,step:1,exact:true},
Domain{min:4,max:4,step:1,exact:true},
Domain{min:5,max:5,step:1,exact:true},
Domain{min:7,max:7,step:1,exact:true},
Domain{min:8,max:8,step:1,exact:true},
Domain{min:16,max:16,step:1,exact:true},
Domain{min:24,max:24,step:1,exact:true},
Domain{min:32,max:32,step:1,exact:true},
Domain{min:40,max:40,step:1,exact:true},
Domain{min:6,max:6,step:1,exact:true},
Domain{min:48,max:48,step:1,exact:true},
Domain{min:56,max:56,step:1,exact:true},
];
static OPERAND_NAMES:&[&[(&str,u64)]]=&[
&[],
&[("bc",0),],
&[("b",0),],
&[("c",1),],
&[("de",1),],
&[("d",2),],
&[("e",3),],
&[("nz",0),],
&[("hl",2),],
&[("h",4),],
&[("z",1),],
&[("l",5),],
&[("nc",2),],
&[("sp",3),],
&[("c",3),],
&[("a",7),],
&[("0x0",0),],
&[("0x8",1),],
&[("0x10",2),],
&[("0x18",3),],
&[("po",4),],
&[("0x20",4),],
&[("pe",5),],
&[("0x28",5),],
&[("p",6),],
&[("af",3),],
&[("0x30",6),],
&[("m",7),],
&[("0x38",7),],
&[("(hl)",6),],
&[("0",0),],
&[("1",1),],
&[("2",2),],
&[("3",3),],
&[("4",4),],
&[("5",5),],
&[("6",6),],
&[("7",7),],
&[("ix",2),],
&[("ixh",4),],
&[("ixl",5),],
&[("0",1),],
&[("1",2),],
&[("2",3),],
&[("0",4),],
&[("0",5),],
&[("1",6),],
&[("2",7),],
&[("iy",2),],
&[("iyh",4),],
&[("iyl",5),],
];
static COMMA_NAMES:&[&[&str]]=&[
&[],
&["bc, ","","","",],
&["b, ","","","","","","","",],
&["","c, ","","","","","","",],
&["","de, ","","",],
&["","","d, ","","","","","",],
&["","","","e, ","","","","",],
&["nz, ","","","",],
&["","","hl, ","",],
&["","","","","h, ","","","",],
&["","z, ","","",],
&["","","","","","l, ","","",],
&["","","nc, ","",],
&["","","","sp, ",],
&["","","","c, ",],
&["","","","","","","","a, ",],
&["nz, ","","","","","","","",],
&["","z, ","","","","","","",],
&["","","nc, ","","","","","",],
&["","","","c, ","","","","",],
&["","","","","po, ","","","",],
&["","","","","","pe, ","","",],
&["","","","","","","p, ","",],
&["","","","af, ",],
&["","","","","","","","m, ",],
&["","","","","","","(hl), ","",],
&["0, ","","","","","","","",],
&["","1, ","","","","","","",],
&["","","2, ","","","","","",],
&["","","","3, ","","","","",],
&["","","","","4, ","","","",],
&["","","","","","5, ","","",],
&["","","","","","","6, ","",],
&["","","","","","","","7, ",],
&["","","ix, ","",],
&["","","","","ixh, ","","","",],
&["","","","","","ixl, ","","",],
&["","","iy, ","",],
&["","","","","iyh, ","","","",],
&["","","","","","iyl, ","","",],
];
static REGISTER_NAMES_0:&[&str]=&["bc","","","",];
static REGISTER_NAMES_1:&[&str]=&["b","","","","","","","",];
static REGISTER_NAMES_2:&[&str]=&["","c","","","","","","",];
static REGISTER_NAMES_3:&[&str]=&["","de","","",];
static REGISTER_NAMES_4:&[&str]=&["","","d","","","","","",];
static REGISTER_NAMES_5:&[&str]=&["","","","e","","","","",];
static REGISTER_NAMES_6:&[&str]=&["nz","","","",];
static REGISTER_NAMES_7:&[&str]=&["","","hl","",];
static REGISTER_NAMES_8:&[&str]=&["","","","","h","","","",];
static REGISTER_NAMES_9:&[&str]=&["","z","","",];
static REGISTER_NAMES_10:&[&str]=&["","","","","","l","","",];
static REGISTER_NAMES_11:&[&str]=&["","","nc","",];
static REGISTER_NAMES_12:&[&str]=&["","","","sp",];
static REGISTER_NAMES_13:&[&str]=&["","","","c",];
static REGISTER_NAMES_14:&[&str]=&["","","","","","","","a",];
static REGISTER_NAMES_15:&[&str]=&["nz","","","","","","","",];
static REGISTER_NAMES_16:&[&str]=&["0x0","","","","","","","",];
static REGISTER_NAMES_17:&[&str]=&["","z","","","","","","",];
static REGISTER_NAMES_18:&[&str]=&["","0x8","","","","","","",];
static REGISTER_NAMES_19:&[&str]=&["","","nc","","","","","",];
static REGISTER_NAMES_20:&[&str]=&["","","0x10","","","","","",];
static REGISTER_NAMES_21:&[&str]=&["","","","c","","","","",];
static REGISTER_NAMES_22:&[&str]=&["","","","0x18","","","","",];
static REGISTER_NAMES_23:&[&str]=&["","","","","po","","","",];
static REGISTER_NAMES_24:&[&str]=&["","","","","0x20","","","",];
static REGISTER_NAMES_25:&[&str]=&["","","","","","pe","","",];
static REGISTER_NAMES_26:&[&str]=&["","","","","","0x28","","",];
static REGISTER_NAMES_27:&[&str]=&["","","","","","","p","",];
static REGISTER_NAMES_28:&[&str]=&["","","","af",];
static REGISTER_NAMES_29:&[&str]=&["","","","","","","0x30","",];
static REGISTER_NAMES_30:&[&str]=&["","","","","","","","m",];
static REGISTER_NAMES_31:&[&str]=&["","","","","","","","0x38",];
static REGISTER_NAMES_32:&[&str]=&["","","","","","","(hl)","",];
static REGISTER_NAMES_33:&[&str]=&["0","","","","","","","",];
static REGISTER_NAMES_34:&[&str]=&["","1","","","","","","",];
static REGISTER_NAMES_35:&[&str]=&["","","2","","","","","",];
static REGISTER_NAMES_36:&[&str]=&["","","","3","","","","",];
static REGISTER_NAMES_37:&[&str]=&["","","","","4","","","",];
static REGISTER_NAMES_38:&[&str]=&["","","","","","5","","",];
static REGISTER_NAMES_39:&[&str]=&["","","","","","","6","",];
static REGISTER_NAMES_40:&[&str]=&["","","","","","","","7",];
static REGISTER_NAMES_41:&[&str]=&["","","ix","",];
static REGISTER_NAMES_42:&[&str]=&["","","","","ixh","","","",];
static REGISTER_NAMES_43:&[&str]=&["","","","","","ixl","","",];
static REGISTER_NAMES_44:&[&str]=&["","0","","","","","","",];
static REGISTER_NAMES_45:&[&str]=&["","","1","","","","","",];
static REGISTER_NAMES_46:&[&str]=&["","","","2","","","","",];
static REGISTER_NAMES_47:&[&str]=&["","","","","0","","","",];
static REGISTER_NAMES_48:&[&str]=&["","","","","","0","","",];
static REGISTER_NAMES_49:&[&str]=&["","","","","","","1","",];
static REGISTER_NAMES_50:&[&str]=&["","","","","","","","2",];
static REGISTER_NAMES_51:&[&str]=&["","","iy","",];
static REGISTER_NAMES_52:&[&str]=&["","","","","iyh","","","",];
static REGISTER_NAMES_53:&[&str]=&["","","","","","iyl","","",];
static FEATURES_0:&[&str]=&["z80n",];
static OPERANDS_0:&[Operand]=&[Operand{name:"imm16",kind:"immediate",class:"w",signed:false,input_signed_bits:16,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},BitSlice{instruction:16,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:0},Operand{name:"pair",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:4,value:0,width:2},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:2,domain_index:1},];
static OPERANDS_1:&[Operand]=&[Operand{name:"pair",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:4,value:0,width:2},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:2,domain_index:1},];
static OPERANDS_2:&[Operand]=&[Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_3:&[Operand]=&[Operand{name:"imm8",kind:"immediate",class:"n",signed:false,input_signed_bits:8,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:2},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_4:&[Operand]=&[Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_5:&[Operand]=&[Operand{name:"imm8",kind:"immediate",class:"n",signed:false,input_signed_bits:8,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:2},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_6:&[Operand]=&[Operand{name:"target",kind:"displacement",class:"o",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:2,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:16,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},];
static OPERANDS_7:&[Operand]=&[Operand{name:"imm16",kind:"immediate",class:"w",signed:false,input_signed_bits:16,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},BitSlice{instruction:16,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:0},Operand{name:"pair",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:4,value:0,width:2},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[],name_index:4,comma_names:4,encoded_width:2,domain_index:3},];
static OPERANDS_8:&[Operand]=&[Operand{name:"pair",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:4,value:0,width:2},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[],name_index:4,comma_names:4,encoded_width:2,domain_index:3},];
static OPERANDS_9:&[Operand]=&[Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_10:&[Operand]=&[Operand{name:"imm8",kind:"immediate",class:"n",signed:false,input_signed_bits:8,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:2},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_11:&[Operand]=&[Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_12:&[Operand]=&[Operand{name:"imm8",kind:"immediate",class:"n",signed:false,input_signed_bits:8,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:2},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_13:&[Operand]=&[Operand{name:"target",kind:"displacement",class:"o",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:2,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:16,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"condition",kind:"condition",class:"condition",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:2},],names:REGISTER_NAMES_6,lookup:&[],aliases:&[],name_index:7,comma_names:7,encoded_width:2,domain_index:1},];
static OPERANDS_14:&[Operand]=&[Operand{name:"imm16",kind:"immediate",class:"w",signed:false,input_signed_bits:16,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},BitSlice{instruction:16,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:0},Operand{name:"pair",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:4,value:0,width:2},],names:REGISTER_NAMES_7,lookup:&[],aliases:&[],name_index:8,comma_names:8,encoded_width:2,domain_index:5},];
static OPERANDS_15:&[Operand]=&[Operand{name:"imm16",kind:"address",class:"w",signed:false,input_signed_bits:16,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},BitSlice{instruction:16,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:0},];
static OPERANDS_16:&[Operand]=&[Operand{name:"pair",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:4,value:0,width:2},],names:REGISTER_NAMES_7,lookup:&[],aliases:&[],name_index:8,comma_names:8,encoded_width:2,domain_index:5},];
static OPERANDS_17:&[Operand]=&[Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},];
static OPERANDS_18:&[Operand]=&[Operand{name:"imm8",kind:"immediate",class:"n",signed:false,input_signed_bits:8,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:2},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},];
static OPERANDS_19:&[Operand]=&[Operand{name:"target",kind:"displacement",class:"o",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:2,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:16,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"condition",kind:"condition",class:"condition",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:2},],names:REGISTER_NAMES_9,lookup:&[],aliases:&[],name_index:10,comma_names:10,encoded_width:2,domain_index:3},];
static OPERANDS_20:&[Operand]=&[Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},];
static OPERANDS_21:&[Operand]=&[Operand{name:"imm8",kind:"immediate",class:"n",signed:false,input_signed_bits:8,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:2},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},];
static OPERANDS_22:&[Operand]=&[Operand{name:"target",kind:"displacement",class:"o",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:2,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:16,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"condition",kind:"condition",class:"condition",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:2},],names:REGISTER_NAMES_11,lookup:&[],aliases:&[],name_index:12,comma_names:12,encoded_width:2,domain_index:5},];
static OPERANDS_23:&[Operand]=&[Operand{name:"imm16",kind:"immediate",class:"w",signed:false,input_signed_bits:16,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},BitSlice{instruction:16,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:0},Operand{name:"pair",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:4,value:0,width:2},],names:REGISTER_NAMES_12,lookup:&[],aliases:&[],name_index:13,comma_names:13,encoded_width:2,domain_index:6},];
static OPERANDS_24:&[Operand]=&[Operand{name:"pair",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:4,value:0,width:2},],names:REGISTER_NAMES_12,lookup:&[],aliases:&[],name_index:13,comma_names:13,encoded_width:2,domain_index:6},];
static OPERANDS_25:&[Operand]=&[Operand{name:"imm8",kind:"immediate",class:"n",signed:false,input_signed_bits:8,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:2},];
static OPERANDS_26:&[Operand]=&[Operand{name:"target",kind:"displacement",class:"o",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:2,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:16,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"condition",kind:"condition",class:"condition",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:2},],names:REGISTER_NAMES_13,lookup:&[],aliases:&[],name_index:14,comma_names:14,encoded_width:2,domain_index:6},];
static OPERANDS_27:&[Operand]=&[Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
static OPERANDS_28:&[Operand]=&[Operand{name:"imm8",kind:"immediate",class:"n",signed:false,input_signed_bits:8,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:2},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
static OPERANDS_29:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_30:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_31:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_32:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_33:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},];
static OPERANDS_34:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},];
static OPERANDS_35:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_36:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
static OPERANDS_37:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_38:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_39:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_40:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_41:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},];
static OPERANDS_42:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},];
static OPERANDS_43:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_44:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
static OPERANDS_45:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_46:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_47:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_48:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_49:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},];
static OPERANDS_50:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},];
static OPERANDS_51:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_52:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
static OPERANDS_53:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_54:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_55:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_56:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_57:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},];
static OPERANDS_58:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},];
static OPERANDS_59:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_60:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
static OPERANDS_61:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_62:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_63:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_64:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_65:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},];
static OPERANDS_66:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},];
static OPERANDS_67:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},];
static OPERANDS_68:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
static OPERANDS_69:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_70:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_71:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_72:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_73:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},];
static OPERANDS_74:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},];
static OPERANDS_75:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},];
static OPERANDS_76:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
static OPERANDS_77:&[Operand]=&[Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_78:&[Operand]=&[Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_79:&[Operand]=&[Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_80:&[Operand]=&[Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_81:&[Operand]=&[Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},];
static OPERANDS_82:&[Operand]=&[Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},];
static OPERANDS_83:&[Operand]=&[Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
static OPERANDS_84:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_85:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_86:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_87:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_88:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},];
static OPERANDS_89:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},];
static OPERANDS_90:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
static OPERANDS_91:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
static OPERANDS_92:&[Operand]=&[Operand{name:"condition",kind:"condition",class:"condition",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_15,lookup:&[],aliases:&[],name_index:7,comma_names:16,encoded_width:3,domain_index:1},];
static OPERANDS_93:&[Operand]=&[Operand{name:"target",kind:"address",class:"a",signed:false,input_signed_bits:16,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},BitSlice{instruction:16,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:0},Operand{name:"condition",kind:"condition",class:"condition",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_15,lookup:&[],aliases:&[],name_index:7,comma_names:16,encoded_width:3,domain_index:1},];
static OPERANDS_94:&[Operand]=&[Operand{name:"target",kind:"address",class:"a",signed:false,input_signed_bits:16,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},BitSlice{instruction:16,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:0},];
static OPERANDS_95:&[Operand]=&[Operand{name:"vector",kind:"address",class:"address",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:8,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_16,lookup:&[],aliases:&[],name_index:16,comma_names:0,encoded_width:3,domain_index:1},];
static OPERANDS_96:&[Operand]=&[Operand{name:"condition",kind:"condition",class:"condition",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_17,lookup:&[],aliases:&[],name_index:10,comma_names:17,encoded_width:3,domain_index:3},];
static OPERANDS_97:&[Operand]=&[Operand{name:"target",kind:"address",class:"a",signed:false,input_signed_bits:16,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},BitSlice{instruction:16,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:0},Operand{name:"condition",kind:"condition",class:"condition",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_17,lookup:&[],aliases:&[],name_index:10,comma_names:17,encoded_width:3,domain_index:3},];
static OPERANDS_98:&[Operand]=&[Operand{name:"vector",kind:"address",class:"address",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:8,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_18,lookup:&[],aliases:&[],name_index:17,comma_names:0,encoded_width:3,domain_index:10},];
static OPERANDS_99:&[Operand]=&[Operand{name:"condition",kind:"condition",class:"condition",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_19,lookup:&[],aliases:&[],name_index:12,comma_names:18,encoded_width:3,domain_index:5},];
static OPERANDS_100:&[Operand]=&[Operand{name:"target",kind:"address",class:"a",signed:false,input_signed_bits:16,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},BitSlice{instruction:16,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:0},Operand{name:"condition",kind:"condition",class:"condition",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_19,lookup:&[],aliases:&[],name_index:12,comma_names:18,encoded_width:3,domain_index:5},];
static OPERANDS_101:&[Operand]=&[Operand{name:"vector",kind:"address",class:"address",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:8,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_20,lookup:&[],aliases:&[],name_index:18,comma_names:0,encoded_width:3,domain_index:11},];
static OPERANDS_102:&[Operand]=&[Operand{name:"condition",kind:"condition",class:"condition",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_21,lookup:&[],aliases:&[],name_index:14,comma_names:19,encoded_width:3,domain_index:6},];
static OPERANDS_103:&[Operand]=&[Operand{name:"target",kind:"address",class:"a",signed:false,input_signed_bits:16,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},BitSlice{instruction:16,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:0},Operand{name:"condition",kind:"condition",class:"condition",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_21,lookup:&[],aliases:&[],name_index:14,comma_names:19,encoded_width:3,domain_index:6},];
static OPERANDS_104:&[Operand]=&[Operand{name:"vector",kind:"address",class:"address",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:8,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_22,lookup:&[],aliases:&[],name_index:19,comma_names:0,encoded_width:3,domain_index:12},];
static OPERANDS_105:&[Operand]=&[Operand{name:"condition",kind:"condition",class:"condition",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_23,lookup:&[],aliases:&[],name_index:20,comma_names:20,encoded_width:3,domain_index:7},];
static OPERANDS_106:&[Operand]=&[Operand{name:"target",kind:"address",class:"a",signed:false,input_signed_bits:16,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},BitSlice{instruction:16,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:0},Operand{name:"condition",kind:"condition",class:"condition",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_23,lookup:&[],aliases:&[],name_index:20,comma_names:20,encoded_width:3,domain_index:7},];
static OPERANDS_107:&[Operand]=&[Operand{name:"vector",kind:"address",class:"address",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:8,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_24,lookup:&[],aliases:&[],name_index:21,comma_names:0,encoded_width:3,domain_index:13},];
static OPERANDS_108:&[Operand]=&[Operand{name:"condition",kind:"condition",class:"condition",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_25,lookup:&[],aliases:&[],name_index:22,comma_names:21,encoded_width:3,domain_index:8},];
static OPERANDS_109:&[Operand]=&[Operand{name:"target",kind:"address",class:"a",signed:false,input_signed_bits:16,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},BitSlice{instruction:16,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:0},Operand{name:"condition",kind:"condition",class:"condition",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_25,lookup:&[],aliases:&[],name_index:22,comma_names:21,encoded_width:3,domain_index:8},];
static OPERANDS_110:&[Operand]=&[Operand{name:"vector",kind:"address",class:"address",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:8,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_26,lookup:&[],aliases:&[],name_index:23,comma_names:0,encoded_width:3,domain_index:14},];
static OPERANDS_111:&[Operand]=&[Operand{name:"condition",kind:"condition",class:"condition",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_27,lookup:&[],aliases:&[],name_index:24,comma_names:22,encoded_width:3,domain_index:15},];
static OPERANDS_112:&[Operand]=&[Operand{name:"pair",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:4,value:0,width:2},],names:REGISTER_NAMES_28,lookup:&[],aliases:&[],name_index:25,comma_names:23,encoded_width:2,domain_index:6},];
static OPERANDS_113:&[Operand]=&[Operand{name:"target",kind:"address",class:"a",signed:false,input_signed_bits:16,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},BitSlice{instruction:16,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:0},Operand{name:"condition",kind:"condition",class:"condition",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_27,lookup:&[],aliases:&[],name_index:24,comma_names:22,encoded_width:3,domain_index:15},];
static OPERANDS_114:&[Operand]=&[Operand{name:"vector",kind:"address",class:"address",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:8,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_29,lookup:&[],aliases:&[],name_index:26,comma_names:0,encoded_width:3,domain_index:16},];
static OPERANDS_115:&[Operand]=&[Operand{name:"condition",kind:"condition",class:"condition",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_30,lookup:&[],aliases:&[],name_index:27,comma_names:24,encoded_width:3,domain_index:9},];
static OPERANDS_116:&[Operand]=&[Operand{name:"target",kind:"address",class:"a",signed:false,input_signed_bits:16,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},BitSlice{instruction:16,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:0},Operand{name:"condition",kind:"condition",class:"condition",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_30,lookup:&[],aliases:&[],name_index:27,comma_names:24,encoded_width:3,domain_index:9},];
static OPERANDS_117:&[Operand]=&[Operand{name:"vector",kind:"address",class:"address",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:8,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:3,value:0,width:3},],names:REGISTER_NAMES_31,lookup:&[],aliases:&[],name_index:28,comma_names:0,encoded_width:3,domain_index:17},];
static OPERANDS_118:&[Operand]=&[Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_119:&[Operand]=&[Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_120:&[Operand]=&[Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_121:&[Operand]=&[Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_122:&[Operand]=&[Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},];
static OPERANDS_123:&[Operand]=&[Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},];
static OPERANDS_124:&[Operand]=&[Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_32,lookup:&[],aliases:&[],name_index:29,comma_names:25,encoded_width:3,domain_index:15},];
static OPERANDS_125:&[Operand]=&[Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
static OPERANDS_126:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_33,lookup:&[],aliases:&[],name_index:30,comma_names:26,encoded_width:3,domain_index:1},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_127:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_33,lookup:&[],aliases:&[],name_index:30,comma_names:26,encoded_width:3,domain_index:1},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_128:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_33,lookup:&[],aliases:&[],name_index:30,comma_names:26,encoded_width:3,domain_index:1},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_129:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_33,lookup:&[],aliases:&[],name_index:30,comma_names:26,encoded_width:3,domain_index:1},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_130:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_33,lookup:&[],aliases:&[],name_index:30,comma_names:26,encoded_width:3,domain_index:1},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},];
static OPERANDS_131:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_33,lookup:&[],aliases:&[],name_index:30,comma_names:26,encoded_width:3,domain_index:1},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},];
static OPERANDS_132:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_33,lookup:&[],aliases:&[],name_index:30,comma_names:26,encoded_width:3,domain_index:1},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_32,lookup:&[],aliases:&[],name_index:29,comma_names:25,encoded_width:3,domain_index:15},];
static OPERANDS_133:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_33,lookup:&[],aliases:&[],name_index:30,comma_names:26,encoded_width:3,domain_index:1},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
static OPERANDS_134:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_34,lookup:&[],aliases:&[],name_index:31,comma_names:27,encoded_width:3,domain_index:3},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_135:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_34,lookup:&[],aliases:&[],name_index:31,comma_names:27,encoded_width:3,domain_index:3},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_136:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_34,lookup:&[],aliases:&[],name_index:31,comma_names:27,encoded_width:3,domain_index:3},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_137:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_34,lookup:&[],aliases:&[],name_index:31,comma_names:27,encoded_width:3,domain_index:3},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_138:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_34,lookup:&[],aliases:&[],name_index:31,comma_names:27,encoded_width:3,domain_index:3},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},];
static OPERANDS_139:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_34,lookup:&[],aliases:&[],name_index:31,comma_names:27,encoded_width:3,domain_index:3},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},];
static OPERANDS_140:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_34,lookup:&[],aliases:&[],name_index:31,comma_names:27,encoded_width:3,domain_index:3},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_32,lookup:&[],aliases:&[],name_index:29,comma_names:25,encoded_width:3,domain_index:15},];
static OPERANDS_141:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_34,lookup:&[],aliases:&[],name_index:31,comma_names:27,encoded_width:3,domain_index:3},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
static OPERANDS_142:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_35,lookup:&[],aliases:&[],name_index:32,comma_names:28,encoded_width:3,domain_index:5},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_143:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_35,lookup:&[],aliases:&[],name_index:32,comma_names:28,encoded_width:3,domain_index:5},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_144:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_35,lookup:&[],aliases:&[],name_index:32,comma_names:28,encoded_width:3,domain_index:5},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_145:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_35,lookup:&[],aliases:&[],name_index:32,comma_names:28,encoded_width:3,domain_index:5},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_146:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_35,lookup:&[],aliases:&[],name_index:32,comma_names:28,encoded_width:3,domain_index:5},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},];
static OPERANDS_147:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_35,lookup:&[],aliases:&[],name_index:32,comma_names:28,encoded_width:3,domain_index:5},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},];
static OPERANDS_148:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_35,lookup:&[],aliases:&[],name_index:32,comma_names:28,encoded_width:3,domain_index:5},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_32,lookup:&[],aliases:&[],name_index:29,comma_names:25,encoded_width:3,domain_index:15},];
static OPERANDS_149:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_35,lookup:&[],aliases:&[],name_index:32,comma_names:28,encoded_width:3,domain_index:5},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
static OPERANDS_150:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_36,lookup:&[],aliases:&[],name_index:33,comma_names:29,encoded_width:3,domain_index:6},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_151:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_36,lookup:&[],aliases:&[],name_index:33,comma_names:29,encoded_width:3,domain_index:6},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_152:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_36,lookup:&[],aliases:&[],name_index:33,comma_names:29,encoded_width:3,domain_index:6},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_153:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_36,lookup:&[],aliases:&[],name_index:33,comma_names:29,encoded_width:3,domain_index:6},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_154:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_36,lookup:&[],aliases:&[],name_index:33,comma_names:29,encoded_width:3,domain_index:6},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},];
static OPERANDS_155:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_36,lookup:&[],aliases:&[],name_index:33,comma_names:29,encoded_width:3,domain_index:6},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},];
static OPERANDS_156:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_36,lookup:&[],aliases:&[],name_index:33,comma_names:29,encoded_width:3,domain_index:6},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_32,lookup:&[],aliases:&[],name_index:29,comma_names:25,encoded_width:3,domain_index:15},];
static OPERANDS_157:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_36,lookup:&[],aliases:&[],name_index:33,comma_names:29,encoded_width:3,domain_index:6},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
static OPERANDS_158:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_37,lookup:&[],aliases:&[],name_index:34,comma_names:30,encoded_width:3,domain_index:7},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_159:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_37,lookup:&[],aliases:&[],name_index:34,comma_names:30,encoded_width:3,domain_index:7},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_160:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_37,lookup:&[],aliases:&[],name_index:34,comma_names:30,encoded_width:3,domain_index:7},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_161:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_37,lookup:&[],aliases:&[],name_index:34,comma_names:30,encoded_width:3,domain_index:7},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_162:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_37,lookup:&[],aliases:&[],name_index:34,comma_names:30,encoded_width:3,domain_index:7},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},];
static OPERANDS_163:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_37,lookup:&[],aliases:&[],name_index:34,comma_names:30,encoded_width:3,domain_index:7},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},];
static OPERANDS_164:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_37,lookup:&[],aliases:&[],name_index:34,comma_names:30,encoded_width:3,domain_index:7},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_32,lookup:&[],aliases:&[],name_index:29,comma_names:25,encoded_width:3,domain_index:15},];
static OPERANDS_165:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_37,lookup:&[],aliases:&[],name_index:34,comma_names:30,encoded_width:3,domain_index:7},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
static OPERANDS_166:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_38,lookup:&[],aliases:&[],name_index:35,comma_names:31,encoded_width:3,domain_index:8},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_167:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_38,lookup:&[],aliases:&[],name_index:35,comma_names:31,encoded_width:3,domain_index:8},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_168:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_38,lookup:&[],aliases:&[],name_index:35,comma_names:31,encoded_width:3,domain_index:8},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_169:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_38,lookup:&[],aliases:&[],name_index:35,comma_names:31,encoded_width:3,domain_index:8},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_170:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_38,lookup:&[],aliases:&[],name_index:35,comma_names:31,encoded_width:3,domain_index:8},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},];
static OPERANDS_171:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_38,lookup:&[],aliases:&[],name_index:35,comma_names:31,encoded_width:3,domain_index:8},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},];
static OPERANDS_172:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_38,lookup:&[],aliases:&[],name_index:35,comma_names:31,encoded_width:3,domain_index:8},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_32,lookup:&[],aliases:&[],name_index:29,comma_names:25,encoded_width:3,domain_index:15},];
static OPERANDS_173:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_38,lookup:&[],aliases:&[],name_index:35,comma_names:31,encoded_width:3,domain_index:8},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
static OPERANDS_174:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_39,lookup:&[],aliases:&[],name_index:36,comma_names:32,encoded_width:3,domain_index:15},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_175:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_39,lookup:&[],aliases:&[],name_index:36,comma_names:32,encoded_width:3,domain_index:15},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_176:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_39,lookup:&[],aliases:&[],name_index:36,comma_names:32,encoded_width:3,domain_index:15},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_177:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_39,lookup:&[],aliases:&[],name_index:36,comma_names:32,encoded_width:3,domain_index:15},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_178:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_39,lookup:&[],aliases:&[],name_index:36,comma_names:32,encoded_width:3,domain_index:15},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},];
static OPERANDS_179:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_39,lookup:&[],aliases:&[],name_index:36,comma_names:32,encoded_width:3,domain_index:15},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},];
static OPERANDS_180:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_39,lookup:&[],aliases:&[],name_index:36,comma_names:32,encoded_width:3,domain_index:15},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_32,lookup:&[],aliases:&[],name_index:29,comma_names:25,encoded_width:3,domain_index:15},];
static OPERANDS_181:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_39,lookup:&[],aliases:&[],name_index:36,comma_names:32,encoded_width:3,domain_index:15},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
static OPERANDS_182:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_40,lookup:&[],aliases:&[],name_index:37,comma_names:33,encoded_width:3,domain_index:9},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_183:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_40,lookup:&[],aliases:&[],name_index:37,comma_names:33,encoded_width:3,domain_index:9},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_184:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_40,lookup:&[],aliases:&[],name_index:37,comma_names:33,encoded_width:3,domain_index:9},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_185:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_40,lookup:&[],aliases:&[],name_index:37,comma_names:33,encoded_width:3,domain_index:9},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_186:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_40,lookup:&[],aliases:&[],name_index:37,comma_names:33,encoded_width:3,domain_index:9},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},];
static OPERANDS_187:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_40,lookup:&[],aliases:&[],name_index:37,comma_names:33,encoded_width:3,domain_index:9},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},];
static OPERANDS_188:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_40,lookup:&[],aliases:&[],name_index:37,comma_names:33,encoded_width:3,domain_index:9},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_32,lookup:&[],aliases:&[],name_index:29,comma_names:25,encoded_width:3,domain_index:15},];
static OPERANDS_189:&[Operand]=&[Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_40,lookup:&[],aliases:&[],name_index:37,comma_names:33,encoded_width:3,domain_index:9},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
static OPERANDS_190:&[Operand]=&[Operand{name:"pair",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:2},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:2,domain_index:1},];
static OPERANDS_191:&[Operand]=&[Operand{name:"pair",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:2},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[],name_index:4,comma_names:4,encoded_width:2,domain_index:3},];
static OPERANDS_192:&[Operand]=&[Operand{name:"imm16",kind:"immediate",class:"w",signed:false,input_signed_bits:16,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:0},Operand{name:"pair",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:2},],names:REGISTER_NAMES_41,lookup:&[],aliases:&[],name_index:38,comma_names:34,encoded_width:2,domain_index:5},];
static OPERANDS_193:&[Operand]=&[Operand{name:"imm16",kind:"address",class:"w",signed:false,input_signed_bits:16,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:0},];
static OPERANDS_194:&[Operand]=&[Operand{name:"pair",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:2},],names:REGISTER_NAMES_41,lookup:&[],aliases:&[],name_index:38,comma_names:34,encoded_width:2,domain_index:5},];
static OPERANDS_195:&[Operand]=&[Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_42,lookup:&[],aliases:&[],name_index:39,comma_names:35,encoded_width:3,domain_index:7},];
static OPERANDS_196:&[Operand]=&[Operand{name:"imm8",kind:"immediate",class:"n",signed:false,input_signed_bits:8,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:2},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_42,lookup:&[],aliases:&[],name_index:39,comma_names:35,encoded_width:3,domain_index:7},];
static OPERANDS_197:&[Operand]=&[Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_43,lookup:&[],aliases:&[],name_index:40,comma_names:36,encoded_width:3,domain_index:8},];
static OPERANDS_198:&[Operand]=&[Operand{name:"imm8",kind:"immediate",class:"n",signed:false,input_signed_bits:8,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:2},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_43,lookup:&[],aliases:&[],name_index:40,comma_names:36,encoded_width:3,domain_index:8},];
static OPERANDS_199:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"o",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},];
static OPERANDS_200:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"o",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"imm8",kind:"immediate",class:"n",signed:false,input_signed_bits:8,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:2},];
static OPERANDS_201:&[Operand]=&[Operand{name:"pair",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:2},],names:REGISTER_NAMES_12,lookup:&[],aliases:&[],name_index:13,comma_names:13,encoded_width:2,domain_index:6},];
static OPERANDS_202:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_42,lookup:&[],aliases:&[],name_index:39,comma_names:35,encoded_width:3,domain_index:7},];
static OPERANDS_203:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_43,lookup:&[],aliases:&[],name_index:40,comma_names:36,encoded_width:3,domain_index:8},];
static OPERANDS_204:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"o",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_205:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_42,lookup:&[],aliases:&[],name_index:39,comma_names:35,encoded_width:3,domain_index:7},];
static OPERANDS_206:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_43,lookup:&[],aliases:&[],name_index:40,comma_names:36,encoded_width:3,domain_index:8},];
static OPERANDS_207:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"o",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_208:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_42,lookup:&[],aliases:&[],name_index:39,comma_names:35,encoded_width:3,domain_index:7},];
static OPERANDS_209:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_43,lookup:&[],aliases:&[],name_index:40,comma_names:36,encoded_width:3,domain_index:8},];
static OPERANDS_210:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"o",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_211:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_42,lookup:&[],aliases:&[],name_index:39,comma_names:35,encoded_width:3,domain_index:7},];
static OPERANDS_212:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_43,lookup:&[],aliases:&[],name_index:40,comma_names:36,encoded_width:3,domain_index:8},];
static OPERANDS_213:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"o",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_214:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_42,lookup:&[],aliases:&[],name_index:39,comma_names:35,encoded_width:3,domain_index:7},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_215:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_42,lookup:&[],aliases:&[],name_index:39,comma_names:35,encoded_width:3,domain_index:7},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_216:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_42,lookup:&[],aliases:&[],name_index:39,comma_names:35,encoded_width:3,domain_index:7},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_217:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_42,lookup:&[],aliases:&[],name_index:39,comma_names:35,encoded_width:3,domain_index:7},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_218:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_42,lookup:&[],aliases:&[],name_index:39,comma_names:35,encoded_width:3,domain_index:7},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_42,lookup:&[],aliases:&[],name_index:39,comma_names:35,encoded_width:3,domain_index:7},];
static OPERANDS_219:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_42,lookup:&[],aliases:&[],name_index:39,comma_names:35,encoded_width:3,domain_index:7},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_43,lookup:&[],aliases:&[],name_index:40,comma_names:36,encoded_width:3,domain_index:8},];
static OPERANDS_220:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"o",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},];
static OPERANDS_221:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_42,lookup:&[],aliases:&[],name_index:39,comma_names:35,encoded_width:3,domain_index:7},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
static OPERANDS_222:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_43,lookup:&[],aliases:&[],name_index:40,comma_names:36,encoded_width:3,domain_index:8},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_223:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_43,lookup:&[],aliases:&[],name_index:40,comma_names:36,encoded_width:3,domain_index:8},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_224:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_43,lookup:&[],aliases:&[],name_index:40,comma_names:36,encoded_width:3,domain_index:8},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_225:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_43,lookup:&[],aliases:&[],name_index:40,comma_names:36,encoded_width:3,domain_index:8},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_226:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_43,lookup:&[],aliases:&[],name_index:40,comma_names:36,encoded_width:3,domain_index:8},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_42,lookup:&[],aliases:&[],name_index:39,comma_names:35,encoded_width:3,domain_index:7},];
static OPERANDS_227:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_43,lookup:&[],aliases:&[],name_index:40,comma_names:36,encoded_width:3,domain_index:8},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_43,lookup:&[],aliases:&[],name_index:40,comma_names:36,encoded_width:3,domain_index:8},];
static OPERANDS_228:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"o",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},];
static OPERANDS_229:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_43,lookup:&[],aliases:&[],name_index:40,comma_names:36,encoded_width:3,domain_index:8},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
static OPERANDS_230:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"o",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_231:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"o",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_232:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"o",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_233:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"o",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_234:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"o",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},];
static OPERANDS_235:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"o",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},];
static OPERANDS_236:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"o",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
static OPERANDS_237:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_42,lookup:&[],aliases:&[],name_index:39,comma_names:35,encoded_width:3,domain_index:7},];
static OPERANDS_238:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_43,lookup:&[],aliases:&[],name_index:40,comma_names:36,encoded_width:3,domain_index:8},];
static OPERANDS_239:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"o",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
static OPERANDS_240:&[Operand]=&[Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_42,lookup:&[],aliases:&[],name_index:39,comma_names:35,encoded_width:3,domain_index:7},];
static OPERANDS_241:&[Operand]=&[Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_43,lookup:&[],aliases:&[],name_index:40,comma_names:36,encoded_width:3,domain_index:8},];
static OPERANDS_242:&[Operand]=&[Operand{name:"imm8",kind:"immediate",class:"n",signed:false,input_signed_bits:8,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:2},];
static OPERANDS_243:&[Operand]=&[Operand{name:"imm16",kind:"immediate",class:"w",signed:false,input_signed_bits:16,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:0},];
static OPERANDS_244:&[Operand]=&[Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_245:&[Operand]=&[Operand{name:"imm16",kind:"address",class:"w",signed:false,input_signed_bits:16,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:0},Operand{name:"pair",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:2},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:2,domain_index:1},];
static OPERANDS_246:&[Operand]=&[Operand{name:"mode",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_33,lookup:&[],aliases:&[],name_index:30,comma_names:26,encoded_width:3,domain_index:1},];
static OPERANDS_247:&[Operand]=&[Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_248:&[Operand]=&[Operand{name:"mode",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:-1,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_44,lookup:&[],aliases:&[],name_index:41,comma_names:0,encoded_width:3,domain_index:1},];
static OPERANDS_249:&[Operand]=&[Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_250:&[Operand]=&[Operand{name:"imm16",kind:"address",class:"w",signed:false,input_signed_bits:16,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:0},Operand{name:"pair",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:2},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[],name_index:4,comma_names:4,encoded_width:2,domain_index:3},];
static OPERANDS_251:&[Operand]=&[Operand{name:"mode",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:-1,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_45,lookup:&[],aliases:&[],name_index:42,comma_names:0,encoded_width:3,domain_index:3},];
static OPERANDS_252:&[Operand]=&[Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_253:&[Operand]=&[Operand{name:"mode",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:-1,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_46,lookup:&[],aliases:&[],name_index:43,comma_names:0,encoded_width:3,domain_index:5},];
static OPERANDS_254:&[Operand]=&[Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},];
static OPERANDS_255:&[Operand]=&[Operand{name:"pair",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:2},],names:REGISTER_NAMES_7,lookup:&[],aliases:&[],name_index:8,comma_names:8,encoded_width:2,domain_index:5},];
static OPERANDS_256:&[Operand]=&[Operand{name:"imm16",kind:"address",class:"w",signed:false,input_signed_bits:16,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:0},Operand{name:"pair",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:2},],names:REGISTER_NAMES_7,lookup:&[],aliases:&[],name_index:8,comma_names:8,encoded_width:2,domain_index:5},];
static OPERANDS_257:&[Operand]=&[Operand{name:"mode",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:-4,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_47,lookup:&[],aliases:&[],name_index:44,comma_names:0,encoded_width:3,domain_index:1},];
static OPERANDS_258:&[Operand]=&[Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},];
static OPERANDS_259:&[Operand]=&[Operand{name:"mode",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:-5,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_48,lookup:&[],aliases:&[],name_index:45,comma_names:0,encoded_width:3,domain_index:1},];
static OPERANDS_260:&[Operand]=&[Operand{name:"imm16",kind:"address",class:"w",signed:false,input_signed_bits:16,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:0},Operand{name:"pair",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:2},],names:REGISTER_NAMES_12,lookup:&[],aliases:&[],name_index:13,comma_names:13,encoded_width:2,domain_index:6},];
static OPERANDS_261:&[Operand]=&[Operand{name:"mode",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:-5,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_49,lookup:&[],aliases:&[],name_index:46,comma_names:0,encoded_width:3,domain_index:3},];
static OPERANDS_262:&[Operand]=&[Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
static OPERANDS_263:&[Operand]=&[Operand{name:"mode",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:-5,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_50,lookup:&[],aliases:&[],name_index:47,comma_names:0,encoded_width:3,domain_index:5},];
static OPERANDS_264:&[Operand]=&[Operand{name:"imm16",kind:"immediate",class:"w",signed:false,input_signed_bits:16,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:0},];
static OPERANDS_265:&[Operand]=&[Operand{name:"imm8",kind:"immediate",class:"n",signed:false,input_signed_bits:8,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:2},Operand{name:"imm8_2",kind:"immediate",class:"n",signed:false,input_signed_bits:8,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:2},];
static OPERANDS_266:&[Operand]=&[Operand{name:"imm16",kind:"immediate",class:"w",signed:false,input_signed_bits:16,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:0},Operand{name:"pair",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:2},],names:REGISTER_NAMES_51,lookup:&[],aliases:&[],name_index:48,comma_names:37,encoded_width:2,domain_index:5},];
static OPERANDS_267:&[Operand]=&[Operand{name:"pair",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:12,value:0,width:2},],names:REGISTER_NAMES_51,lookup:&[],aliases:&[],name_index:48,comma_names:37,encoded_width:2,domain_index:5},];
static OPERANDS_268:&[Operand]=&[Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_52,lookup:&[],aliases:&[],name_index:49,comma_names:38,encoded_width:3,domain_index:7},];
static OPERANDS_269:&[Operand]=&[Operand{name:"imm8",kind:"immediate",class:"n",signed:false,input_signed_bits:8,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:2},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_52,lookup:&[],aliases:&[],name_index:49,comma_names:38,encoded_width:3,domain_index:7},];
static OPERANDS_270:&[Operand]=&[Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_53,lookup:&[],aliases:&[],name_index:50,comma_names:39,encoded_width:3,domain_index:8},];
static OPERANDS_271:&[Operand]=&[Operand{name:"imm8",kind:"immediate",class:"n",signed:false,input_signed_bits:8,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:2},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_53,lookup:&[],aliases:&[],name_index:50,comma_names:39,encoded_width:3,domain_index:8},];
static OPERANDS_272:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_52,lookup:&[],aliases:&[],name_index:49,comma_names:38,encoded_width:3,domain_index:7},];
static OPERANDS_273:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_53,lookup:&[],aliases:&[],name_index:50,comma_names:39,encoded_width:3,domain_index:8},];
static OPERANDS_274:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_52,lookup:&[],aliases:&[],name_index:49,comma_names:38,encoded_width:3,domain_index:7},];
static OPERANDS_275:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_53,lookup:&[],aliases:&[],name_index:50,comma_names:39,encoded_width:3,domain_index:8},];
static OPERANDS_276:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_52,lookup:&[],aliases:&[],name_index:49,comma_names:38,encoded_width:3,domain_index:7},];
static OPERANDS_277:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_53,lookup:&[],aliases:&[],name_index:50,comma_names:39,encoded_width:3,domain_index:8},];
static OPERANDS_278:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_52,lookup:&[],aliases:&[],name_index:49,comma_names:38,encoded_width:3,domain_index:7},];
static OPERANDS_279:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_53,lookup:&[],aliases:&[],name_index:50,comma_names:39,encoded_width:3,domain_index:8},];
static OPERANDS_280:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_52,lookup:&[],aliases:&[],name_index:49,comma_names:38,encoded_width:3,domain_index:7},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_281:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_52,lookup:&[],aliases:&[],name_index:49,comma_names:38,encoded_width:3,domain_index:7},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_282:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_52,lookup:&[],aliases:&[],name_index:49,comma_names:38,encoded_width:3,domain_index:7},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_283:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_52,lookup:&[],aliases:&[],name_index:49,comma_names:38,encoded_width:3,domain_index:7},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_284:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_52,lookup:&[],aliases:&[],name_index:49,comma_names:38,encoded_width:3,domain_index:7},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_52,lookup:&[],aliases:&[],name_index:49,comma_names:38,encoded_width:3,domain_index:7},];
static OPERANDS_285:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_52,lookup:&[],aliases:&[],name_index:49,comma_names:38,encoded_width:3,domain_index:7},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_53,lookup:&[],aliases:&[],name_index:50,comma_names:39,encoded_width:3,domain_index:8},];
static OPERANDS_286:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_52,lookup:&[],aliases:&[],name_index:49,comma_names:38,encoded_width:3,domain_index:7},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
static OPERANDS_287:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_53,lookup:&[],aliases:&[],name_index:50,comma_names:39,encoded_width:3,domain_index:8},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_288:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_53,lookup:&[],aliases:&[],name_index:50,comma_names:39,encoded_width:3,domain_index:8},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_289:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_53,lookup:&[],aliases:&[],name_index:50,comma_names:39,encoded_width:3,domain_index:8},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_290:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_53,lookup:&[],aliases:&[],name_index:50,comma_names:39,encoded_width:3,domain_index:8},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_291:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_53,lookup:&[],aliases:&[],name_index:50,comma_names:39,encoded_width:3,domain_index:8},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_52,lookup:&[],aliases:&[],name_index:49,comma_names:38,encoded_width:3,domain_index:7},];
static OPERANDS_292:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_53,lookup:&[],aliases:&[],name_index:50,comma_names:39,encoded_width:3,domain_index:8},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_53,lookup:&[],aliases:&[],name_index:50,comma_names:39,encoded_width:3,domain_index:8},];
static OPERANDS_293:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_53,lookup:&[],aliases:&[],name_index:50,comma_names:39,encoded_width:3,domain_index:8},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
static OPERANDS_294:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_52,lookup:&[],aliases:&[],name_index:49,comma_names:38,encoded_width:3,domain_index:7},];
static OPERANDS_295:&[Operand]=&[Operand{name:"dst",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:11,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_53,lookup:&[],aliases:&[],name_index:50,comma_names:39,encoded_width:3,domain_index:8},];
static OPERANDS_296:&[Operand]=&[Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_52,lookup:&[],aliases:&[],name_index:49,comma_names:38,encoded_width:3,domain_index:7},];
static OPERANDS_297:&[Operand]=&[Operand{name:"src",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:3},],names:REGISTER_NAMES_53,lookup:&[],aliases:&[],name_index:50,comma_names:39,encoded_width:3,domain_index:8},];
static OPERANDS_298:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_299:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_300:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_301:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_302:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},];
static OPERANDS_303:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},];
static OPERANDS_304:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},];
static OPERANDS_305:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
static OPERANDS_306:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_33,lookup:&[],aliases:&[],name_index:30,comma_names:26,encoded_width:3,domain_index:1},];
static OPERANDS_307:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_34,lookup:&[],aliases:&[],name_index:31,comma_names:27,encoded_width:3,domain_index:3},];
static OPERANDS_308:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_35,lookup:&[],aliases:&[],name_index:32,comma_names:28,encoded_width:3,domain_index:5},];
static OPERANDS_309:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_36,lookup:&[],aliases:&[],name_index:33,comma_names:29,encoded_width:3,domain_index:6},];
static OPERANDS_310:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_37,lookup:&[],aliases:&[],name_index:34,comma_names:30,encoded_width:3,domain_index:7},];
static OPERANDS_311:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_38,lookup:&[],aliases:&[],name_index:35,comma_names:31,encoded_width:3,domain_index:8},];
static OPERANDS_312:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_39,lookup:&[],aliases:&[],name_index:36,comma_names:32,encoded_width:3,domain_index:15},];
static OPERANDS_313:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_40,lookup:&[],aliases:&[],name_index:37,comma_names:33,encoded_width:3,domain_index:9},];
static OPERANDS_314:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_33,lookup:&[],aliases:&[],name_index:30,comma_names:26,encoded_width:3,domain_index:1},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_315:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_33,lookup:&[],aliases:&[],name_index:30,comma_names:26,encoded_width:3,domain_index:1},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_316:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_33,lookup:&[],aliases:&[],name_index:30,comma_names:26,encoded_width:3,domain_index:1},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_317:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_33,lookup:&[],aliases:&[],name_index:30,comma_names:26,encoded_width:3,domain_index:1},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_318:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_33,lookup:&[],aliases:&[],name_index:30,comma_names:26,encoded_width:3,domain_index:1},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},];
static OPERANDS_319:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_33,lookup:&[],aliases:&[],name_index:30,comma_names:26,encoded_width:3,domain_index:1},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},];
static OPERANDS_320:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_33,lookup:&[],aliases:&[],name_index:30,comma_names:26,encoded_width:3,domain_index:1},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
static OPERANDS_321:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_34,lookup:&[],aliases:&[],name_index:31,comma_names:27,encoded_width:3,domain_index:3},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_322:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_34,lookup:&[],aliases:&[],name_index:31,comma_names:27,encoded_width:3,domain_index:3},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_323:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_34,lookup:&[],aliases:&[],name_index:31,comma_names:27,encoded_width:3,domain_index:3},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_324:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_34,lookup:&[],aliases:&[],name_index:31,comma_names:27,encoded_width:3,domain_index:3},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_325:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_34,lookup:&[],aliases:&[],name_index:31,comma_names:27,encoded_width:3,domain_index:3},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},];
static OPERANDS_326:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_34,lookup:&[],aliases:&[],name_index:31,comma_names:27,encoded_width:3,domain_index:3},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},];
static OPERANDS_327:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_34,lookup:&[],aliases:&[],name_index:31,comma_names:27,encoded_width:3,domain_index:3},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
static OPERANDS_328:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_35,lookup:&[],aliases:&[],name_index:32,comma_names:28,encoded_width:3,domain_index:5},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_329:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_35,lookup:&[],aliases:&[],name_index:32,comma_names:28,encoded_width:3,domain_index:5},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_330:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_35,lookup:&[],aliases:&[],name_index:32,comma_names:28,encoded_width:3,domain_index:5},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_331:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_35,lookup:&[],aliases:&[],name_index:32,comma_names:28,encoded_width:3,domain_index:5},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_332:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_35,lookup:&[],aliases:&[],name_index:32,comma_names:28,encoded_width:3,domain_index:5},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},];
static OPERANDS_333:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_35,lookup:&[],aliases:&[],name_index:32,comma_names:28,encoded_width:3,domain_index:5},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},];
static OPERANDS_334:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_35,lookup:&[],aliases:&[],name_index:32,comma_names:28,encoded_width:3,domain_index:5},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
static OPERANDS_335:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_36,lookup:&[],aliases:&[],name_index:33,comma_names:29,encoded_width:3,domain_index:6},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_336:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_36,lookup:&[],aliases:&[],name_index:33,comma_names:29,encoded_width:3,domain_index:6},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_337:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_36,lookup:&[],aliases:&[],name_index:33,comma_names:29,encoded_width:3,domain_index:6},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_338:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_36,lookup:&[],aliases:&[],name_index:33,comma_names:29,encoded_width:3,domain_index:6},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_339:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_36,lookup:&[],aliases:&[],name_index:33,comma_names:29,encoded_width:3,domain_index:6},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},];
static OPERANDS_340:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_36,lookup:&[],aliases:&[],name_index:33,comma_names:29,encoded_width:3,domain_index:6},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},];
static OPERANDS_341:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_36,lookup:&[],aliases:&[],name_index:33,comma_names:29,encoded_width:3,domain_index:6},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
static OPERANDS_342:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_37,lookup:&[],aliases:&[],name_index:34,comma_names:30,encoded_width:3,domain_index:7},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_343:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_37,lookup:&[],aliases:&[],name_index:34,comma_names:30,encoded_width:3,domain_index:7},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_344:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_37,lookup:&[],aliases:&[],name_index:34,comma_names:30,encoded_width:3,domain_index:7},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_345:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_37,lookup:&[],aliases:&[],name_index:34,comma_names:30,encoded_width:3,domain_index:7},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_346:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_37,lookup:&[],aliases:&[],name_index:34,comma_names:30,encoded_width:3,domain_index:7},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},];
static OPERANDS_347:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_37,lookup:&[],aliases:&[],name_index:34,comma_names:30,encoded_width:3,domain_index:7},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},];
static OPERANDS_348:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_37,lookup:&[],aliases:&[],name_index:34,comma_names:30,encoded_width:3,domain_index:7},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
static OPERANDS_349:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_38,lookup:&[],aliases:&[],name_index:35,comma_names:31,encoded_width:3,domain_index:8},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_350:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_38,lookup:&[],aliases:&[],name_index:35,comma_names:31,encoded_width:3,domain_index:8},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_351:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_38,lookup:&[],aliases:&[],name_index:35,comma_names:31,encoded_width:3,domain_index:8},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_352:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_38,lookup:&[],aliases:&[],name_index:35,comma_names:31,encoded_width:3,domain_index:8},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_353:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_38,lookup:&[],aliases:&[],name_index:35,comma_names:31,encoded_width:3,domain_index:8},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},];
static OPERANDS_354:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_38,lookup:&[],aliases:&[],name_index:35,comma_names:31,encoded_width:3,domain_index:8},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},];
static OPERANDS_355:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_38,lookup:&[],aliases:&[],name_index:35,comma_names:31,encoded_width:3,domain_index:8},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
static OPERANDS_356:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_39,lookup:&[],aliases:&[],name_index:36,comma_names:32,encoded_width:3,domain_index:15},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_357:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_39,lookup:&[],aliases:&[],name_index:36,comma_names:32,encoded_width:3,domain_index:15},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_358:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_39,lookup:&[],aliases:&[],name_index:36,comma_names:32,encoded_width:3,domain_index:15},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_359:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_39,lookup:&[],aliases:&[],name_index:36,comma_names:32,encoded_width:3,domain_index:15},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_360:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_39,lookup:&[],aliases:&[],name_index:36,comma_names:32,encoded_width:3,domain_index:15},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},];
static OPERANDS_361:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_39,lookup:&[],aliases:&[],name_index:36,comma_names:32,encoded_width:3,domain_index:15},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},];
static OPERANDS_362:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_39,lookup:&[],aliases:&[],name_index:36,comma_names:32,encoded_width:3,domain_index:15},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
static OPERANDS_363:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_40,lookup:&[],aliases:&[],name_index:37,comma_names:33,encoded_width:3,domain_index:9},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:3,domain_index:1},];
static OPERANDS_364:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_40,lookup:&[],aliases:&[],name_index:37,comma_names:33,encoded_width:3,domain_index:9},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:3,domain_index:3},];
static OPERANDS_365:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_40,lookup:&[],aliases:&[],name_index:37,comma_names:33,encoded_width:3,domain_index:9},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:5},];
static OPERANDS_366:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_40,lookup:&[],aliases:&[],name_index:37,comma_names:33,encoded_width:3,domain_index:9},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:6},];
static OPERANDS_367:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_40,lookup:&[],aliases:&[],name_index:37,comma_names:33,encoded_width:3,domain_index:9},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_8,lookup:&[],aliases:&[],name_index:9,comma_names:9,encoded_width:3,domain_index:7},];
static OPERANDS_368:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_40,lookup:&[],aliases:&[],name_index:37,comma_names:33,encoded_width:3,domain_index:9},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_10,lookup:&[],aliases:&[],name_index:11,comma_names:11,encoded_width:3,domain_index:8},];
static OPERANDS_369:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"signed_index_displacement",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},Operand{name:"bit",kind:"immediate",class:"immediate",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:27,value:0,width:3},],names:REGISTER_NAMES_40,lookup:&[],aliases:&[],name_index:37,comma_names:33,encoded_width:3,domain_index:9},Operand{name:"reg",kind:"register",class:"register",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:24,value:0,width:3},],names:REGISTER_NAMES_14,lookup:&[],aliases:&[],name_index:15,comma_names:15,encoded_width:3,domain_index:9},];
pub const ARCHITECTURE: &str = "z80n";
pub static ENCODINGS: &[Encoding] = &[
Encoding{id:"0000",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"0001",mnemonic:"ld",syntax:"ld {pair},{imm16}",mask:&[207,0,0],value:&[1,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"0002",mnemonic:"ld",syntax:"ld (bc),a",mask:&[255],value:&[2],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"0003",mnemonic:"inc",syntax:"inc {pair}",mask:&[207],value:&[3],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"0004",mnemonic:"inc",syntax:"inc {reg}",mask:&[199],value:&[4],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"0005",mnemonic:"dec",syntax:"dec {reg}",mask:&[199],value:&[5],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"0006",mnemonic:"ld",syntax:"ld {reg},{imm8}",mask:&[199,0],value:&[6,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"0007",mnemonic:"rlca",syntax:"rlca",mask:&[255],value:&[7],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"0008",mnemonic:"ex",syntax:"ex af,af'",mask:&[255],value:&[8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"0009",mnemonic:"add",syntax:"add hl,{pair}",mask:&[207],value:&[9],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"000a",mnemonic:"ld",syntax:"ld a,(bc)",mask:&[255],value:&[10],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"000b",mnemonic:"dec",syntax:"dec {pair}",mask:&[207],value:&[11],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"000c",mnemonic:"inc",syntax:"inc {reg}",mask:&[199],value:&[4],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"000d",mnemonic:"dec",syntax:"dec {reg}",mask:&[199],value:&[5],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"000e",mnemonic:"ld",syntax:"ld {reg},{imm8}",mask:&[199,0],value:&[6,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"000f",mnemonic:"rrca",syntax:"rrca",mask:&[255],value:&[15],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"0010",mnemonic:"djnz",syntax:"djnz {target}",mask:&[255,0],value:&[16,0],flow_control:"conditional_branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"0011",mnemonic:"ld",syntax:"ld {pair},{imm16}",mask:&[207,0,0],value:&[1,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"0012",mnemonic:"ld",syntax:"ld (de),a",mask:&[255],value:&[18],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"0013",mnemonic:"inc",syntax:"inc {pair}",mask:&[207],value:&[3],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"0014",mnemonic:"inc",syntax:"inc {reg}",mask:&[199],value:&[4],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"0015",mnemonic:"dec",syntax:"dec {reg}",mask:&[199],value:&[5],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"0016",mnemonic:"ld",syntax:"ld {reg},{imm8}",mask:&[199,0],value:&[6,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"0017",mnemonic:"rla",syntax:"rla",mask:&[255],value:&[23],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"0018",mnemonic:"jr",syntax:"jr {target}",mask:&[255,0],value:&[24,0],flow_control:"branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"0019",mnemonic:"add",syntax:"add hl,{pair}",mask:&[207],value:&[9],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"001a",mnemonic:"ld",syntax:"ld a,(de)",mask:&[255],value:&[26],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"001b",mnemonic:"dec",syntax:"dec {pair}",mask:&[207],value:&[11],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"001c",mnemonic:"inc",syntax:"inc {reg}",mask:&[199],value:&[4],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_11,constraints:&[],},
Encoding{id:"001d",mnemonic:"dec",syntax:"dec {reg}",mask:&[199],value:&[5],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_11,constraints:&[],},
Encoding{id:"001e",mnemonic:"ld",syntax:"ld {reg},{imm8}",mask:&[199,0],value:&[6,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_12,constraints:&[],},
Encoding{id:"001f",mnemonic:"rra",syntax:"rra",mask:&[255],value:&[31],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"0020",mnemonic:"jr",syntax:"jr {condition},{target}",mask:&[231,0],value:&[32,0],flow_control:"conditional_branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_13,constraints:&[],},
Encoding{id:"0021",mnemonic:"ld",syntax:"ld {pair},{imm16}",mask:&[207,0,0],value:&[1,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"0022",mnemonic:"ld",syntax:"ld ({imm16}),hl",mask:&[255,0,0],value:&[34,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"0023",mnemonic:"inc",syntax:"inc {pair}",mask:&[207],value:&[3],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_16,constraints:&[],},
Encoding{id:"0024",mnemonic:"inc",syntax:"inc {reg}",mask:&[199],value:&[4],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_17,constraints:&[],},
Encoding{id:"0025",mnemonic:"dec",syntax:"dec {reg}",mask:&[199],value:&[5],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_17,constraints:&[],},
Encoding{id:"0026",mnemonic:"ld",syntax:"ld {reg},{imm8}",mask:&[199,0],value:&[6,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_18,constraints:&[],},
Encoding{id:"0027",mnemonic:"daa",syntax:"daa",mask:&[255],value:&[39],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"0028",mnemonic:"jr",syntax:"jr {condition},{target}",mask:&[231,0],value:&[32,0],flow_control:"conditional_branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_19,constraints:&[],},
Encoding{id:"0029",mnemonic:"add",syntax:"add hl,{pair}",mask:&[207],value:&[9],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_16,constraints:&[],},
Encoding{id:"002a",mnemonic:"ld",syntax:"ld hl,({imm16})",mask:&[255,0,0],value:&[42,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"002b",mnemonic:"dec",syntax:"dec {pair}",mask:&[207],value:&[11],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_16,constraints:&[],},
Encoding{id:"002c",mnemonic:"inc",syntax:"inc {reg}",mask:&[199],value:&[4],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_20,constraints:&[],},
Encoding{id:"002d",mnemonic:"dec",syntax:"dec {reg}",mask:&[199],value:&[5],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_20,constraints:&[],},
Encoding{id:"002e",mnemonic:"ld",syntax:"ld {reg},{imm8}",mask:&[199,0],value:&[6,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_21,constraints:&[],},
Encoding{id:"002f",mnemonic:"cpl",syntax:"cpl",mask:&[255],value:&[47],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"0030",mnemonic:"jr",syntax:"jr {condition},{target}",mask:&[231,0],value:&[32,0],flow_control:"conditional_branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_22,constraints:&[],},
Encoding{id:"0031",mnemonic:"ld",syntax:"ld {pair},{imm16}",mask:&[207,0,0],value:&[1,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_23,constraints:&[],},
Encoding{id:"0032",mnemonic:"ld",syntax:"ld ({imm16}),a",mask:&[255,0,0],value:&[50,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"0033",mnemonic:"inc",syntax:"inc {pair}",mask:&[207],value:&[3],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_24,constraints:&[],},
Encoding{id:"0034",mnemonic:"inc",syntax:"inc (hl)",mask:&[255],value:&[52],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"0035",mnemonic:"dec",syntax:"dec (hl)",mask:&[255],value:&[53],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"0036",mnemonic:"ld",syntax:"ld (hl),{imm8}",mask:&[255,0],value:&[54,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_25,constraints:&[],},
Encoding{id:"0037",mnemonic:"scf",syntax:"scf",mask:&[255],value:&[55],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"0038",mnemonic:"jr",syntax:"jr {condition},{target}",mask:&[231,0],value:&[32,0],flow_control:"conditional_branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_26,constraints:&[],},
Encoding{id:"0039",mnemonic:"add",syntax:"add hl,{pair}",mask:&[207],value:&[9],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_24,constraints:&[],},
Encoding{id:"003a",mnemonic:"ld",syntax:"ld a,({imm16})",mask:&[255,0,0],value:&[58,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"003b",mnemonic:"dec",syntax:"dec {pair}",mask:&[207],value:&[11],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_24,constraints:&[],},
Encoding{id:"003c",mnemonic:"inc",syntax:"inc {reg}",mask:&[199],value:&[4],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_27,constraints:&[],},
Encoding{id:"003d",mnemonic:"dec",syntax:"dec {reg}",mask:&[199],value:&[5],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_27,constraints:&[],},
Encoding{id:"003e",mnemonic:"ld",syntax:"ld {reg},{imm8}",mask:&[199,0],value:&[6,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_28,constraints:&[],},
Encoding{id:"003f",mnemonic:"ccf",syntax:"ccf",mask:&[255],value:&[63],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"0040",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_29,constraints:&[],},
Encoding{id:"0041",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_30,constraints:&[],},
Encoding{id:"0042",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_31,constraints:&[],},
Encoding{id:"0043",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_32,constraints:&[],},
Encoding{id:"0044",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_33,constraints:&[],},
Encoding{id:"0045",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_34,constraints:&[],},
Encoding{id:"0046",mnemonic:"ld",syntax:"ld {dst},(hl)",mask:&[199],value:&[70],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_35,constraints:&[],},
Encoding{id:"0047",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_36,constraints:&[],},
Encoding{id:"0048",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_37,constraints:&[],},
Encoding{id:"0049",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_38,constraints:&[],},
Encoding{id:"004a",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_39,constraints:&[],},
Encoding{id:"004b",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_40,constraints:&[],},
Encoding{id:"004c",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_41,constraints:&[],},
Encoding{id:"004d",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_42,constraints:&[],},
Encoding{id:"004e",mnemonic:"ld",syntax:"ld {dst},(hl)",mask:&[199],value:&[70],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_43,constraints:&[],},
Encoding{id:"004f",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_44,constraints:&[],},
Encoding{id:"0050",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_45,constraints:&[],},
Encoding{id:"0051",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_46,constraints:&[],},
Encoding{id:"0052",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_47,constraints:&[],},
Encoding{id:"0053",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_48,constraints:&[],},
Encoding{id:"0054",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_49,constraints:&[],},
Encoding{id:"0055",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_50,constraints:&[],},
Encoding{id:"0056",mnemonic:"ld",syntax:"ld {dst},(hl)",mask:&[199],value:&[70],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_51,constraints:&[],},
Encoding{id:"0057",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_52,constraints:&[],},
Encoding{id:"0058",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_53,constraints:&[],},
Encoding{id:"0059",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_54,constraints:&[],},
Encoding{id:"005a",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_55,constraints:&[],},
Encoding{id:"005b",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_56,constraints:&[],},
Encoding{id:"005c",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_57,constraints:&[],},
Encoding{id:"005d",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_58,constraints:&[],},
Encoding{id:"005e",mnemonic:"ld",syntax:"ld {dst},(hl)",mask:&[199],value:&[70],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_59,constraints:&[],},
Encoding{id:"005f",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_60,constraints:&[],},
Encoding{id:"0060",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_61,constraints:&[],},
Encoding{id:"0061",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_62,constraints:&[],},
Encoding{id:"0062",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_63,constraints:&[],},
Encoding{id:"0063",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_64,constraints:&[],},
Encoding{id:"0064",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_65,constraints:&[],},
Encoding{id:"0065",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_66,constraints:&[],},
Encoding{id:"0066",mnemonic:"ld",syntax:"ld {dst},(hl)",mask:&[199],value:&[70],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_67,constraints:&[],},
Encoding{id:"0067",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_68,constraints:&[],},
Encoding{id:"0068",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_69,constraints:&[],},
Encoding{id:"0069",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_70,constraints:&[],},
Encoding{id:"006a",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_71,constraints:&[],},
Encoding{id:"006b",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_72,constraints:&[],},
Encoding{id:"006c",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_73,constraints:&[],},
Encoding{id:"006d",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_74,constraints:&[],},
Encoding{id:"006e",mnemonic:"ld",syntax:"ld {dst},(hl)",mask:&[199],value:&[70],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_75,constraints:&[],},
Encoding{id:"006f",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_76,constraints:&[],},
Encoding{id:"0070",mnemonic:"ld",syntax:"ld (hl),{src}",mask:&[248],value:&[112],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_77,constraints:&[],},
Encoding{id:"0071",mnemonic:"ld",syntax:"ld (hl),{src}",mask:&[248],value:&[112],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_78,constraints:&[],},
Encoding{id:"0072",mnemonic:"ld",syntax:"ld (hl),{src}",mask:&[248],value:&[112],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_79,constraints:&[],},
Encoding{id:"0073",mnemonic:"ld",syntax:"ld (hl),{src}",mask:&[248],value:&[112],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_80,constraints:&[],},
Encoding{id:"0074",mnemonic:"ld",syntax:"ld (hl),{src}",mask:&[248],value:&[112],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_81,constraints:&[],},
Encoding{id:"0075",mnemonic:"ld",syntax:"ld (hl),{src}",mask:&[248],value:&[112],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_82,constraints:&[],},
Encoding{id:"0076",mnemonic:"halt",syntax:"halt",mask:&[255],value:&[118],flow_control:"halt",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"0077",mnemonic:"ld",syntax:"ld (hl),{src}",mask:&[248],value:&[112],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_83,constraints:&[],},
Encoding{id:"0078",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_84,constraints:&[],},
Encoding{id:"0079",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_85,constraints:&[],},
Encoding{id:"007a",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_86,constraints:&[],},
Encoding{id:"007b",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_87,constraints:&[],},
Encoding{id:"007c",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_88,constraints:&[],},
Encoding{id:"007d",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_89,constraints:&[],},
Encoding{id:"007e",mnemonic:"ld",syntax:"ld {dst},(hl)",mask:&[199],value:&[70],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_90,constraints:&[],},
Encoding{id:"007f",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[192],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_91,constraints:&[],},
Encoding{id:"0080",mnemonic:"add",syntax:"add a,{src}",mask:&[248],value:&[128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_77,constraints:&[],},
Encoding{id:"0081",mnemonic:"add",syntax:"add a,{src}",mask:&[248],value:&[128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_78,constraints:&[],},
Encoding{id:"0082",mnemonic:"add",syntax:"add a,{src}",mask:&[248],value:&[128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_79,constraints:&[],},
Encoding{id:"0083",mnemonic:"add",syntax:"add a,{src}",mask:&[248],value:&[128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_80,constraints:&[],},
Encoding{id:"0084",mnemonic:"add",syntax:"add a,{src}",mask:&[248],value:&[128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_81,constraints:&[],},
Encoding{id:"0085",mnemonic:"add",syntax:"add a,{src}",mask:&[248],value:&[128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_82,constraints:&[],},
Encoding{id:"0086",mnemonic:"add",syntax:"add a,(hl)",mask:&[255],value:&[134],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"0087",mnemonic:"add",syntax:"add a,{src}",mask:&[248],value:&[128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_83,constraints:&[],},
Encoding{id:"0088",mnemonic:"adc",syntax:"adc a,{src}",mask:&[248],value:&[136],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_77,constraints:&[],},
Encoding{id:"0089",mnemonic:"adc",syntax:"adc a,{src}",mask:&[248],value:&[136],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_78,constraints:&[],},
Encoding{id:"008a",mnemonic:"adc",syntax:"adc a,{src}",mask:&[248],value:&[136],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_79,constraints:&[],},
Encoding{id:"008b",mnemonic:"adc",syntax:"adc a,{src}",mask:&[248],value:&[136],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_80,constraints:&[],},
Encoding{id:"008c",mnemonic:"adc",syntax:"adc a,{src}",mask:&[248],value:&[136],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_81,constraints:&[],},
Encoding{id:"008d",mnemonic:"adc",syntax:"adc a,{src}",mask:&[248],value:&[136],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_82,constraints:&[],},
Encoding{id:"008e",mnemonic:"adc",syntax:"adc a,(hl)",mask:&[255],value:&[142],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"008f",mnemonic:"adc",syntax:"adc a,{src}",mask:&[248],value:&[136],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_83,constraints:&[],},
Encoding{id:"0090",mnemonic:"sub",syntax:"sub {src}",mask:&[248],value:&[144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_77,constraints:&[],},
Encoding{id:"0091",mnemonic:"sub",syntax:"sub {src}",mask:&[248],value:&[144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_78,constraints:&[],},
Encoding{id:"0092",mnemonic:"sub",syntax:"sub {src}",mask:&[248],value:&[144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_79,constraints:&[],},
Encoding{id:"0093",mnemonic:"sub",syntax:"sub {src}",mask:&[248],value:&[144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_80,constraints:&[],},
Encoding{id:"0094",mnemonic:"sub",syntax:"sub {src}",mask:&[248],value:&[144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_81,constraints:&[],},
Encoding{id:"0095",mnemonic:"sub",syntax:"sub {src}",mask:&[248],value:&[144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_82,constraints:&[],},
Encoding{id:"0096",mnemonic:"sub",syntax:"sub (hl)",mask:&[255],value:&[150],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"0097",mnemonic:"sub",syntax:"sub {src}",mask:&[248],value:&[144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_83,constraints:&[],},
Encoding{id:"0098",mnemonic:"sbc",syntax:"sbc a,{src}",mask:&[248],value:&[152],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_77,constraints:&[],},
Encoding{id:"0099",mnemonic:"sbc",syntax:"sbc a,{src}",mask:&[248],value:&[152],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_78,constraints:&[],},
Encoding{id:"009a",mnemonic:"sbc",syntax:"sbc a,{src}",mask:&[248],value:&[152],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_79,constraints:&[],},
Encoding{id:"009b",mnemonic:"sbc",syntax:"sbc a,{src}",mask:&[248],value:&[152],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_80,constraints:&[],},
Encoding{id:"009c",mnemonic:"sbc",syntax:"sbc a,{src}",mask:&[248],value:&[152],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_81,constraints:&[],},
Encoding{id:"009d",mnemonic:"sbc",syntax:"sbc a,{src}",mask:&[248],value:&[152],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_82,constraints:&[],},
Encoding{id:"009e",mnemonic:"sbc",syntax:"sbc a,(hl)",mask:&[255],value:&[158],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"009f",mnemonic:"sbc",syntax:"sbc a,{src}",mask:&[248],value:&[152],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_83,constraints:&[],},
Encoding{id:"00a0",mnemonic:"and",syntax:"and {src}",mask:&[248],value:&[160],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_77,constraints:&[],},
Encoding{id:"00a1",mnemonic:"and",syntax:"and {src}",mask:&[248],value:&[160],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_78,constraints:&[],},
Encoding{id:"00a2",mnemonic:"and",syntax:"and {src}",mask:&[248],value:&[160],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_79,constraints:&[],},
Encoding{id:"00a3",mnemonic:"and",syntax:"and {src}",mask:&[248],value:&[160],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_80,constraints:&[],},
Encoding{id:"00a4",mnemonic:"and",syntax:"and {src}",mask:&[248],value:&[160],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_81,constraints:&[],},
Encoding{id:"00a5",mnemonic:"and",syntax:"and {src}",mask:&[248],value:&[160],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_82,constraints:&[],},
Encoding{id:"00a6",mnemonic:"and",syntax:"and (hl)",mask:&[255],value:&[166],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"00a7",mnemonic:"and",syntax:"and {src}",mask:&[248],value:&[160],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_83,constraints:&[],},
Encoding{id:"00a8",mnemonic:"xor",syntax:"xor {src}",mask:&[248],value:&[168],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_77,constraints:&[],},
Encoding{id:"00a9",mnemonic:"xor",syntax:"xor {src}",mask:&[248],value:&[168],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_78,constraints:&[],},
Encoding{id:"00aa",mnemonic:"xor",syntax:"xor {src}",mask:&[248],value:&[168],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_79,constraints:&[],},
Encoding{id:"00ab",mnemonic:"xor",syntax:"xor {src}",mask:&[248],value:&[168],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_80,constraints:&[],},
Encoding{id:"00ac",mnemonic:"xor",syntax:"xor {src}",mask:&[248],value:&[168],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_81,constraints:&[],},
Encoding{id:"00ad",mnemonic:"xor",syntax:"xor {src}",mask:&[248],value:&[168],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_82,constraints:&[],},
Encoding{id:"00ae",mnemonic:"xor",syntax:"xor (hl)",mask:&[255],value:&[174],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"00af",mnemonic:"xor",syntax:"xor {src}",mask:&[248],value:&[168],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_83,constraints:&[],},
Encoding{id:"00b0",mnemonic:"or",syntax:"or {src}",mask:&[248],value:&[176],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_77,constraints:&[],},
Encoding{id:"00b1",mnemonic:"or",syntax:"or {src}",mask:&[248],value:&[176],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_78,constraints:&[],},
Encoding{id:"00b2",mnemonic:"or",syntax:"or {src}",mask:&[248],value:&[176],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_79,constraints:&[],},
Encoding{id:"00b3",mnemonic:"or",syntax:"or {src}",mask:&[248],value:&[176],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_80,constraints:&[],},
Encoding{id:"00b4",mnemonic:"or",syntax:"or {src}",mask:&[248],value:&[176],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_81,constraints:&[],},
Encoding{id:"00b5",mnemonic:"or",syntax:"or {src}",mask:&[248],value:&[176],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_82,constraints:&[],},
Encoding{id:"00b6",mnemonic:"or",syntax:"or (hl)",mask:&[255],value:&[182],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"00b7",mnemonic:"or",syntax:"or {src}",mask:&[248],value:&[176],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_83,constraints:&[],},
Encoding{id:"00b8",mnemonic:"cp",syntax:"cp {src}",mask:&[248],value:&[184],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_77,constraints:&[],},
Encoding{id:"00b9",mnemonic:"cp",syntax:"cp {src}",mask:&[248],value:&[184],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_78,constraints:&[],},
Encoding{id:"00ba",mnemonic:"cp",syntax:"cp {src}",mask:&[248],value:&[184],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_79,constraints:&[],},
Encoding{id:"00bb",mnemonic:"cp",syntax:"cp {src}",mask:&[248],value:&[184],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_80,constraints:&[],},
Encoding{id:"00bc",mnemonic:"cp",syntax:"cp {src}",mask:&[248],value:&[184],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_81,constraints:&[],},
Encoding{id:"00bd",mnemonic:"cp",syntax:"cp {src}",mask:&[248],value:&[184],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_82,constraints:&[],},
Encoding{id:"00be",mnemonic:"cp",syntax:"cp (hl)",mask:&[255],value:&[190],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"00bf",mnemonic:"cp",syntax:"cp {src}",mask:&[248],value:&[184],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_83,constraints:&[],},
Encoding{id:"00c0",mnemonic:"ret",syntax:"ret {condition}",mask:&[199],value:&[192],flow_control:"conditional_return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_92,constraints:&[],},
Encoding{id:"00c1",mnemonic:"pop",syntax:"pop {pair}",mask:&[207],value:&[193],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"00c2",mnemonic:"jp",syntax:"jp {condition},{target}",mask:&[199,0,0],value:&[194,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_93,constraints:&[],},
Encoding{id:"00c3",mnemonic:"jp",syntax:"jp {target}",mask:&[255,0,0],value:&[195,0,0],flow_control:"branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_94,constraints:&[],},
Encoding{id:"00c4",mnemonic:"call",syntax:"call {condition},{target}",mask:&[199,0,0],value:&[196,0,0],flow_control:"conditional_call",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_93,constraints:&[],},
Encoding{id:"00c5",mnemonic:"push",syntax:"push {pair}",mask:&[207],value:&[197],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"00c6",mnemonic:"add",syntax:"add a,{imm8}",mask:&[255,0],value:&[198,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_25,constraints:&[],},
Encoding{id:"00c7",mnemonic:"rst",syntax:"rst {vector}",mask:&[199],value:&[199],flow_control:"call",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_95,constraints:&[],},
Encoding{id:"00c8",mnemonic:"ret",syntax:"ret {condition}",mask:&[199],value:&[192],flow_control:"conditional_return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_96,constraints:&[],},
Encoding{id:"00c9",mnemonic:"ret",syntax:"ret",mask:&[255],value:&[201],flow_control:"return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"00ca",mnemonic:"jp",syntax:"jp {condition},{target}",mask:&[199,0,0],value:&[194,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_97,constraints:&[],},
Encoding{id:"00cc",mnemonic:"call",syntax:"call {condition},{target}",mask:&[199,0,0],value:&[196,0,0],flow_control:"conditional_call",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_97,constraints:&[],},
Encoding{id:"00cd",mnemonic:"call",syntax:"call {target}",mask:&[255,0,0],value:&[205,0,0],flow_control:"call",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_94,constraints:&[],},
Encoding{id:"00ce",mnemonic:"adc",syntax:"adc a,{imm8}",mask:&[255,0],value:&[206,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_25,constraints:&[],},
Encoding{id:"00cf",mnemonic:"rst",syntax:"rst {vector}",mask:&[199],value:&[199],flow_control:"call",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_98,constraints:&[],},
Encoding{id:"00d0",mnemonic:"ret",syntax:"ret {condition}",mask:&[199],value:&[192],flow_control:"conditional_return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_99,constraints:&[],},
Encoding{id:"00d1",mnemonic:"pop",syntax:"pop {pair}",mask:&[207],value:&[193],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"00d2",mnemonic:"jp",syntax:"jp {condition},{target}",mask:&[199,0,0],value:&[194,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_100,constraints:&[],},
Encoding{id:"00d3",mnemonic:"out",syntax:"out ({imm8}),a",mask:&[255,0],value:&[211,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_25,constraints:&[],},
Encoding{id:"00d4",mnemonic:"call",syntax:"call {condition},{target}",mask:&[199,0,0],value:&[196,0,0],flow_control:"conditional_call",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_100,constraints:&[],},
Encoding{id:"00d5",mnemonic:"push",syntax:"push {pair}",mask:&[207],value:&[197],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"00d6",mnemonic:"sub",syntax:"sub {imm8}",mask:&[255,0],value:&[214,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_25,constraints:&[],},
Encoding{id:"00d7",mnemonic:"rst",syntax:"rst {vector}",mask:&[199],value:&[199],flow_control:"call",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_101,constraints:&[],},
Encoding{id:"00d8",mnemonic:"ret",syntax:"ret {condition}",mask:&[199],value:&[192],flow_control:"conditional_return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_102,constraints:&[],},
Encoding{id:"00d9",mnemonic:"exx",syntax:"exx",mask:&[255],value:&[217],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"00da",mnemonic:"jp",syntax:"jp {condition},{target}",mask:&[199,0,0],value:&[194,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_103,constraints:&[],},
Encoding{id:"00db",mnemonic:"in",syntax:"in a,({imm8})",mask:&[255,0],value:&[219,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_25,constraints:&[],},
Encoding{id:"00dc",mnemonic:"call",syntax:"call {condition},{target}",mask:&[199,0,0],value:&[196,0,0],flow_control:"conditional_call",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_103,constraints:&[],},
Encoding{id:"00de",mnemonic:"sbc",syntax:"sbc a,{imm8}",mask:&[255,0],value:&[222,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_25,constraints:&[],},
Encoding{id:"00df",mnemonic:"rst",syntax:"rst {vector}",mask:&[199],value:&[199],flow_control:"call",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_104,constraints:&[],},
Encoding{id:"00e0",mnemonic:"ret",syntax:"ret {condition}",mask:&[199],value:&[192],flow_control:"conditional_return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_105,constraints:&[],},
Encoding{id:"00e1",mnemonic:"pop",syntax:"pop {pair}",mask:&[207],value:&[193],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_16,constraints:&[],},
Encoding{id:"00e2",mnemonic:"jp",syntax:"jp {condition},{target}",mask:&[199,0,0],value:&[194,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_106,constraints:&[],},
Encoding{id:"00e3",mnemonic:"ex",syntax:"ex (sp),hl",mask:&[255],value:&[227],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"00e4",mnemonic:"call",syntax:"call {condition},{target}",mask:&[199,0,0],value:&[196,0,0],flow_control:"conditional_call",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_106,constraints:&[],},
Encoding{id:"00e5",mnemonic:"push",syntax:"push {pair}",mask:&[207],value:&[197],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_16,constraints:&[],},
Encoding{id:"00e6",mnemonic:"and",syntax:"and {imm8}",mask:&[255,0],value:&[230,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_25,constraints:&[],},
Encoding{id:"00e7",mnemonic:"rst",syntax:"rst {vector}",mask:&[199],value:&[199],flow_control:"call",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_107,constraints:&[],},
Encoding{id:"00e8",mnemonic:"ret",syntax:"ret {condition}",mask:&[199],value:&[192],flow_control:"conditional_return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_108,constraints:&[],},
Encoding{id:"00e9",mnemonic:"jp",syntax:"jp (hl)",mask:&[255],value:&[233],flow_control:"branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"00ea",mnemonic:"jp",syntax:"jp {condition},{target}",mask:&[199,0,0],value:&[194,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_109,constraints:&[],},
Encoding{id:"00eb",mnemonic:"ex",syntax:"ex de,hl",mask:&[255],value:&[235],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"00ec",mnemonic:"call",syntax:"call {condition},{target}",mask:&[199,0,0],value:&[196,0,0],flow_control:"conditional_call",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_109,constraints:&[],},
Encoding{id:"00ee",mnemonic:"xor",syntax:"xor {imm8}",mask:&[255,0],value:&[238,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_25,constraints:&[],},
Encoding{id:"00ef",mnemonic:"rst",syntax:"rst {vector}",mask:&[199],value:&[199],flow_control:"call",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_110,constraints:&[],},
Encoding{id:"00f0",mnemonic:"ret",syntax:"ret {condition}",mask:&[199],value:&[192],flow_control:"conditional_return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_111,constraints:&[],},
Encoding{id:"00f1",mnemonic:"pop",syntax:"pop {pair}",mask:&[207],value:&[193],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_112,constraints:&[],},
Encoding{id:"00f2",mnemonic:"jp",syntax:"jp {condition},{target}",mask:&[199,0,0],value:&[194,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_113,constraints:&[],},
Encoding{id:"00f3",mnemonic:"di",syntax:"di",mask:&[255],value:&[243],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"00f4",mnemonic:"call",syntax:"call {condition},{target}",mask:&[199,0,0],value:&[196,0,0],flow_control:"conditional_call",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_113,constraints:&[],},
Encoding{id:"00f5",mnemonic:"push",syntax:"push {pair}",mask:&[207],value:&[197],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_112,constraints:&[],},
Encoding{id:"00f6",mnemonic:"or",syntax:"or {imm8}",mask:&[255,0],value:&[246,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_25,constraints:&[],},
Encoding{id:"00f7",mnemonic:"rst",syntax:"rst {vector}",mask:&[199],value:&[199],flow_control:"call",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_114,constraints:&[],},
Encoding{id:"00f8",mnemonic:"ret",syntax:"ret {condition}",mask:&[199],value:&[192],flow_control:"conditional_return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_115,constraints:&[],},
Encoding{id:"00f9",mnemonic:"ld",syntax:"ld sp,hl",mask:&[255],value:&[249],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"00fa",mnemonic:"jp",syntax:"jp {condition},{target}",mask:&[199,0,0],value:&[194,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_116,constraints:&[],},
Encoding{id:"00fb",mnemonic:"ei",syntax:"ei",mask:&[255],value:&[251],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"00fc",mnemonic:"call",syntax:"call {condition},{target}",mask:&[199,0,0],value:&[196,0,0],flow_control:"conditional_call",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_116,constraints:&[],},
Encoding{id:"00fe",mnemonic:"cp",syntax:"cp {imm8}",mask:&[255,0],value:&[254,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_25,constraints:&[],},
Encoding{id:"00ff",mnemonic:"rst",syntax:"rst {vector}",mask:&[199],value:&[199],flow_control:"call",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_117,constraints:&[],},
Encoding{id:"cb00",mnemonic:"rlc",syntax:"rlc {reg}",mask:&[255,248],value:&[203,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_118,constraints:&[],},
Encoding{id:"cb01",mnemonic:"rlc",syntax:"rlc {reg}",mask:&[255,248],value:&[203,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_119,constraints:&[],},
Encoding{id:"cb02",mnemonic:"rlc",syntax:"rlc {reg}",mask:&[255,248],value:&[203,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_120,constraints:&[],},
Encoding{id:"cb03",mnemonic:"rlc",syntax:"rlc {reg}",mask:&[255,248],value:&[203,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_121,constraints:&[],},
Encoding{id:"cb04",mnemonic:"rlc",syntax:"rlc {reg}",mask:&[255,248],value:&[203,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_122,constraints:&[],},
Encoding{id:"cb05",mnemonic:"rlc",syntax:"rlc {reg}",mask:&[255,248],value:&[203,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_123,constraints:&[],},
Encoding{id:"cb06",mnemonic:"rlc",syntax:"rlc {reg}",mask:&[255,248],value:&[203,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_124,constraints:&[],},
Encoding{id:"cb07",mnemonic:"rlc",syntax:"rlc {reg}",mask:&[255,248],value:&[203,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_125,constraints:&[],},
Encoding{id:"cb08",mnemonic:"rrc",syntax:"rrc {reg}",mask:&[255,248],value:&[203,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_118,constraints:&[],},
Encoding{id:"cb09",mnemonic:"rrc",syntax:"rrc {reg}",mask:&[255,248],value:&[203,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_119,constraints:&[],},
Encoding{id:"cb0a",mnemonic:"rrc",syntax:"rrc {reg}",mask:&[255,248],value:&[203,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_120,constraints:&[],},
Encoding{id:"cb0b",mnemonic:"rrc",syntax:"rrc {reg}",mask:&[255,248],value:&[203,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_121,constraints:&[],},
Encoding{id:"cb0c",mnemonic:"rrc",syntax:"rrc {reg}",mask:&[255,248],value:&[203,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_122,constraints:&[],},
Encoding{id:"cb0d",mnemonic:"rrc",syntax:"rrc {reg}",mask:&[255,248],value:&[203,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_123,constraints:&[],},
Encoding{id:"cb0e",mnemonic:"rrc",syntax:"rrc {reg}",mask:&[255,248],value:&[203,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_124,constraints:&[],},
Encoding{id:"cb0f",mnemonic:"rrc",syntax:"rrc {reg}",mask:&[255,248],value:&[203,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_125,constraints:&[],},
Encoding{id:"cb10",mnemonic:"rl",syntax:"rl {reg}",mask:&[255,248],value:&[203,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_118,constraints:&[],},
Encoding{id:"cb11",mnemonic:"rl",syntax:"rl {reg}",mask:&[255,248],value:&[203,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_119,constraints:&[],},
Encoding{id:"cb12",mnemonic:"rl",syntax:"rl {reg}",mask:&[255,248],value:&[203,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_120,constraints:&[],},
Encoding{id:"cb13",mnemonic:"rl",syntax:"rl {reg}",mask:&[255,248],value:&[203,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_121,constraints:&[],},
Encoding{id:"cb14",mnemonic:"rl",syntax:"rl {reg}",mask:&[255,248],value:&[203,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_122,constraints:&[],},
Encoding{id:"cb15",mnemonic:"rl",syntax:"rl {reg}",mask:&[255,248],value:&[203,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_123,constraints:&[],},
Encoding{id:"cb16",mnemonic:"rl",syntax:"rl {reg}",mask:&[255,248],value:&[203,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_124,constraints:&[],},
Encoding{id:"cb17",mnemonic:"rl",syntax:"rl {reg}",mask:&[255,248],value:&[203,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_125,constraints:&[],},
Encoding{id:"cb18",mnemonic:"rr",syntax:"rr {reg}",mask:&[255,248],value:&[203,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_118,constraints:&[],},
Encoding{id:"cb19",mnemonic:"rr",syntax:"rr {reg}",mask:&[255,248],value:&[203,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_119,constraints:&[],},
Encoding{id:"cb1a",mnemonic:"rr",syntax:"rr {reg}",mask:&[255,248],value:&[203,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_120,constraints:&[],},
Encoding{id:"cb1b",mnemonic:"rr",syntax:"rr {reg}",mask:&[255,248],value:&[203,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_121,constraints:&[],},
Encoding{id:"cb1c",mnemonic:"rr",syntax:"rr {reg}",mask:&[255,248],value:&[203,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_122,constraints:&[],},
Encoding{id:"cb1d",mnemonic:"rr",syntax:"rr {reg}",mask:&[255,248],value:&[203,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_123,constraints:&[],},
Encoding{id:"cb1e",mnemonic:"rr",syntax:"rr {reg}",mask:&[255,248],value:&[203,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_124,constraints:&[],},
Encoding{id:"cb1f",mnemonic:"rr",syntax:"rr {reg}",mask:&[255,248],value:&[203,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_125,constraints:&[],},
Encoding{id:"cb20",mnemonic:"sla",syntax:"sla {reg}",mask:&[255,248],value:&[203,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_118,constraints:&[],},
Encoding{id:"cb21",mnemonic:"sla",syntax:"sla {reg}",mask:&[255,248],value:&[203,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_119,constraints:&[],},
Encoding{id:"cb22",mnemonic:"sla",syntax:"sla {reg}",mask:&[255,248],value:&[203,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_120,constraints:&[],},
Encoding{id:"cb23",mnemonic:"sla",syntax:"sla {reg}",mask:&[255,248],value:&[203,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_121,constraints:&[],},
Encoding{id:"cb24",mnemonic:"sla",syntax:"sla {reg}",mask:&[255,248],value:&[203,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_122,constraints:&[],},
Encoding{id:"cb25",mnemonic:"sla",syntax:"sla {reg}",mask:&[255,248],value:&[203,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_123,constraints:&[],},
Encoding{id:"cb26",mnemonic:"sla",syntax:"sla {reg}",mask:&[255,248],value:&[203,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_124,constraints:&[],},
Encoding{id:"cb27",mnemonic:"sla",syntax:"sla {reg}",mask:&[255,248],value:&[203,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_125,constraints:&[],},
Encoding{id:"cb28",mnemonic:"sra",syntax:"sra {reg}",mask:&[255,248],value:&[203,40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_118,constraints:&[],},
Encoding{id:"cb29",mnemonic:"sra",syntax:"sra {reg}",mask:&[255,248],value:&[203,40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_119,constraints:&[],},
Encoding{id:"cb2a",mnemonic:"sra",syntax:"sra {reg}",mask:&[255,248],value:&[203,40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_120,constraints:&[],},
Encoding{id:"cb2b",mnemonic:"sra",syntax:"sra {reg}",mask:&[255,248],value:&[203,40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_121,constraints:&[],},
Encoding{id:"cb2c",mnemonic:"sra",syntax:"sra {reg}",mask:&[255,248],value:&[203,40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_122,constraints:&[],},
Encoding{id:"cb2d",mnemonic:"sra",syntax:"sra {reg}",mask:&[255,248],value:&[203,40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_123,constraints:&[],},
Encoding{id:"cb2e",mnemonic:"sra",syntax:"sra {reg}",mask:&[255,248],value:&[203,40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_124,constraints:&[],},
Encoding{id:"cb2f",mnemonic:"sra",syntax:"sra {reg}",mask:&[255,248],value:&[203,40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_125,constraints:&[],},
Encoding{id:"cb30",mnemonic:"sll",syntax:"sll {reg}",mask:&[255,248],value:&[203,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_118,constraints:&[],},
Encoding{id:"cb31",mnemonic:"sll",syntax:"sll {reg}",mask:&[255,248],value:&[203,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_119,constraints:&[],},
Encoding{id:"cb32",mnemonic:"sll",syntax:"sll {reg}",mask:&[255,248],value:&[203,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_120,constraints:&[],},
Encoding{id:"cb33",mnemonic:"sll",syntax:"sll {reg}",mask:&[255,248],value:&[203,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_121,constraints:&[],},
Encoding{id:"cb34",mnemonic:"sll",syntax:"sll {reg}",mask:&[255,248],value:&[203,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_122,constraints:&[],},
Encoding{id:"cb35",mnemonic:"sll",syntax:"sll {reg}",mask:&[255,248],value:&[203,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_123,constraints:&[],},
Encoding{id:"cb36",mnemonic:"sll",syntax:"sll {reg}",mask:&[255,248],value:&[203,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_124,constraints:&[],},
Encoding{id:"cb37",mnemonic:"sll",syntax:"sll {reg}",mask:&[255,248],value:&[203,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_125,constraints:&[],},
Encoding{id:"cb38",mnemonic:"srl",syntax:"srl {reg}",mask:&[255,248],value:&[203,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_118,constraints:&[],},
Encoding{id:"cb39",mnemonic:"srl",syntax:"srl {reg}",mask:&[255,248],value:&[203,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_119,constraints:&[],},
Encoding{id:"cb3a",mnemonic:"srl",syntax:"srl {reg}",mask:&[255,248],value:&[203,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_120,constraints:&[],},
Encoding{id:"cb3b",mnemonic:"srl",syntax:"srl {reg}",mask:&[255,248],value:&[203,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_121,constraints:&[],},
Encoding{id:"cb3c",mnemonic:"srl",syntax:"srl {reg}",mask:&[255,248],value:&[203,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_122,constraints:&[],},
Encoding{id:"cb3d",mnemonic:"srl",syntax:"srl {reg}",mask:&[255,248],value:&[203,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_123,constraints:&[],},
Encoding{id:"cb3e",mnemonic:"srl",syntax:"srl {reg}",mask:&[255,248],value:&[203,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_124,constraints:&[],},
Encoding{id:"cb3f",mnemonic:"srl",syntax:"srl {reg}",mask:&[255,248],value:&[203,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_125,constraints:&[],},
Encoding{id:"cb40",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_126,constraints:&[],},
Encoding{id:"cb41",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_127,constraints:&[],},
Encoding{id:"cb42",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_128,constraints:&[],},
Encoding{id:"cb43",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_129,constraints:&[],},
Encoding{id:"cb44",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_130,constraints:&[],},
Encoding{id:"cb45",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_131,constraints:&[],},
Encoding{id:"cb46",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_132,constraints:&[],},
Encoding{id:"cb47",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_133,constraints:&[],},
Encoding{id:"cb48",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_134,constraints:&[],},
Encoding{id:"cb49",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_135,constraints:&[],},
Encoding{id:"cb4a",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_136,constraints:&[],},
Encoding{id:"cb4b",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_137,constraints:&[],},
Encoding{id:"cb4c",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_138,constraints:&[],},
Encoding{id:"cb4d",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_139,constraints:&[],},
Encoding{id:"cb4e",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_140,constraints:&[],},
Encoding{id:"cb4f",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_141,constraints:&[],},
Encoding{id:"cb50",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_142,constraints:&[],},
Encoding{id:"cb51",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_143,constraints:&[],},
Encoding{id:"cb52",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_144,constraints:&[],},
Encoding{id:"cb53",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_145,constraints:&[],},
Encoding{id:"cb54",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_146,constraints:&[],},
Encoding{id:"cb55",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_147,constraints:&[],},
Encoding{id:"cb56",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_148,constraints:&[],},
Encoding{id:"cb57",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_149,constraints:&[],},
Encoding{id:"cb58",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_150,constraints:&[],},
Encoding{id:"cb59",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_151,constraints:&[],},
Encoding{id:"cb5a",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_152,constraints:&[],},
Encoding{id:"cb5b",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_153,constraints:&[],},
Encoding{id:"cb5c",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_154,constraints:&[],},
Encoding{id:"cb5d",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_155,constraints:&[],},
Encoding{id:"cb5e",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_156,constraints:&[],},
Encoding{id:"cb5f",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_157,constraints:&[],},
Encoding{id:"cb60",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_158,constraints:&[],},
Encoding{id:"cb61",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_159,constraints:&[],},
Encoding{id:"cb62",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_160,constraints:&[],},
Encoding{id:"cb63",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_161,constraints:&[],},
Encoding{id:"cb64",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_162,constraints:&[],},
Encoding{id:"cb65",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_163,constraints:&[],},
Encoding{id:"cb66",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_164,constraints:&[],},
Encoding{id:"cb67",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_165,constraints:&[],},
Encoding{id:"cb68",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_166,constraints:&[],},
Encoding{id:"cb69",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_167,constraints:&[],},
Encoding{id:"cb6a",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_168,constraints:&[],},
Encoding{id:"cb6b",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_169,constraints:&[],},
Encoding{id:"cb6c",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_170,constraints:&[],},
Encoding{id:"cb6d",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_171,constraints:&[],},
Encoding{id:"cb6e",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_172,constraints:&[],},
Encoding{id:"cb6f",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_173,constraints:&[],},
Encoding{id:"cb70",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_174,constraints:&[],},
Encoding{id:"cb71",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_175,constraints:&[],},
Encoding{id:"cb72",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_176,constraints:&[],},
Encoding{id:"cb73",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_177,constraints:&[],},
Encoding{id:"cb74",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_178,constraints:&[],},
Encoding{id:"cb75",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_179,constraints:&[],},
Encoding{id:"cb76",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_180,constraints:&[],},
Encoding{id:"cb77",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_181,constraints:&[],},
Encoding{id:"cb78",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_182,constraints:&[],},
Encoding{id:"cb79",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_183,constraints:&[],},
Encoding{id:"cb7a",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_184,constraints:&[],},
Encoding{id:"cb7b",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_185,constraints:&[],},
Encoding{id:"cb7c",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_186,constraints:&[],},
Encoding{id:"cb7d",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_187,constraints:&[],},
Encoding{id:"cb7e",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_188,constraints:&[],},
Encoding{id:"cb7f",mnemonic:"bit",syntax:"bit {bit},{reg}",mask:&[255,192],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_189,constraints:&[],},
Encoding{id:"cb80",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_126,constraints:&[],},
Encoding{id:"cb81",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_127,constraints:&[],},
Encoding{id:"cb82",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_128,constraints:&[],},
Encoding{id:"cb83",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_129,constraints:&[],},
Encoding{id:"cb84",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_130,constraints:&[],},
Encoding{id:"cb85",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_131,constraints:&[],},
Encoding{id:"cb86",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_132,constraints:&[],},
Encoding{id:"cb87",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_133,constraints:&[],},
Encoding{id:"cb88",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_134,constraints:&[],},
Encoding{id:"cb89",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_135,constraints:&[],},
Encoding{id:"cb8a",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_136,constraints:&[],},
Encoding{id:"cb8b",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_137,constraints:&[],},
Encoding{id:"cb8c",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_138,constraints:&[],},
Encoding{id:"cb8d",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_139,constraints:&[],},
Encoding{id:"cb8e",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_140,constraints:&[],},
Encoding{id:"cb8f",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_141,constraints:&[],},
Encoding{id:"cb90",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_142,constraints:&[],},
Encoding{id:"cb91",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_143,constraints:&[],},
Encoding{id:"cb92",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_144,constraints:&[],},
Encoding{id:"cb93",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_145,constraints:&[],},
Encoding{id:"cb94",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_146,constraints:&[],},
Encoding{id:"cb95",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_147,constraints:&[],},
Encoding{id:"cb96",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_148,constraints:&[],},
Encoding{id:"cb97",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_149,constraints:&[],},
Encoding{id:"cb98",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_150,constraints:&[],},
Encoding{id:"cb99",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_151,constraints:&[],},
Encoding{id:"cb9a",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_152,constraints:&[],},
Encoding{id:"cb9b",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_153,constraints:&[],},
Encoding{id:"cb9c",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_154,constraints:&[],},
Encoding{id:"cb9d",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_155,constraints:&[],},
Encoding{id:"cb9e",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_156,constraints:&[],},
Encoding{id:"cb9f",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_157,constraints:&[],},
Encoding{id:"cba0",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_158,constraints:&[],},
Encoding{id:"cba1",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_159,constraints:&[],},
Encoding{id:"cba2",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_160,constraints:&[],},
Encoding{id:"cba3",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_161,constraints:&[],},
Encoding{id:"cba4",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_162,constraints:&[],},
Encoding{id:"cba5",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_163,constraints:&[],},
Encoding{id:"cba6",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_164,constraints:&[],},
Encoding{id:"cba7",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_165,constraints:&[],},
Encoding{id:"cba8",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_166,constraints:&[],},
Encoding{id:"cba9",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_167,constraints:&[],},
Encoding{id:"cbaa",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_168,constraints:&[],},
Encoding{id:"cbab",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_169,constraints:&[],},
Encoding{id:"cbac",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_170,constraints:&[],},
Encoding{id:"cbad",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_171,constraints:&[],},
Encoding{id:"cbae",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_172,constraints:&[],},
Encoding{id:"cbaf",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_173,constraints:&[],},
Encoding{id:"cbb0",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_174,constraints:&[],},
Encoding{id:"cbb1",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_175,constraints:&[],},
Encoding{id:"cbb2",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_176,constraints:&[],},
Encoding{id:"cbb3",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_177,constraints:&[],},
Encoding{id:"cbb4",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_178,constraints:&[],},
Encoding{id:"cbb5",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_179,constraints:&[],},
Encoding{id:"cbb6",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_180,constraints:&[],},
Encoding{id:"cbb7",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_181,constraints:&[],},
Encoding{id:"cbb8",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_182,constraints:&[],},
Encoding{id:"cbb9",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_183,constraints:&[],},
Encoding{id:"cbba",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_184,constraints:&[],},
Encoding{id:"cbbb",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_185,constraints:&[],},
Encoding{id:"cbbc",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_186,constraints:&[],},
Encoding{id:"cbbd",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_187,constraints:&[],},
Encoding{id:"cbbe",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_188,constraints:&[],},
Encoding{id:"cbbf",mnemonic:"res",syntax:"res {bit},{reg}",mask:&[255,192],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_189,constraints:&[],},
Encoding{id:"cbc0",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_126,constraints:&[],},
Encoding{id:"cbc1",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_127,constraints:&[],},
Encoding{id:"cbc2",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_128,constraints:&[],},
Encoding{id:"cbc3",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_129,constraints:&[],},
Encoding{id:"cbc4",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_130,constraints:&[],},
Encoding{id:"cbc5",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_131,constraints:&[],},
Encoding{id:"cbc6",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_132,constraints:&[],},
Encoding{id:"cbc7",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_133,constraints:&[],},
Encoding{id:"cbc8",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_134,constraints:&[],},
Encoding{id:"cbc9",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_135,constraints:&[],},
Encoding{id:"cbca",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_136,constraints:&[],},
Encoding{id:"cbcb",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_137,constraints:&[],},
Encoding{id:"cbcc",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_138,constraints:&[],},
Encoding{id:"cbcd",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_139,constraints:&[],},
Encoding{id:"cbce",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_140,constraints:&[],},
Encoding{id:"cbcf",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_141,constraints:&[],},
Encoding{id:"cbd0",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_142,constraints:&[],},
Encoding{id:"cbd1",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_143,constraints:&[],},
Encoding{id:"cbd2",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_144,constraints:&[],},
Encoding{id:"cbd3",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_145,constraints:&[],},
Encoding{id:"cbd4",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_146,constraints:&[],},
Encoding{id:"cbd5",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_147,constraints:&[],},
Encoding{id:"cbd6",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_148,constraints:&[],},
Encoding{id:"cbd7",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_149,constraints:&[],},
Encoding{id:"cbd8",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_150,constraints:&[],},
Encoding{id:"cbd9",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_151,constraints:&[],},
Encoding{id:"cbda",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_152,constraints:&[],},
Encoding{id:"cbdb",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_153,constraints:&[],},
Encoding{id:"cbdc",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_154,constraints:&[],},
Encoding{id:"cbdd",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_155,constraints:&[],},
Encoding{id:"cbde",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_156,constraints:&[],},
Encoding{id:"cbdf",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_157,constraints:&[],},
Encoding{id:"cbe0",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_158,constraints:&[],},
Encoding{id:"cbe1",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_159,constraints:&[],},
Encoding{id:"cbe2",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_160,constraints:&[],},
Encoding{id:"cbe3",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_161,constraints:&[],},
Encoding{id:"cbe4",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_162,constraints:&[],},
Encoding{id:"cbe5",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_163,constraints:&[],},
Encoding{id:"cbe6",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_164,constraints:&[],},
Encoding{id:"cbe7",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_165,constraints:&[],},
Encoding{id:"cbe8",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_166,constraints:&[],},
Encoding{id:"cbe9",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_167,constraints:&[],},
Encoding{id:"cbea",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_168,constraints:&[],},
Encoding{id:"cbeb",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_169,constraints:&[],},
Encoding{id:"cbec",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_170,constraints:&[],},
Encoding{id:"cbed",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_171,constraints:&[],},
Encoding{id:"cbee",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_172,constraints:&[],},
Encoding{id:"cbef",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_173,constraints:&[],},
Encoding{id:"cbf0",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_174,constraints:&[],},
Encoding{id:"cbf1",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_175,constraints:&[],},
Encoding{id:"cbf2",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_176,constraints:&[],},
Encoding{id:"cbf3",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_177,constraints:&[],},
Encoding{id:"cbf4",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_178,constraints:&[],},
Encoding{id:"cbf5",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_179,constraints:&[],},
Encoding{id:"cbf6",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_180,constraints:&[],},
Encoding{id:"cbf7",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_181,constraints:&[],},
Encoding{id:"cbf8",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_182,constraints:&[],},
Encoding{id:"cbf9",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_183,constraints:&[],},
Encoding{id:"cbfa",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_184,constraints:&[],},
Encoding{id:"cbfb",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_185,constraints:&[],},
Encoding{id:"cbfc",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_186,constraints:&[],},
Encoding{id:"cbfd",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_187,constraints:&[],},
Encoding{id:"cbfe",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_188,constraints:&[],},
Encoding{id:"cbff",mnemonic:"set",syntax:"set {bit},{reg}",mask:&[255,192],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_189,constraints:&[],},
Encoding{id:"dd09",mnemonic:"add",syntax:"add ix,{pair}",mask:&[255,207],value:&[221,9],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_190,constraints:&[],},
Encoding{id:"dd19",mnemonic:"add",syntax:"add ix,{pair}",mask:&[255,207],value:&[221,9],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_191,constraints:&[],},
Encoding{id:"dd21",mnemonic:"ld",syntax:"ld {pair},{imm16}",mask:&[255,207,0,0],value:&[221,1,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_192,constraints:&[],},
Encoding{id:"dd22",mnemonic:"ld",syntax:"ld ({imm16}),ix",mask:&[255,255,0,0],value:&[221,34,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_193,constraints:&[],},
Encoding{id:"dd23",mnemonic:"inc",syntax:"inc {pair}",mask:&[255,207],value:&[221,3],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_194,constraints:&[],},
Encoding{id:"dd24",mnemonic:"inc",syntax:"inc {reg}",mask:&[255,199],value:&[221,4],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_195,constraints:&[],},
Encoding{id:"dd25",mnemonic:"dec",syntax:"dec {reg}",mask:&[255,199],value:&[221,5],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_195,constraints:&[],},
Encoding{id:"dd26",mnemonic:"ld",syntax:"ld {reg},{imm8}",mask:&[255,199,0],value:&[221,6,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_196,constraints:&[],},
Encoding{id:"dd29",mnemonic:"add",syntax:"add ix,{pair}",mask:&[255,207],value:&[221,9],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_194,constraints:&[],},
Encoding{id:"dd2a",mnemonic:"ld",syntax:"ld ix,({imm16})",mask:&[255,255,0,0],value:&[221,42,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_193,constraints:&[],},
Encoding{id:"dd2b",mnemonic:"dec",syntax:"dec {pair}",mask:&[255,207],value:&[221,11],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_194,constraints:&[],},
Encoding{id:"dd2c",mnemonic:"inc",syntax:"inc {reg}",mask:&[255,199],value:&[221,4],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_197,constraints:&[],},
Encoding{id:"dd2d",mnemonic:"dec",syntax:"dec {reg}",mask:&[255,199],value:&[221,5],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_197,constraints:&[],},
Encoding{id:"dd2e",mnemonic:"ld",syntax:"ld {reg},{imm8}",mask:&[255,199,0],value:&[221,6,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_198,constraints:&[],},
Encoding{id:"dd34",mnemonic:"inc",syntax:"inc (ix+{disp})",mask:&[255,255,0],value:&[221,52,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_199,constraints:&[],},
Encoding{id:"dd35",mnemonic:"dec",syntax:"dec (ix+{disp})",mask:&[255,255,0],value:&[221,53,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_199,constraints:&[],},
Encoding{id:"dd36",mnemonic:"ld",syntax:"ld (ix+{disp}),{imm8}",mask:&[255,255,0,0],value:&[221,54,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_200,constraints:&[],},
Encoding{id:"dd39",mnemonic:"add",syntax:"add ix,{pair}",mask:&[255,207],value:&[221,9],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_201,constraints:&[],},
Encoding{id:"dd44",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[221,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_202,constraints:&[],},
Encoding{id:"dd45",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[221,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_203,constraints:&[],},
Encoding{id:"dd46",mnemonic:"ld",syntax:"ld {dst},(ix+{disp})",mask:&[255,199,0],value:&[221,70,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_204,constraints:&[],},
Encoding{id:"dd4c",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[221,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_205,constraints:&[],},
Encoding{id:"dd4d",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[221,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_206,constraints:&[],},
Encoding{id:"dd4e",mnemonic:"ld",syntax:"ld {dst},(ix+{disp})",mask:&[255,199,0],value:&[221,70,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_207,constraints:&[],},
Encoding{id:"dd54",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[221,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_208,constraints:&[],},
Encoding{id:"dd55",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[221,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_209,constraints:&[],},
Encoding{id:"dd56",mnemonic:"ld",syntax:"ld {dst},(ix+{disp})",mask:&[255,199,0],value:&[221,70,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_210,constraints:&[],},
Encoding{id:"dd5c",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[221,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_211,constraints:&[],},
Encoding{id:"dd5d",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[221,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_212,constraints:&[],},
Encoding{id:"dd5e",mnemonic:"ld",syntax:"ld {dst},(ix+{disp})",mask:&[255,199,0],value:&[221,70,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_213,constraints:&[],},
Encoding{id:"dd60",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[221,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_214,constraints:&[],},
Encoding{id:"dd61",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[221,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_215,constraints:&[],},
Encoding{id:"dd62",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[221,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_216,constraints:&[],},
Encoding{id:"dd63",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[221,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_217,constraints:&[],},
Encoding{id:"dd64",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[221,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_218,constraints:&[],},
Encoding{id:"dd65",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[221,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_219,constraints:&[],},
Encoding{id:"dd66",mnemonic:"ld",syntax:"ld {dst},(ix+{disp})",mask:&[255,199,0],value:&[221,70,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_220,constraints:&[],},
Encoding{id:"dd67",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[221,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_221,constraints:&[],},
Encoding{id:"dd68",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[221,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_222,constraints:&[],},
Encoding{id:"dd69",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[221,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_223,constraints:&[],},
Encoding{id:"dd6a",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[221,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_224,constraints:&[],},
Encoding{id:"dd6b",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[221,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_225,constraints:&[],},
Encoding{id:"dd6c",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[221,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_226,constraints:&[],},
Encoding{id:"dd6d",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[221,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_227,constraints:&[],},
Encoding{id:"dd6e",mnemonic:"ld",syntax:"ld {dst},(ix+{disp})",mask:&[255,199,0],value:&[221,70,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_228,constraints:&[],},
Encoding{id:"dd6f",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[221,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_229,constraints:&[],},
Encoding{id:"dd70",mnemonic:"ld",syntax:"ld (ix+{disp}),{src}",mask:&[255,248,0],value:&[221,112,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_230,constraints:&[],},
Encoding{id:"dd71",mnemonic:"ld",syntax:"ld (ix+{disp}),{src}",mask:&[255,248,0],value:&[221,112,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_231,constraints:&[],},
Encoding{id:"dd72",mnemonic:"ld",syntax:"ld (ix+{disp}),{src}",mask:&[255,248,0],value:&[221,112,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_232,constraints:&[],},
Encoding{id:"dd73",mnemonic:"ld",syntax:"ld (ix+{disp}),{src}",mask:&[255,248,0],value:&[221,112,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_233,constraints:&[],},
Encoding{id:"dd74",mnemonic:"ld",syntax:"ld (ix+{disp}),{src}",mask:&[255,248,0],value:&[221,112,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_234,constraints:&[],},
Encoding{id:"dd75",mnemonic:"ld",syntax:"ld (ix+{disp}),{src}",mask:&[255,248,0],value:&[221,112,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_235,constraints:&[],},
Encoding{id:"dd77",mnemonic:"ld",syntax:"ld (ix+{disp}),{src}",mask:&[255,248,0],value:&[221,112,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_236,constraints:&[],},
Encoding{id:"dd7c",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[221,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_237,constraints:&[],},
Encoding{id:"dd7d",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[221,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_238,constraints:&[],},
Encoding{id:"dd7e",mnemonic:"ld",syntax:"ld {dst},(ix+{disp})",mask:&[255,199,0],value:&[221,70,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_239,constraints:&[],},
Encoding{id:"dd84",mnemonic:"add",syntax:"add a,{src}",mask:&[255,248],value:&[221,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_240,constraints:&[],},
Encoding{id:"dd85",mnemonic:"add",syntax:"add a,{src}",mask:&[255,248],value:&[221,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_241,constraints:&[],},
Encoding{id:"dd86",mnemonic:"add",syntax:"add a,(ix+{disp})",mask:&[255,255,0],value:&[221,134,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_199,constraints:&[],},
Encoding{id:"dd8c",mnemonic:"adc",syntax:"adc a,{src}",mask:&[255,248],value:&[221,136],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_240,constraints:&[],},
Encoding{id:"dd8d",mnemonic:"adc",syntax:"adc a,{src}",mask:&[255,248],value:&[221,136],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_241,constraints:&[],},
Encoding{id:"dd8e",mnemonic:"adc",syntax:"adc a,(ix+{disp})",mask:&[255,255,0],value:&[221,142,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_199,constraints:&[],},
Encoding{id:"dd94",mnemonic:"sub",syntax:"sub {src}",mask:&[255,248],value:&[221,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_240,constraints:&[],},
Encoding{id:"dd95",mnemonic:"sub",syntax:"sub {src}",mask:&[255,248],value:&[221,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_241,constraints:&[],},
Encoding{id:"dd96",mnemonic:"sub",syntax:"sub (ix+{disp})",mask:&[255,255,0],value:&[221,150,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_199,constraints:&[],},
Encoding{id:"dd9c",mnemonic:"sbc",syntax:"sbc a,{src}",mask:&[255,248],value:&[221,152],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_240,constraints:&[],},
Encoding{id:"dd9d",mnemonic:"sbc",syntax:"sbc a,{src}",mask:&[255,248],value:&[221,152],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_241,constraints:&[],},
Encoding{id:"dd9e",mnemonic:"sbc",syntax:"sbc a,(ix+{disp})",mask:&[255,255,0],value:&[221,158,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_199,constraints:&[],},
Encoding{id:"dda4",mnemonic:"and",syntax:"and {src}",mask:&[255,248],value:&[221,160],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_240,constraints:&[],},
Encoding{id:"dda5",mnemonic:"and",syntax:"and {src}",mask:&[255,248],value:&[221,160],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_241,constraints:&[],},
Encoding{id:"dda6",mnemonic:"and",syntax:"and (ix+{disp})",mask:&[255,255,0],value:&[221,166,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_199,constraints:&[],},
Encoding{id:"ddac",mnemonic:"xor",syntax:"xor {src}",mask:&[255,248],value:&[221,168],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_240,constraints:&[],},
Encoding{id:"ddad",mnemonic:"xor",syntax:"xor {src}",mask:&[255,248],value:&[221,168],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_241,constraints:&[],},
Encoding{id:"ddae",mnemonic:"xor",syntax:"xor (ix+{disp})",mask:&[255,255,0],value:&[221,174,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_199,constraints:&[],},
Encoding{id:"ddb4",mnemonic:"or",syntax:"or {src}",mask:&[255,248],value:&[221,176],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_240,constraints:&[],},
Encoding{id:"ddb5",mnemonic:"or",syntax:"or {src}",mask:&[255,248],value:&[221,176],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_241,constraints:&[],},
Encoding{id:"ddb6",mnemonic:"or",syntax:"or (ix+{disp})",mask:&[255,255,0],value:&[221,182,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_199,constraints:&[],},
Encoding{id:"ddbc",mnemonic:"cp",syntax:"cp {src}",mask:&[255,248],value:&[221,184],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_240,constraints:&[],},
Encoding{id:"ddbd",mnemonic:"cp",syntax:"cp {src}",mask:&[255,248],value:&[221,184],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_241,constraints:&[],},
Encoding{id:"ddbe",mnemonic:"cp",syntax:"cp (ix+{disp})",mask:&[255,255,0],value:&[221,190,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_199,constraints:&[],},
Encoding{id:"dde1",mnemonic:"pop",syntax:"pop {pair}",mask:&[255,207],value:&[221,193],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_194,constraints:&[],},
Encoding{id:"dde3",mnemonic:"ex",syntax:"ex (sp),ix",mask:&[255,255],value:&[221,227],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"dde5",mnemonic:"push",syntax:"push {pair}",mask:&[255,207],value:&[221,197],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_194,constraints:&[],},
Encoding{id:"dde9",mnemonic:"jp",syntax:"jp (ix)",mask:&[255,255],value:&[221,233],flow_control:"branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ddf9",mnemonic:"ld",syntax:"ld sp,ix",mask:&[255,255],value:&[221,249],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed00",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed01",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,1],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed02",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,2],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed03",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,3],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed04",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,4],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed05",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,5],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed06",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,6],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed07",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,7],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed08",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed09",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,9],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed0a",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,10],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed0b",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,11],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed0c",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,12],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed0d",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,13],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed0e",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,14],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed0f",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,15],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed10",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed11",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,17],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed12",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,18],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed13",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,19],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed14",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,20],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed15",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,21],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed16",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,22],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed17",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,23],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed18",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed19",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,25],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed1a",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,26],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed1b",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,27],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed1c",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,28],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed1d",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,29],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed1e",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,30],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed1f",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,31],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed20",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed21",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,33],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed22",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,34],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed23",mnemonic:"swapnib",syntax:"swapnib",mask:&[255,255],value:&[237,35],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed24",mnemonic:"mirror",syntax:"mirror a",mask:&[255,255],value:&[237,36],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed25",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,37],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed26",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,38],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed27",mnemonic:"test",syntax:"test {imm8}",mask:&[255,255,0],value:&[237,39,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_242,constraints:&[],},
Encoding{id:"ed28",mnemonic:"bsla",syntax:"bsla de,b",mask:&[255,255],value:&[237,40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed29",mnemonic:"bsra",syntax:"bsra de,b",mask:&[255,255],value:&[237,41],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed2a",mnemonic:"bsrl",syntax:"bsrl de,b",mask:&[255,255],value:&[237,42],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed2b",mnemonic:"bsrf",syntax:"bsrf de,b",mask:&[255,255],value:&[237,43],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed2c",mnemonic:"brlc",syntax:"brlc de,b",mask:&[255,255],value:&[237,44],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed2d",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,45],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed2e",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,46],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed2f",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,47],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed30",mnemonic:"mul",syntax:"mul d,e",mask:&[255,255],value:&[237,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed31",mnemonic:"add",syntax:"add hl,a",mask:&[255,255],value:&[237,49],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed32",mnemonic:"add",syntax:"add de,a",mask:&[255,255],value:&[237,50],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed33",mnemonic:"add",syntax:"add bc,a",mask:&[255,255],value:&[237,51],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed34",mnemonic:"add",syntax:"add hl,{imm16}",mask:&[255,255,0,0],value:&[237,52,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_243,constraints:&[],},
Encoding{id:"ed35",mnemonic:"add",syntax:"add de,{imm16}",mask:&[255,255,0,0],value:&[237,53,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_243,constraints:&[],},
Encoding{id:"ed36",mnemonic:"add",syntax:"add bc,{imm16}",mask:&[255,255,0,0],value:&[237,54,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_243,constraints:&[],},
Encoding{id:"ed37",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,55],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed38",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed39",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,57],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed3a",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,58],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed3b",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed3c",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed3d",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,61],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed3e",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,62],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed3f",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,63],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed40",mnemonic:"in",syntax:"in {reg},(c)",mask:&[255,199],value:&[237,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_244,constraints:&[],},
Encoding{id:"ed41",mnemonic:"out",syntax:"out (c),{reg}",mask:&[255,199],value:&[237,65],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_244,constraints:&[],},
Encoding{id:"ed42",mnemonic:"sbc",syntax:"sbc hl,{pair}",mask:&[255,207],value:&[237,66],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_190,constraints:&[],},
Encoding{id:"ed43",mnemonic:"ld",syntax:"ld ({imm16}),{pair}",mask:&[255,207,0,0],value:&[237,67,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_245,constraints:&[],},
Encoding{id:"ed44",mnemonic:"neg",syntax:"neg",mask:&[255,255],value:&[237,68],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed45",mnemonic:"retn",syntax:"retn",mask:&[255,255],value:&[237,69],flow_control:"return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed46",mnemonic:"im",syntax:"im {mode}",mask:&[255,199],value:&[237,70],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_246,constraints:&[],},
Encoding{id:"ed47",mnemonic:"ld",syntax:"ld i,a",mask:&[255,255],value:&[237,71],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed48",mnemonic:"in",syntax:"in {reg},(c)",mask:&[255,199],value:&[237,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_247,constraints:&[],},
Encoding{id:"ed49",mnemonic:"out",syntax:"out (c),{reg}",mask:&[255,199],value:&[237,65],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_247,constraints:&[],},
Encoding{id:"ed4a",mnemonic:"adc",syntax:"adc hl,{pair}",mask:&[255,207],value:&[237,74],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_190,constraints:&[],},
Encoding{id:"ed4b",mnemonic:"ld",syntax:"ld {pair},({imm16})",mask:&[255,207,0,0],value:&[237,75,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_245,constraints:&[],},
Encoding{id:"ed4c",mnemonic:"neg",syntax:"neg",mask:&[255,255],value:&[237,76],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed4d",mnemonic:"reti",syntax:"reti",mask:&[255,255],value:&[237,77],flow_control:"return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed4e",mnemonic:"im",syntax:"im {mode}",mask:&[255,199],value:&[237,70],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_248,constraints:&[],},
Encoding{id:"ed4f",mnemonic:"ld",syntax:"ld r,a",mask:&[255,255],value:&[237,79],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed50",mnemonic:"in",syntax:"in {reg},(c)",mask:&[255,199],value:&[237,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_249,constraints:&[],},
Encoding{id:"ed51",mnemonic:"out",syntax:"out (c),{reg}",mask:&[255,199],value:&[237,65],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_249,constraints:&[],},
Encoding{id:"ed52",mnemonic:"sbc",syntax:"sbc hl,{pair}",mask:&[255,207],value:&[237,66],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_191,constraints:&[],},
Encoding{id:"ed53",mnemonic:"ld",syntax:"ld ({imm16}),{pair}",mask:&[255,207,0,0],value:&[237,67,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_250,constraints:&[],},
Encoding{id:"ed54",mnemonic:"neg",syntax:"neg",mask:&[255,255],value:&[237,84],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed55",mnemonic:"retn",syntax:"retn",mask:&[255,255],value:&[237,85],flow_control:"return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed56",mnemonic:"im",syntax:"im {mode}",mask:&[255,199],value:&[237,70],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_251,constraints:&[],},
Encoding{id:"ed57",mnemonic:"ld",syntax:"ld a,i",mask:&[255,255],value:&[237,87],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed58",mnemonic:"in",syntax:"in {reg},(c)",mask:&[255,199],value:&[237,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_252,constraints:&[],},
Encoding{id:"ed59",mnemonic:"out",syntax:"out (c),{reg}",mask:&[255,199],value:&[237,65],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_252,constraints:&[],},
Encoding{id:"ed5a",mnemonic:"adc",syntax:"adc hl,{pair}",mask:&[255,207],value:&[237,74],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_191,constraints:&[],},
Encoding{id:"ed5b",mnemonic:"ld",syntax:"ld {pair},({imm16})",mask:&[255,207,0,0],value:&[237,75,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_250,constraints:&[],},
Encoding{id:"ed5c",mnemonic:"neg",syntax:"neg",mask:&[255,255],value:&[237,92],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed5d",mnemonic:"reti",syntax:"reti",mask:&[255,255],value:&[237,93],flow_control:"return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed5e",mnemonic:"im",syntax:"im {mode}",mask:&[255,199],value:&[237,70],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_253,constraints:&[],},
Encoding{id:"ed5f",mnemonic:"ld",syntax:"ld a,r",mask:&[255,255],value:&[237,95],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed60",mnemonic:"in",syntax:"in {reg},(c)",mask:&[255,199],value:&[237,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_254,constraints:&[],},
Encoding{id:"ed61",mnemonic:"out",syntax:"out (c),{reg}",mask:&[255,199],value:&[237,65],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_254,constraints:&[],},
Encoding{id:"ed62",mnemonic:"sbc",syntax:"sbc hl,{pair}",mask:&[255,207],value:&[237,66],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_255,constraints:&[],},
Encoding{id:"ed63",mnemonic:"ld",syntax:"ld ({imm16}),{pair}",mask:&[255,207,0,0],value:&[237,67,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_256,constraints:&[],},
Encoding{id:"ed64",mnemonic:"neg",syntax:"neg",mask:&[255,255],value:&[237,100],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed65",mnemonic:"retn",syntax:"retn",mask:&[255,255],value:&[237,101],flow_control:"return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed66",mnemonic:"im",syntax:"im {mode}",mask:&[255,199],value:&[237,70],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_257,constraints:&[],},
Encoding{id:"ed67",mnemonic:"rrd",syntax:"rrd",mask:&[255,255],value:&[237,103],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed68",mnemonic:"in",syntax:"in {reg},(c)",mask:&[255,199],value:&[237,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_258,constraints:&[],},
Encoding{id:"ed69",mnemonic:"out",syntax:"out (c),{reg}",mask:&[255,199],value:&[237,65],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_258,constraints:&[],},
Encoding{id:"ed6a",mnemonic:"adc",syntax:"adc hl,{pair}",mask:&[255,207],value:&[237,74],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_255,constraints:&[],},
Encoding{id:"ed6b",mnemonic:"ld",syntax:"ld {pair},({imm16})",mask:&[255,207,0,0],value:&[237,75,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_256,constraints:&[],},
Encoding{id:"ed6c",mnemonic:"neg",syntax:"neg",mask:&[255,255],value:&[237,108],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed6d",mnemonic:"reti",syntax:"reti",mask:&[255,255],value:&[237,109],flow_control:"return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed6e",mnemonic:"im",syntax:"im {mode}",mask:&[255,199],value:&[237,70],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_259,constraints:&[],},
Encoding{id:"ed6f",mnemonic:"rld",syntax:"rld",mask:&[255,255],value:&[237,111],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed70",mnemonic:"in",syntax:"in f,(c)",mask:&[255,255],value:&[237,112],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed71",mnemonic:"out",syntax:"out (c),0",mask:&[255,255],value:&[237,113],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed72",mnemonic:"sbc",syntax:"sbc hl,{pair}",mask:&[255,207],value:&[237,66],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_201,constraints:&[],},
Encoding{id:"ed73",mnemonic:"ld",syntax:"ld ({imm16}),{pair}",mask:&[255,207,0,0],value:&[237,67,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_260,constraints:&[],},
Encoding{id:"ed74",mnemonic:"neg",syntax:"neg",mask:&[255,255],value:&[237,116],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed75",mnemonic:"retn",syntax:"retn",mask:&[255,255],value:&[237,117],flow_control:"return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed76",mnemonic:"im",syntax:"im {mode}",mask:&[255,199],value:&[237,70],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_261,constraints:&[],},
Encoding{id:"ed77",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,119],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed78",mnemonic:"in",syntax:"in {reg},(c)",mask:&[255,199],value:&[237,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_262,constraints:&[],},
Encoding{id:"ed79",mnemonic:"out",syntax:"out (c),{reg}",mask:&[255,199],value:&[237,65],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_262,constraints:&[],},
Encoding{id:"ed7a",mnemonic:"adc",syntax:"adc hl,{pair}",mask:&[255,207],value:&[237,74],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_201,constraints:&[],},
Encoding{id:"ed7b",mnemonic:"ld",syntax:"ld {pair},({imm16})",mask:&[255,207,0,0],value:&[237,75,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_260,constraints:&[],},
Encoding{id:"ed7c",mnemonic:"neg",syntax:"neg",mask:&[255,255],value:&[237,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed7d",mnemonic:"reti",syntax:"reti",mask:&[255,255],value:&[237,125],flow_control:"return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed7e",mnemonic:"im",syntax:"im {mode}",mask:&[255,199],value:&[237,70],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_263,constraints:&[],},
Encoding{id:"ed7f",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,127],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed80",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed81",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,129],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed82",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,130],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed83",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,131],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed84",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,132],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed85",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,133],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed86",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,134],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed87",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,135],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed88",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,136],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed89",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,137],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed8a",mnemonic:"push",syntax:"push {imm16}",mask:&[255,255,0,0],value:&[237,138,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_264,constraints:&[],},
Encoding{id:"ed8b",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,139],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed8c",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,140],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed8d",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,141],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed8e",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,142],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed8f",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,143],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed90",mnemonic:"outinb",syntax:"outinb",mask:&[255,255],value:&[237,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed91",mnemonic:"nextreg",syntax:"nextreg {imm8},{imm8_2}",mask:&[255,255,0,0],value:&[237,145,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_265,constraints:&[],},
Encoding{id:"ed92",mnemonic:"nextreg",syntax:"nextreg {imm8},a",mask:&[255,255,0],value:&[237,146,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_242,constraints:&[],},
Encoding{id:"ed93",mnemonic:"pixeldn",syntax:"pixeldn",mask:&[255,255],value:&[237,147],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed94",mnemonic:"pixelad",syntax:"pixelad",mask:&[255,255],value:&[237,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed95",mnemonic:"setae",syntax:"setae",mask:&[255,255],value:&[237,149],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed96",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,150],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed97",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,151],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed98",mnemonic:"jp",syntax:"jp (c)",mask:&[255,255],value:&[237,152],flow_control:"branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed99",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,153],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed9a",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,154],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed9b",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,155],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed9c",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,156],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed9d",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,157],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed9e",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,158],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ed9f",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,159],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"eda0",mnemonic:"ldi",syntax:"ldi",mask:&[255,255],value:&[237,160],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"eda1",mnemonic:"cpi",syntax:"cpi",mask:&[255,255],value:&[237,161],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"eda2",mnemonic:"ini",syntax:"ini",mask:&[255,255],value:&[237,162],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"eda3",mnemonic:"outi",syntax:"outi",mask:&[255,255],value:&[237,163],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"eda4",mnemonic:"ldix",syntax:"ldix",mask:&[255,255],value:&[237,164],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"eda5",mnemonic:"ldws",syntax:"ldws",mask:&[255,255],value:&[237,165],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"eda6",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,166],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"eda7",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,167],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"eda8",mnemonic:"ldd",syntax:"ldd",mask:&[255,255],value:&[237,168],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"eda9",mnemonic:"cpd",syntax:"cpd",mask:&[255,255],value:&[237,169],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edaa",mnemonic:"ind",syntax:"ind",mask:&[255,255],value:&[237,170],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edab",mnemonic:"outd",syntax:"outd",mask:&[255,255],value:&[237,171],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edac",mnemonic:"lddx",syntax:"lddx",mask:&[255,255],value:&[237,172],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edad",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,173],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edae",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,174],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edaf",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,175],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edb0",mnemonic:"ldir",syntax:"ldir",mask:&[255,255],value:&[237,176],flow_control:"conditional_branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edb1",mnemonic:"cpir",syntax:"cpir",mask:&[255,255],value:&[237,177],flow_control:"conditional_branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edb2",mnemonic:"inir",syntax:"inir",mask:&[255,255],value:&[237,178],flow_control:"conditional_branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edb3",mnemonic:"otir",syntax:"otir",mask:&[255,255],value:&[237,179],flow_control:"conditional_branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edb4",mnemonic:"ldirx",syntax:"ldirx",mask:&[255,255],value:&[237,180],flow_control:"conditional_branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edb5",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,181],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edb6",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,182],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edb7",mnemonic:"ldpirx",syntax:"ldpirx",mask:&[255,255],value:&[237,183],flow_control:"conditional_branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edb8",mnemonic:"lddr",syntax:"lddr",mask:&[255,255],value:&[237,184],flow_control:"conditional_branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edb9",mnemonic:"cpdr",syntax:"cpdr",mask:&[255,255],value:&[237,185],flow_control:"conditional_branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edba",mnemonic:"indr",syntax:"indr",mask:&[255,255],value:&[237,186],flow_control:"conditional_branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edbb",mnemonic:"otdr",syntax:"otdr",mask:&[255,255],value:&[237,187],flow_control:"conditional_branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edbc",mnemonic:"lddrx",syntax:"lddrx",mask:&[255,255],value:&[237,188],flow_control:"conditional_branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edbd",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,189],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edbe",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,190],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edbf",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,191],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edc0",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edc1",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,193],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edc2",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,194],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edc3",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,195],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edc4",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,196],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edc5",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,197],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edc6",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,198],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edc7",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,199],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edc8",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,200],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edc9",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,201],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edca",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,202],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edcb",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,203],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edcc",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,204],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edcd",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,205],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edce",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,206],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edcf",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,207],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edd0",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,208],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edd1",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,209],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edd2",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,210],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edd3",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,211],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edd4",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,212],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edd5",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,213],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edd6",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,214],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edd7",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,215],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edd8",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,216],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edd9",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,217],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edda",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,218],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"eddb",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,219],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"eddc",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,220],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"eddd",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,221],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edde",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,222],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"eddf",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,223],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ede0",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,224],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ede1",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,225],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ede2",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,226],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ede3",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,227],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ede4",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,228],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ede5",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,229],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ede6",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,230],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ede7",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,231],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ede8",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,232],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ede9",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,233],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edea",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,234],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edeb",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,235],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edec",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,236],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"eded",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,237],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edee",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,238],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edef",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,239],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edf0",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,240],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edf1",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,241],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edf2",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,242],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edf3",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,243],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edf4",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,244],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edf5",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,245],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edf6",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,246],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edf7",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,247],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edf8",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,248],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edf9",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,249],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edfa",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,250],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edfb",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,251],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edfc",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edfd",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,253],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edfe",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,254],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"edff",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[237,255],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"fd09",mnemonic:"add",syntax:"add iy,{pair}",mask:&[255,207],value:&[253,9],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_190,constraints:&[],},
Encoding{id:"fd19",mnemonic:"add",syntax:"add iy,{pair}",mask:&[255,207],value:&[253,9],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_191,constraints:&[],},
Encoding{id:"fd21",mnemonic:"ld",syntax:"ld {pair},{imm16}",mask:&[255,207,0,0],value:&[253,1,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_266,constraints:&[],},
Encoding{id:"fd22",mnemonic:"ld",syntax:"ld ({imm16}),iy",mask:&[255,255,0,0],value:&[253,34,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_193,constraints:&[],},
Encoding{id:"fd23",mnemonic:"inc",syntax:"inc {pair}",mask:&[255,207],value:&[253,3],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_267,constraints:&[],},
Encoding{id:"fd24",mnemonic:"inc",syntax:"inc {reg}",mask:&[255,199],value:&[253,4],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_268,constraints:&[],},
Encoding{id:"fd25",mnemonic:"dec",syntax:"dec {reg}",mask:&[255,199],value:&[253,5],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_268,constraints:&[],},
Encoding{id:"fd26",mnemonic:"ld",syntax:"ld {reg},{imm8}",mask:&[255,199,0],value:&[253,6,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_269,constraints:&[],},
Encoding{id:"fd29",mnemonic:"add",syntax:"add iy,{pair}",mask:&[255,207],value:&[253,9],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_267,constraints:&[],},
Encoding{id:"fd2a",mnemonic:"ld",syntax:"ld iy,({imm16})",mask:&[255,255,0,0],value:&[253,42,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_193,constraints:&[],},
Encoding{id:"fd2b",mnemonic:"dec",syntax:"dec {pair}",mask:&[255,207],value:&[253,11],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_267,constraints:&[],},
Encoding{id:"fd2c",mnemonic:"inc",syntax:"inc {reg}",mask:&[255,199],value:&[253,4],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_270,constraints:&[],},
Encoding{id:"fd2d",mnemonic:"dec",syntax:"dec {reg}",mask:&[255,199],value:&[253,5],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_270,constraints:&[],},
Encoding{id:"fd2e",mnemonic:"ld",syntax:"ld {reg},{imm8}",mask:&[255,199,0],value:&[253,6,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_271,constraints:&[],},
Encoding{id:"fd34",mnemonic:"inc",syntax:"inc (iy+{disp})",mask:&[255,255,0],value:&[253,52,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_199,constraints:&[],},
Encoding{id:"fd35",mnemonic:"dec",syntax:"dec (iy+{disp})",mask:&[255,255,0],value:&[253,53,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_199,constraints:&[],},
Encoding{id:"fd36",mnemonic:"ld",syntax:"ld (iy+{disp}),{imm8}",mask:&[255,255,0,0],value:&[253,54,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_200,constraints:&[],},
Encoding{id:"fd39",mnemonic:"add",syntax:"add iy,{pair}",mask:&[255,207],value:&[253,9],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_201,constraints:&[],},
Encoding{id:"fd44",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[253,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_272,constraints:&[],},
Encoding{id:"fd45",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[253,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_273,constraints:&[],},
Encoding{id:"fd46",mnemonic:"ld",syntax:"ld {dst},(iy+{disp})",mask:&[255,199,0],value:&[253,70,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_204,constraints:&[],},
Encoding{id:"fd4c",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[253,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_274,constraints:&[],},
Encoding{id:"fd4d",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[253,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_275,constraints:&[],},
Encoding{id:"fd4e",mnemonic:"ld",syntax:"ld {dst},(iy+{disp})",mask:&[255,199,0],value:&[253,70,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_207,constraints:&[],},
Encoding{id:"fd54",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[253,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_276,constraints:&[],},
Encoding{id:"fd55",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[253,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_277,constraints:&[],},
Encoding{id:"fd56",mnemonic:"ld",syntax:"ld {dst},(iy+{disp})",mask:&[255,199,0],value:&[253,70,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_210,constraints:&[],},
Encoding{id:"fd5c",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[253,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_278,constraints:&[],},
Encoding{id:"fd5d",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[253,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_279,constraints:&[],},
Encoding{id:"fd5e",mnemonic:"ld",syntax:"ld {dst},(iy+{disp})",mask:&[255,199,0],value:&[253,70,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_213,constraints:&[],},
Encoding{id:"fd60",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[253,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_280,constraints:&[],},
Encoding{id:"fd61",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[253,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_281,constraints:&[],},
Encoding{id:"fd62",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[253,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_282,constraints:&[],},
Encoding{id:"fd63",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[253,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_283,constraints:&[],},
Encoding{id:"fd64",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[253,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_284,constraints:&[],},
Encoding{id:"fd65",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[253,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_285,constraints:&[],},
Encoding{id:"fd66",mnemonic:"ld",syntax:"ld {dst},(iy+{disp})",mask:&[255,199,0],value:&[253,70,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_220,constraints:&[],},
Encoding{id:"fd67",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[253,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_286,constraints:&[],},
Encoding{id:"fd68",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[253,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_287,constraints:&[],},
Encoding{id:"fd69",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[253,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_288,constraints:&[],},
Encoding{id:"fd6a",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[253,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_289,constraints:&[],},
Encoding{id:"fd6b",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[253,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_290,constraints:&[],},
Encoding{id:"fd6c",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[253,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_291,constraints:&[],},
Encoding{id:"fd6d",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[253,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_292,constraints:&[],},
Encoding{id:"fd6e",mnemonic:"ld",syntax:"ld {dst},(iy+{disp})",mask:&[255,199,0],value:&[253,70,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_228,constraints:&[],},
Encoding{id:"fd6f",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[253,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_293,constraints:&[],},
Encoding{id:"fd70",mnemonic:"ld",syntax:"ld (iy+{disp}),{src}",mask:&[255,248,0],value:&[253,112,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_230,constraints:&[],},
Encoding{id:"fd71",mnemonic:"ld",syntax:"ld (iy+{disp}),{src}",mask:&[255,248,0],value:&[253,112,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_231,constraints:&[],},
Encoding{id:"fd72",mnemonic:"ld",syntax:"ld (iy+{disp}),{src}",mask:&[255,248,0],value:&[253,112,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_232,constraints:&[],},
Encoding{id:"fd73",mnemonic:"ld",syntax:"ld (iy+{disp}),{src}",mask:&[255,248,0],value:&[253,112,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_233,constraints:&[],},
Encoding{id:"fd74",mnemonic:"ld",syntax:"ld (iy+{disp}),{src}",mask:&[255,248,0],value:&[253,112,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_234,constraints:&[],},
Encoding{id:"fd75",mnemonic:"ld",syntax:"ld (iy+{disp}),{src}",mask:&[255,248,0],value:&[253,112,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_235,constraints:&[],},
Encoding{id:"fd77",mnemonic:"ld",syntax:"ld (iy+{disp}),{src}",mask:&[255,248,0],value:&[253,112,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_236,constraints:&[],},
Encoding{id:"fd7c",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[253,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_294,constraints:&[],},
Encoding{id:"fd7d",mnemonic:"ld",syntax:"ld {dst},{src}",mask:&[255,192],value:&[253,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_295,constraints:&[],},
Encoding{id:"fd7e",mnemonic:"ld",syntax:"ld {dst},(iy+{disp})",mask:&[255,199,0],value:&[253,70,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_239,constraints:&[],},
Encoding{id:"fd84",mnemonic:"add",syntax:"add a,{src}",mask:&[255,248],value:&[253,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_296,constraints:&[],},
Encoding{id:"fd85",mnemonic:"add",syntax:"add a,{src}",mask:&[255,248],value:&[253,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_297,constraints:&[],},
Encoding{id:"fd86",mnemonic:"add",syntax:"add a,(iy+{disp})",mask:&[255,255,0],value:&[253,134,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_199,constraints:&[],},
Encoding{id:"fd8c",mnemonic:"adc",syntax:"adc a,{src}",mask:&[255,248],value:&[253,136],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_296,constraints:&[],},
Encoding{id:"fd8d",mnemonic:"adc",syntax:"adc a,{src}",mask:&[255,248],value:&[253,136],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_297,constraints:&[],},
Encoding{id:"fd8e",mnemonic:"adc",syntax:"adc a,(iy+{disp})",mask:&[255,255,0],value:&[253,142,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_199,constraints:&[],},
Encoding{id:"fd94",mnemonic:"sub",syntax:"sub {src}",mask:&[255,248],value:&[253,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_296,constraints:&[],},
Encoding{id:"fd95",mnemonic:"sub",syntax:"sub {src}",mask:&[255,248],value:&[253,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_297,constraints:&[],},
Encoding{id:"fd96",mnemonic:"sub",syntax:"sub (iy+{disp})",mask:&[255,255,0],value:&[253,150,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_199,constraints:&[],},
Encoding{id:"fd9c",mnemonic:"sbc",syntax:"sbc a,{src}",mask:&[255,248],value:&[253,152],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_296,constraints:&[],},
Encoding{id:"fd9d",mnemonic:"sbc",syntax:"sbc a,{src}",mask:&[255,248],value:&[253,152],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_297,constraints:&[],},
Encoding{id:"fd9e",mnemonic:"sbc",syntax:"sbc a,(iy+{disp})",mask:&[255,255,0],value:&[253,158,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_199,constraints:&[],},
Encoding{id:"fda4",mnemonic:"and",syntax:"and {src}",mask:&[255,248],value:&[253,160],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_296,constraints:&[],},
Encoding{id:"fda5",mnemonic:"and",syntax:"and {src}",mask:&[255,248],value:&[253,160],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_297,constraints:&[],},
Encoding{id:"fda6",mnemonic:"and",syntax:"and (iy+{disp})",mask:&[255,255,0],value:&[253,166,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_199,constraints:&[],},
Encoding{id:"fdac",mnemonic:"xor",syntax:"xor {src}",mask:&[255,248],value:&[253,168],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_296,constraints:&[],},
Encoding{id:"fdad",mnemonic:"xor",syntax:"xor {src}",mask:&[255,248],value:&[253,168],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_297,constraints:&[],},
Encoding{id:"fdae",mnemonic:"xor",syntax:"xor (iy+{disp})",mask:&[255,255,0],value:&[253,174,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_199,constraints:&[],},
Encoding{id:"fdb4",mnemonic:"or",syntax:"or {src}",mask:&[255,248],value:&[253,176],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_296,constraints:&[],},
Encoding{id:"fdb5",mnemonic:"or",syntax:"or {src}",mask:&[255,248],value:&[253,176],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_297,constraints:&[],},
Encoding{id:"fdb6",mnemonic:"or",syntax:"or (iy+{disp})",mask:&[255,255,0],value:&[253,182,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_199,constraints:&[],},
Encoding{id:"fdbc",mnemonic:"cp",syntax:"cp {src}",mask:&[255,248],value:&[253,184],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_296,constraints:&[],},
Encoding{id:"fdbd",mnemonic:"cp",syntax:"cp {src}",mask:&[255,248],value:&[253,184],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_297,constraints:&[],},
Encoding{id:"fdbe",mnemonic:"cp",syntax:"cp (iy+{disp})",mask:&[255,255,0],value:&[253,190,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_199,constraints:&[],},
Encoding{id:"fde1",mnemonic:"pop",syntax:"pop {pair}",mask:&[255,207],value:&[253,193],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_267,constraints:&[],},
Encoding{id:"fde3",mnemonic:"ex",syntax:"ex (sp),iy",mask:&[255,255],value:&[253,227],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"fde5",mnemonic:"push",syntax:"push {pair}",mask:&[255,207],value:&[253,197],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_267,constraints:&[],},
Encoding{id:"fde9",mnemonic:"jp",syntax:"jp (iy)",mask:&[255,255],value:&[253,233],flow_control:"branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"fdf9",mnemonic:"ld",syntax:"ld sp,iy",mask:&[255,255],value:&[253,249],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ddcb00",mnemonic:"rlc",syntax:"rlc (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_298,constraints:&[],},
Encoding{id:"fdcb00",mnemonic:"rlc",syntax:"rlc (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_298,constraints:&[],},
Encoding{id:"ddcb01",mnemonic:"rlc",syntax:"rlc (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_299,constraints:&[],},
Encoding{id:"fdcb01",mnemonic:"rlc",syntax:"rlc (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_299,constraints:&[],},
Encoding{id:"ddcb02",mnemonic:"rlc",syntax:"rlc (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_300,constraints:&[],},
Encoding{id:"fdcb02",mnemonic:"rlc",syntax:"rlc (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_300,constraints:&[],},
Encoding{id:"ddcb03",mnemonic:"rlc",syntax:"rlc (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_301,constraints:&[],},
Encoding{id:"fdcb03",mnemonic:"rlc",syntax:"rlc (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_301,constraints:&[],},
Encoding{id:"ddcb04",mnemonic:"rlc",syntax:"rlc (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_302,constraints:&[],},
Encoding{id:"fdcb04",mnemonic:"rlc",syntax:"rlc (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_302,constraints:&[],},
Encoding{id:"ddcb05",mnemonic:"rlc",syntax:"rlc (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_303,constraints:&[],},
Encoding{id:"fdcb05",mnemonic:"rlc",syntax:"rlc (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_303,constraints:&[],},
Encoding{id:"ddcb06",mnemonic:"rlc",syntax:"rlc (ix+{disp})",mask:&[255,255,0,255],value:&[221,203,0,6],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_304,constraints:&[],},
Encoding{id:"fdcb06",mnemonic:"rlc",syntax:"rlc (iy+{disp})",mask:&[255,255,0,255],value:&[253,203,0,6],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_304,constraints:&[],},
Encoding{id:"ddcb07",mnemonic:"rlc",syntax:"rlc (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_305,constraints:&[],},
Encoding{id:"fdcb07",mnemonic:"rlc",syntax:"rlc (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_305,constraints:&[],},
Encoding{id:"ddcb08",mnemonic:"rrc",syntax:"rrc (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_298,constraints:&[],},
Encoding{id:"fdcb08",mnemonic:"rrc",syntax:"rrc (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_298,constraints:&[],},
Encoding{id:"ddcb09",mnemonic:"rrc",syntax:"rrc (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_299,constraints:&[],},
Encoding{id:"fdcb09",mnemonic:"rrc",syntax:"rrc (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_299,constraints:&[],},
Encoding{id:"ddcb0a",mnemonic:"rrc",syntax:"rrc (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_300,constraints:&[],},
Encoding{id:"fdcb0a",mnemonic:"rrc",syntax:"rrc (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_300,constraints:&[],},
Encoding{id:"ddcb0b",mnemonic:"rrc",syntax:"rrc (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_301,constraints:&[],},
Encoding{id:"fdcb0b",mnemonic:"rrc",syntax:"rrc (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_301,constraints:&[],},
Encoding{id:"ddcb0c",mnemonic:"rrc",syntax:"rrc (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_302,constraints:&[],},
Encoding{id:"fdcb0c",mnemonic:"rrc",syntax:"rrc (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_302,constraints:&[],},
Encoding{id:"ddcb0d",mnemonic:"rrc",syntax:"rrc (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_303,constraints:&[],},
Encoding{id:"fdcb0d",mnemonic:"rrc",syntax:"rrc (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_303,constraints:&[],},
Encoding{id:"ddcb0e",mnemonic:"rrc",syntax:"rrc (ix+{disp})",mask:&[255,255,0,255],value:&[221,203,0,14],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_304,constraints:&[],},
Encoding{id:"fdcb0e",mnemonic:"rrc",syntax:"rrc (iy+{disp})",mask:&[255,255,0,255],value:&[253,203,0,14],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_304,constraints:&[],},
Encoding{id:"ddcb0f",mnemonic:"rrc",syntax:"rrc (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_305,constraints:&[],},
Encoding{id:"fdcb0f",mnemonic:"rrc",syntax:"rrc (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_305,constraints:&[],},
Encoding{id:"ddcb10",mnemonic:"rl",syntax:"rl (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_298,constraints:&[],},
Encoding{id:"fdcb10",mnemonic:"rl",syntax:"rl (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_298,constraints:&[],},
Encoding{id:"ddcb11",mnemonic:"rl",syntax:"rl (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_299,constraints:&[],},
Encoding{id:"fdcb11",mnemonic:"rl",syntax:"rl (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_299,constraints:&[],},
Encoding{id:"ddcb12",mnemonic:"rl",syntax:"rl (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_300,constraints:&[],},
Encoding{id:"fdcb12",mnemonic:"rl",syntax:"rl (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_300,constraints:&[],},
Encoding{id:"ddcb13",mnemonic:"rl",syntax:"rl (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_301,constraints:&[],},
Encoding{id:"fdcb13",mnemonic:"rl",syntax:"rl (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_301,constraints:&[],},
Encoding{id:"ddcb14",mnemonic:"rl",syntax:"rl (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_302,constraints:&[],},
Encoding{id:"fdcb14",mnemonic:"rl",syntax:"rl (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_302,constraints:&[],},
Encoding{id:"ddcb15",mnemonic:"rl",syntax:"rl (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_303,constraints:&[],},
Encoding{id:"fdcb15",mnemonic:"rl",syntax:"rl (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_303,constraints:&[],},
Encoding{id:"ddcb16",mnemonic:"rl",syntax:"rl (ix+{disp})",mask:&[255,255,0,255],value:&[221,203,0,22],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_304,constraints:&[],},
Encoding{id:"fdcb16",mnemonic:"rl",syntax:"rl (iy+{disp})",mask:&[255,255,0,255],value:&[253,203,0,22],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_304,constraints:&[],},
Encoding{id:"ddcb17",mnemonic:"rl",syntax:"rl (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_305,constraints:&[],},
Encoding{id:"fdcb17",mnemonic:"rl",syntax:"rl (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_305,constraints:&[],},
Encoding{id:"ddcb18",mnemonic:"rr",syntax:"rr (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_298,constraints:&[],},
Encoding{id:"fdcb18",mnemonic:"rr",syntax:"rr (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_298,constraints:&[],},
Encoding{id:"ddcb19",mnemonic:"rr",syntax:"rr (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_299,constraints:&[],},
Encoding{id:"fdcb19",mnemonic:"rr",syntax:"rr (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_299,constraints:&[],},
Encoding{id:"ddcb1a",mnemonic:"rr",syntax:"rr (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_300,constraints:&[],},
Encoding{id:"fdcb1a",mnemonic:"rr",syntax:"rr (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_300,constraints:&[],},
Encoding{id:"ddcb1b",mnemonic:"rr",syntax:"rr (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_301,constraints:&[],},
Encoding{id:"fdcb1b",mnemonic:"rr",syntax:"rr (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_301,constraints:&[],},
Encoding{id:"ddcb1c",mnemonic:"rr",syntax:"rr (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_302,constraints:&[],},
Encoding{id:"fdcb1c",mnemonic:"rr",syntax:"rr (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_302,constraints:&[],},
Encoding{id:"ddcb1d",mnemonic:"rr",syntax:"rr (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_303,constraints:&[],},
Encoding{id:"fdcb1d",mnemonic:"rr",syntax:"rr (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_303,constraints:&[],},
Encoding{id:"ddcb1e",mnemonic:"rr",syntax:"rr (ix+{disp})",mask:&[255,255,0,255],value:&[221,203,0,30],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_304,constraints:&[],},
Encoding{id:"fdcb1e",mnemonic:"rr",syntax:"rr (iy+{disp})",mask:&[255,255,0,255],value:&[253,203,0,30],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_304,constraints:&[],},
Encoding{id:"ddcb1f",mnemonic:"rr",syntax:"rr (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_305,constraints:&[],},
Encoding{id:"fdcb1f",mnemonic:"rr",syntax:"rr (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_305,constraints:&[],},
Encoding{id:"ddcb20",mnemonic:"sla",syntax:"sla (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_298,constraints:&[],},
Encoding{id:"fdcb20",mnemonic:"sla",syntax:"sla (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_298,constraints:&[],},
Encoding{id:"ddcb21",mnemonic:"sla",syntax:"sla (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_299,constraints:&[],},
Encoding{id:"fdcb21",mnemonic:"sla",syntax:"sla (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_299,constraints:&[],},
Encoding{id:"ddcb22",mnemonic:"sla",syntax:"sla (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_300,constraints:&[],},
Encoding{id:"fdcb22",mnemonic:"sla",syntax:"sla (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_300,constraints:&[],},
Encoding{id:"ddcb23",mnemonic:"sla",syntax:"sla (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_301,constraints:&[],},
Encoding{id:"fdcb23",mnemonic:"sla",syntax:"sla (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_301,constraints:&[],},
Encoding{id:"ddcb24",mnemonic:"sla",syntax:"sla (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_302,constraints:&[],},
Encoding{id:"fdcb24",mnemonic:"sla",syntax:"sla (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_302,constraints:&[],},
Encoding{id:"ddcb25",mnemonic:"sla",syntax:"sla (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_303,constraints:&[],},
Encoding{id:"fdcb25",mnemonic:"sla",syntax:"sla (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_303,constraints:&[],},
Encoding{id:"ddcb26",mnemonic:"sla",syntax:"sla (ix+{disp})",mask:&[255,255,0,255],value:&[221,203,0,38],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_304,constraints:&[],},
Encoding{id:"fdcb26",mnemonic:"sla",syntax:"sla (iy+{disp})",mask:&[255,255,0,255],value:&[253,203,0,38],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_304,constraints:&[],},
Encoding{id:"ddcb27",mnemonic:"sla",syntax:"sla (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_305,constraints:&[],},
Encoding{id:"fdcb27",mnemonic:"sla",syntax:"sla (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_305,constraints:&[],},
Encoding{id:"ddcb28",mnemonic:"sra",syntax:"sra (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_298,constraints:&[],},
Encoding{id:"fdcb28",mnemonic:"sra",syntax:"sra (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_298,constraints:&[],},
Encoding{id:"ddcb29",mnemonic:"sra",syntax:"sra (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_299,constraints:&[],},
Encoding{id:"fdcb29",mnemonic:"sra",syntax:"sra (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_299,constraints:&[],},
Encoding{id:"ddcb2a",mnemonic:"sra",syntax:"sra (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_300,constraints:&[],},
Encoding{id:"fdcb2a",mnemonic:"sra",syntax:"sra (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_300,constraints:&[],},
Encoding{id:"ddcb2b",mnemonic:"sra",syntax:"sra (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_301,constraints:&[],},
Encoding{id:"fdcb2b",mnemonic:"sra",syntax:"sra (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_301,constraints:&[],},
Encoding{id:"ddcb2c",mnemonic:"sra",syntax:"sra (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_302,constraints:&[],},
Encoding{id:"fdcb2c",mnemonic:"sra",syntax:"sra (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_302,constraints:&[],},
Encoding{id:"ddcb2d",mnemonic:"sra",syntax:"sra (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_303,constraints:&[],},
Encoding{id:"fdcb2d",mnemonic:"sra",syntax:"sra (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_303,constraints:&[],},
Encoding{id:"ddcb2e",mnemonic:"sra",syntax:"sra (ix+{disp})",mask:&[255,255,0,255],value:&[221,203,0,46],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_304,constraints:&[],},
Encoding{id:"fdcb2e",mnemonic:"sra",syntax:"sra (iy+{disp})",mask:&[255,255,0,255],value:&[253,203,0,46],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_304,constraints:&[],},
Encoding{id:"ddcb2f",mnemonic:"sra",syntax:"sra (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_305,constraints:&[],},
Encoding{id:"fdcb2f",mnemonic:"sra",syntax:"sra (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_305,constraints:&[],},
Encoding{id:"ddcb30",mnemonic:"sll",syntax:"sll (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_298,constraints:&[],},
Encoding{id:"fdcb30",mnemonic:"sll",syntax:"sll (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_298,constraints:&[],},
Encoding{id:"ddcb31",mnemonic:"sll",syntax:"sll (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_299,constraints:&[],},
Encoding{id:"fdcb31",mnemonic:"sll",syntax:"sll (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_299,constraints:&[],},
Encoding{id:"ddcb32",mnemonic:"sll",syntax:"sll (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_300,constraints:&[],},
Encoding{id:"fdcb32",mnemonic:"sll",syntax:"sll (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_300,constraints:&[],},
Encoding{id:"ddcb33",mnemonic:"sll",syntax:"sll (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_301,constraints:&[],},
Encoding{id:"fdcb33",mnemonic:"sll",syntax:"sll (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_301,constraints:&[],},
Encoding{id:"ddcb34",mnemonic:"sll",syntax:"sll (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_302,constraints:&[],},
Encoding{id:"fdcb34",mnemonic:"sll",syntax:"sll (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_302,constraints:&[],},
Encoding{id:"ddcb35",mnemonic:"sll",syntax:"sll (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_303,constraints:&[],},
Encoding{id:"fdcb35",mnemonic:"sll",syntax:"sll (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_303,constraints:&[],},
Encoding{id:"ddcb36",mnemonic:"sll",syntax:"sll (ix+{disp})",mask:&[255,255,0,255],value:&[221,203,0,54],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_304,constraints:&[],},
Encoding{id:"fdcb36",mnemonic:"sll",syntax:"sll (iy+{disp})",mask:&[255,255,0,255],value:&[253,203,0,54],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_304,constraints:&[],},
Encoding{id:"ddcb37",mnemonic:"sll",syntax:"sll (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_305,constraints:&[],},
Encoding{id:"fdcb37",mnemonic:"sll",syntax:"sll (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_305,constraints:&[],},
Encoding{id:"ddcb38",mnemonic:"srl",syntax:"srl (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_298,constraints:&[],},
Encoding{id:"fdcb38",mnemonic:"srl",syntax:"srl (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_298,constraints:&[],},
Encoding{id:"ddcb39",mnemonic:"srl",syntax:"srl (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_299,constraints:&[],},
Encoding{id:"fdcb39",mnemonic:"srl",syntax:"srl (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_299,constraints:&[],},
Encoding{id:"ddcb3a",mnemonic:"srl",syntax:"srl (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_300,constraints:&[],},
Encoding{id:"fdcb3a",mnemonic:"srl",syntax:"srl (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_300,constraints:&[],},
Encoding{id:"ddcb3b",mnemonic:"srl",syntax:"srl (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_301,constraints:&[],},
Encoding{id:"fdcb3b",mnemonic:"srl",syntax:"srl (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_301,constraints:&[],},
Encoding{id:"ddcb3c",mnemonic:"srl",syntax:"srl (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_302,constraints:&[],},
Encoding{id:"fdcb3c",mnemonic:"srl",syntax:"srl (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_302,constraints:&[],},
Encoding{id:"ddcb3d",mnemonic:"srl",syntax:"srl (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_303,constraints:&[],},
Encoding{id:"fdcb3d",mnemonic:"srl",syntax:"srl (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_303,constraints:&[],},
Encoding{id:"ddcb3e",mnemonic:"srl",syntax:"srl (ix+{disp})",mask:&[255,255,0,255],value:&[221,203,0,62],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_304,constraints:&[],},
Encoding{id:"fdcb3e",mnemonic:"srl",syntax:"srl (iy+{disp})",mask:&[255,255,0,255],value:&[253,203,0,62],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_304,constraints:&[],},
Encoding{id:"ddcb3f",mnemonic:"srl",syntax:"srl (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_305,constraints:&[],},
Encoding{id:"fdcb3f",mnemonic:"srl",syntax:"srl (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_305,constraints:&[],},
Encoding{id:"ddcb40",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_306,constraints:&[],},
Encoding{id:"fdcb40",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_306,constraints:&[],},
Encoding{id:"ddcb41",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,65],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_306,constraints:&[],},
Encoding{id:"fdcb41",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,65],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_306,constraints:&[],},
Encoding{id:"ddcb42",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,66],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_306,constraints:&[],},
Encoding{id:"fdcb42",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,66],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_306,constraints:&[],},
Encoding{id:"ddcb43",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,67],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_306,constraints:&[],},
Encoding{id:"fdcb43",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,67],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_306,constraints:&[],},
Encoding{id:"ddcb44",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,68],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_306,constraints:&[],},
Encoding{id:"fdcb44",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,68],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_306,constraints:&[],},
Encoding{id:"ddcb45",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,69],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_306,constraints:&[],},
Encoding{id:"fdcb45",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,69],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_306,constraints:&[],},
Encoding{id:"ddcb46",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,70],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_306,constraints:&[],},
Encoding{id:"fdcb46",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,70],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_306,constraints:&[],},
Encoding{id:"ddcb47",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,71],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_306,constraints:&[],},
Encoding{id:"fdcb47",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,71],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_306,constraints:&[],},
Encoding{id:"ddcb48",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_307,constraints:&[],},
Encoding{id:"fdcb48",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_307,constraints:&[],},
Encoding{id:"ddcb49",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,65],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_307,constraints:&[],},
Encoding{id:"fdcb49",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,65],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_307,constraints:&[],},
Encoding{id:"ddcb4a",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,66],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_307,constraints:&[],},
Encoding{id:"fdcb4a",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,66],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_307,constraints:&[],},
Encoding{id:"ddcb4b",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,67],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_307,constraints:&[],},
Encoding{id:"fdcb4b",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,67],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_307,constraints:&[],},
Encoding{id:"ddcb4c",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,68],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_307,constraints:&[],},
Encoding{id:"fdcb4c",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,68],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_307,constraints:&[],},
Encoding{id:"ddcb4d",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,69],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_307,constraints:&[],},
Encoding{id:"fdcb4d",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,69],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_307,constraints:&[],},
Encoding{id:"ddcb4e",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,70],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_307,constraints:&[],},
Encoding{id:"fdcb4e",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,70],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_307,constraints:&[],},
Encoding{id:"ddcb4f",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,71],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_307,constraints:&[],},
Encoding{id:"fdcb4f",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,71],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_307,constraints:&[],},
Encoding{id:"ddcb50",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_308,constraints:&[],},
Encoding{id:"fdcb50",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_308,constraints:&[],},
Encoding{id:"ddcb51",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,65],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_308,constraints:&[],},
Encoding{id:"fdcb51",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,65],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_308,constraints:&[],},
Encoding{id:"ddcb52",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,66],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_308,constraints:&[],},
Encoding{id:"fdcb52",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,66],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_308,constraints:&[],},
Encoding{id:"ddcb53",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,67],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_308,constraints:&[],},
Encoding{id:"fdcb53",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,67],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_308,constraints:&[],},
Encoding{id:"ddcb54",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,68],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_308,constraints:&[],},
Encoding{id:"fdcb54",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,68],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_308,constraints:&[],},
Encoding{id:"ddcb55",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,69],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_308,constraints:&[],},
Encoding{id:"fdcb55",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,69],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_308,constraints:&[],},
Encoding{id:"ddcb56",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,70],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_308,constraints:&[],},
Encoding{id:"fdcb56",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,70],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_308,constraints:&[],},
Encoding{id:"ddcb57",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,71],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_308,constraints:&[],},
Encoding{id:"fdcb57",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,71],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_308,constraints:&[],},
Encoding{id:"ddcb58",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_309,constraints:&[],},
Encoding{id:"fdcb58",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_309,constraints:&[],},
Encoding{id:"ddcb59",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,65],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_309,constraints:&[],},
Encoding{id:"fdcb59",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,65],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_309,constraints:&[],},
Encoding{id:"ddcb5a",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,66],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_309,constraints:&[],},
Encoding{id:"fdcb5a",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,66],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_309,constraints:&[],},
Encoding{id:"ddcb5b",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,67],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_309,constraints:&[],},
Encoding{id:"fdcb5b",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,67],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_309,constraints:&[],},
Encoding{id:"ddcb5c",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,68],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_309,constraints:&[],},
Encoding{id:"fdcb5c",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,68],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_309,constraints:&[],},
Encoding{id:"ddcb5d",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,69],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_309,constraints:&[],},
Encoding{id:"fdcb5d",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,69],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_309,constraints:&[],},
Encoding{id:"ddcb5e",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,70],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_309,constraints:&[],},
Encoding{id:"fdcb5e",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,70],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_309,constraints:&[],},
Encoding{id:"ddcb5f",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,71],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_309,constraints:&[],},
Encoding{id:"fdcb5f",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,71],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_309,constraints:&[],},
Encoding{id:"ddcb60",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_310,constraints:&[],},
Encoding{id:"fdcb60",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_310,constraints:&[],},
Encoding{id:"ddcb61",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,65],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_310,constraints:&[],},
Encoding{id:"fdcb61",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,65],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_310,constraints:&[],},
Encoding{id:"ddcb62",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,66],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_310,constraints:&[],},
Encoding{id:"fdcb62",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,66],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_310,constraints:&[],},
Encoding{id:"ddcb63",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,67],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_310,constraints:&[],},
Encoding{id:"fdcb63",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,67],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_310,constraints:&[],},
Encoding{id:"ddcb64",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,68],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_310,constraints:&[],},
Encoding{id:"fdcb64",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,68],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_310,constraints:&[],},
Encoding{id:"ddcb65",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,69],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_310,constraints:&[],},
Encoding{id:"fdcb65",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,69],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_310,constraints:&[],},
Encoding{id:"ddcb66",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,70],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_310,constraints:&[],},
Encoding{id:"fdcb66",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,70],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_310,constraints:&[],},
Encoding{id:"ddcb67",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,71],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_310,constraints:&[],},
Encoding{id:"fdcb67",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,71],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_310,constraints:&[],},
Encoding{id:"ddcb68",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_311,constraints:&[],},
Encoding{id:"fdcb68",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_311,constraints:&[],},
Encoding{id:"ddcb69",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,65],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_311,constraints:&[],},
Encoding{id:"fdcb69",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,65],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_311,constraints:&[],},
Encoding{id:"ddcb6a",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,66],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_311,constraints:&[],},
Encoding{id:"fdcb6a",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,66],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_311,constraints:&[],},
Encoding{id:"ddcb6b",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,67],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_311,constraints:&[],},
Encoding{id:"fdcb6b",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,67],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_311,constraints:&[],},
Encoding{id:"ddcb6c",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,68],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_311,constraints:&[],},
Encoding{id:"fdcb6c",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,68],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_311,constraints:&[],},
Encoding{id:"ddcb6d",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,69],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_311,constraints:&[],},
Encoding{id:"fdcb6d",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,69],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_311,constraints:&[],},
Encoding{id:"ddcb6e",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,70],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_311,constraints:&[],},
Encoding{id:"fdcb6e",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,70],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_311,constraints:&[],},
Encoding{id:"ddcb6f",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,71],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_311,constraints:&[],},
Encoding{id:"fdcb6f",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,71],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_311,constraints:&[],},
Encoding{id:"ddcb70",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_312,constraints:&[],},
Encoding{id:"fdcb70",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_312,constraints:&[],},
Encoding{id:"ddcb71",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,65],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_312,constraints:&[],},
Encoding{id:"fdcb71",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,65],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_312,constraints:&[],},
Encoding{id:"ddcb72",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,66],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_312,constraints:&[],},
Encoding{id:"fdcb72",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,66],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_312,constraints:&[],},
Encoding{id:"ddcb73",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,67],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_312,constraints:&[],},
Encoding{id:"fdcb73",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,67],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_312,constraints:&[],},
Encoding{id:"ddcb74",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,68],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_312,constraints:&[],},
Encoding{id:"fdcb74",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,68],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_312,constraints:&[],},
Encoding{id:"ddcb75",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,69],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_312,constraints:&[],},
Encoding{id:"fdcb75",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,69],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_312,constraints:&[],},
Encoding{id:"ddcb76",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,70],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_312,constraints:&[],},
Encoding{id:"fdcb76",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,70],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_312,constraints:&[],},
Encoding{id:"ddcb77",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,71],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_312,constraints:&[],},
Encoding{id:"fdcb77",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,71],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_312,constraints:&[],},
Encoding{id:"ddcb78",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_313,constraints:&[],},
Encoding{id:"fdcb78",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_313,constraints:&[],},
Encoding{id:"ddcb79",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,65],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_313,constraints:&[],},
Encoding{id:"fdcb79",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,65],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_313,constraints:&[],},
Encoding{id:"ddcb7a",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,66],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_313,constraints:&[],},
Encoding{id:"fdcb7a",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,66],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_313,constraints:&[],},
Encoding{id:"ddcb7b",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,67],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_313,constraints:&[],},
Encoding{id:"fdcb7b",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,67],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_313,constraints:&[],},
Encoding{id:"ddcb7c",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,68],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_313,constraints:&[],},
Encoding{id:"fdcb7c",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,68],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_313,constraints:&[],},
Encoding{id:"ddcb7d",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,69],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_313,constraints:&[],},
Encoding{id:"fdcb7d",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,69],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_313,constraints:&[],},
Encoding{id:"ddcb7e",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,70],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_313,constraints:&[],},
Encoding{id:"fdcb7e",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,70],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_313,constraints:&[],},
Encoding{id:"ddcb7f",mnemonic:"bit",syntax:"bit {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,71],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_313,constraints:&[],},
Encoding{id:"fdcb7f",mnemonic:"bit",syntax:"bit {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,71],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_313,constraints:&[],},
Encoding{id:"ddcb80",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_314,constraints:&[],},
Encoding{id:"fdcb80",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_314,constraints:&[],},
Encoding{id:"ddcb81",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_315,constraints:&[],},
Encoding{id:"fdcb81",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_315,constraints:&[],},
Encoding{id:"ddcb82",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_316,constraints:&[],},
Encoding{id:"fdcb82",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_316,constraints:&[],},
Encoding{id:"ddcb83",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_317,constraints:&[],},
Encoding{id:"fdcb83",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_317,constraints:&[],},
Encoding{id:"ddcb84",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_318,constraints:&[],},
Encoding{id:"fdcb84",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_318,constraints:&[],},
Encoding{id:"ddcb85",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_319,constraints:&[],},
Encoding{id:"fdcb85",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_319,constraints:&[],},
Encoding{id:"ddcb86",mnemonic:"res",syntax:"res {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,134],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_306,constraints:&[],},
Encoding{id:"fdcb86",mnemonic:"res",syntax:"res {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,134],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_306,constraints:&[],},
Encoding{id:"ddcb87",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_320,constraints:&[],},
Encoding{id:"fdcb87",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_320,constraints:&[],},
Encoding{id:"ddcb88",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_321,constraints:&[],},
Encoding{id:"fdcb88",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_321,constraints:&[],},
Encoding{id:"ddcb89",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_322,constraints:&[],},
Encoding{id:"fdcb89",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_322,constraints:&[],},
Encoding{id:"ddcb8a",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_323,constraints:&[],},
Encoding{id:"fdcb8a",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_323,constraints:&[],},
Encoding{id:"ddcb8b",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_324,constraints:&[],},
Encoding{id:"fdcb8b",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_324,constraints:&[],},
Encoding{id:"ddcb8c",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_325,constraints:&[],},
Encoding{id:"fdcb8c",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_325,constraints:&[],},
Encoding{id:"ddcb8d",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_326,constraints:&[],},
Encoding{id:"fdcb8d",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_326,constraints:&[],},
Encoding{id:"ddcb8e",mnemonic:"res",syntax:"res {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,134],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_307,constraints:&[],},
Encoding{id:"fdcb8e",mnemonic:"res",syntax:"res {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,134],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_307,constraints:&[],},
Encoding{id:"ddcb8f",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_327,constraints:&[],},
Encoding{id:"fdcb8f",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_327,constraints:&[],},
Encoding{id:"ddcb90",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_328,constraints:&[],},
Encoding{id:"fdcb90",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_328,constraints:&[],},
Encoding{id:"ddcb91",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_329,constraints:&[],},
Encoding{id:"fdcb91",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_329,constraints:&[],},
Encoding{id:"ddcb92",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_330,constraints:&[],},
Encoding{id:"fdcb92",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_330,constraints:&[],},
Encoding{id:"ddcb93",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_331,constraints:&[],},
Encoding{id:"fdcb93",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_331,constraints:&[],},
Encoding{id:"ddcb94",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_332,constraints:&[],},
Encoding{id:"fdcb94",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_332,constraints:&[],},
Encoding{id:"ddcb95",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_333,constraints:&[],},
Encoding{id:"fdcb95",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_333,constraints:&[],},
Encoding{id:"ddcb96",mnemonic:"res",syntax:"res {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,134],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_308,constraints:&[],},
Encoding{id:"fdcb96",mnemonic:"res",syntax:"res {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,134],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_308,constraints:&[],},
Encoding{id:"ddcb97",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_334,constraints:&[],},
Encoding{id:"fdcb97",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_334,constraints:&[],},
Encoding{id:"ddcb98",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_335,constraints:&[],},
Encoding{id:"fdcb98",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_335,constraints:&[],},
Encoding{id:"ddcb99",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_336,constraints:&[],},
Encoding{id:"fdcb99",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_336,constraints:&[],},
Encoding{id:"ddcb9a",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_337,constraints:&[],},
Encoding{id:"fdcb9a",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_337,constraints:&[],},
Encoding{id:"ddcb9b",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_338,constraints:&[],},
Encoding{id:"fdcb9b",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_338,constraints:&[],},
Encoding{id:"ddcb9c",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_339,constraints:&[],},
Encoding{id:"fdcb9c",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_339,constraints:&[],},
Encoding{id:"ddcb9d",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_340,constraints:&[],},
Encoding{id:"fdcb9d",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_340,constraints:&[],},
Encoding{id:"ddcb9e",mnemonic:"res",syntax:"res {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,134],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_309,constraints:&[],},
Encoding{id:"fdcb9e",mnemonic:"res",syntax:"res {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,134],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_309,constraints:&[],},
Encoding{id:"ddcb9f",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_341,constraints:&[],},
Encoding{id:"fdcb9f",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_341,constraints:&[],},
Encoding{id:"ddcba0",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_342,constraints:&[],},
Encoding{id:"fdcba0",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_342,constraints:&[],},
Encoding{id:"ddcba1",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_343,constraints:&[],},
Encoding{id:"fdcba1",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_343,constraints:&[],},
Encoding{id:"ddcba2",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_344,constraints:&[],},
Encoding{id:"fdcba2",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_344,constraints:&[],},
Encoding{id:"ddcba3",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_345,constraints:&[],},
Encoding{id:"fdcba3",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_345,constraints:&[],},
Encoding{id:"ddcba4",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_346,constraints:&[],},
Encoding{id:"fdcba4",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_346,constraints:&[],},
Encoding{id:"ddcba5",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_347,constraints:&[],},
Encoding{id:"fdcba5",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_347,constraints:&[],},
Encoding{id:"ddcba6",mnemonic:"res",syntax:"res {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,134],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_310,constraints:&[],},
Encoding{id:"fdcba6",mnemonic:"res",syntax:"res {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,134],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_310,constraints:&[],},
Encoding{id:"ddcba7",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_348,constraints:&[],},
Encoding{id:"fdcba7",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_348,constraints:&[],},
Encoding{id:"ddcba8",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_349,constraints:&[],},
Encoding{id:"fdcba8",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_349,constraints:&[],},
Encoding{id:"ddcba9",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_350,constraints:&[],},
Encoding{id:"fdcba9",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_350,constraints:&[],},
Encoding{id:"ddcbaa",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_351,constraints:&[],},
Encoding{id:"fdcbaa",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_351,constraints:&[],},
Encoding{id:"ddcbab",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_352,constraints:&[],},
Encoding{id:"fdcbab",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_352,constraints:&[],},
Encoding{id:"ddcbac",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_353,constraints:&[],},
Encoding{id:"fdcbac",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_353,constraints:&[],},
Encoding{id:"ddcbad",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_354,constraints:&[],},
Encoding{id:"fdcbad",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_354,constraints:&[],},
Encoding{id:"ddcbae",mnemonic:"res",syntax:"res {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,134],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_311,constraints:&[],},
Encoding{id:"fdcbae",mnemonic:"res",syntax:"res {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,134],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_311,constraints:&[],},
Encoding{id:"ddcbaf",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_355,constraints:&[],},
Encoding{id:"fdcbaf",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_355,constraints:&[],},
Encoding{id:"ddcbb0",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_356,constraints:&[],},
Encoding{id:"fdcbb0",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_356,constraints:&[],},
Encoding{id:"ddcbb1",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_357,constraints:&[],},
Encoding{id:"fdcbb1",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_357,constraints:&[],},
Encoding{id:"ddcbb2",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_358,constraints:&[],},
Encoding{id:"fdcbb2",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_358,constraints:&[],},
Encoding{id:"ddcbb3",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_359,constraints:&[],},
Encoding{id:"fdcbb3",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_359,constraints:&[],},
Encoding{id:"ddcbb4",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_360,constraints:&[],},
Encoding{id:"fdcbb4",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_360,constraints:&[],},
Encoding{id:"ddcbb5",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_361,constraints:&[],},
Encoding{id:"fdcbb5",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_361,constraints:&[],},
Encoding{id:"ddcbb6",mnemonic:"res",syntax:"res {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,134],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_312,constraints:&[],},
Encoding{id:"fdcbb6",mnemonic:"res",syntax:"res {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,134],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_312,constraints:&[],},
Encoding{id:"ddcbb7",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_362,constraints:&[],},
Encoding{id:"fdcbb7",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_362,constraints:&[],},
Encoding{id:"ddcbb8",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_363,constraints:&[],},
Encoding{id:"fdcbb8",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_363,constraints:&[],},
Encoding{id:"ddcbb9",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_364,constraints:&[],},
Encoding{id:"fdcbb9",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_364,constraints:&[],},
Encoding{id:"ddcbba",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_365,constraints:&[],},
Encoding{id:"fdcbba",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_365,constraints:&[],},
Encoding{id:"ddcbbb",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_366,constraints:&[],},
Encoding{id:"fdcbbb",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_366,constraints:&[],},
Encoding{id:"ddcbbc",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_367,constraints:&[],},
Encoding{id:"fdcbbc",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_367,constraints:&[],},
Encoding{id:"ddcbbd",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_368,constraints:&[],},
Encoding{id:"fdcbbd",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_368,constraints:&[],},
Encoding{id:"ddcbbe",mnemonic:"res",syntax:"res {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,134],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_313,constraints:&[],},
Encoding{id:"fdcbbe",mnemonic:"res",syntax:"res {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,134],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_313,constraints:&[],},
Encoding{id:"ddcbbf",mnemonic:"res",syntax:"res {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_369,constraints:&[],},
Encoding{id:"fdcbbf",mnemonic:"res",syntax:"res {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_369,constraints:&[],},
Encoding{id:"ddcbc0",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_314,constraints:&[],},
Encoding{id:"fdcbc0",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_314,constraints:&[],},
Encoding{id:"ddcbc1",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_315,constraints:&[],},
Encoding{id:"fdcbc1",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_315,constraints:&[],},
Encoding{id:"ddcbc2",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_316,constraints:&[],},
Encoding{id:"fdcbc2",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_316,constraints:&[],},
Encoding{id:"ddcbc3",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_317,constraints:&[],},
Encoding{id:"fdcbc3",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_317,constraints:&[],},
Encoding{id:"ddcbc4",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_318,constraints:&[],},
Encoding{id:"fdcbc4",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_318,constraints:&[],},
Encoding{id:"ddcbc5",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_319,constraints:&[],},
Encoding{id:"fdcbc5",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_319,constraints:&[],},
Encoding{id:"ddcbc6",mnemonic:"set",syntax:"set {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,198],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_306,constraints:&[],},
Encoding{id:"fdcbc6",mnemonic:"set",syntax:"set {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,198],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_306,constraints:&[],},
Encoding{id:"ddcbc7",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_320,constraints:&[],},
Encoding{id:"fdcbc7",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_320,constraints:&[],},
Encoding{id:"ddcbc8",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_321,constraints:&[],},
Encoding{id:"fdcbc8",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_321,constraints:&[],},
Encoding{id:"ddcbc9",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_322,constraints:&[],},
Encoding{id:"fdcbc9",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_322,constraints:&[],},
Encoding{id:"ddcbca",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_323,constraints:&[],},
Encoding{id:"fdcbca",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_323,constraints:&[],},
Encoding{id:"ddcbcb",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_324,constraints:&[],},
Encoding{id:"fdcbcb",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_324,constraints:&[],},
Encoding{id:"ddcbcc",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_325,constraints:&[],},
Encoding{id:"fdcbcc",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_325,constraints:&[],},
Encoding{id:"ddcbcd",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_326,constraints:&[],},
Encoding{id:"fdcbcd",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_326,constraints:&[],},
Encoding{id:"ddcbce",mnemonic:"set",syntax:"set {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,198],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_307,constraints:&[],},
Encoding{id:"fdcbce",mnemonic:"set",syntax:"set {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,198],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_307,constraints:&[],},
Encoding{id:"ddcbcf",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_327,constraints:&[],},
Encoding{id:"fdcbcf",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_327,constraints:&[],},
Encoding{id:"ddcbd0",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_328,constraints:&[],},
Encoding{id:"fdcbd0",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_328,constraints:&[],},
Encoding{id:"ddcbd1",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_329,constraints:&[],},
Encoding{id:"fdcbd1",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_329,constraints:&[],},
Encoding{id:"ddcbd2",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_330,constraints:&[],},
Encoding{id:"fdcbd2",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_330,constraints:&[],},
Encoding{id:"ddcbd3",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_331,constraints:&[],},
Encoding{id:"fdcbd3",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_331,constraints:&[],},
Encoding{id:"ddcbd4",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_332,constraints:&[],},
Encoding{id:"fdcbd4",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_332,constraints:&[],},
Encoding{id:"ddcbd5",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_333,constraints:&[],},
Encoding{id:"fdcbd5",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_333,constraints:&[],},
Encoding{id:"ddcbd6",mnemonic:"set",syntax:"set {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,198],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_308,constraints:&[],},
Encoding{id:"fdcbd6",mnemonic:"set",syntax:"set {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,198],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_308,constraints:&[],},
Encoding{id:"ddcbd7",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_334,constraints:&[],},
Encoding{id:"fdcbd7",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_334,constraints:&[],},
Encoding{id:"ddcbd8",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_335,constraints:&[],},
Encoding{id:"fdcbd8",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_335,constraints:&[],},
Encoding{id:"ddcbd9",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_336,constraints:&[],},
Encoding{id:"fdcbd9",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_336,constraints:&[],},
Encoding{id:"ddcbda",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_337,constraints:&[],},
Encoding{id:"fdcbda",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_337,constraints:&[],},
Encoding{id:"ddcbdb",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_338,constraints:&[],},
Encoding{id:"fdcbdb",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_338,constraints:&[],},
Encoding{id:"ddcbdc",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_339,constraints:&[],},
Encoding{id:"fdcbdc",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_339,constraints:&[],},
Encoding{id:"ddcbdd",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_340,constraints:&[],},
Encoding{id:"fdcbdd",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_340,constraints:&[],},
Encoding{id:"ddcbde",mnemonic:"set",syntax:"set {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,198],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_309,constraints:&[],},
Encoding{id:"fdcbde",mnemonic:"set",syntax:"set {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,198],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_309,constraints:&[],},
Encoding{id:"ddcbdf",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_341,constraints:&[],},
Encoding{id:"fdcbdf",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_341,constraints:&[],},
Encoding{id:"ddcbe0",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_342,constraints:&[],},
Encoding{id:"fdcbe0",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_342,constraints:&[],},
Encoding{id:"ddcbe1",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_343,constraints:&[],},
Encoding{id:"fdcbe1",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_343,constraints:&[],},
Encoding{id:"ddcbe2",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_344,constraints:&[],},
Encoding{id:"fdcbe2",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_344,constraints:&[],},
Encoding{id:"ddcbe3",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_345,constraints:&[],},
Encoding{id:"fdcbe3",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_345,constraints:&[],},
Encoding{id:"ddcbe4",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_346,constraints:&[],},
Encoding{id:"fdcbe4",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_346,constraints:&[],},
Encoding{id:"ddcbe5",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_347,constraints:&[],},
Encoding{id:"fdcbe5",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_347,constraints:&[],},
Encoding{id:"ddcbe6",mnemonic:"set",syntax:"set {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,198],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_310,constraints:&[],},
Encoding{id:"fdcbe6",mnemonic:"set",syntax:"set {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,198],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_310,constraints:&[],},
Encoding{id:"ddcbe7",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_348,constraints:&[],},
Encoding{id:"fdcbe7",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_348,constraints:&[],},
Encoding{id:"ddcbe8",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_349,constraints:&[],},
Encoding{id:"fdcbe8",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_349,constraints:&[],},
Encoding{id:"ddcbe9",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_350,constraints:&[],},
Encoding{id:"fdcbe9",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_350,constraints:&[],},
Encoding{id:"ddcbea",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_351,constraints:&[],},
Encoding{id:"fdcbea",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_351,constraints:&[],},
Encoding{id:"ddcbeb",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_352,constraints:&[],},
Encoding{id:"fdcbeb",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_352,constraints:&[],},
Encoding{id:"ddcbec",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_353,constraints:&[],},
Encoding{id:"fdcbec",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_353,constraints:&[],},
Encoding{id:"ddcbed",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_354,constraints:&[],},
Encoding{id:"fdcbed",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_354,constraints:&[],},
Encoding{id:"ddcbee",mnemonic:"set",syntax:"set {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,198],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_311,constraints:&[],},
Encoding{id:"fdcbee",mnemonic:"set",syntax:"set {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,198],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_311,constraints:&[],},
Encoding{id:"ddcbef",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_355,constraints:&[],},
Encoding{id:"fdcbef",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_355,constraints:&[],},
Encoding{id:"ddcbf0",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_356,constraints:&[],},
Encoding{id:"fdcbf0",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_356,constraints:&[],},
Encoding{id:"ddcbf1",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_357,constraints:&[],},
Encoding{id:"fdcbf1",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_357,constraints:&[],},
Encoding{id:"ddcbf2",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_358,constraints:&[],},
Encoding{id:"fdcbf2",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_358,constraints:&[],},
Encoding{id:"ddcbf3",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_359,constraints:&[],},
Encoding{id:"fdcbf3",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_359,constraints:&[],},
Encoding{id:"ddcbf4",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_360,constraints:&[],},
Encoding{id:"fdcbf4",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_360,constraints:&[],},
Encoding{id:"ddcbf5",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_361,constraints:&[],},
Encoding{id:"fdcbf5",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_361,constraints:&[],},
Encoding{id:"ddcbf6",mnemonic:"set",syntax:"set {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,198],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_312,constraints:&[],},
Encoding{id:"fdcbf6",mnemonic:"set",syntax:"set {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,198],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_312,constraints:&[],},
Encoding{id:"ddcbf7",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_362,constraints:&[],},
Encoding{id:"fdcbf7",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_362,constraints:&[],},
Encoding{id:"ddcbf8",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_363,constraints:&[],},
Encoding{id:"fdcbf8",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_363,constraints:&[],},
Encoding{id:"ddcbf9",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_364,constraints:&[],},
Encoding{id:"fdcbf9",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_364,constraints:&[],},
Encoding{id:"ddcbfa",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_365,constraints:&[],},
Encoding{id:"fdcbfa",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_365,constraints:&[],},
Encoding{id:"ddcbfb",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_366,constraints:&[],},
Encoding{id:"fdcbfb",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_366,constraints:&[],},
Encoding{id:"ddcbfc",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_367,constraints:&[],},
Encoding{id:"fdcbfc",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_367,constraints:&[],},
Encoding{id:"ddcbfd",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_368,constraints:&[],},
Encoding{id:"fdcbfd",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_368,constraints:&[],},
Encoding{id:"ddcbfe",mnemonic:"set",syntax:"set {bit},(ix+{disp})",mask:&[255,255,0,199],value:&[221,203,0,198],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_313,constraints:&[],},
Encoding{id:"fdcbfe",mnemonic:"set",syntax:"set {bit},(iy+{disp})",mask:&[255,255,0,199],value:&[253,203,0,198],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_313,constraints:&[],},
Encoding{id:"ddcbff",mnemonic:"set",syntax:"set {bit},(ix+{disp}),{reg}",mask:&[255,255,0,192],value:&[221,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_369,constraints:&[],},
Encoding{id:"fdcbff",mnemonic:"set",syntax:"set {bit},(iy+{disp}),{reg}",mask:&[255,255,0,192],value:&[253,203,0,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_369,constraints:&[],},
Encoding{id:"alias:cb30",mnemonic:"sli",syntax:"sli {reg}",mask:&[255,248],value:&[203,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_118,constraints:&[],},
Encoding{id:"alias:cb31",mnemonic:"sli",syntax:"sli {reg}",mask:&[255,248],value:&[203,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_119,constraints:&[],},
Encoding{id:"alias:cb32",mnemonic:"sli",syntax:"sli {reg}",mask:&[255,248],value:&[203,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_120,constraints:&[],},
Encoding{id:"alias:cb33",mnemonic:"sli",syntax:"sli {reg}",mask:&[255,248],value:&[203,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_121,constraints:&[],},
Encoding{id:"alias:cb34",mnemonic:"sli",syntax:"sli {reg}",mask:&[255,248],value:&[203,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_122,constraints:&[],},
Encoding{id:"alias:cb35",mnemonic:"sli",syntax:"sli {reg}",mask:&[255,248],value:&[203,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_123,constraints:&[],},
Encoding{id:"alias:cb36",mnemonic:"sli",syntax:"sli {reg}",mask:&[255,248],value:&[203,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_124,constraints:&[],},
Encoding{id:"alias:cb37",mnemonic:"sli",syntax:"sli {reg}",mask:&[255,248],value:&[203,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_125,constraints:&[],},
Encoding{id:"alias:ed24",mnemonic:"mirror",syntax:"mirror",mask:&[255,255],value:&[237,36],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:ddcb30",mnemonic:"sli",syntax:"sli (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_298,constraints:&[],},
Encoding{id:"alias:fdcb30",mnemonic:"sli",syntax:"sli (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_298,constraints:&[],},
Encoding{id:"alias:ddcb31",mnemonic:"sli",syntax:"sli (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_299,constraints:&[],},
Encoding{id:"alias:fdcb31",mnemonic:"sli",syntax:"sli (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_299,constraints:&[],},
Encoding{id:"alias:ddcb32",mnemonic:"sli",syntax:"sli (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_300,constraints:&[],},
Encoding{id:"alias:fdcb32",mnemonic:"sli",syntax:"sli (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_300,constraints:&[],},
Encoding{id:"alias:ddcb33",mnemonic:"sli",syntax:"sli (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_301,constraints:&[],},
Encoding{id:"alias:fdcb33",mnemonic:"sli",syntax:"sli (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_301,constraints:&[],},
Encoding{id:"alias:ddcb34",mnemonic:"sli",syntax:"sli (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_302,constraints:&[],},
Encoding{id:"alias:fdcb34",mnemonic:"sli",syntax:"sli (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_302,constraints:&[],},
Encoding{id:"alias:ddcb35",mnemonic:"sli",syntax:"sli (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_303,constraints:&[],},
Encoding{id:"alias:fdcb35",mnemonic:"sli",syntax:"sli (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_303,constraints:&[],},
Encoding{id:"alias:ddcb36",mnemonic:"sli",syntax:"sli (ix+{disp})",mask:&[255,255,0,255],value:&[221,203,0,54],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_304,constraints:&[],},
Encoding{id:"alias:fdcb36",mnemonic:"sli",syntax:"sli (iy+{disp})",mask:&[255,255,0,255],value:&[253,203,0,54],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_304,constraints:&[],},
Encoding{id:"alias:ddcb37",mnemonic:"sli",syntax:"sli (ix+{disp}),{reg}",mask:&[255,255,0,248],value:&[221,203,0,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_305,constraints:&[],},
Encoding{id:"alias:fdcb37",mnemonic:"sli",syntax:"sli (iy+{disp}),{reg}",mask:&[255,255,0,248],value:&[253,203,0,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_305,constraints:&[],},
];
pub const MAX_OPERANDS: usize = 3;
static ENCODING_IDS: &[(&str,usize)] = &[
("0000",0),
("0001",1),
("0002",2),
("0003",3),
("0004",4),
("0005",5),
("0006",6),
("0007",7),
("0008",8),
("0009",9),
("000a",10),
("000b",11),
("000c",12),
("000d",13),
("000e",14),
("000f",15),
("0010",16),
("0011",17),
("0012",18),
("0013",19),
("0014",20),
("0015",21),
("0016",22),
("0017",23),
("0018",24),
("0019",25),
("001a",26),
("001b",27),
("001c",28),
("001d",29),
("001e",30),
("001f",31),
("0020",32),
("0021",33),
("0022",34),
("0023",35),
("0024",36),
("0025",37),
("0026",38),
("0027",39),
("0028",40),
("0029",41),
("002a",42),
("002b",43),
("002c",44),
("002d",45),
("002e",46),
("002f",47),
("0030",48),
("0031",49),
("0032",50),
("0033",51),
("0034",52),
("0035",53),
("0036",54),
("0037",55),
("0038",56),
("0039",57),
("003a",58),
("003b",59),
("003c",60),
("003d",61),
("003e",62),
("003f",63),
("0040",64),
("0041",65),
("0042",66),
("0043",67),
("0044",68),
("0045",69),
("0046",70),
("0047",71),
("0048",72),
("0049",73),
("004a",74),
("004b",75),
("004c",76),
("004d",77),
("004e",78),
("004f",79),
("0050",80),
("0051",81),
("0052",82),
("0053",83),
("0054",84),
("0055",85),
("0056",86),
("0057",87),
("0058",88),
("0059",89),
("005a",90),
("005b",91),
("005c",92),
("005d",93),
("005e",94),
("005f",95),
("0060",96),
("0061",97),
("0062",98),
("0063",99),
("0064",100),
("0065",101),
("0066",102),
("0067",103),
("0068",104),
("0069",105),
("006a",106),
("006b",107),
("006c",108),
("006d",109),
("006e",110),
("006f",111),
("0070",112),
("0071",113),
("0072",114),
("0073",115),
("0074",116),
("0075",117),
("0076",118),
("0077",119),
("0078",120),
("0079",121),
("007a",122),
("007b",123),
("007c",124),
("007d",125),
("007e",126),
("007f",127),
("0080",128),
("0081",129),
("0082",130),
("0083",131),
("0084",132),
("0085",133),
("0086",134),
("0087",135),
("0088",136),
("0089",137),
("008a",138),
("008b",139),
("008c",140),
("008d",141),
("008e",142),
("008f",143),
("0090",144),
("0091",145),
("0092",146),
("0093",147),
("0094",148),
("0095",149),
("0096",150),
("0097",151),
("0098",152),
("0099",153),
("009a",154),
("009b",155),
("009c",156),
("009d",157),
("009e",158),
("009f",159),
("00a0",160),
("00a1",161),
("00a2",162),
("00a3",163),
("00a4",164),
("00a5",165),
("00a6",166),
("00a7",167),
("00a8",168),
("00a9",169),
("00aa",170),
("00ab",171),
("00ac",172),
("00ad",173),
("00ae",174),
("00af",175),
("00b0",176),
("00b1",177),
("00b2",178),
("00b3",179),
("00b4",180),
("00b5",181),
("00b6",182),
("00b7",183),
("00b8",184),
("00b9",185),
("00ba",186),
("00bb",187),
("00bc",188),
("00bd",189),
("00be",190),
("00bf",191),
("00c0",192),
("00c1",193),
("00c2",194),
("00c3",195),
("00c4",196),
("00c5",197),
("00c6",198),
("00c7",199),
("00c8",200),
("00c9",201),
("00ca",202),
("00cc",203),
("00cd",204),
("00ce",205),
("00cf",206),
("00d0",207),
("00d1",208),
("00d2",209),
("00d3",210),
("00d4",211),
("00d5",212),
("00d6",213),
("00d7",214),
("00d8",215),
("00d9",216),
("00da",217),
("00db",218),
("00dc",219),
("00de",220),
("00df",221),
("00e0",222),
("00e1",223),
("00e2",224),
("00e3",225),
("00e4",226),
("00e5",227),
("00e6",228),
("00e7",229),
("00e8",230),
("00e9",231),
("00ea",232),
("00eb",233),
("00ec",234),
("00ee",235),
("00ef",236),
("00f0",237),
("00f1",238),
("00f2",239),
("00f3",240),
("00f4",241),
("00f5",242),
("00f6",243),
("00f7",244),
("00f8",245),
("00f9",246),
("00fa",247),
("00fb",248),
("00fc",249),
("00fe",250),
("00ff",251),
("alias:cb30",1446),
("alias:cb31",1447),
("alias:cb32",1448),
("alias:cb33",1449),
("alias:cb34",1450),
("alias:cb35",1451),
("alias:cb36",1452),
("alias:cb37",1453),
("alias:ddcb30",1455),
("alias:ddcb31",1457),
("alias:ddcb32",1459),
("alias:ddcb33",1461),
("alias:ddcb34",1463),
("alias:ddcb35",1465),
("alias:ddcb36",1467),
("alias:ddcb37",1469),
("alias:ed24",1454),
("alias:fdcb30",1456),
("alias:fdcb31",1458),
("alias:fdcb32",1460),
("alias:fdcb33",1462),
("alias:fdcb34",1464),
("alias:fdcb35",1466),
("alias:fdcb36",1468),
("alias:fdcb37",1470),
("cb00",252),
("cb01",253),
("cb02",254),
("cb03",255),
("cb04",256),
("cb05",257),
("cb06",258),
("cb07",259),
("cb08",260),
("cb09",261),
("cb0a",262),
("cb0b",263),
("cb0c",264),
("cb0d",265),
("cb0e",266),
("cb0f",267),
("cb10",268),
("cb11",269),
("cb12",270),
("cb13",271),
("cb14",272),
("cb15",273),
("cb16",274),
("cb17",275),
("cb18",276),
("cb19",277),
("cb1a",278),
("cb1b",279),
("cb1c",280),
("cb1d",281),
("cb1e",282),
("cb1f",283),
("cb20",284),
("cb21",285),
("cb22",286),
("cb23",287),
("cb24",288),
("cb25",289),
("cb26",290),
("cb27",291),
("cb28",292),
("cb29",293),
("cb2a",294),
("cb2b",295),
("cb2c",296),
("cb2d",297),
("cb2e",298),
("cb2f",299),
("cb30",300),
("cb31",301),
("cb32",302),
("cb33",303),
("cb34",304),
("cb35",305),
("cb36",306),
("cb37",307),
("cb38",308),
("cb39",309),
("cb3a",310),
("cb3b",311),
("cb3c",312),
("cb3d",313),
("cb3e",314),
("cb3f",315),
("cb40",316),
("cb41",317),
("cb42",318),
("cb43",319),
("cb44",320),
("cb45",321),
("cb46",322),
("cb47",323),
("cb48",324),
("cb49",325),
("cb4a",326),
("cb4b",327),
("cb4c",328),
("cb4d",329),
("cb4e",330),
("cb4f",331),
("cb50",332),
("cb51",333),
("cb52",334),
("cb53",335),
("cb54",336),
("cb55",337),
("cb56",338),
("cb57",339),
("cb58",340),
("cb59",341),
("cb5a",342),
("cb5b",343),
("cb5c",344),
("cb5d",345),
("cb5e",346),
("cb5f",347),
("cb60",348),
("cb61",349),
("cb62",350),
("cb63",351),
("cb64",352),
("cb65",353),
("cb66",354),
("cb67",355),
("cb68",356),
("cb69",357),
("cb6a",358),
("cb6b",359),
("cb6c",360),
("cb6d",361),
("cb6e",362),
("cb6f",363),
("cb70",364),
("cb71",365),
("cb72",366),
("cb73",367),
("cb74",368),
("cb75",369),
("cb76",370),
("cb77",371),
("cb78",372),
("cb79",373),
("cb7a",374),
("cb7b",375),
("cb7c",376),
("cb7d",377),
("cb7e",378),
("cb7f",379),
("cb80",380),
("cb81",381),
("cb82",382),
("cb83",383),
("cb84",384),
("cb85",385),
("cb86",386),
("cb87",387),
("cb88",388),
("cb89",389),
("cb8a",390),
("cb8b",391),
("cb8c",392),
("cb8d",393),
("cb8e",394),
("cb8f",395),
("cb90",396),
("cb91",397),
("cb92",398),
("cb93",399),
("cb94",400),
("cb95",401),
("cb96",402),
("cb97",403),
("cb98",404),
("cb99",405),
("cb9a",406),
("cb9b",407),
("cb9c",408),
("cb9d",409),
("cb9e",410),
("cb9f",411),
("cba0",412),
("cba1",413),
("cba2",414),
("cba3",415),
("cba4",416),
("cba5",417),
("cba6",418),
("cba7",419),
("cba8",420),
("cba9",421),
("cbaa",422),
("cbab",423),
("cbac",424),
("cbad",425),
("cbae",426),
("cbaf",427),
("cbb0",428),
("cbb1",429),
("cbb2",430),
("cbb3",431),
("cbb4",432),
("cbb5",433),
("cbb6",434),
("cbb7",435),
("cbb8",436),
("cbb9",437),
("cbba",438),
("cbbb",439),
("cbbc",440),
("cbbd",441),
("cbbe",442),
("cbbf",443),
("cbc0",444),
("cbc1",445),
("cbc2",446),
("cbc3",447),
("cbc4",448),
("cbc5",449),
("cbc6",450),
("cbc7",451),
("cbc8",452),
("cbc9",453),
("cbca",454),
("cbcb",455),
("cbcc",456),
("cbcd",457),
("cbce",458),
("cbcf",459),
("cbd0",460),
("cbd1",461),
("cbd2",462),
("cbd3",463),
("cbd4",464),
("cbd5",465),
("cbd6",466),
("cbd7",467),
("cbd8",468),
("cbd9",469),
("cbda",470),
("cbdb",471),
("cbdc",472),
("cbdd",473),
("cbde",474),
("cbdf",475),
("cbe0",476),
("cbe1",477),
("cbe2",478),
("cbe3",479),
("cbe4",480),
("cbe5",481),
("cbe6",482),
("cbe7",483),
("cbe8",484),
("cbe9",485),
("cbea",486),
("cbeb",487),
("cbec",488),
("cbed",489),
("cbee",490),
("cbef",491),
("cbf0",492),
("cbf1",493),
("cbf2",494),
("cbf3",495),
("cbf4",496),
("cbf5",497),
("cbf6",498),
("cbf7",499),
("cbf8",500),
("cbf9",501),
("cbfa",502),
("cbfb",503),
("cbfc",504),
("cbfd",505),
("cbfe",506),
("cbff",507),
("dd09",508),
("dd19",509),
("dd21",510),
("dd22",511),
("dd23",512),
("dd24",513),
("dd25",514),
("dd26",515),
("dd29",516),
("dd2a",517),
("dd2b",518),
("dd2c",519),
("dd2d",520),
("dd2e",521),
("dd34",522),
("dd35",523),
("dd36",524),
("dd39",525),
("dd44",526),
("dd45",527),
("dd46",528),
("dd4c",529),
("dd4d",530),
("dd4e",531),
("dd54",532),
("dd55",533),
("dd56",534),
("dd5c",535),
("dd5d",536),
("dd5e",537),
("dd60",538),
("dd61",539),
("dd62",540),
("dd63",541),
("dd64",542),
("dd65",543),
("dd66",544),
("dd67",545),
("dd68",546),
("dd69",547),
("dd6a",548),
("dd6b",549),
("dd6c",550),
("dd6d",551),
("dd6e",552),
("dd6f",553),
("dd70",554),
("dd71",555),
("dd72",556),
("dd73",557),
("dd74",558),
("dd75",559),
("dd77",560),
("dd7c",561),
("dd7d",562),
("dd7e",563),
("dd84",564),
("dd85",565),
("dd86",566),
("dd8c",567),
("dd8d",568),
("dd8e",569),
("dd94",570),
("dd95",571),
("dd96",572),
("dd9c",573),
("dd9d",574),
("dd9e",575),
("dda4",576),
("dda5",577),
("dda6",578),
("ddac",579),
("ddad",580),
("ddae",581),
("ddb4",582),
("ddb5",583),
("ddb6",584),
("ddbc",585),
("ddbd",586),
("ddbe",587),
("ddcb00",934),
("ddcb01",936),
("ddcb02",938),
("ddcb03",940),
("ddcb04",942),
("ddcb05",944),
("ddcb06",946),
("ddcb07",948),
("ddcb08",950),
("ddcb09",952),
("ddcb0a",954),
("ddcb0b",956),
("ddcb0c",958),
("ddcb0d",960),
("ddcb0e",962),
("ddcb0f",964),
("ddcb10",966),
("ddcb11",968),
("ddcb12",970),
("ddcb13",972),
("ddcb14",974),
("ddcb15",976),
("ddcb16",978),
("ddcb17",980),
("ddcb18",982),
("ddcb19",984),
("ddcb1a",986),
("ddcb1b",988),
("ddcb1c",990),
("ddcb1d",992),
("ddcb1e",994),
("ddcb1f",996),
("ddcb20",998),
("ddcb21",1000),
("ddcb22",1002),
("ddcb23",1004),
("ddcb24",1006),
("ddcb25",1008),
("ddcb26",1010),
("ddcb27",1012),
("ddcb28",1014),
("ddcb29",1016),
("ddcb2a",1018),
("ddcb2b",1020),
("ddcb2c",1022),
("ddcb2d",1024),
("ddcb2e",1026),
("ddcb2f",1028),
("ddcb30",1030),
("ddcb31",1032),
("ddcb32",1034),
("ddcb33",1036),
("ddcb34",1038),
("ddcb35",1040),
("ddcb36",1042),
("ddcb37",1044),
("ddcb38",1046),
("ddcb39",1048),
("ddcb3a",1050),
("ddcb3b",1052),
("ddcb3c",1054),
("ddcb3d",1056),
("ddcb3e",1058),
("ddcb3f",1060),
("ddcb40",1062),
("ddcb41",1064),
("ddcb42",1066),
("ddcb43",1068),
("ddcb44",1070),
("ddcb45",1072),
("ddcb46",1074),
("ddcb47",1076),
("ddcb48",1078),
("ddcb49",1080),
("ddcb4a",1082),
("ddcb4b",1084),
("ddcb4c",1086),
("ddcb4d",1088),
("ddcb4e",1090),
("ddcb4f",1092),
("ddcb50",1094),
("ddcb51",1096),
("ddcb52",1098),
("ddcb53",1100),
("ddcb54",1102),
("ddcb55",1104),
("ddcb56",1106),
("ddcb57",1108),
("ddcb58",1110),
("ddcb59",1112),
("ddcb5a",1114),
("ddcb5b",1116),
("ddcb5c",1118),
("ddcb5d",1120),
("ddcb5e",1122),
("ddcb5f",1124),
("ddcb60",1126),
("ddcb61",1128),
("ddcb62",1130),
("ddcb63",1132),
("ddcb64",1134),
("ddcb65",1136),
("ddcb66",1138),
("ddcb67",1140),
("ddcb68",1142),
("ddcb69",1144),
("ddcb6a",1146),
("ddcb6b",1148),
("ddcb6c",1150),
("ddcb6d",1152),
("ddcb6e",1154),
("ddcb6f",1156),
("ddcb70",1158),
("ddcb71",1160),
("ddcb72",1162),
("ddcb73",1164),
("ddcb74",1166),
("ddcb75",1168),
("ddcb76",1170),
("ddcb77",1172),
("ddcb78",1174),
("ddcb79",1176),
("ddcb7a",1178),
("ddcb7b",1180),
("ddcb7c",1182),
("ddcb7d",1184),
("ddcb7e",1186),
("ddcb7f",1188),
("ddcb80",1190),
("ddcb81",1192),
("ddcb82",1194),
("ddcb83",1196),
("ddcb84",1198),
("ddcb85",1200),
("ddcb86",1202),
("ddcb87",1204),
("ddcb88",1206),
("ddcb89",1208),
("ddcb8a",1210),
("ddcb8b",1212),
("ddcb8c",1214),
("ddcb8d",1216),
("ddcb8e",1218),
("ddcb8f",1220),
("ddcb90",1222),
("ddcb91",1224),
("ddcb92",1226),
("ddcb93",1228),
("ddcb94",1230),
("ddcb95",1232),
("ddcb96",1234),
("ddcb97",1236),
("ddcb98",1238),
("ddcb99",1240),
("ddcb9a",1242),
("ddcb9b",1244),
("ddcb9c",1246),
("ddcb9d",1248),
("ddcb9e",1250),
("ddcb9f",1252),
("ddcba0",1254),
("ddcba1",1256),
("ddcba2",1258),
("ddcba3",1260),
("ddcba4",1262),
("ddcba5",1264),
("ddcba6",1266),
("ddcba7",1268),
("ddcba8",1270),
("ddcba9",1272),
("ddcbaa",1274),
("ddcbab",1276),
("ddcbac",1278),
("ddcbad",1280),
("ddcbae",1282),
("ddcbaf",1284),
("ddcbb0",1286),
("ddcbb1",1288),
("ddcbb2",1290),
("ddcbb3",1292),
("ddcbb4",1294),
("ddcbb5",1296),
("ddcbb6",1298),
("ddcbb7",1300),
("ddcbb8",1302),
("ddcbb9",1304),
("ddcbba",1306),
("ddcbbb",1308),
("ddcbbc",1310),
("ddcbbd",1312),
("ddcbbe",1314),
("ddcbbf",1316),
("ddcbc0",1318),
("ddcbc1",1320),
("ddcbc2",1322),
("ddcbc3",1324),
("ddcbc4",1326),
("ddcbc5",1328),
("ddcbc6",1330),
("ddcbc7",1332),
("ddcbc8",1334),
("ddcbc9",1336),
("ddcbca",1338),
("ddcbcb",1340),
("ddcbcc",1342),
("ddcbcd",1344),
("ddcbce",1346),
("ddcbcf",1348),
("ddcbd0",1350),
("ddcbd1",1352),
("ddcbd2",1354),
("ddcbd3",1356),
("ddcbd4",1358),
("ddcbd5",1360),
("ddcbd6",1362),
("ddcbd7",1364),
("ddcbd8",1366),
("ddcbd9",1368),
("ddcbda",1370),
("ddcbdb",1372),
("ddcbdc",1374),
("ddcbdd",1376),
("ddcbde",1378),
("ddcbdf",1380),
("ddcbe0",1382),
("ddcbe1",1384),
("ddcbe2",1386),
("ddcbe3",1388),
("ddcbe4",1390),
("ddcbe5",1392),
("ddcbe6",1394),
("ddcbe7",1396),
("ddcbe8",1398),
("ddcbe9",1400),
("ddcbea",1402),
("ddcbeb",1404),
("ddcbec",1406),
("ddcbed",1408),
("ddcbee",1410),
("ddcbef",1412),
("ddcbf0",1414),
("ddcbf1",1416),
("ddcbf2",1418),
("ddcbf3",1420),
("ddcbf4",1422),
("ddcbf5",1424),
("ddcbf6",1426),
("ddcbf7",1428),
("ddcbf8",1430),
("ddcbf9",1432),
("ddcbfa",1434),
("ddcbfb",1436),
("ddcbfc",1438),
("ddcbfd",1440),
("ddcbfe",1442),
("ddcbff",1444),
("dde1",588),
("dde3",589),
("dde5",590),
("dde9",591),
("ddf9",592),
("ed00",593),
("ed01",594),
("ed02",595),
("ed03",596),
("ed04",597),
("ed05",598),
("ed06",599),
("ed07",600),
("ed08",601),
("ed09",602),
("ed0a",603),
("ed0b",604),
("ed0c",605),
("ed0d",606),
("ed0e",607),
("ed0f",608),
("ed10",609),
("ed11",610),
("ed12",611),
("ed13",612),
("ed14",613),
("ed15",614),
("ed16",615),
("ed17",616),
("ed18",617),
("ed19",618),
("ed1a",619),
("ed1b",620),
("ed1c",621),
("ed1d",622),
("ed1e",623),
("ed1f",624),
("ed20",625),
("ed21",626),
("ed22",627),
("ed23",628),
("ed24",629),
("ed25",630),
("ed26",631),
("ed27",632),
("ed28",633),
("ed29",634),
("ed2a",635),
("ed2b",636),
("ed2c",637),
("ed2d",638),
("ed2e",639),
("ed2f",640),
("ed30",641),
("ed31",642),
("ed32",643),
("ed33",644),
("ed34",645),
("ed35",646),
("ed36",647),
("ed37",648),
("ed38",649),
("ed39",650),
("ed3a",651),
("ed3b",652),
("ed3c",653),
("ed3d",654),
("ed3e",655),
("ed3f",656),
("ed40",657),
("ed41",658),
("ed42",659),
("ed43",660),
("ed44",661),
("ed45",662),
("ed46",663),
("ed47",664),
("ed48",665),
("ed49",666),
("ed4a",667),
("ed4b",668),
("ed4c",669),
("ed4d",670),
("ed4e",671),
("ed4f",672),
("ed50",673),
("ed51",674),
("ed52",675),
("ed53",676),
("ed54",677),
("ed55",678),
("ed56",679),
("ed57",680),
("ed58",681),
("ed59",682),
("ed5a",683),
("ed5b",684),
("ed5c",685),
("ed5d",686),
("ed5e",687),
("ed5f",688),
("ed60",689),
("ed61",690),
("ed62",691),
("ed63",692),
("ed64",693),
("ed65",694),
("ed66",695),
("ed67",696),
("ed68",697),
("ed69",698),
("ed6a",699),
("ed6b",700),
("ed6c",701),
("ed6d",702),
("ed6e",703),
("ed6f",704),
("ed70",705),
("ed71",706),
("ed72",707),
("ed73",708),
("ed74",709),
("ed75",710),
("ed76",711),
("ed77",712),
("ed78",713),
("ed79",714),
("ed7a",715),
("ed7b",716),
("ed7c",717),
("ed7d",718),
("ed7e",719),
("ed7f",720),
("ed80",721),
("ed81",722),
("ed82",723),
("ed83",724),
("ed84",725),
("ed85",726),
("ed86",727),
("ed87",728),
("ed88",729),
("ed89",730),
("ed8a",731),
("ed8b",732),
("ed8c",733),
("ed8d",734),
("ed8e",735),
("ed8f",736),
("ed90",737),
("ed91",738),
("ed92",739),
("ed93",740),
("ed94",741),
("ed95",742),
("ed96",743),
("ed97",744),
("ed98",745),
("ed99",746),
("ed9a",747),
("ed9b",748),
("ed9c",749),
("ed9d",750),
("ed9e",751),
("ed9f",752),
("eda0",753),
("eda1",754),
("eda2",755),
("eda3",756),
("eda4",757),
("eda5",758),
("eda6",759),
("eda7",760),
("eda8",761),
("eda9",762),
("edaa",763),
("edab",764),
("edac",765),
("edad",766),
("edae",767),
("edaf",768),
("edb0",769),
("edb1",770),
("edb2",771),
("edb3",772),
("edb4",773),
("edb5",774),
("edb6",775),
("edb7",776),
("edb8",777),
("edb9",778),
("edba",779),
("edbb",780),
("edbc",781),
("edbd",782),
("edbe",783),
("edbf",784),
("edc0",785),
("edc1",786),
("edc2",787),
("edc3",788),
("edc4",789),
("edc5",790),
("edc6",791),
("edc7",792),
("edc8",793),
("edc9",794),
("edca",795),
("edcb",796),
("edcc",797),
("edcd",798),
("edce",799),
("edcf",800),
("edd0",801),
("edd1",802),
("edd2",803),
("edd3",804),
("edd4",805),
("edd5",806),
("edd6",807),
("edd7",808),
("edd8",809),
("edd9",810),
("edda",811),
("eddb",812),
("eddc",813),
("eddd",814),
("edde",815),
("eddf",816),
("ede0",817),
("ede1",818),
("ede2",819),
("ede3",820),
("ede4",821),
("ede5",822),
("ede6",823),
("ede7",824),
("ede8",825),
("ede9",826),
("edea",827),
("edeb",828),
("edec",829),
("eded",830),
("edee",831),
("edef",832),
("edf0",833),
("edf1",834),
("edf2",835),
("edf3",836),
("edf4",837),
("edf5",838),
("edf6",839),
("edf7",840),
("edf8",841),
("edf9",842),
("edfa",843),
("edfb",844),
("edfc",845),
("edfd",846),
("edfe",847),
("edff",848),
("fd09",849),
("fd19",850),
("fd21",851),
("fd22",852),
("fd23",853),
("fd24",854),
("fd25",855),
("fd26",856),
("fd29",857),
("fd2a",858),
("fd2b",859),
("fd2c",860),
("fd2d",861),
("fd2e",862),
("fd34",863),
("fd35",864),
("fd36",865),
("fd39",866),
("fd44",867),
("fd45",868),
("fd46",869),
("fd4c",870),
("fd4d",871),
("fd4e",872),
("fd54",873),
("fd55",874),
("fd56",875),
("fd5c",876),
("fd5d",877),
("fd5e",878),
("fd60",879),
("fd61",880),
("fd62",881),
("fd63",882),
("fd64",883),
("fd65",884),
("fd66",885),
("fd67",886),
("fd68",887),
("fd69",888),
("fd6a",889),
("fd6b",890),
("fd6c",891),
("fd6d",892),
("fd6e",893),
("fd6f",894),
("fd70",895),
("fd71",896),
("fd72",897),
("fd73",898),
("fd74",899),
("fd75",900),
("fd77",901),
("fd7c",902),
("fd7d",903),
("fd7e",904),
("fd84",905),
("fd85",906),
("fd86",907),
("fd8c",908),
("fd8d",909),
("fd8e",910),
("fd94",911),
("fd95",912),
("fd96",913),
("fd9c",914),
("fd9d",915),
("fd9e",916),
("fda4",917),
("fda5",918),
("fda6",919),
("fdac",920),
("fdad",921),
("fdae",922),
("fdb4",923),
("fdb5",924),
("fdb6",925),
("fdbc",926),
("fdbd",927),
("fdbe",928),
("fdcb00",935),
("fdcb01",937),
("fdcb02",939),
("fdcb03",941),
("fdcb04",943),
("fdcb05",945),
("fdcb06",947),
("fdcb07",949),
("fdcb08",951),
("fdcb09",953),
("fdcb0a",955),
("fdcb0b",957),
("fdcb0c",959),
("fdcb0d",961),
("fdcb0e",963),
("fdcb0f",965),
("fdcb10",967),
("fdcb11",969),
("fdcb12",971),
("fdcb13",973),
("fdcb14",975),
("fdcb15",977),
("fdcb16",979),
("fdcb17",981),
("fdcb18",983),
("fdcb19",985),
("fdcb1a",987),
("fdcb1b",989),
("fdcb1c",991),
("fdcb1d",993),
("fdcb1e",995),
("fdcb1f",997),
("fdcb20",999),
("fdcb21",1001),
("fdcb22",1003),
("fdcb23",1005),
("fdcb24",1007),
("fdcb25",1009),
("fdcb26",1011),
("fdcb27",1013),
("fdcb28",1015),
("fdcb29",1017),
("fdcb2a",1019),
("fdcb2b",1021),
("fdcb2c",1023),
("fdcb2d",1025),
("fdcb2e",1027),
("fdcb2f",1029),
("fdcb30",1031),
("fdcb31",1033),
("fdcb32",1035),
("fdcb33",1037),
("fdcb34",1039),
("fdcb35",1041),
("fdcb36",1043),
("fdcb37",1045),
("fdcb38",1047),
("fdcb39",1049),
("fdcb3a",1051),
("fdcb3b",1053),
("fdcb3c",1055),
("fdcb3d",1057),
("fdcb3e",1059),
("fdcb3f",1061),
("fdcb40",1063),
("fdcb41",1065),
("fdcb42",1067),
("fdcb43",1069),
("fdcb44",1071),
("fdcb45",1073),
("fdcb46",1075),
("fdcb47",1077),
("fdcb48",1079),
("fdcb49",1081),
("fdcb4a",1083),
("fdcb4b",1085),
("fdcb4c",1087),
("fdcb4d",1089),
("fdcb4e",1091),
("fdcb4f",1093),
("fdcb50",1095),
("fdcb51",1097),
("fdcb52",1099),
("fdcb53",1101),
("fdcb54",1103),
("fdcb55",1105),
("fdcb56",1107),
("fdcb57",1109),
("fdcb58",1111),
("fdcb59",1113),
("fdcb5a",1115),
("fdcb5b",1117),
("fdcb5c",1119),
("fdcb5d",1121),
("fdcb5e",1123),
("fdcb5f",1125),
("fdcb60",1127),
("fdcb61",1129),
("fdcb62",1131),
("fdcb63",1133),
("fdcb64",1135),
("fdcb65",1137),
("fdcb66",1139),
("fdcb67",1141),
("fdcb68",1143),
("fdcb69",1145),
("fdcb6a",1147),
("fdcb6b",1149),
("fdcb6c",1151),
("fdcb6d",1153),
("fdcb6e",1155),
("fdcb6f",1157),
("fdcb70",1159),
("fdcb71",1161),
("fdcb72",1163),
("fdcb73",1165),
("fdcb74",1167),
("fdcb75",1169),
("fdcb76",1171),
("fdcb77",1173),
("fdcb78",1175),
("fdcb79",1177),
("fdcb7a",1179),
("fdcb7b",1181),
("fdcb7c",1183),
("fdcb7d",1185),
("fdcb7e",1187),
("fdcb7f",1189),
("fdcb80",1191),
("fdcb81",1193),
("fdcb82",1195),
("fdcb83",1197),
("fdcb84",1199),
("fdcb85",1201),
("fdcb86",1203),
("fdcb87",1205),
("fdcb88",1207),
("fdcb89",1209),
("fdcb8a",1211),
("fdcb8b",1213),
("fdcb8c",1215),
("fdcb8d",1217),
("fdcb8e",1219),
("fdcb8f",1221),
("fdcb90",1223),
("fdcb91",1225),
("fdcb92",1227),
("fdcb93",1229),
("fdcb94",1231),
("fdcb95",1233),
("fdcb96",1235),
("fdcb97",1237),
("fdcb98",1239),
("fdcb99",1241),
("fdcb9a",1243),
("fdcb9b",1245),
("fdcb9c",1247),
("fdcb9d",1249),
("fdcb9e",1251),
("fdcb9f",1253),
("fdcba0",1255),
("fdcba1",1257),
("fdcba2",1259),
("fdcba3",1261),
("fdcba4",1263),
("fdcba5",1265),
("fdcba6",1267),
("fdcba7",1269),
("fdcba8",1271),
("fdcba9",1273),
("fdcbaa",1275),
("fdcbab",1277),
("fdcbac",1279),
("fdcbad",1281),
("fdcbae",1283),
("fdcbaf",1285),
("fdcbb0",1287),
("fdcbb1",1289),
("fdcbb2",1291),
("fdcbb3",1293),
("fdcbb4",1295),
("fdcbb5",1297),
("fdcbb6",1299),
("fdcbb7",1301),
("fdcbb8",1303),
("fdcbb9",1305),
("fdcbba",1307),
("fdcbbb",1309),
("fdcbbc",1311),
("fdcbbd",1313),
("fdcbbe",1315),
("fdcbbf",1317),
("fdcbc0",1319),
("fdcbc1",1321),
("fdcbc2",1323),
("fdcbc3",1325),
("fdcbc4",1327),
("fdcbc5",1329),
("fdcbc6",1331),
("fdcbc7",1333),
("fdcbc8",1335),
("fdcbc9",1337),
("fdcbca",1339),
("fdcbcb",1341),
("fdcbcc",1343),
("fdcbcd",1345),
("fdcbce",1347),
("fdcbcf",1349),
("fdcbd0",1351),
("fdcbd1",1353),
("fdcbd2",1355),
("fdcbd3",1357),
("fdcbd4",1359),
("fdcbd5",1361),
("fdcbd6",1363),
("fdcbd7",1365),
("fdcbd8",1367),
("fdcbd9",1369),
("fdcbda",1371),
("fdcbdb",1373),
("fdcbdc",1375),
("fdcbdd",1377),
("fdcbde",1379),
("fdcbdf",1381),
("fdcbe0",1383),
("fdcbe1",1385),
("fdcbe2",1387),
("fdcbe3",1389),
("fdcbe4",1391),
("fdcbe5",1393),
("fdcbe6",1395),
("fdcbe7",1397),
("fdcbe8",1399),
("fdcbe9",1401),
("fdcbea",1403),
("fdcbeb",1405),
("fdcbec",1407),
("fdcbed",1409),
("fdcbee",1411),
("fdcbef",1413),
("fdcbf0",1415),
("fdcbf1",1417),
("fdcbf2",1419),
("fdcbf3",1421),
("fdcbf4",1423),
("fdcbf5",1425),
("fdcbf6",1427),
("fdcbf7",1429),
("fdcbf8",1431),
("fdcbf9",1433),
("fdcbfa",1435),
("fdcbfb",1437),
("fdcbfc",1439),
("fdcbfd",1441),
("fdcbfe",1443),
("fdcbff",1445),
("fde1",929),
("fde3",930),
("fde5",931),
("fde9",932),
("fdf9",933),
];
pub static UNSUPPORTED: &[(&str,&str)] = &[
];
pub const DISPATCH_BYTE: usize = 0;
static ENCODING_FAULTS: &[EncodingFaultPattern] = &[
];
// (instruction bit, zero child/start, one child/count); u32::MAX marks a leaf.
static DECODE_TREE:&[(u32,u32,u32)]=&[
(5,1,157),
(1,2,88),
(7,3,12),
(6,4,11),
(2,5,8),
(3,6,7),
(4294967295,0,6),
(4294967295,6,6),
(0,9,10),
(4294967295,12,7),
(4294967295,19,7),
(4294967295,26,49),
(6,13,20),
(3,14,17),
(4,15,16),
(4294967295,75,7),
(4294967295,82,7),
(4,18,19),
(4294967295,89,7),
(4294967295,96,7),
(0,21,24),
(2,22,23),
(4294967295,103,8),
(4294967295,111,8),
(3,25,26),
(4294967295,119,8),
(2,27,28),
(4294967295,127,2),
(15,29,40),
(14,30,37),
(10,31,34),
(9,32,33),
(4294967295,129,6),
(4294967295,135,5),
(8,35,36),
(4294967295,140,7),
(4294967295,147,4),
(4,38,39),
(4294967295,151,1),
(4294967295,152,38),
(14,41,48),
(11,42,45),
(12,43,44),
(4294967295,190,7),
(4294967295,197,7),
(12,46,47),
(4294967295,204,7),
(4294967295,211,7),
(9,49,50),
(4294967295,218,5),
(4,38,51),
(11,52,53),
(4294967295,223,1),
(30,54,71),
(31,55,70),
(27,56,63),
(28,57,60),
(29,58,59),
(4294967295,224,8),
(4294967295,232,8),
(29,61,62),
(4294967295,240,8),
(4294967295,248,8),
(28,64,67),
(29,65,66),
(4294967295,256,8),
(4294967295,264,8),
(29,68,69),
(4294967295,272,8),
(4294967295,280,8),
(4294967295,288,64),
(31,72,87),
(24,73,80),
(25,74,77),
(26,75,76),
(4294967295,352,8),
(4294967295,360,8),
(26,78,79),
(4294967295,368,8),
(4294967295,376,8),
(25,81,84),
(26,82,83),
(4294967295,384,8),
(4294967295,392,8),
(26,85,86),
(4294967295,400,8),
(4294967295,408,8),
(4294967295,416,64),
(7,89,98),
(6,90,97),
(0,91,94),
(2,92,93),
(4294967295,480,4),
(4294967295,484,7),
(3,95,96),
(4294967295,491,6),
(4294967295,497,6),
(4294967295,503,56),
(6,99,106),
(3,100,103),
(4,101,102),
(4294967295,559,8),
(4294967295,567,8),
(4,104,105),
(4294967295,575,8),
(4294967295,583,8),
(0,107,110),
(2,108,109),
(4294967295,591,8),
(4294967295,599,4),
(2,111,156),
(14,112,149),
(15,113,146),
(11,114,131),
(12,115,124),
(13,116,121),
(3,117,118),
(4294967295,603,2),
(4,119,120),
(4294967295,605,8),
(4294967295,613,1),
(3,117,122),
(4,123,120),
(4294967295,614,8),
(13,125,128),
(3,117,126),
(4,127,120),
(4294967295,622,8),
(3,117,129),
(4,130,120),
(4294967295,630,8),
(12,132,139),
(13,133,136),
(3,117,134),
(4,135,120),
(4294967295,638,8),
(3,117,137),
(4,138,120),
(4294967295,646,8),
(13,140,143),
(3,117,141),
(4,142,120),
(4294967295,654,8),
(3,117,144),
(4,145,120),
(4294967295,662,8),
(3,117,147),
(4,148,120),
(4294967295,670,64),
(15,150,153),
(3,117,151),
(4,152,120),
(4294967295,734,64),
(3,117,154),
(4,155,120),
(4294967295,798,64),
(4294967295,862,8),
(4,158,258),
(7,159,172),
(6,160,97),
(2,161,168),
(1,162,165),
(0,163,164),
(4294967295,870,4),
(4294967295,874,8),
(3,166,167),
(4294967295,882,5),
(4294967295,887,5),
(0,169,170),
(1,9,93),
(1,10,171),
(4294967295,892,2),
(0,173,180),
(6,174,177),
(3,175,176),
(4294967295,894,8),
(4294967295,902,8),
(1,21,178),
(2,108,179),
(4294967295,910,2),
(3,181,187),
(1,182,184),
(6,183,25),
(4294967295,912,7),
(6,183,185),
(2,186,156),
(4294967295,919,1),
(1,188,255),
(6,189,190),
(4294967295,920,7),
(2,191,192),
(4294967295,927,1),
(8,193,224),
(9,194,209),
(10,195,202),
(14,196,199),
(11,197,198),
(4294967295,928,8),
(4294967295,936,8),
(15,200,201),
(4294967295,944,8),
(4294967295,952,8),
(11,203,206),
(12,204,205),
(4294967295,960,8),
(4294967295,968,8),
(12,207,208),
(4294967295,976,8),
(4294967295,984,8),
(10,210,217),
(11,211,214),
(14,212,213),
(4294967295,992,8),
(4294967295,1000,8),
(14,215,216),
(4294967295,1008,8),
(4294967295,1016,8),
(14,218,221),
(11,219,220),
(4294967295,1024,8),
(4294967295,1032,8),
(15,222,223),
(4294967295,1040,8),
(4294967295,1048,8),
(9,225,240),
(10,226,233),
(14,227,230),
(11,228,229),
(4294967295,1056,8),
(4294967295,1064,8),
(15,231,232),
(4294967295,1072,8),
(4294967295,1080,8),
(11,234,237),
(12,235,236),
(4294967295,1088,8),
(4294967295,1096,8),
(12,238,239),
(4294967295,1104,8),
(4294967295,1112,8),
(10,241,248),
(11,242,245),
(14,243,244),
(4294967295,1120,8),
(4294967295,1128,8),
(14,246,247),
(4294967295,1136,8),
(4294967295,1144,8),
(11,249,252),
(12,250,251),
(4294967295,1152,8),
(4294967295,1160,8),
(12,253,254),
(4294967295,1168,8),
(4294967295,1176,8),
(6,189,256),
(2,257,156),
(4294967295,1184,1),
(7,259,274),
(6,260,273),
(0,261,267),
(1,262,264),
(2,163,263),
(4294967295,1185,8),
(2,265,266),
(4294967295,1193,2),
(4294967295,1195,8),
(1,268,270),
(2,164,269),
(4294967295,1203,8),
(3,271,272),
(4294967295,1211,5),
(4294967295,1216,5),
(4294967295,1221,64),
(0,275,282),
(6,276,279),
(3,277,278),
(4294967295,1285,8),
(4294967295,1293,8),
(1,21,280),
(2,108,281),
(4294967295,1301,2),
(3,283,289),
(1,284,286),
(6,285,25),
(4294967295,1303,7),
(6,285,287),
(2,288,156),
(4294967295,1310,1),
(1,290,351),
(6,291,292),
(4294967295,1311,7),
(2,293,294),
(4294967295,1318,1),
(15,295,304),
(14,296,303),
(10,297,300),
(9,298,299),
(4294967295,1319,5),
(4294967295,1324,4),
(8,301,302),
(4294967295,1328,6),
(4294967295,1334,3),
(4294967295,1337,38),
(14,305,312),
(11,306,309),
(12,307,308),
(4294967295,1375,6),
(4294967295,1381,6),
(12,310,311),
(4294967295,1387,6),
(4294967295,1393,6),
(9,313,314),
(4294967295,1399,4),
(11,315,316),
(4294967295,1403,1),
(30,317,334),
(31,318,333),
(27,319,326),
(28,320,323),
(29,321,322),
(4294967295,1404,8),
(4294967295,1412,8),
(29,324,325),
(4294967295,1420,8),
(4294967295,1428,8),
(28,327,330),
(29,328,329),
(4294967295,1436,8),
(4294967295,1444,8),
(29,331,332),
(4294967295,1452,8),
(4294967295,1460,8),
(4294967295,1468,64),
(31,335,350),
(24,336,343),
(25,337,340),
(26,338,339),
(4294967295,1532,8),
(4294967295,1540,8),
(26,341,342),
(4294967295,1548,8),
(4294967295,1556,8),
(25,344,347),
(26,345,346),
(4294967295,1564,8),
(4294967295,1572,8),
(26,348,349),
(4294967295,1580,8),
(4294967295,1588,8),
(4294967295,1596,64),
(6,291,352),
(2,353,156),
(4294967295,1660,1),
];
static DECODE_CANDIDATES:&[u32]=&[0,16,1,17,33,49,8,24,9,25,41,57,4,12,20,28,36,44,60,5,13,21,29,37,45,61,64,65,66,67,68,69,71,72,73,74,75,76,77,79,80,81,82,83,84,85,87,88,89,90,91,92,93,95,96,97,98,99,100,101,103,104,105,106,107,108,109,111,120,121,122,123,124,125,127,128,129,130,131,132,133,135,144,145,146,147,148,149,151,136,137,138,139,140,141,143,152,153,154,155,156,157,159,192,200,207,215,222,230,237,245,196,203,211,219,226,234,241,249,193,197,208,212,223,227,238,242,201,216,508,509,510,516,525,204,511,517,512,518,204,522,524,513,515,519,521,204,523,514,520,204,204,528,531,534,537,544,552,554,555,556,557,558,559,560,563,526,527,529,530,532,533,535,536,538,539,540,541,542,543,545,546,547,548,549,550,551,553,561,562,566,578,564,565,576,577,204,572,584,570,571,582,583,204,569,581,567,568,579,580,204,575,587,573,574,585,586,204,591,592,588,590,204,589,946,934,936,938,940,942,944,948,1010,998,1000,1002,1004,1006,1008,1012,978,966,968,970,972,974,976,980,1042,1030,1032,1034,1036,1038,1040,1044,962,950,952,954,956,958,960,964,1026,1014,1016,1018,1020,1022,1024,1028,994,982,984,986,988,990,992,996,1058,1046,1048,1050,1052,1054,1056,1060,1202,1218,1234,1250,1266,1282,1298,1314,1190,1192,1194,1196,1198,1200,1204,1206,1208,1210,1212,1214,1216,1220,1222,1224,1226,1228,1230,1232,1236,1238,1240,1242,1244,1246,1248,1252,1254,1256,1258,1260,1262,1264,1268,1270,1272,1274,1276,1278,1280,1284,1286,1288,1290,1292,1294,1296,1300,1302,1304,1306,1308,1310,1312,1316,1062,1078,1094,1110,1126,1142,1158,1174,1070,1086,1102,1118,1134,1150,1166,1182,1066,1082,1098,1114,1130,1146,1162,1178,1074,1090,1106,1122,1138,1154,1170,1186,1064,1080,1096,1112,1128,1144,1160,1176,1072,1088,1104,1120,1136,1152,1168,1184,1068,1084,1100,1116,1132,1148,1164,1180,1076,1092,1108,1124,1140,1156,1172,1188,1330,1346,1362,1378,1394,1410,1426,1442,1318,1320,1322,1324,1326,1328,1332,1334,1336,1338,1340,1342,1344,1348,1350,1352,1354,1356,1358,1360,1364,1366,1368,1370,1372,1374,1376,1380,1382,1384,1386,1388,1390,1392,1396,1398,1400,1402,1404,1406,1408,1412,1414,1416,1418,1420,1422,1424,1428,1430,1432,1434,1436,1438,1440,1444,2,10,18,26,6,14,22,30,38,46,62,7,23,3,19,35,51,15,31,11,27,43,59,70,78,86,94,102,110,126,64,65,66,67,68,69,71,72,73,74,75,76,77,79,80,81,82,83,84,85,87,88,89,90,91,92,93,95,96,97,98,99,100,101,103,104,105,106,107,108,109,111,120,121,122,123,124,125,127,134,128,129,130,131,132,133,135,150,144,145,146,147,148,149,151,142,136,137,138,139,140,141,143,158,152,153,154,155,156,157,159,194,202,209,217,224,232,239,247,198,205,213,220,195,210,252,253,254,255,256,257,258,259,218,284,285,286,287,288,289,290,291,268,269,270,271,272,273,274,275,300,301,302,303,304,305,306,307,260,261,262,263,264,265,266,267,292,293,294,295,296,297,298,299,276,277,278,279,280,281,282,283,308,309,310,311,312,313,314,315,380,381,382,383,384,385,386,387,388,389,390,391,392,393,394,395,396,397,398,399,400,401,402,403,404,405,406,407,408,409,410,411,412,413,414,415,416,417,418,419,420,421,422,423,424,425,426,427,428,429,430,431,432,433,434,435,436,437,438,439,440,441,442,443,316,317,318,319,320,321,322,323,324,325,326,327,328,329,330,331,332,333,334,335,336,337,338,339,340,341,342,343,344,345,346,347,348,349,350,351,352,353,354,355,356,357,358,359,360,361,362,363,364,365,366,367,368,369,370,371,372,373,374,375,376,377,378,379,444,445,446,447,448,449,450,451,452,453,454,455,456,457,458,459,460,461,462,463,464,465,466,467,468,469,470,471,472,473,474,475,476,477,478,479,480,481,482,483,484,485,486,487,488,489,490,491,492,493,494,495,496,497,498,499,500,501,502,503,504,505,506,507,199,206,214,221,229,236,244,251,32,40,48,56,1,9,17,25,33,41,49,57,34,3,19,35,51,42,11,27,43,59,39,47,166,160,161,162,163,164,165,167,174,168,169,170,171,172,173,175,228,235,160,161,162,163,164,165,167,225,168,169,170,171,172,173,175,231,593,609,625,641,721,737,753,769,601,617,633,649,729,745,761,777,705,657,665,673,681,689,697,713,785,793,801,809,817,825,833,841,597,629,661,693,725,757,789,821,613,645,677,709,741,773,805,837,605,637,669,701,733,765,797,829,621,653,685,717,749,781,813,845,595,611,627,643,723,739,755,771,787,803,819,835,659,675,691,707,603,619,635,651,731,747,763,779,795,811,827,843,667,683,699,715,599,615,631,647,727,743,759,775,607,623,639,655,735,751,767,783,663,671,679,687,695,703,711,719,791,799,807,815,823,831,839,847,594,610,626,642,722,738,754,770,602,618,634,650,730,746,762,778,706,658,666,674,682,690,698,714,786,794,802,810,818,826,834,842,598,630,662,694,726,758,790,822,614,646,678,710,742,774,806,838,606,638,670,702,734,766,798,830,622,654,686,718,750,782,814,846,596,612,628,644,724,740,756,772,788,804,820,836,660,676,692,708,604,620,636,652,732,748,764,780,796,812,828,844,668,684,700,716,600,632,664,696,728,760,792,824,616,648,680,712,744,776,808,840,608,640,672,704,736,768,800,832,624,656,688,720,752,784,816,848,233,52,4,12,20,28,36,44,60,50,58,54,6,14,22,30,38,46,62,53,5,13,21,29,37,45,61,55,3,19,35,51,63,11,27,43,59,118,70,78,86,94,102,110,112,113,114,115,116,117,119,126,64,65,66,67,68,69,71,72,73,74,75,76,77,79,80,81,82,83,84,85,87,88,89,90,91,92,93,95,96,97,98,99,100,101,103,104,105,106,107,108,109,111,120,121,122,123,124,125,127,182,176,177,178,179,180,181,183,190,184,185,186,187,188,189,191,243,250,176,177,178,179,180,181,183,240,184,185,186,187,188,189,191,246,849,850,851,857,866,852,858,853,859,863,865,854,856,860,862,864,855,861,869,872,875,878,885,893,895,896,897,898,899,900,901,904,867,868,870,871,873,874,876,877,879,880,881,882,883,884,886,887,888,889,890,891,892,894,902,903,907,919,905,906,917,918,913,925,911,912,923,924,910,922,908,909,920,921,916,928,914,915,926,927,932,933,929,931,930,947,935,937,939,941,943,945,949,1011,999,1001,1003,1005,1007,1009,1013,979,967,969,971,973,975,977,981,1043,1031,1033,1035,1037,1039,1041,1045,963,951,953,955,957,959,961,965,1027,1015,1017,1019,1021,1023,1025,1029,995,983,985,987,989,991,993,997,1059,1047,1049,1051,1053,1055,1057,1061,1203,1219,1235,1251,1267,1283,1299,1315,1191,1193,1195,1197,1199,1201,1205,1207,1209,1211,1213,1215,1217,1221,1223,1225,1227,1229,1231,1233,1237,1239,1241,1243,1245,1247,1249,1253,1255,1257,1259,1261,1263,1265,1269,1271,1273,1275,1277,1279,1281,1285,1287,1289,1291,1293,1295,1297,1301,1303,1305,1307,1309,1311,1313,1317,1063,1079,1095,1111,1127,1143,1159,1175,1071,1087,1103,1119,1135,1151,1167,1183,1067,1083,1099,1115,1131,1147,1163,1179,1075,1091,1107,1123,1139,1155,1171,1187,1065,1081,1097,1113,1129,1145,1161,1177,1073,1089,1105,1121,1137,1153,1169,1185,1069,1085,1101,1117,1133,1149,1165,1181,1077,1093,1109,1125,1141,1157,1173,1189,1331,1347,1363,1379,1395,1411,1427,1443,1319,1321,1323,1325,1327,1329,1333,1335,1337,1339,1341,1343,1345,1349,1351,1353,1355,1357,1359,1361,1365,1367,1369,1371,1373,1375,1377,1381,1383,1385,1387,1389,1391,1393,1397,1399,1401,1403,1405,1407,1409,1413,1415,1417,1419,1421,1423,1425,1429,1431,1433,1435,1437,1439,1441,1445,248,];
static DECODE_ORDER:&[u32]=&[946,947,962,963,978,979,994,995,1010,1011,1026,1027,1042,1043,1058,1059,934,935,936,937,938,939,940,941,942,943,944,945,948,949,950,951,952,953,954,955,956,957,958,959,960,961,964,965,966,967,968,969,970,971,972,973,974,975,976,977,980,981,982,983,984,985,986,987,988,989,990,991,992,993,996,997,998,999,1000,1001,1002,1003,1004,1005,1006,1007,1008,1009,1012,1013,1014,1015,1016,1017,1018,1019,1020,1021,1022,1023,1024,1025,1028,1029,1030,1031,1032,1033,1034,1035,1036,1037,1038,1039,1040,1041,1044,1045,1046,1047,1048,1049,1050,1051,1052,1053,1054,1055,1056,1057,1060,1061,1062,1063,1064,1065,1066,1067,1068,1069,1070,1071,1072,1073,1074,1075,1076,1077,1078,1079,1080,1081,1082,1083,1084,1085,1086,1087,1088,1089,1090,1091,1092,1093,1094,1095,1096,1097,1098,1099,1100,1101,1102,1103,1104,1105,1106,1107,1108,1109,1110,1111,1112,1113,1114,1115,1116,1117,1118,1119,1120,1121,1122,1123,1124,1125,1126,1127,1128,1129,1130,1131,1132,1133,1134,1135,1136,1137,1138,1139,1140,1141,1142,1143,1144,1145,1146,1147,1148,1149,1150,1151,1152,1153,1154,1155,1156,1157,1158,1159,1160,1161,1162,1163,1164,1165,1166,1167,1168,1169,1170,1171,1172,1173,1174,1175,1176,1177,1178,1179,1180,1181,1182,1183,1184,1185,1186,1187,1188,1189,1202,1203,1218,1219,1234,1235,1250,1251,1266,1267,1282,1283,1298,1299,1314,1315,1330,1331,1346,1347,1362,1363,1378,1379,1394,1395,1410,1411,1426,1427,1442,1443,1190,1191,1192,1193,1194,1195,1196,1197,1198,1199,1200,1201,1204,1205,1206,1207,1208,1209,1210,1211,1212,1213,1214,1215,1216,1217,1220,1221,1222,1223,1224,1225,1226,1227,1228,1229,1230,1231,1232,1233,1236,1237,1238,1239,1240,1241,1242,1243,1244,1245,1246,1247,1248,1249,1252,1253,1254,1255,1256,1257,1258,1259,1260,1261,1262,1263,1264,1265,1268,1269,1270,1271,1272,1273,1274,1275,1276,1277,1278,1279,1280,1281,1284,1285,1286,1287,1288,1289,1290,1291,1292,1293,1294,1295,1296,1297,1300,1301,1302,1303,1304,1305,1306,1307,1308,1309,1310,1311,1312,1313,1316,1317,1318,1319,1320,1321,1322,1323,1324,1325,1326,1327,1328,1329,1332,1333,1334,1335,1336,1337,1338,1339,1340,1341,1342,1343,1344,1345,1348,1349,1350,1351,1352,1353,1354,1355,1356,1357,1358,1359,1360,1361,1364,1365,1366,1367,1368,1369,1370,1371,1372,1373,1374,1375,1376,1377,1380,1381,1382,1383,1384,1385,1386,1387,1388,1389,1390,1391,1392,1393,1396,1397,1398,1399,1400,1401,1402,1403,1404,1405,1406,1407,1408,1409,1412,1413,1414,1415,1416,1417,1418,1419,1420,1421,1422,1423,1424,1425,1428,1429,1430,1431,1432,1433,1434,1435,1436,1437,1438,1439,1440,1441,1444,1445,511,517,522,523,524,566,569,572,575,578,581,584,587,589,591,592,593,594,595,596,597,598,599,600,601,602,603,604,605,606,607,608,609,610,611,612,613,614,615,616,617,618,619,620,621,622,623,624,625,626,627,628,629,630,631,632,633,634,635,636,637,638,639,640,641,642,643,644,645,646,647,648,649,650,651,652,653,654,655,656,661,662,664,669,670,672,677,678,680,685,686,688,693,694,696,701,702,704,705,706,709,710,712,717,718,720,721,722,723,724,725,726,727,728,729,730,731,732,733,734,735,736,737,738,739,740,741,742,743,744,745,746,747,748,749,750,751,752,753,754,755,756,757,758,759,760,761,762,763,764,765,766,767,768,769,770,771,772,773,774,775,776,777,778,779,780,781,782,783,784,785,786,787,788,789,790,791,792,793,794,795,796,797,798,799,800,801,802,803,804,805,806,807,808,809,810,811,812,813,814,815,816,817,818,819,820,821,822,823,824,825,826,827,828,829,830,831,832,833,834,835,836,837,838,839,840,841,842,843,844,845,846,847,848,852,858,863,864,865,907,910,913,916,919,922,925,928,930,932,933,508,509,510,512,516,518,525,588,590,659,660,667,668,675,676,683,684,691,692,699,700,707,708,715,716,849,850,851,853,857,859,866,929,931,252,253,254,255,256,257,258,259,260,261,262,263,264,265,266,267,268,269,270,271,272,273,274,275,276,277,278,279,280,281,282,283,284,285,286,287,288,289,290,291,292,293,294,295,296,297,298,299,300,301,302,303,304,305,306,307,308,309,310,311,312,313,314,315,513,514,515,519,520,521,528,531,534,537,544,552,554,555,556,557,558,559,560,563,564,565,567,568,570,571,573,574,576,577,579,580,582,583,585,586,657,658,663,665,666,671,673,674,679,681,682,687,689,690,695,697,698,703,711,713,714,719,854,855,856,860,861,862,869,872,875,878,885,893,895,896,897,898,899,900,901,904,905,906,908,909,911,912,914,915,917,918,920,921,923,924,926,927,316,317,318,319,320,321,322,323,324,325,326,327,328,329,330,331,332,333,334,335,336,337,338,339,340,341,342,343,344,345,346,347,348,349,350,351,352,353,354,355,356,357,358,359,360,361,362,363,364,365,366,367,368,369,370,371,372,373,374,375,376,377,378,379,380,381,382,383,384,385,386,387,388,389,390,391,392,393,394,395,396,397,398,399,400,401,402,403,404,405,406,407,408,409,410,411,412,413,414,415,416,417,418,419,420,421,422,423,424,425,426,427,428,429,430,431,432,433,434,435,436,437,438,439,440,441,442,443,444,445,446,447,448,449,450,451,452,453,454,455,456,457,458,459,460,461,462,463,464,465,466,467,468,469,470,471,472,473,474,475,476,477,478,479,480,481,482,483,484,485,486,487,488,489,490,491,492,493,494,495,496,497,498,499,500,501,502,503,504,505,506,507,526,527,529,530,532,533,535,536,538,539,540,541,542,543,545,546,547,548,549,550,551,553,561,562,867,868,870,871,873,874,876,877,879,880,881,882,883,884,886,887,888,889,890,891,892,894,902,903,0,2,7,8,10,15,16,18,23,24,26,31,34,39,42,47,50,52,53,54,55,58,63,118,134,142,150,158,166,174,182,190,195,198,201,204,205,210,213,216,218,220,225,228,231,233,235,240,243,246,248,250,1,3,9,11,17,19,25,27,32,33,35,40,41,43,48,49,51,56,57,59,193,197,208,212,223,227,238,242,4,5,6,12,13,14,20,21,22,28,29,30,36,37,38,44,45,46,60,61,62,70,78,86,94,102,110,112,113,114,115,116,117,119,126,128,129,130,131,132,133,135,136,137,138,139,140,141,143,144,145,146,147,148,149,151,152,153,154,155,156,157,159,160,161,162,163,164,165,167,168,169,170,171,172,173,175,176,177,178,179,180,181,183,184,185,186,187,188,189,191,192,194,196,199,200,202,203,206,207,209,211,214,215,217,219,221,222,224,226,229,230,232,234,236,237,239,241,244,245,247,249,251,64,65,66,67,68,69,71,72,73,74,75,76,77,79,80,81,82,83,84,85,87,88,89,90,91,92,93,95,96,97,98,99,100,101,103,104,105,106,107,108,109,111,120,121,122,123,124,125,127,];
static ASSEMBLY_LITERALS:&[u64]=&[131072,0,13835058059711348746,1125899906842624,1125899906842624,281474976710656,0,288230376152236032,2305873950158094336,288239447122641408,140752789176322,281474976710656,16386,2097168,4611686018595178497,4611686018427387904,0,140748259330048,131072,0,134742032,576460752303423488,18023469480673280,1125899906842624,4611686018561605632,1126175053448192,72339343892808704,288230685523575808,1,140748225773568,256,0,274878432256,288230685523575808,1101659111424,140874927309312,141151953225216,8796101410944,9073127326848,1,9105330668545,8388992,277034304896,1048576,288235049077179392,67108864,309305803776,0,309238694912,0,275952698368,1073741824,4294967296,0,0,17609365913600,4398046543872,140874927309312,8589934592,1073741824,17609365913600,8796101410944,4611686018964258880,1,536870912,297237577553936384,8388992,81064795709112338,1048576,1126174785799168,2323857682634637328,67108864,0,0,2305843009213763632,0,0,288230376151711744,16384,0,0,137438953472,72057594037927936,4503599627370496,128,536870912,1,64,4503874522055168,9224497936895836160,4539058879463424,1688858720731136,72902027560091648,8743026688,562958545453056,8743026688,703835620246016,571756794347648,42951770625,562960701325696,4406656368640,8660189188,8593080324,2251809479458816,9305562732470206466,3377708327239680,11529219444115046432,4613937822537089024,577604244463943680,1073774592,4505128636252160,72067781700354049,9088318570624,79456895041600,324400752472621056,6324232,288239447156195840,277025391121,585467951558165064,288239447122641408,277025391105,576460752303424072,288234774198222848,9223376435505266752,275423166472,134217728,9007199254740992,18014399583223808,0,18255708160,26663156973576,0,1073741824,275012124736,140746111844352,149542171312128,17592186044416,33554432,288234911637184513,9223394027691311168,4398046543872,140737497792576,288230447086305280,288230447086305280,288265560548966402,864691128472436738,74766790688832,1154051802560200704,2097152,8388608,2199023255552,8388672,274880004096,9223372036854841344,2305843009213693952,9223372036854775808,131072,4611686018427387968,2305843017803628544,140737490452480,8389632,576462951326679040,3298534883328,141837002080256,9223377534412915712,2305847407260205056,9223372036854775840,18014398509613056,34359869440,2305847441619943424,16777746,1125900577931264,2097170,9225060921343213568,9296274090182574080,9223372071365509120,9223935021167935488,9223372071365509120,9224075898242728448,9223943819416830080,9223372071214514689,9223935023323808128,9223376469278851072,9223372071282671620,9223372071215562756,9225623872101941248,82190696152301570,9226750011453210624,2305847407797141536,288793334697172992,9512165397319655424,288793334697172992,9512165397319655424,577023710848892928,9800395773471375360,577023710848892928,9800395773471375360,36028805610995712,9259400868235575296,36028805610995712,9259400868235575296,8592033796,9223372071214516228,8592033796,9223372071214516228,1126045937827840,9224498117150244864,1126045937827840,9224498117150244864,72057604777443328,9295429675989860352,72057604777443328,9295429675989860352,4503608219403264,9227875670843982848,4503608219403264,9227875670843982848,36028805610995840,9259400868235575424,36028805610995840,9259400868235575424,562959082323968,9223935021704806400,562958545453057,9223935021167935489,562958545453057,9223935021167935489,562958545453120,9223935021167935552,562958545453120,9223935021167935552,16777216,577604244396834816,13977518080,9223372076600000512,13977518080,9223372076600000512,];
const MAX_INSTRUCTION_BYTES:usize=4;
const MAX_SYNTAX_OPERANDS:usize=3;
struct Syntax{pattern:&'static[u8],display:&'static str,parts:&'static[(u32,u32)]}
static SYNTAXES:&[Syntax]=&[
Syntax{pattern:b"nop",display:"nop",parts:&[(0,3),]},
Syntax{pattern:b"ld\xff\x01,\xff\x00",display:"ld {pair},{imm16}",parts:&[(0,3),(1,u32::MAX),(9,10),(0,u32::MAX),]},
Syntax{pattern:b"ld(bc),a",display:"ld (bc),a",parts:&[(0,9),]},
Syntax{pattern:b"inc\xff\x00",display:"inc {pair}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"inc\xff\x00",display:"inc {reg}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"dec\xff\x00",display:"dec {reg}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"ld\xff\x01,\xff\x00",display:"ld {reg},{imm8}",parts:&[(0,3),(1,u32::MAX),(8,9),(0,u32::MAX),]},
Syntax{pattern:b"rlca",display:"rlca",parts:&[(0,4),]},
Syntax{pattern:b"exaf,af'",display:"ex af,af'",parts:&[(0,9),]},
Syntax{pattern:b"addhl,\xff\x00",display:"add hl,{pair}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"lda,(bc)",display:"ld a,(bc)",parts:&[(0,9),]},
Syntax{pattern:b"dec\xff\x00",display:"dec {pair}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"rrca",display:"rrca",parts:&[(0,4),]},
Syntax{pattern:b"djnz\xff\x00",display:"djnz {target}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"ld(de),a",display:"ld (de),a",parts:&[(0,9),]},
Syntax{pattern:b"rla",display:"rla",parts:&[(0,3),]},
Syntax{pattern:b"jr\xff\x00",display:"jr {target}",parts:&[(0,3),(0,u32::MAX),]},
Syntax{pattern:b"lda,(de)",display:"ld a,(de)",parts:&[(0,9),]},
Syntax{pattern:b"rra",display:"rra",parts:&[(0,3),]},
Syntax{pattern:b"jr\xff\x01,\xff\x00",display:"jr {condition},{target}",parts:&[(0,3),(1,u32::MAX),(14,15),(0,u32::MAX),]},
Syntax{pattern:b"ld(\xff\x00),hl",display:"ld ({imm16}),hl",parts:&[(0,4),(0,u32::MAX),(11,15),]},
Syntax{pattern:b"daa",display:"daa",parts:&[(0,3),]},
Syntax{pattern:b"ldhl,(\xff\x00)",display:"ld hl,({imm16})",parts:&[(0,7),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"cpl",display:"cpl",parts:&[(0,3),]},
Syntax{pattern:b"ld(\xff\x00),a",display:"ld ({imm16}),a",parts:&[(0,4),(0,u32::MAX),(11,14),]},
Syntax{pattern:b"inc(hl)",display:"inc (hl)",parts:&[(0,8),]},
Syntax{pattern:b"dec(hl)",display:"dec (hl)",parts:&[(0,8),]},
Syntax{pattern:b"ld(hl),\xff\x00",display:"ld (hl),{imm8}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"scf",display:"scf",parts:&[(0,3),]},
Syntax{pattern:b"lda,(\xff\x00)",display:"ld a,({imm16})",parts:&[(0,6),(0,u32::MAX),(13,14),]},
Syntax{pattern:b"ccf",display:"ccf",parts:&[(0,3),]},
Syntax{pattern:b"ld\xff\x00,\xff\x01",display:"ld {dst},{src}",parts:&[(0,3),(0,u32::MAX),(8,9),(1,u32::MAX),]},
Syntax{pattern:b"ld\xff\x00,(hl)",display:"ld {dst},(hl)",parts:&[(0,3),(0,u32::MAX),(8,13),]},
Syntax{pattern:b"ld(hl),\xff\x00",display:"ld (hl),{src}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"halt",display:"halt",parts:&[(0,4),]},
Syntax{pattern:b"adda,\xff\x00",display:"add a,{src}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"adda,(hl)",display:"add a,(hl)",parts:&[(0,10),]},
Syntax{pattern:b"adca,\xff\x00",display:"adc a,{src}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"adca,(hl)",display:"adc a,(hl)",parts:&[(0,10),]},
Syntax{pattern:b"sub\xff\x00",display:"sub {src}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"sub(hl)",display:"sub (hl)",parts:&[(0,8),]},
Syntax{pattern:b"sbca,\xff\x00",display:"sbc a,{src}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"sbca,(hl)",display:"sbc a,(hl)",parts:&[(0,10),]},
Syntax{pattern:b"and\xff\x00",display:"and {src}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"and(hl)",display:"and (hl)",parts:&[(0,8),]},
Syntax{pattern:b"xor\xff\x00",display:"xor {src}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"xor(hl)",display:"xor (hl)",parts:&[(0,8),]},
Syntax{pattern:b"or\xff\x00",display:"or {src}",parts:&[(0,3),(0,u32::MAX),]},
Syntax{pattern:b"or(hl)",display:"or (hl)",parts:&[(0,7),]},
Syntax{pattern:b"cp\xff\x00",display:"cp {src}",parts:&[(0,3),(0,u32::MAX),]},
Syntax{pattern:b"cp(hl)",display:"cp (hl)",parts:&[(0,7),]},
Syntax{pattern:b"ret\xff\x00",display:"ret {condition}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"pop\xff\x00",display:"pop {pair}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"jp\xff\x01,\xff\x00",display:"jp {condition},{target}",parts:&[(0,3),(1,u32::MAX),(14,15),(0,u32::MAX),]},
Syntax{pattern:b"jp\xff\x00",display:"jp {target}",parts:&[(0,3),(0,u32::MAX),]},
Syntax{pattern:b"call\xff\x01,\xff\x00",display:"call {condition},{target}",parts:&[(0,5),(1,u32::MAX),(16,17),(0,u32::MAX),]},
Syntax{pattern:b"push\xff\x00",display:"push {pair}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"adda,\xff\x00",display:"add a,{imm8}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"rst\xff\x00",display:"rst {vector}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"ret",display:"ret",parts:&[(0,3),]},
Syntax{pattern:b"call\xff\x00",display:"call {target}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"adca,\xff\x00",display:"adc a,{imm8}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"out(\xff\x00),a",display:"out ({imm8}),a",parts:&[(0,5),(0,u32::MAX),(11,14),]},
Syntax{pattern:b"sub\xff\x00",display:"sub {imm8}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"exx",display:"exx",parts:&[(0,3),]},
Syntax{pattern:b"ina,(\xff\x00)",display:"in a,({imm8})",parts:&[(0,6),(0,u32::MAX),(12,13),]},
Syntax{pattern:b"sbca,\xff\x00",display:"sbc a,{imm8}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"ex(sp),hl",display:"ex (sp),hl",parts:&[(0,10),]},
Syntax{pattern:b"and\xff\x00",display:"and {imm8}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"jp(hl)",display:"jp (hl)",parts:&[(0,7),]},
Syntax{pattern:b"exde,hl",display:"ex de,hl",parts:&[(0,8),]},
Syntax{pattern:b"xor\xff\x00",display:"xor {imm8}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"di",display:"di",parts:&[(0,2),]},
Syntax{pattern:b"or\xff\x00",display:"or {imm8}",parts:&[(0,3),(0,u32::MAX),]},
Syntax{pattern:b"ldsp,hl",display:"ld sp,hl",parts:&[(0,8),]},
Syntax{pattern:b"ei",display:"ei",parts:&[(0,2),]},
Syntax{pattern:b"cp\xff\x00",display:"cp {imm8}",parts:&[(0,3),(0,u32::MAX),]},
Syntax{pattern:b"rlc\xff\x00",display:"rlc {reg}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"rrc\xff\x00",display:"rrc {reg}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"rl\xff\x00",display:"rl {reg}",parts:&[(0,3),(0,u32::MAX),]},
Syntax{pattern:b"rr\xff\x00",display:"rr {reg}",parts:&[(0,3),(0,u32::MAX),]},
Syntax{pattern:b"sla\xff\x00",display:"sla {reg}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"sra\xff\x00",display:"sra {reg}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"sll\xff\x00",display:"sll {reg}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"srl\xff\x00",display:"srl {reg}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"bit\xff\x00,\xff\x01",display:"bit {bit},{reg}",parts:&[(0,4),(0,u32::MAX),(9,10),(1,u32::MAX),]},
Syntax{pattern:b"res\xff\x00,\xff\x01",display:"res {bit},{reg}",parts:&[(0,4),(0,u32::MAX),(9,10),(1,u32::MAX),]},
Syntax{pattern:b"set\xff\x00,\xff\x01",display:"set {bit},{reg}",parts:&[(0,4),(0,u32::MAX),(9,10),(1,u32::MAX),]},
Syntax{pattern:b"addix,\xff\x00",display:"add ix,{pair}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"ld(\xff\x00),ix",display:"ld ({imm16}),ix",parts:&[(0,4),(0,u32::MAX),(11,15),]},
Syntax{pattern:b"ldix,(\xff\x00)",display:"ld ix,({imm16})",parts:&[(0,7),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"inc(ix+\xff\x00)",display:"inc (ix+{disp})",parts:&[(0,8),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"dec(ix+\xff\x00)",display:"dec (ix+{disp})",parts:&[(0,8),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"ld(ix+\xff\x00),\xff\x01",display:"ld (ix+{disp}),{imm8}",parts:&[(0,7),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"ld\xff\x01,(ix+\xff\x00)",display:"ld {dst},(ix+{disp})",parts:&[(0,3),(1,u32::MAX),(8,13),(0,u32::MAX),(19,20),]},
Syntax{pattern:b"ld(ix+\xff\x00),\xff\x01",display:"ld (ix+{disp}),{src}",parts:&[(0,7),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"adda,(ix+\xff\x00)",display:"add a,(ix+{disp})",parts:&[(0,10),(0,u32::MAX),(16,17),]},
Syntax{pattern:b"adca,(ix+\xff\x00)",display:"adc a,(ix+{disp})",parts:&[(0,10),(0,u32::MAX),(16,17),]},
Syntax{pattern:b"sub(ix+\xff\x00)",display:"sub (ix+{disp})",parts:&[(0,8),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"sbca,(ix+\xff\x00)",display:"sbc a,(ix+{disp})",parts:&[(0,10),(0,u32::MAX),(16,17),]},
Syntax{pattern:b"and(ix+\xff\x00)",display:"and (ix+{disp})",parts:&[(0,8),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"xor(ix+\xff\x00)",display:"xor (ix+{disp})",parts:&[(0,8),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"or(ix+\xff\x00)",display:"or (ix+{disp})",parts:&[(0,7),(0,u32::MAX),(13,14),]},
Syntax{pattern:b"cp(ix+\xff\x00)",display:"cp (ix+{disp})",parts:&[(0,7),(0,u32::MAX),(13,14),]},
Syntax{pattern:b"ex(sp),ix",display:"ex (sp),ix",parts:&[(0,10),]},
Syntax{pattern:b"jp(ix)",display:"jp (ix)",parts:&[(0,7),]},
Syntax{pattern:b"ldsp,ix",display:"ld sp,ix",parts:&[(0,8),]},
Syntax{pattern:b"swapnib",display:"swapnib",parts:&[(0,7),]},
Syntax{pattern:b"mirrora",display:"mirror a",parts:&[(0,8),]},
Syntax{pattern:b"test\xff\x00",display:"test {imm8}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"bslade,b",display:"bsla de,b",parts:&[(0,9),]},
Syntax{pattern:b"bsrade,b",display:"bsra de,b",parts:&[(0,9),]},
Syntax{pattern:b"bsrlde,b",display:"bsrl de,b",parts:&[(0,9),]},
Syntax{pattern:b"bsrfde,b",display:"bsrf de,b",parts:&[(0,9),]},
Syntax{pattern:b"brlcde,b",display:"brlc de,b",parts:&[(0,9),]},
Syntax{pattern:b"muld,e",display:"mul d,e",parts:&[(0,7),]},
Syntax{pattern:b"addhl,a",display:"add hl,a",parts:&[(0,8),]},
Syntax{pattern:b"addde,a",display:"add de,a",parts:&[(0,8),]},
Syntax{pattern:b"addbc,a",display:"add bc,a",parts:&[(0,8),]},
Syntax{pattern:b"addhl,\xff\x00",display:"add hl,{imm16}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"addde,\xff\x00",display:"add de,{imm16}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"addbc,\xff\x00",display:"add bc,{imm16}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"in\xff\x00,(c)",display:"in {reg},(c)",parts:&[(0,3),(0,u32::MAX),(8,12),]},
Syntax{pattern:b"out(c),\xff\x00",display:"out (c),{reg}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"sbchl,\xff\x00",display:"sbc hl,{pair}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"ld(\xff\x00),\xff\x01",display:"ld ({imm16}),{pair}",parts:&[(0,4),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"neg",display:"neg",parts:&[(0,3),]},
Syntax{pattern:b"retn",display:"retn",parts:&[(0,4),]},
Syntax{pattern:b"im\xff\x00",display:"im {mode}",parts:&[(0,3),(0,u32::MAX),]},
Syntax{pattern:b"ldi,a",display:"ld i,a",parts:&[(0,6),]},
Syntax{pattern:b"adchl,\xff\x00",display:"adc hl,{pair}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"ld\xff\x01,(\xff\x00)",display:"ld {pair},({imm16})",parts:&[(0,3),(1,u32::MAX),(9,11),(0,u32::MAX),(18,19),]},
Syntax{pattern:b"reti",display:"reti",parts:&[(0,4),]},
Syntax{pattern:b"ldr,a",display:"ld r,a",parts:&[(0,6),]},
Syntax{pattern:b"lda,i",display:"ld a,i",parts:&[(0,6),]},
Syntax{pattern:b"lda,r",display:"ld a,r",parts:&[(0,6),]},
Syntax{pattern:b"rrd",display:"rrd",parts:&[(0,3),]},
Syntax{pattern:b"rld",display:"rld",parts:&[(0,3),]},
Syntax{pattern:b"inf,(c)",display:"in f,(c)",parts:&[(0,8),]},
Syntax{pattern:b"out(c),0",display:"out (c),0",parts:&[(0,9),]},
Syntax{pattern:b"push\xff\x00",display:"push {imm16}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"outinb",display:"outinb",parts:&[(0,6),]},
Syntax{pattern:b"nextreg\xff\x00,\xff\x01",display:"nextreg {imm8},{imm8_2}",parts:&[(0,8),(0,u32::MAX),(14,15),(1,u32::MAX),]},
Syntax{pattern:b"nextreg\xff\x00,a",display:"nextreg {imm8},a",parts:&[(0,8),(0,u32::MAX),(14,16),]},
Syntax{pattern:b"pixeldn",display:"pixeldn",parts:&[(0,7),]},
Syntax{pattern:b"pixelad",display:"pixelad",parts:&[(0,7),]},
Syntax{pattern:b"setae",display:"setae",parts:&[(0,5),]},
Syntax{pattern:b"jp(c)",display:"jp (c)",parts:&[(0,6),]},
Syntax{pattern:b"ldi",display:"ldi",parts:&[(0,3),]},
Syntax{pattern:b"cpi",display:"cpi",parts:&[(0,3),]},
Syntax{pattern:b"ini",display:"ini",parts:&[(0,3),]},
Syntax{pattern:b"outi",display:"outi",parts:&[(0,4),]},
Syntax{pattern:b"ldix",display:"ldix",parts:&[(0,4),]},
Syntax{pattern:b"ldws",display:"ldws",parts:&[(0,4),]},
Syntax{pattern:b"ldd",display:"ldd",parts:&[(0,3),]},
Syntax{pattern:b"cpd",display:"cpd",parts:&[(0,3),]},
Syntax{pattern:b"ind",display:"ind",parts:&[(0,3),]},
Syntax{pattern:b"outd",display:"outd",parts:&[(0,4),]},
Syntax{pattern:b"lddx",display:"lddx",parts:&[(0,4),]},
Syntax{pattern:b"ldir",display:"ldir",parts:&[(0,4),]},
Syntax{pattern:b"cpir",display:"cpir",parts:&[(0,4),]},
Syntax{pattern:b"inir",display:"inir",parts:&[(0,4),]},
Syntax{pattern:b"otir",display:"otir",parts:&[(0,4),]},
Syntax{pattern:b"ldirx",display:"ldirx",parts:&[(0,5),]},
Syntax{pattern:b"ldpirx",display:"ldpirx",parts:&[(0,6),]},
Syntax{pattern:b"lddr",display:"lddr",parts:&[(0,4),]},
Syntax{pattern:b"cpdr",display:"cpdr",parts:&[(0,4),]},
Syntax{pattern:b"indr",display:"indr",parts:&[(0,4),]},
Syntax{pattern:b"otdr",display:"otdr",parts:&[(0,4),]},
Syntax{pattern:b"lddrx",display:"lddrx",parts:&[(0,5),]},
Syntax{pattern:b"addiy,\xff\x00",display:"add iy,{pair}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"ld(\xff\x00),iy",display:"ld ({imm16}),iy",parts:&[(0,4),(0,u32::MAX),(11,15),]},
Syntax{pattern:b"ldiy,(\xff\x00)",display:"ld iy,({imm16})",parts:&[(0,7),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"inc(iy+\xff\x00)",display:"inc (iy+{disp})",parts:&[(0,8),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"dec(iy+\xff\x00)",display:"dec (iy+{disp})",parts:&[(0,8),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"ld(iy+\xff\x00),\xff\x01",display:"ld (iy+{disp}),{imm8}",parts:&[(0,7),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"ld\xff\x01,(iy+\xff\x00)",display:"ld {dst},(iy+{disp})",parts:&[(0,3),(1,u32::MAX),(8,13),(0,u32::MAX),(19,20),]},
Syntax{pattern:b"ld(iy+\xff\x00),\xff\x01",display:"ld (iy+{disp}),{src}",parts:&[(0,7),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"adda,(iy+\xff\x00)",display:"add a,(iy+{disp})",parts:&[(0,10),(0,u32::MAX),(16,17),]},
Syntax{pattern:b"adca,(iy+\xff\x00)",display:"adc a,(iy+{disp})",parts:&[(0,10),(0,u32::MAX),(16,17),]},
Syntax{pattern:b"sub(iy+\xff\x00)",display:"sub (iy+{disp})",parts:&[(0,8),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"sbca,(iy+\xff\x00)",display:"sbc a,(iy+{disp})",parts:&[(0,10),(0,u32::MAX),(16,17),]},
Syntax{pattern:b"and(iy+\xff\x00)",display:"and (iy+{disp})",parts:&[(0,8),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"xor(iy+\xff\x00)",display:"xor (iy+{disp})",parts:&[(0,8),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"or(iy+\xff\x00)",display:"or (iy+{disp})",parts:&[(0,7),(0,u32::MAX),(13,14),]},
Syntax{pattern:b"cp(iy+\xff\x00)",display:"cp (iy+{disp})",parts:&[(0,7),(0,u32::MAX),(13,14),]},
Syntax{pattern:b"ex(sp),iy",display:"ex (sp),iy",parts:&[(0,10),]},
Syntax{pattern:b"jp(iy)",display:"jp (iy)",parts:&[(0,7),]},
Syntax{pattern:b"ldsp,iy",display:"ld sp,iy",parts:&[(0,8),]},
Syntax{pattern:b"rlc(ix+\xff\x00),\xff\x01",display:"rlc (ix+{disp}),{reg}",parts:&[(0,8),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"rlc(iy+\xff\x00),\xff\x01",display:"rlc (iy+{disp}),{reg}",parts:&[(0,8),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"rlc(ix+\xff\x00)",display:"rlc (ix+{disp})",parts:&[(0,8),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"rlc(iy+\xff\x00)",display:"rlc (iy+{disp})",parts:&[(0,8),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"rrc(ix+\xff\x00),\xff\x01",display:"rrc (ix+{disp}),{reg}",parts:&[(0,8),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"rrc(iy+\xff\x00),\xff\x01",display:"rrc (iy+{disp}),{reg}",parts:&[(0,8),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"rrc(ix+\xff\x00)",display:"rrc (ix+{disp})",parts:&[(0,8),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"rrc(iy+\xff\x00)",display:"rrc (iy+{disp})",parts:&[(0,8),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"rl(ix+\xff\x00),\xff\x01",display:"rl (ix+{disp}),{reg}",parts:&[(0,7),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"rl(iy+\xff\x00),\xff\x01",display:"rl (iy+{disp}),{reg}",parts:&[(0,7),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"rl(ix+\xff\x00)",display:"rl (ix+{disp})",parts:&[(0,7),(0,u32::MAX),(13,14),]},
Syntax{pattern:b"rl(iy+\xff\x00)",display:"rl (iy+{disp})",parts:&[(0,7),(0,u32::MAX),(13,14),]},
Syntax{pattern:b"rr(ix+\xff\x00),\xff\x01",display:"rr (ix+{disp}),{reg}",parts:&[(0,7),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"rr(iy+\xff\x00),\xff\x01",display:"rr (iy+{disp}),{reg}",parts:&[(0,7),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"rr(ix+\xff\x00)",display:"rr (ix+{disp})",parts:&[(0,7),(0,u32::MAX),(13,14),]},
Syntax{pattern:b"rr(iy+\xff\x00)",display:"rr (iy+{disp})",parts:&[(0,7),(0,u32::MAX),(13,14),]},
Syntax{pattern:b"sla(ix+\xff\x00),\xff\x01",display:"sla (ix+{disp}),{reg}",parts:&[(0,8),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"sla(iy+\xff\x00),\xff\x01",display:"sla (iy+{disp}),{reg}",parts:&[(0,8),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"sla(ix+\xff\x00)",display:"sla (ix+{disp})",parts:&[(0,8),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"sla(iy+\xff\x00)",display:"sla (iy+{disp})",parts:&[(0,8),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"sra(ix+\xff\x00),\xff\x01",display:"sra (ix+{disp}),{reg}",parts:&[(0,8),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"sra(iy+\xff\x00),\xff\x01",display:"sra (iy+{disp}),{reg}",parts:&[(0,8),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"sra(ix+\xff\x00)",display:"sra (ix+{disp})",parts:&[(0,8),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"sra(iy+\xff\x00)",display:"sra (iy+{disp})",parts:&[(0,8),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"sll(ix+\xff\x00),\xff\x01",display:"sll (ix+{disp}),{reg}",parts:&[(0,8),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"sll(iy+\xff\x00),\xff\x01",display:"sll (iy+{disp}),{reg}",parts:&[(0,8),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"sll(ix+\xff\x00)",display:"sll (ix+{disp})",parts:&[(0,8),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"sll(iy+\xff\x00)",display:"sll (iy+{disp})",parts:&[(0,8),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"srl(ix+\xff\x00),\xff\x01",display:"srl (ix+{disp}),{reg}",parts:&[(0,8),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"srl(iy+\xff\x00),\xff\x01",display:"srl (iy+{disp}),{reg}",parts:&[(0,8),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"srl(ix+\xff\x00)",display:"srl (ix+{disp})",parts:&[(0,8),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"srl(iy+\xff\x00)",display:"srl (iy+{disp})",parts:&[(0,8),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"bit\xff\x01,(ix+\xff\x00)",display:"bit {bit},(ix+{disp})",parts:&[(0,4),(1,u32::MAX),(9,14),(0,u32::MAX),(20,21),]},
Syntax{pattern:b"bit\xff\x01,(iy+\xff\x00)",display:"bit {bit},(iy+{disp})",parts:&[(0,4),(1,u32::MAX),(9,14),(0,u32::MAX),(20,21),]},
Syntax{pattern:b"res\xff\x01,(ix+\xff\x00),\xff\x02",display:"res {bit},(ix+{disp}),{reg}",parts:&[(0,4),(1,u32::MAX),(9,14),(0,u32::MAX),(20,22),(2,u32::MAX),]},
Syntax{pattern:b"res\xff\x01,(iy+\xff\x00),\xff\x02",display:"res {bit},(iy+{disp}),{reg}",parts:&[(0,4),(1,u32::MAX),(9,14),(0,u32::MAX),(20,22),(2,u32::MAX),]},
Syntax{pattern:b"res\xff\x01,(ix+\xff\x00)",display:"res {bit},(ix+{disp})",parts:&[(0,4),(1,u32::MAX),(9,14),(0,u32::MAX),(20,21),]},
Syntax{pattern:b"res\xff\x01,(iy+\xff\x00)",display:"res {bit},(iy+{disp})",parts:&[(0,4),(1,u32::MAX),(9,14),(0,u32::MAX),(20,21),]},
Syntax{pattern:b"set\xff\x01,(ix+\xff\x00),\xff\x02",display:"set {bit},(ix+{disp}),{reg}",parts:&[(0,4),(1,u32::MAX),(9,14),(0,u32::MAX),(20,22),(2,u32::MAX),]},
Syntax{pattern:b"set\xff\x01,(iy+\xff\x00),\xff\x02",display:"set {bit},(iy+{disp}),{reg}",parts:&[(0,4),(1,u32::MAX),(9,14),(0,u32::MAX),(20,22),(2,u32::MAX),]},
Syntax{pattern:b"set\xff\x01,(ix+\xff\x00)",display:"set {bit},(ix+{disp})",parts:&[(0,4),(1,u32::MAX),(9,14),(0,u32::MAX),(20,21),]},
Syntax{pattern:b"set\xff\x01,(iy+\xff\x00)",display:"set {bit},(iy+{disp})",parts:&[(0,4),(1,u32::MAX),(9,14),(0,u32::MAX),(20,21),]},
Syntax{pattern:b"sli\xff\x00",display:"sli {reg}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"mirror",display:"mirror",parts:&[(0,6),]},
Syntax{pattern:b"sli(ix+\xff\x00),\xff\x01",display:"sli (ix+{disp}),{reg}",parts:&[(0,8),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"sli(iy+\xff\x00),\xff\x01",display:"sli (iy+{disp}),{reg}",parts:&[(0,8),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"sli(ix+\xff\x00)",display:"sli (ix+{disp})",parts:&[(0,8),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"sli(iy+\xff\x00)",display:"sli (iy+{disp})",parts:&[(0,8),(0,u32::MAX),(14,15),]},
];
static SYNTAX_INDEX:&[u32]=&[0,1,2,3,4,5,6,7,8,9,10,11,4,5,6,12,13,1,14,3,4,5,6,15,16,9,17,11,4,5,6,18,19,1,20,3,4,5,6,21,19,9,22,11,4,5,6,23,19,1,24,3,25,26,27,28,19,9,29,11,4,5,6,30,31,31,31,31,31,31,32,31,31,31,31,31,31,31,32,31,31,31,31,31,31,31,32,31,31,31,31,31,31,31,32,31,31,31,31,31,31,31,32,31,31,31,31,31,31,31,32,31,33,33,33,33,33,33,34,33,31,31,31,31,31,31,32,31,35,35,35,35,35,35,36,35,37,37,37,37,37,37,38,37,39,39,39,39,39,39,40,39,41,41,41,41,41,41,42,41,43,43,43,43,43,43,44,43,45,45,45,45,45,45,46,45,47,47,47,47,47,47,48,47,49,49,49,49,49,49,50,49,51,52,53,54,55,56,57,58,51,59,53,55,60,61,58,51,52,53,62,55,56,63,58,51,64,53,65,55,66,58,51,52,53,67,55,56,68,58,51,69,53,70,55,71,58,51,52,53,72,55,56,73,58,51,74,53,75,55,76,58,77,77,77,77,77,77,77,77,78,78,78,78,78,78,78,78,79,79,79,79,79,79,79,79,80,80,80,80,80,80,80,80,81,81,81,81,81,81,81,81,82,82,82,82,82,82,82,82,83,83,83,83,83,83,83,83,84,84,84,84,84,84,84,84,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,85,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,88,88,1,89,3,4,5,6,88,90,11,4,5,6,91,92,93,88,31,31,94,31,31,94,31,31,94,31,31,94,31,31,31,31,31,31,94,31,31,31,31,31,31,31,94,31,95,95,95,95,95,95,95,31,31,94,35,35,96,37,37,97,39,39,98,41,41,99,43,43,100,45,45,101,47,47,102,49,49,103,52,104,56,105,106,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,107,108,0,0,109,110,111,112,113,114,0,0,0,115,116,117,118,119,120,121,0,0,0,0,0,0,0,0,0,122,123,124,125,126,127,128,129,122,123,130,131,126,132,128,133,122,123,124,125,126,127,128,134,122,123,130,131,126,132,128,135,122,123,124,125,126,127,128,136,122,123,130,131,126,132,128,137,138,139,124,125,126,127,128,0,122,123,130,131,126,132,128,0,0,0,0,0,0,0,0,0,0,0,140,0,0,0,0,0,141,142,143,144,145,146,0,0,147,0,0,0,0,0,0,0,148,149,150,151,152,153,0,0,154,155,156,157,158,0,0,0,159,160,161,162,163,0,0,164,165,166,167,168,169,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,170,170,1,171,3,4,5,6,170,172,11,4,5,6,173,174,175,170,31,31,176,31,31,176,31,31,176,31,31,176,31,31,31,31,31,31,176,31,31,31,31,31,31,31,176,31,177,177,177,177,177,177,177,31,31,176,35,35,178,37,37,179,39,39,180,41,41,181,43,43,182,45,45,183,47,47,184,49,49,185,52,186,56,187,188,189,190,189,190,189,190,189,190,189,190,189,190,191,192,189,190,193,194,193,194,193,194,193,194,193,194,193,194,195,196,193,194,197,198,197,198,197,198,197,198,197,198,197,198,199,200,197,198,201,202,201,202,201,202,201,202,201,202,201,202,203,204,201,202,205,206,205,206,205,206,205,206,205,206,205,206,207,208,205,206,209,210,209,210,209,210,209,210,209,210,209,210,211,212,209,210,213,214,213,214,213,214,213,214,213,214,213,214,215,216,213,214,217,218,217,218,217,218,217,218,217,218,217,218,219,220,217,218,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,221,222,223,224,223,224,223,224,223,224,223,224,223,224,225,226,223,224,223,224,223,224,223,224,223,224,223,224,223,224,225,226,223,224,223,224,223,224,223,224,223,224,223,224,223,224,225,226,223,224,223,224,223,224,223,224,223,224,223,224,223,224,225,226,223,224,223,224,223,224,223,224,223,224,223,224,223,224,225,226,223,224,223,224,223,224,223,224,223,224,223,224,223,224,225,226,223,224,223,224,223,224,223,224,223,224,223,224,223,224,225,226,223,224,223,224,223,224,223,224,223,224,223,224,223,224,225,226,223,224,227,228,227,228,227,228,227,228,227,228,227,228,229,230,227,228,227,228,227,228,227,228,227,228,227,228,227,228,229,230,227,228,227,228,227,228,227,228,227,228,227,228,227,228,229,230,227,228,227,228,227,228,227,228,227,228,227,228,227,228,229,230,227,228,227,228,227,228,227,228,227,228,227,228,227,228,229,230,227,228,227,228,227,228,227,228,227,228,227,228,227,228,229,230,227,228,227,228,227,228,227,228,227,228,227,228,227,228,229,230,227,228,227,228,227,228,227,228,227,228,227,228,227,228,229,230,227,228,231,231,231,231,231,231,231,231,232,233,234,233,234,233,234,233,234,233,234,233,234,235,236,233,234,];
static MNEMONICS: &[(&str,&[u32],&[u32])] = &[
("adc",&[136,137,138,139,140,141,142,143,205,567,568,569,667,683,699,715,908,909,910,],&[136,137,138,139,140,141,142,143,205,567,568,667,683,699,715,908,909,569,910,]),
("add",&[9,25,41,57,128,129,130,131,132,133,134,135,198,508,509,516,525,564,565,566,642,643,644,645,646,647,849,850,857,866,905,906,907,],&[9,25,41,57,128,129,130,131,132,133,134,135,198,508,509,516,525,564,565,642,643,644,849,850,857,866,905,906,566,907,645,646,647,]),
("and",&[160,161,162,163,164,165,166,167,228,576,577,578,917,918,919,],&[160,161,162,163,164,165,166,167,228,576,577,917,918,578,919,]),
("bit",&[316,317,318,319,320,321,322,323,324,325,326,327,328,329,330,331,332,333,334,335,336,337,338,339,340,341,342,343,344,345,346,347,348,349,350,351,352,353,354,355,356,357,358,359,360,361,362,363,364,365,366,367,368,369,370,371,372,373,374,375,376,377,378,379,1062,1063,1064,1065,1066,1067,1068,1069,1070,1071,1072,1073,1074,1075,1076,1077,1078,1079,1080,1081,1082,1083,1084,1085,1086,1087,1088,1089,1090,1091,1092,1093,1094,1095,1096,1097,1098,1099,1100,1101,1102,1103,1104,1105,1106,1107,1108,1109,1110,1111,1112,1113,1114,1115,1116,1117,1118,1119,1120,1121,1122,1123,1124,1125,1126,1127,1128,1129,1130,1131,1132,1133,1134,1135,1136,1137,1138,1139,1140,1141,1142,1143,1144,1145,1146,1147,1148,1149,1150,1151,1152,1153,1154,1155,1156,1157,1158,1159,1160,1161,1162,1163,1164,1165,1166,1167,1168,1169,1170,1171,1172,1173,1174,1175,1176,1177,1178,1179,1180,1181,1182,1183,1184,1185,1186,1187,1188,1189,],&[]),
("brlc",&[637,],&[]),
("bsla",&[633,],&[]),
("bsra",&[634,],&[]),
("bsrf",&[636,],&[]),
("bsrl",&[635,],&[]),
("call",&[196,203,204,211,219,226,234,241,249,],&[]),
("ccf",&[63,],&[]),
("cp",&[184,185,186,187,188,189,190,191,250,585,586,587,926,927,928,],&[184,185,186,187,188,189,190,191,250,585,586,926,927,587,928,]),
("cpd",&[762,],&[]),
("cpdr",&[778,],&[]),
("cpi",&[754,],&[]),
("cpir",&[770,],&[]),
("cpl",&[47,],&[]),
("daa",&[39,],&[]),
("dec",&[5,11,13,21,27,29,37,43,45,53,59,61,514,518,520,523,855,859,861,864,],&[5,11,13,21,27,29,37,43,45,53,59,61,514,518,520,855,859,861,523,864,]),
("di",&[240,],&[]),
("djnz",&[16,],&[]),
("ei",&[248,],&[]),
("ex",&[8,225,233,589,930,],&[]),
("exx",&[216,],&[]),
("halt",&[118,],&[]),
("im",&[663,671,679,687,695,703,711,719,],&[]),
("in",&[218,657,665,673,681,689,697,705,713,],&[]),
("inc",&[3,4,12,19,20,28,35,36,44,51,52,60,512,513,519,522,853,854,860,863,],&[3,4,12,19,20,28,35,36,44,51,52,60,512,513,519,853,854,860,522,863,]),
("ind",&[763,],&[]),
("indr",&[779,],&[]),
("ini",&[755,],&[]),
("inir",&[771,],&[]),
("jp",&[194,195,202,209,217,224,231,232,239,247,591,745,932,],&[231,591,745,932,194,195,202,209,217,224,232,239,247,]),
("jr",&[24,32,40,48,56,],&[]),
("ld",&[1,2,6,10,14,17,18,22,26,30,33,34,38,42,46,49,50,54,58,62,64,65,66,67,68,69,70,71,72,73,74,75,76,77,78,79,80,81,82,83,84,85,86,87,88,89,90,91,92,93,94,95,96,97,98,99,100,101,102,103,104,105,106,107,108,109,110,111,112,113,114,115,116,117,119,120,121,122,123,124,125,126,127,246,510,511,515,517,521,524,526,527,528,529,530,531,532,533,534,535,536,537,538,539,540,541,542,543,544,545,546,547,548,549,550,551,552,553,554,555,556,557,558,559,560,561,562,563,592,660,664,668,672,676,680,684,688,692,700,708,716,851,852,856,858,862,865,867,868,869,870,871,872,873,874,875,876,877,878,879,880,881,882,883,884,885,886,887,888,889,890,891,892,893,894,895,896,897,898,899,900,901,902,903,904,933,],&[2,10,18,26,64,65,66,67,68,69,70,71,72,73,74,75,76,77,78,79,80,81,82,83,84,85,86,87,88,89,90,91,92,93,94,95,96,97,98,99,100,101,102,103,104,105,106,107,108,109,110,111,112,113,114,115,116,117,119,120,121,122,123,124,125,126,127,246,6,14,22,30,38,46,54,62,526,527,529,530,532,533,535,536,538,539,540,541,542,543,545,546,547,548,549,550,551,553,561,562,592,664,672,680,688,867,868,870,871,873,874,876,877,879,880,881,882,883,884,886,887,888,889,890,891,892,894,902,903,933,1,17,33,34,42,49,50,58,515,521,528,531,534,537,544,552,554,555,556,557,558,559,560,563,856,862,869,872,875,878,885,893,895,896,897,898,899,900,901,904,510,511,517,524,660,668,676,684,692,700,708,716,851,852,858,865,]),
("ldd",&[761,],&[]),
("lddr",&[777,],&[]),
("lddrx",&[781,],&[]),
("lddx",&[765,],&[]),
("ldi",&[753,],&[]),
("ldir",&[769,],&[]),
("ldirx",&[773,],&[]),
("ldix",&[757,],&[]),
("ldpirx",&[776,],&[]),
("ldws",&[758,],&[]),
("mirror",&[629,1454,],&[]),
("mul",&[641,],&[]),
("neg",&[661,669,677,685,693,701,709,717,],&[]),
("nextreg",&[738,739,],&[739,738,]),
("nop",&[0,593,594,595,596,597,598,599,600,601,602,603,604,605,606,607,608,609,610,611,612,613,614,615,616,617,618,619,620,621,622,623,624,625,626,627,630,631,638,639,640,648,649,650,651,652,653,654,655,656,712,720,721,722,723,724,725,726,727,728,729,730,732,733,734,735,736,743,744,746,747,748,749,750,751,752,759,760,766,767,768,774,775,782,783,784,785,786,787,788,789,790,791,792,793,794,795,796,797,798,799,800,801,802,803,804,805,806,807,808,809,810,811,812,813,814,815,816,817,818,819,820,821,822,823,824,825,826,827,828,829,830,831,832,833,834,835,836,837,838,839,840,841,842,843,844,845,846,847,848,],&[]),
("or",&[176,177,178,179,180,181,182,183,243,582,583,584,923,924,925,],&[176,177,178,179,180,181,182,183,243,582,583,923,924,584,925,]),
("otdr",&[780,],&[]),
("otir",&[772,],&[]),
("out",&[210,658,666,674,682,690,698,706,714,],&[]),
("outd",&[764,],&[]),
("outi",&[756,],&[]),
("outinb",&[737,],&[]),
("pixelad",&[741,],&[]),
("pixeldn",&[740,],&[]),
("pop",&[193,208,223,238,588,929,],&[]),
("push",&[197,212,227,242,590,731,931,],&[197,212,227,242,590,931,731,]),
("res",&[380,381,382,383,384,385,386,387,388,389,390,391,392,393,394,395,396,397,398,399,400,401,402,403,404,405,406,407,408,409,410,411,412,413,414,415,416,417,418,419,420,421,422,423,424,425,426,427,428,429,430,431,432,433,434,435,436,437,438,439,440,441,442,443,1190,1191,1192,1193,1194,1195,1196,1197,1198,1199,1200,1201,1202,1203,1204,1205,1206,1207,1208,1209,1210,1211,1212,1213,1214,1215,1216,1217,1218,1219,1220,1221,1222,1223,1224,1225,1226,1227,1228,1229,1230,1231,1232,1233,1234,1235,1236,1237,1238,1239,1240,1241,1242,1243,1244,1245,1246,1247,1248,1249,1250,1251,1252,1253,1254,1255,1256,1257,1258,1259,1260,1261,1262,1263,1264,1265,1266,1267,1268,1269,1270,1271,1272,1273,1274,1275,1276,1277,1278,1279,1280,1281,1282,1283,1284,1285,1286,1287,1288,1289,1290,1291,1292,1293,1294,1295,1296,1297,1298,1299,1300,1301,1302,1303,1304,1305,1306,1307,1308,1309,1310,1311,1312,1313,1314,1315,1316,1317,],&[]),
("ret",&[192,200,201,207,215,222,230,237,245,],&[]),
("reti",&[670,686,702,718,],&[]),
("retn",&[662,678,694,710,],&[]),
("rl",&[268,269,270,271,272,273,274,275,966,967,968,969,970,971,972,973,974,975,976,977,978,979,980,981,],&[]),
("rla",&[23,],&[]),
("rlc",&[252,253,254,255,256,257,258,259,934,935,936,937,938,939,940,941,942,943,944,945,946,947,948,949,],&[]),
("rlca",&[7,],&[]),
("rld",&[704,],&[]),
("rr",&[276,277,278,279,280,281,282,283,982,983,984,985,986,987,988,989,990,991,992,993,994,995,996,997,],&[]),
("rra",&[31,],&[]),
("rrc",&[260,261,262,263,264,265,266,267,950,951,952,953,954,955,956,957,958,959,960,961,962,963,964,965,],&[]),
("rrca",&[15,],&[]),
("rrd",&[696,],&[]),
("rst",&[199,206,214,221,229,236,244,251,],&[]),
("sbc",&[152,153,154,155,156,157,158,159,220,573,574,575,659,675,691,707,914,915,916,],&[152,153,154,155,156,157,158,159,220,573,574,659,675,691,707,914,915,575,916,]),
("scf",&[55,],&[]),
("set",&[444,445,446,447,448,449,450,451,452,453,454,455,456,457,458,459,460,461,462,463,464,465,466,467,468,469,470,471,472,473,474,475,476,477,478,479,480,481,482,483,484,485,486,487,488,489,490,491,492,493,494,495,496,497,498,499,500,501,502,503,504,505,506,507,1318,1319,1320,1321,1322,1323,1324,1325,1326,1327,1328,1329,1330,1331,1332,1333,1334,1335,1336,1337,1338,1339,1340,1341,1342,1343,1344,1345,1346,1347,1348,1349,1350,1351,1352,1353,1354,1355,1356,1357,1358,1359,1360,1361,1362,1363,1364,1365,1366,1367,1368,1369,1370,1371,1372,1373,1374,1375,1376,1377,1378,1379,1380,1381,1382,1383,1384,1385,1386,1387,1388,1389,1390,1391,1392,1393,1394,1395,1396,1397,1398,1399,1400,1401,1402,1403,1404,1405,1406,1407,1408,1409,1410,1411,1412,1413,1414,1415,1416,1417,1418,1419,1420,1421,1422,1423,1424,1425,1426,1427,1428,1429,1430,1431,1432,1433,1434,1435,1436,1437,1438,1439,1440,1441,1442,1443,1444,1445,],&[]),
("setae",&[742,],&[]),
("sla",&[284,285,286,287,288,289,290,291,998,999,1000,1001,1002,1003,1004,1005,1006,1007,1008,1009,1010,1011,1012,1013,],&[]),
("sli",&[1446,1447,1448,1449,1450,1451,1452,1453,1455,1456,1457,1458,1459,1460,1461,1462,1463,1464,1465,1466,1467,1468,1469,1470,],&[]),
("sll",&[300,301,302,303,304,305,306,307,1030,1031,1032,1033,1034,1035,1036,1037,1038,1039,1040,1041,1042,1043,1044,1045,],&[]),
("sra",&[292,293,294,295,296,297,298,299,1014,1015,1016,1017,1018,1019,1020,1021,1022,1023,1024,1025,1026,1027,1028,1029,],&[]),
("srl",&[308,309,310,311,312,313,314,315,1046,1047,1048,1049,1050,1051,1052,1053,1054,1055,1056,1057,1058,1059,1060,1061,],&[]),
("sub",&[144,145,146,147,148,149,150,151,213,570,571,572,911,912,913,],&[144,145,146,147,148,149,150,151,213,570,571,911,912,572,913,]),
("swapnib",&[628,],&[]),
("test",&[632,],&[]),
("xor",&[168,169,170,171,172,173,174,175,235,579,580,581,920,921,922,],&[168,169,170,171,172,173,174,175,235,579,580,920,921,581,922,]),
];
static DYNAMIC_MNEMONICS:&[u32]=&[];
static DYNAMIC_MNEMONICS_SHORTEST:&[u32]=&[];
pub static FEATURE_SETS: &[(&str,&[&str])] = &[
("default",&["z80n",]),
("z80n",&["z80n",]),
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
