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
Domain{min:0,max:1,step:1,exact:true},
Domain{min:0,max:15,step:1,exact:true},
Domain{min:16,max:23,step:1,exact:true},
Domain{min:24,max:31,step:1,exact:true},
Domain{min:0,max:7,step:1,exact:true},
Domain{min:-2,max:8189,step:1,exact:true},
Domain{min:0,max:510,step:2,exact:true},
];
static OPERAND_NAMES:&[&[(&str,u64)]]=&[
&[],
&[("f",1),("w",0),],
&[("alusta",4),("bsr",15),("cpusta",6),("fsr0",1),("fsr1",9),("indf0",0),("indf1",8),("intsta",7),("pcl",2),("pclath",3),("t0sta",5),("tblptrh",14),("tblptrl",13),("tmr0h",12),("tmr0l",11),("wreg",10),],
&[("tblath",1),("tblatl",0),],
&[("0",0),("1",1),],
];
static COMMA_NAMES:&[&[&str]]=&[
&[],
&["w, ","f, ",],
&["INDF0, ","FSR0, ","PCL, ","PCLATH, ","ALUSTA, ","T0STA, ","CPUSTA, ","INTSTA, ","INDF1, ","FSR1, ","WREG, ","TMR0L, ","TMR0H, ","TBLPTRL, ","TBLPTRH, ","BSR, ",],
&["TBLATL, ","TBLATH, ",],
&["0, ","1, ",],
];
static REGISTER_NAMES_0:&[&str]=&["w","f",];
static REGISTER_NAMES_1:&[&str]=&["INDF0","FSR0","PCL","PCLATH","ALUSTA","T0STA","CPUSTA","INTSTA","INDF1","FSR1","WREG","TMR0L","TMR0H","TBLPTRL","TBLPTRH","BSR",];
static REGISTER_NAMES_2:&[&str]=&["TBLATL","TBLATH",];
static REGISTER_NAMES_3:&[&str]=&["0","1",];
static FEATURES_0:&[&str]=&["pic-pic17",];
static OPERANDS_0:&[Operand]=&[Operand{name:"p0_0",kind:"immediate",class:"k8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},];
static OPERANDS_1:&[Operand]=&[Operand{name:"p0",kind:"register",class:"sleigh-enumeration",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:1},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:1,domain_index:1},Operand{name:"p1_0_0",kind:"register",class:"f8reg",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:2},];
static OPERANDS_2:&[Operand]=&[Operand{name:"p0",kind:"register",class:"sleigh-enumeration",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:1},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:1,domain_index:1},Operand{name:"p1_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:16,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:3},];
static OPERANDS_3:&[Operand]=&[Operand{name:"p0",kind:"register",class:"sleigh-enumeration",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:1},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:1,domain_index:1},];
static OPERANDS_4:&[Operand]=&[Operand{name:"p0",kind:"register",class:"sleigh-enumeration",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:1},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:1,domain_index:1},Operand{name:"p1_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:24,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:4},];
static OPERANDS_5:&[Operand]=&[Operand{name:"p0",kind:"register",class:"sleigh-enumeration",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:1},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:1,domain_index:1},Operand{name:"p1_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},];
static OPERANDS_6:&[Operand]=&[Operand{name:"p0_0",kind:"immediate",class:"b3",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"p1_0_0",kind:"register",class:"f8reg",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:2},];
static OPERANDS_7:&[Operand]=&[Operand{name:"p0_0",kind:"immediate",class:"b3",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"p1_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:16,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:3},];
static OPERANDS_8:&[Operand]=&[Operand{name:"p0_0",kind:"immediate",class:"b3",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},];
static OPERANDS_9:&[Operand]=&[Operand{name:"p0_0",kind:"immediate",class:"b3",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"p1_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:24,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:4},];
static OPERANDS_10:&[Operand]=&[Operand{name:"p0_0",kind:"immediate",class:"b3",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:5},Operand{name:"p1_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},];
static OPERANDS_11:&[Operand]=&[Operand{name:"p0_1",kind:"address",class:"nLoc",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:-2,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:2,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:16,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:8},BitSlice{instruction:8,value:8,width:5},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:13,domain_index:6},];
static OPERANDS_12:&[Operand]=&[Operand{name:"p1_0_0",kind:"register",class:"f8reg",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:2},];
static OPERANDS_13:&[Operand]=&[Operand{name:"p1_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:16,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:3},];
static OPERANDS_14:&[Operand]=&[Operand{name:"p1_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:24,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:4},];
static OPERANDS_15:&[Operand]=&[Operand{name:"p1_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},];
static OPERANDS_16:&[Operand]=&[Operand{name:"p0_0_0",kind:"register",class:"f8reg",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:2},];
static OPERANDS_17:&[Operand]=&[Operand{name:"p0_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:16,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:3},];
static OPERANDS_18:&[Operand]=&[Operand{name:"p0_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:24,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:4},];
static OPERANDS_19:&[Operand]=&[Operand{name:"p0_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},];
static OPERANDS_20:&[Operand]=&[Operand{name:"p0_0",kind:"address",class:"k8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:2,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:9,pc_wrap_bits:17,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:7},];
static OPERANDS_21:&[Operand]=&[Operand{name:"p0_0_0",kind:"register",class:"f8reg",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:2},Operand{name:"p1_0_0",kind:"register",class:"p5reg",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:2},];
static OPERANDS_22:&[Operand]=&[Operand{name:"p0_0_0",kind:"register",class:"f8reg",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:2},Operand{name:"p1_0_0",kind:"immediate",class:"p5",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:16,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:3},];
static OPERANDS_23:&[Operand]=&[Operand{name:"p0_0_0",kind:"register",class:"f8reg",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:2},Operand{name:"p1_0_0",kind:"immediate",class:"p5",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:24,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:4},];
static OPERANDS_24:&[Operand]=&[Operand{name:"p0_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:16,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:3},Operand{name:"p1_0_0",kind:"register",class:"p5reg",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:2},];
static OPERANDS_25:&[Operand]=&[Operand{name:"p0_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:16,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:3},Operand{name:"p1_0_0",kind:"immediate",class:"p5",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:16,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:3},];
static OPERANDS_26:&[Operand]=&[Operand{name:"p0_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:16,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:3},Operand{name:"p1_0_0",kind:"immediate",class:"p5",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:24,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:4},];
static OPERANDS_27:&[Operand]=&[Operand{name:"p1_0_0",kind:"register",class:"p5reg",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:2},];
static OPERANDS_28:&[Operand]=&[Operand{name:"p1_0_0",kind:"immediate",class:"p5",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:16,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:3},];
static OPERANDS_29:&[Operand]=&[Operand{name:"p1_0_0",kind:"immediate",class:"p5",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:24,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:4},];
static OPERANDS_30:&[Operand]=&[Operand{name:"p0_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:24,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:4},Operand{name:"p1_0_0",kind:"register",class:"p5reg",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:2},];
static OPERANDS_31:&[Operand]=&[Operand{name:"p0_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:24,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:4},Operand{name:"p1_0_0",kind:"immediate",class:"p5",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:16,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:3},];
static OPERANDS_32:&[Operand]=&[Operand{name:"p0_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:24,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:4},Operand{name:"p1_0_0",kind:"immediate",class:"p5",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:24,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:4},];
static OPERANDS_33:&[Operand]=&[Operand{name:"p0_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},Operand{name:"p1_0_0",kind:"register",class:"p5reg",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:2},];
static OPERANDS_34:&[Operand]=&[Operand{name:"p0_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},Operand{name:"p1_0_0",kind:"immediate",class:"p5",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:16,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:3},];
static OPERANDS_35:&[Operand]=&[Operand{name:"p0_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},Operand{name:"p1_0_0",kind:"immediate",class:"p5",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:24,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:4},];
static OPERANDS_36:&[Operand]=&[Operand{name:"p0_0",kind:"immediate",class:"k8_l",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:4},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:4,domain_index:2},];
static OPERANDS_37:&[Operand]=&[Operand{name:"p0_0",kind:"immediate",class:"k8_h",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:4,value:0,width:4},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:4,domain_index:2},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:1},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:1,domain_index:1},];
static OPERANDS_38:&[Operand]=&[Operand{name:"p0_0_0",kind:"register",class:"p5reg",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:2},Operand{name:"p1_0_0",kind:"register",class:"f8reg",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:2},];
static OPERANDS_39:&[Operand]=&[Operand{name:"p0_0_0",kind:"register",class:"p5reg",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:2},Operand{name:"p1_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:16,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:3},];
static OPERANDS_40:&[Operand]=&[Operand{name:"p0_0_0",kind:"register",class:"p5reg",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:2},];
static OPERANDS_41:&[Operand]=&[Operand{name:"p0_0_0",kind:"register",class:"p5reg",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:2},Operand{name:"p1_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:24,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:4},];
static OPERANDS_42:&[Operand]=&[Operand{name:"p0_0_0",kind:"register",class:"p5reg",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:2},Operand{name:"p1_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},];
static OPERANDS_43:&[Operand]=&[Operand{name:"p0_0_0",kind:"immediate",class:"p5",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:16,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:3},Operand{name:"p1_0_0",kind:"register",class:"f8reg",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:2},];
static OPERANDS_44:&[Operand]=&[Operand{name:"p0_0_0",kind:"immediate",class:"p5",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:16,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:3},Operand{name:"p1_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:16,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:3},];
static OPERANDS_45:&[Operand]=&[Operand{name:"p0_0_0",kind:"immediate",class:"p5",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:16,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:3},];
static OPERANDS_46:&[Operand]=&[Operand{name:"p0_0_0",kind:"immediate",class:"p5",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:16,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:3},Operand{name:"p1_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:24,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:4},];
static OPERANDS_47:&[Operand]=&[Operand{name:"p0_0_0",kind:"immediate",class:"p5",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:16,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:3},Operand{name:"p1_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},];
static OPERANDS_48:&[Operand]=&[Operand{name:"p0_0_0",kind:"immediate",class:"p5",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:24,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:4},Operand{name:"p1_0_0",kind:"register",class:"f8reg",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:2},];
static OPERANDS_49:&[Operand]=&[Operand{name:"p0_0_0",kind:"immediate",class:"p5",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:24,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:4},Operand{name:"p1_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:16,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:3},];
static OPERANDS_50:&[Operand]=&[Operand{name:"p0_0_0",kind:"immediate",class:"p5",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:24,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:4},];
static OPERANDS_51:&[Operand]=&[Operand{name:"p0_0_0",kind:"immediate",class:"p5",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:24,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:4},Operand{name:"p1_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:24,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:4},];
static OPERANDS_52:&[Operand]=&[Operand{name:"p0_0_0",kind:"immediate",class:"p5",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:24,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:4},Operand{name:"p1_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},];
static OPERANDS_53:&[Operand]=&[Operand{name:"p0_0",kind:"register",class:"t",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:9,value:0,width:1},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:1,domain_index:1},Operand{name:"p1",kind:"register",class:"sleigh-enumeration",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:1},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[],name_index:4,comma_names:4,encoded_width:1,domain_index:1},Operand{name:"p3_0_0",kind:"register",class:"f8reg",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:2},];
static OPERANDS_54:&[Operand]=&[Operand{name:"p0_0",kind:"register",class:"t",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:9,value:0,width:1},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:1,domain_index:1},Operand{name:"p1",kind:"register",class:"sleigh-enumeration",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:1},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[],name_index:4,comma_names:4,encoded_width:1,domain_index:1},Operand{name:"p3_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:16,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:3},];
static OPERANDS_55:&[Operand]=&[Operand{name:"p0_0",kind:"register",class:"t",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:9,value:0,width:1},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:1,domain_index:1},Operand{name:"p1",kind:"register",class:"sleigh-enumeration",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:1},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[],name_index:4,comma_names:4,encoded_width:1,domain_index:1},];
static OPERANDS_56:&[Operand]=&[Operand{name:"p0_0",kind:"register",class:"t",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:9,value:0,width:1},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:1,domain_index:1},Operand{name:"p1",kind:"register",class:"sleigh-enumeration",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:1},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[],name_index:4,comma_names:4,encoded_width:1,domain_index:1},Operand{name:"p3_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:24,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:4},];
static OPERANDS_57:&[Operand]=&[Operand{name:"p0_0",kind:"register",class:"t",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:9,value:0,width:1},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:1,domain_index:1},Operand{name:"p1",kind:"register",class:"sleigh-enumeration",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:8,value:0,width:1},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[],name_index:4,comma_names:4,encoded_width:1,domain_index:1},Operand{name:"p3_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},];
static OPERANDS_58:&[Operand]=&[Operand{name:"p0_0",kind:"register",class:"t",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:9,value:0,width:1},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:1,domain_index:1},Operand{name:"p1_0_0",kind:"register",class:"f8reg",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:2},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:1},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:1,domain_index:1},];
static OPERANDS_59:&[Operand]=&[Operand{name:"p0_0",kind:"register",class:"t",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:9,value:0,width:1},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:1,domain_index:1},Operand{name:"p1_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:16,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:3},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:1},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:1,domain_index:1},];
static OPERANDS_60:&[Operand]=&[Operand{name:"p0_0",kind:"register",class:"t",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:9,value:0,width:1},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:1,domain_index:1},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:1},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:1,domain_index:1},];
static OPERANDS_61:&[Operand]=&[Operand{name:"p0_0",kind:"register",class:"t",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:9,value:0,width:1},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:1,domain_index:1},Operand{name:"p1_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:24,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:4},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:1},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:1,domain_index:1},];
static OPERANDS_62:&[Operand]=&[Operand{name:"p0_0",kind:"register",class:"t",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:9,value:0,width:1},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:1,domain_index:1},Operand{name:"p1_0_0",kind:"immediate",class:"f8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:1},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:1,domain_index:1},];
pub const ARCHITECTURE: &str = "pic17";
pub static ENCODINGS: &[Encoding] = &[
Encoding{id:"pic17_L300_1",mnemonic:"ADDLW",syntax:"ADDLW #{p0_0}",mask:&[0,255],value:&[0,177],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pic17_L310_1",mnemonic:"ADDWF",syntax:"ADDWF {p1_0_0}, {p0}",mask:&[240,254],value:&[0,14],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic17_L310_2",mnemonic:"ADDWF",syntax:"ADDWF {p1_0_0}, {p0}",mask:&[248,254],value:&[16,14],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic17_L310_3",mnemonic:"ADDWF",syntax:"ADDWF PRODL, {p0}",mask:&[255,254],value:&[24,14],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L310_4",mnemonic:"ADDWF",syntax:"ADDWF PRODH, {p0}",mask:&[255,254],value:&[25,14],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L310_5",mnemonic:"ADDWF",syntax:"ADDWF {p1_0_0}, {p0}",mask:&[248,254],value:&[24,14],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic17_L310_6",mnemonic:"ADDWF",syntax:"ADDWF {p1_0_0}, {p0}",mask:&[0,254],value:&[0,14],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic17_L310_7",mnemonic:"ADDWF",syntax:"ADDWF INDF0, {p0}",mask:&[255,254],value:&[0,14],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L310_8",mnemonic:"ADDWF",syntax:"ADDWF INDF1, {p0}",mask:&[255,254],value:&[8,14],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L310_9",mnemonic:"ADDWF",syntax:"ADDWF PC, {p0}",mask:&[255,254],value:&[2,14],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L320_1",mnemonic:"ADDWF",syntax:"ADDWF PC, f",mask:&[255,255],value:&[2,15],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L335_1",mnemonic:"ADDWFC",syntax:"ADDWFC {p1_0_0}, {p0}",mask:&[240,254],value:&[0,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic17_L335_2",mnemonic:"ADDWFC",syntax:"ADDWFC {p1_0_0}, {p0}",mask:&[248,254],value:&[16,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic17_L335_3",mnemonic:"ADDWFC",syntax:"ADDWFC PRODL, {p0}",mask:&[255,254],value:&[24,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L335_4",mnemonic:"ADDWFC",syntax:"ADDWFC PRODH, {p0}",mask:&[255,254],value:&[25,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L335_5",mnemonic:"ADDWFC",syntax:"ADDWFC {p1_0_0}, {p0}",mask:&[248,254],value:&[24,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic17_L335_6",mnemonic:"ADDWFC",syntax:"ADDWFC {p1_0_0}, {p0}",mask:&[0,254],value:&[0,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic17_L335_7",mnemonic:"ADDWFC",syntax:"ADDWFC INDF0, {p0}",mask:&[255,254],value:&[0,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L335_8",mnemonic:"ADDWFC",syntax:"ADDWFC INDF1, {p0}",mask:&[255,254],value:&[8,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L335_9",mnemonic:"ADDWFC",syntax:"ADDWFC PC, {p0}",mask:&[255,254],value:&[2,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L346_1",mnemonic:"ANDLW",syntax:"ANDLW #{p0_0}",mask:&[0,255],value:&[0,181],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pic17_L353_1",mnemonic:"ANDWF",syntax:"ANDWF {p1_0_0}, {p0}",mask:&[240,254],value:&[0,10],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic17_L353_2",mnemonic:"ANDWF",syntax:"ANDWF {p1_0_0}, {p0}",mask:&[248,254],value:&[16,10],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic17_L353_3",mnemonic:"ANDWF",syntax:"ANDWF PRODL, {p0}",mask:&[255,254],value:&[24,10],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L353_4",mnemonic:"ANDWF",syntax:"ANDWF PRODH, {p0}",mask:&[255,254],value:&[25,10],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L353_5",mnemonic:"ANDWF",syntax:"ANDWF {p1_0_0}, {p0}",mask:&[248,254],value:&[24,10],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic17_L353_6",mnemonic:"ANDWF",syntax:"ANDWF {p1_0_0}, {p0}",mask:&[0,254],value:&[0,10],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic17_L353_7",mnemonic:"ANDWF",syntax:"ANDWF INDF0, {p0}",mask:&[255,254],value:&[0,10],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L353_8",mnemonic:"ANDWF",syntax:"ANDWF INDF1, {p0}",mask:&[255,254],value:&[8,10],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L353_9",mnemonic:"ANDWF",syntax:"ANDWF PC, {p0}",mask:&[255,254],value:&[2,10],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L360_1",mnemonic:"BCF",syntax:"BCF {p1_0_0}, #{p0_0}",mask:&[240,248],value:&[0,136],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"pic17_L360_2",mnemonic:"BCF",syntax:"BCF {p1_0_0}, #{p0_0}",mask:&[248,248],value:&[16,136],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"pic17_L360_3",mnemonic:"BCF",syntax:"BCF PRODL, #{p0_0}",mask:&[255,248],value:&[24,136],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pic17_L360_4",mnemonic:"BCF",syntax:"BCF PRODH, #{p0_0}",mask:&[255,248],value:&[25,136],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pic17_L360_5",mnemonic:"BCF",syntax:"BCF {p1_0_0}, #{p0_0}",mask:&[248,248],value:&[24,136],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pic17_L360_6",mnemonic:"BCF",syntax:"BCF {p1_0_0}, #{p0_0}",mask:&[0,248],value:&[0,136],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"pic17_L360_7",mnemonic:"BCF",syntax:"BCF INDF0, #{p0_0}",mask:&[255,248],value:&[0,136],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pic17_L360_8",mnemonic:"BCF",syntax:"BCF INDF1, #{p0_0}",mask:&[255,248],value:&[8,136],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pic17_L360_9",mnemonic:"BCF",syntax:"BCF PC, #{p0_0}",mask:&[255,248],value:&[2,136],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pic17_L366_1",mnemonic:"BCF",syntax:"BCF ALUSTA, #0",mask:&[255,255],value:&[4,136],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L371_1",mnemonic:"BCF",syntax:"BCF ALUSTA, #1",mask:&[255,255],value:&[4,137],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L376_1",mnemonic:"BCF",syntax:"BCF ALUSTA, #2",mask:&[255,255],value:&[4,138],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L381_1",mnemonic:"BCF",syntax:"BCF ALUSTA, #3",mask:&[255,255],value:&[4,139],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L386_1",mnemonic:"BCF",syntax:"BCF ALUSTA, #4",mask:&[255,255],value:&[4,140],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L391_1",mnemonic:"BCF",syntax:"BCF ALUSTA, #5",mask:&[255,255],value:&[4,141],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L396_1",mnemonic:"BCF",syntax:"BCF ALUSTA, #6",mask:&[255,255],value:&[4,142],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L401_1",mnemonic:"BCF",syntax:"BCF ALUSTA, #7",mask:&[255,255],value:&[4,143],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L406_1",mnemonic:"BSF",syntax:"BSF {p1_0_0}, #{p0_0}",mask:&[240,248],value:&[0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"pic17_L406_2",mnemonic:"BSF",syntax:"BSF {p1_0_0}, #{p0_0}",mask:&[248,248],value:&[16,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"pic17_L406_3",mnemonic:"BSF",syntax:"BSF PRODL, #{p0_0}",mask:&[255,248],value:&[24,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pic17_L406_4",mnemonic:"BSF",syntax:"BSF PRODH, #{p0_0}",mask:&[255,248],value:&[25,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pic17_L406_5",mnemonic:"BSF",syntax:"BSF {p1_0_0}, #{p0_0}",mask:&[248,248],value:&[24,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pic17_L406_6",mnemonic:"BSF",syntax:"BSF {p1_0_0}, #{p0_0}",mask:&[0,248],value:&[0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"pic17_L406_7",mnemonic:"BSF",syntax:"BSF INDF0, #{p0_0}",mask:&[255,248],value:&[0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pic17_L406_8",mnemonic:"BSF",syntax:"BSF INDF1, #{p0_0}",mask:&[255,248],value:&[8,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pic17_L406_9",mnemonic:"BSF",syntax:"BSF PC, #{p0_0}",mask:&[255,248],value:&[2,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pic17_L412_1",mnemonic:"BSF",syntax:"BSF ALUSTA, #0",mask:&[255,255],value:&[4,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L417_1",mnemonic:"BSF",syntax:"BSF ALUSTA, #1",mask:&[255,255],value:&[4,129],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L422_1",mnemonic:"BSF",syntax:"BSF ALUSTA, #2",mask:&[255,255],value:&[4,130],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L427_1",mnemonic:"BSF",syntax:"BSF ALUSTA, #3",mask:&[255,255],value:&[4,131],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L432_1",mnemonic:"BSF",syntax:"BSF ALUSTA, #4",mask:&[255,255],value:&[4,132],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L437_1",mnemonic:"BSF",syntax:"BSF ALUSTA, #5",mask:&[255,255],value:&[4,133],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L442_1",mnemonic:"BSF",syntax:"BSF ALUSTA, #6",mask:&[255,255],value:&[4,134],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L447_1",mnemonic:"BSF",syntax:"BSF ALUSTA, #7",mask:&[255,255],value:&[4,135],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L452_1",mnemonic:"BTFSC",syntax:"BTFSC {p1_0_0}, #{p0_0}",mask:&[240,248],value:&[0,152],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"pic17_L452_2",mnemonic:"BTFSC",syntax:"BTFSC {p1_0_0}, #{p0_0}",mask:&[248,248],value:&[16,152],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"pic17_L452_3",mnemonic:"BTFSC",syntax:"BTFSC PRODL, #{p0_0}",mask:&[255,248],value:&[24,152],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pic17_L452_4",mnemonic:"BTFSC",syntax:"BTFSC PRODH, #{p0_0}",mask:&[255,248],value:&[25,152],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pic17_L452_5",mnemonic:"BTFSC",syntax:"BTFSC {p1_0_0}, #{p0_0}",mask:&[248,248],value:&[24,152],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pic17_L452_6",mnemonic:"BTFSC",syntax:"BTFSC {p1_0_0}, #{p0_0}",mask:&[0,248],value:&[0,152],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"pic17_L452_7",mnemonic:"BTFSC",syntax:"BTFSC INDF0, #{p0_0}",mask:&[255,248],value:&[0,152],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pic17_L452_8",mnemonic:"BTFSC",syntax:"BTFSC INDF1, #{p0_0}",mask:&[255,248],value:&[8,152],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pic17_L452_9",mnemonic:"BTFSC",syntax:"BTFSC PC, #{p0_0}",mask:&[255,248],value:&[2,152],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pic17_L459_1",mnemonic:"BTFSC",syntax:"BTFSC ALUSTA, #0",mask:&[255,255],value:&[4,152],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L464_1",mnemonic:"BTFSC",syntax:"BTFSC ALUSTA, #1",mask:&[255,255],value:&[4,153],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L469_1",mnemonic:"BTFSC",syntax:"BTFSC ALUSTA, #2",mask:&[255,255],value:&[4,154],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L474_1",mnemonic:"BTFSC",syntax:"BTFSC ALUSTA, #3",mask:&[255,255],value:&[4,155],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L479_1",mnemonic:"BTFSS",syntax:"BTFSS {p1_0_0}, #{p0_0}",mask:&[240,248],value:&[0,144],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"pic17_L479_2",mnemonic:"BTFSS",syntax:"BTFSS {p1_0_0}, #{p0_0}",mask:&[248,248],value:&[16,144],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"pic17_L479_3",mnemonic:"BTFSS",syntax:"BTFSS PRODL, #{p0_0}",mask:&[255,248],value:&[24,144],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pic17_L479_4",mnemonic:"BTFSS",syntax:"BTFSS PRODH, #{p0_0}",mask:&[255,248],value:&[25,144],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pic17_L479_5",mnemonic:"BTFSS",syntax:"BTFSS {p1_0_0}, #{p0_0}",mask:&[248,248],value:&[24,144],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pic17_L479_6",mnemonic:"BTFSS",syntax:"BTFSS {p1_0_0}, #{p0_0}",mask:&[0,248],value:&[0,144],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"pic17_L479_7",mnemonic:"BTFSS",syntax:"BTFSS INDF0, #{p0_0}",mask:&[255,248],value:&[0,144],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pic17_L479_8",mnemonic:"BTFSS",syntax:"BTFSS INDF1, #{p0_0}",mask:&[255,248],value:&[8,144],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pic17_L479_9",mnemonic:"BTFSS",syntax:"BTFSS PC, #{p0_0}",mask:&[255,248],value:&[2,144],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pic17_L486_1",mnemonic:"BTFSS",syntax:"BTFSS ALUSTA, #0",mask:&[255,255],value:&[4,144],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L491_1",mnemonic:"BTFSS",syntax:"BTFSS ALUSTA, #1",mask:&[255,255],value:&[4,145],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L496_1",mnemonic:"BTFSS",syntax:"BTFSS ALUSTA, #2",mask:&[255,255],value:&[4,146],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L501_1",mnemonic:"BTFSS",syntax:"BTFSS ALUSTA, #3",mask:&[255,255],value:&[4,147],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L506_1",mnemonic:"BTG",syntax:"BTG {p1_0_0}, #{p0_0}",mask:&[240,248],value:&[0,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"pic17_L506_2",mnemonic:"BTG",syntax:"BTG {p1_0_0}, #{p0_0}",mask:&[248,248],value:&[16,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"pic17_L506_3",mnemonic:"BTG",syntax:"BTG PRODL, #{p0_0}",mask:&[255,248],value:&[24,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pic17_L506_4",mnemonic:"BTG",syntax:"BTG PRODH, #{p0_0}",mask:&[255,248],value:&[25,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pic17_L506_5",mnemonic:"BTG",syntax:"BTG {p1_0_0}, #{p0_0}",mask:&[248,248],value:&[24,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pic17_L506_6",mnemonic:"BTG",syntax:"BTG {p1_0_0}, #{p0_0}",mask:&[0,248],value:&[0,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"pic17_L506_7",mnemonic:"BTG",syntax:"BTG INDF0, #{p0_0}",mask:&[255,248],value:&[0,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pic17_L506_8",mnemonic:"BTG",syntax:"BTG INDF1, #{p0_0}",mask:&[255,248],value:&[8,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pic17_L506_9",mnemonic:"BTG",syntax:"BTG PC, #{p0_0}",mask:&[255,248],value:&[2,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pic17_L513_1",mnemonic:"CALL",syntax:"CALL {p0_1}",mask:&[0,224],value:&[0,224],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_11,constraints:&[],},
Encoding{id:"pic17_L522_1",mnemonic:"CLRF",syntax:"CLRF {p1_0_0}, 0",mask:&[240,255],value:&[0,40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_12,constraints:&[],},
Encoding{id:"pic17_L522_2",mnemonic:"CLRF",syntax:"CLRF {p1_0_0}, 0",mask:&[248,255],value:&[16,40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_13,constraints:&[],},
Encoding{id:"pic17_L522_3",mnemonic:"CLRF",syntax:"CLRF PRODL, 0",mask:&[255,255],value:&[24,40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L522_4",mnemonic:"CLRF",syntax:"CLRF PRODH, 0",mask:&[255,255],value:&[25,40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L522_5",mnemonic:"CLRF",syntax:"CLRF {p1_0_0}, 0",mask:&[248,255],value:&[24,40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"pic17_L522_6",mnemonic:"CLRF",syntax:"CLRF {p1_0_0}, 0",mask:&[0,255],value:&[0,40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"pic17_L522_7",mnemonic:"CLRF",syntax:"CLRF INDF0, 0",mask:&[255,255],value:&[0,40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L522_8",mnemonic:"CLRF",syntax:"CLRF INDF1, 0",mask:&[255,255],value:&[8,40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L528_1",mnemonic:"CLRF",syntax:"CLRF {p1_0_0}, 1",mask:&[240,255],value:&[0,41],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_12,constraints:&[],},
Encoding{id:"pic17_L528_2",mnemonic:"CLRF",syntax:"CLRF {p1_0_0}, 1",mask:&[248,255],value:&[16,41],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_13,constraints:&[],},
Encoding{id:"pic17_L528_3",mnemonic:"CLRF",syntax:"CLRF PRODL, 1",mask:&[255,255],value:&[24,41],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L528_4",mnemonic:"CLRF",syntax:"CLRF PRODH, 1",mask:&[255,255],value:&[25,41],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L528_5",mnemonic:"CLRF",syntax:"CLRF {p1_0_0}, 1",mask:&[248,255],value:&[24,41],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"pic17_L528_6",mnemonic:"CLRF",syntax:"CLRF {p1_0_0}, 1",mask:&[0,255],value:&[0,41],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"pic17_L528_7",mnemonic:"CLRF",syntax:"CLRF INDF0, 1",mask:&[255,255],value:&[0,41],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L528_8",mnemonic:"CLRF",syntax:"CLRF INDF1, 1",mask:&[255,255],value:&[8,41],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L533_1",mnemonic:"CLRF",syntax:"CLRF ALUSTA, 0",mask:&[255,255],value:&[4,40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L544_1",mnemonic:"CLRF",syntax:"CLRF ALUSTA, 1",mask:&[255,255],value:&[4,41],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L554_1",mnemonic:"CLRWDT",syntax:"CLRWDT",mask:&[255,255],value:&[4,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L559_1",mnemonic:"COMF",syntax:"COMF {p1_0_0}, {p0}",mask:&[240,254],value:&[0,18],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic17_L559_2",mnemonic:"COMF",syntax:"COMF {p1_0_0}, {p0}",mask:&[248,254],value:&[16,18],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic17_L559_3",mnemonic:"COMF",syntax:"COMF PRODL, {p0}",mask:&[255,254],value:&[24,18],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L559_4",mnemonic:"COMF",syntax:"COMF PRODH, {p0}",mask:&[255,254],value:&[25,18],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L559_5",mnemonic:"COMF",syntax:"COMF {p1_0_0}, {p0}",mask:&[248,254],value:&[24,18],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic17_L559_6",mnemonic:"COMF",syntax:"COMF {p1_0_0}, {p0}",mask:&[0,254],value:&[0,18],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic17_L559_7",mnemonic:"COMF",syntax:"COMF INDF0, {p0}",mask:&[255,254],value:&[0,18],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L559_8",mnemonic:"COMF",syntax:"COMF INDF1, {p0}",mask:&[255,254],value:&[8,18],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L559_9",mnemonic:"COMF",syntax:"COMF PC, {p0}",mask:&[255,254],value:&[2,18],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L566_1",mnemonic:"CPFSEQ",syntax:"CPFSEQ {p0_0_0}",mask:&[240,255],value:&[0,49],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_16,constraints:&[],},
Encoding{id:"pic17_L566_2",mnemonic:"CPFSEQ",syntax:"CPFSEQ {p0_0_0}",mask:&[248,255],value:&[16,49],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_17,constraints:&[],},
Encoding{id:"pic17_L566_3",mnemonic:"CPFSEQ",syntax:"CPFSEQ PRODL",mask:&[255,255],value:&[24,49],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L566_4",mnemonic:"CPFSEQ",syntax:"CPFSEQ PRODH",mask:&[255,255],value:&[25,49],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L566_5",mnemonic:"CPFSEQ",syntax:"CPFSEQ {p0_0_0}",mask:&[248,255],value:&[24,49],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_18,constraints:&[],},
Encoding{id:"pic17_L566_6",mnemonic:"CPFSEQ",syntax:"CPFSEQ {p0_0_0}",mask:&[0,255],value:&[0,49],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_19,constraints:&[],},
Encoding{id:"pic17_L566_7",mnemonic:"CPFSEQ",syntax:"CPFSEQ INDF0",mask:&[255,255],value:&[0,49],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L566_8",mnemonic:"CPFSEQ",syntax:"CPFSEQ INDF1",mask:&[255,255],value:&[8,49],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L566_9",mnemonic:"CPFSEQ",syntax:"CPFSEQ PC",mask:&[255,255],value:&[2,49],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L571_1",mnemonic:"CPFSGT",syntax:"CPFSGT {p0_0_0}",mask:&[240,255],value:&[0,50],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_16,constraints:&[],},
Encoding{id:"pic17_L571_2",mnemonic:"CPFSGT",syntax:"CPFSGT {p0_0_0}",mask:&[248,255],value:&[16,50],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_17,constraints:&[],},
Encoding{id:"pic17_L571_3",mnemonic:"CPFSGT",syntax:"CPFSGT PRODL",mask:&[255,255],value:&[24,50],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L571_4",mnemonic:"CPFSGT",syntax:"CPFSGT PRODH",mask:&[255,255],value:&[25,50],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L571_5",mnemonic:"CPFSGT",syntax:"CPFSGT {p0_0_0}",mask:&[248,255],value:&[24,50],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_18,constraints:&[],},
Encoding{id:"pic17_L571_6",mnemonic:"CPFSGT",syntax:"CPFSGT {p0_0_0}",mask:&[0,255],value:&[0,50],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_19,constraints:&[],},
Encoding{id:"pic17_L571_7",mnemonic:"CPFSGT",syntax:"CPFSGT INDF0",mask:&[255,255],value:&[0,50],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L571_8",mnemonic:"CPFSGT",syntax:"CPFSGT INDF1",mask:&[255,255],value:&[8,50],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L571_9",mnemonic:"CPFSGT",syntax:"CPFSGT PC",mask:&[255,255],value:&[2,50],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L576_1",mnemonic:"CPFSLT",syntax:"CPFSLT {p0_0_0}",mask:&[240,255],value:&[0,48],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_16,constraints:&[],},
Encoding{id:"pic17_L576_2",mnemonic:"CPFSLT",syntax:"CPFSLT {p0_0_0}",mask:&[248,255],value:&[16,48],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_17,constraints:&[],},
Encoding{id:"pic17_L576_3",mnemonic:"CPFSLT",syntax:"CPFSLT PRODL",mask:&[255,255],value:&[24,48],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L576_4",mnemonic:"CPFSLT",syntax:"CPFSLT PRODH",mask:&[255,255],value:&[25,48],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L576_5",mnemonic:"CPFSLT",syntax:"CPFSLT {p0_0_0}",mask:&[248,255],value:&[24,48],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_18,constraints:&[],},
Encoding{id:"pic17_L576_6",mnemonic:"CPFSLT",syntax:"CPFSLT {p0_0_0}",mask:&[0,255],value:&[0,48],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_19,constraints:&[],},
Encoding{id:"pic17_L576_7",mnemonic:"CPFSLT",syntax:"CPFSLT INDF0",mask:&[255,255],value:&[0,48],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L576_8",mnemonic:"CPFSLT",syntax:"CPFSLT INDF1",mask:&[255,255],value:&[8,48],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L576_9",mnemonic:"CPFSLT",syntax:"CPFSLT PC",mask:&[255,255],value:&[2,48],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L581_1",mnemonic:"DAW",syntax:"DAW {p1_0_0}, 0",mask:&[240,255],value:&[0,46],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_12,constraints:&[],},
Encoding{id:"pic17_L581_2",mnemonic:"DAW",syntax:"DAW {p1_0_0}, 0",mask:&[248,255],value:&[16,46],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_13,constraints:&[],},
Encoding{id:"pic17_L581_3",mnemonic:"DAW",syntax:"DAW PRODL, 0",mask:&[255,255],value:&[24,46],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L581_4",mnemonic:"DAW",syntax:"DAW PRODH, 0",mask:&[255,255],value:&[25,46],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L581_5",mnemonic:"DAW",syntax:"DAW {p1_0_0}, 0",mask:&[248,255],value:&[24,46],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"pic17_L581_6",mnemonic:"DAW",syntax:"DAW {p1_0_0}, 0",mask:&[0,255],value:&[0,46],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"pic17_L581_7",mnemonic:"DAW",syntax:"DAW INDF0, 0",mask:&[255,255],value:&[0,46],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L581_8",mnemonic:"DAW",syntax:"DAW INDF1, 0",mask:&[255,255],value:&[8,46],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L588_1",mnemonic:"DAW",syntax:"DAW {p1_0_0}, 1",mask:&[240,255],value:&[0,47],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_12,constraints:&[],},
Encoding{id:"pic17_L588_2",mnemonic:"DAW",syntax:"DAW {p1_0_0}, 1",mask:&[248,255],value:&[16,47],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_13,constraints:&[],},
Encoding{id:"pic17_L588_3",mnemonic:"DAW",syntax:"DAW PRODL, 1",mask:&[255,255],value:&[24,47],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L588_4",mnemonic:"DAW",syntax:"DAW PRODH, 1",mask:&[255,255],value:&[25,47],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L588_5",mnemonic:"DAW",syntax:"DAW {p1_0_0}, 1",mask:&[248,255],value:&[24,47],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"pic17_L588_6",mnemonic:"DAW",syntax:"DAW {p1_0_0}, 1",mask:&[0,255],value:&[0,47],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"pic17_L588_7",mnemonic:"DAW",syntax:"DAW INDF0, 1",mask:&[255,255],value:&[0,47],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L588_8",mnemonic:"DAW",syntax:"DAW INDF1, 1",mask:&[255,255],value:&[8,47],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L595_1",mnemonic:"DECF",syntax:"DECF {p1_0_0}, {p0}",mask:&[240,254],value:&[0,6],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic17_L595_2",mnemonic:"DECF",syntax:"DECF {p1_0_0}, {p0}",mask:&[248,254],value:&[16,6],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic17_L595_3",mnemonic:"DECF",syntax:"DECF PRODL, {p0}",mask:&[255,254],value:&[24,6],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L595_4",mnemonic:"DECF",syntax:"DECF PRODH, {p0}",mask:&[255,254],value:&[25,6],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L595_5",mnemonic:"DECF",syntax:"DECF {p1_0_0}, {p0}",mask:&[248,254],value:&[24,6],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic17_L595_6",mnemonic:"DECF",syntax:"DECF {p1_0_0}, {p0}",mask:&[0,254],value:&[0,6],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic17_L595_7",mnemonic:"DECF",syntax:"DECF INDF0, {p0}",mask:&[255,254],value:&[0,6],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L595_8",mnemonic:"DECF",syntax:"DECF INDF1, {p0}",mask:&[255,254],value:&[8,6],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L595_9",mnemonic:"DECF",syntax:"DECF PC, {p0}",mask:&[255,254],value:&[2,6],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L604_1",mnemonic:"DECFSZ",syntax:"DECFSZ {p1_0_0}, {p0}",mask:&[240,254],value:&[0,22],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic17_L604_2",mnemonic:"DECFSZ",syntax:"DECFSZ {p1_0_0}, {p0}",mask:&[248,254],value:&[16,22],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic17_L604_3",mnemonic:"DECFSZ",syntax:"DECFSZ PRODL, {p0}",mask:&[255,254],value:&[24,22],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L604_4",mnemonic:"DECFSZ",syntax:"DECFSZ PRODH, {p0}",mask:&[255,254],value:&[25,22],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L604_5",mnemonic:"DECFSZ",syntax:"DECFSZ {p1_0_0}, {p0}",mask:&[248,254],value:&[24,22],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic17_L604_6",mnemonic:"DECFSZ",syntax:"DECFSZ {p1_0_0}, {p0}",mask:&[0,254],value:&[0,22],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic17_L604_7",mnemonic:"DECFSZ",syntax:"DECFSZ INDF0, {p0}",mask:&[255,254],value:&[0,22],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L604_8",mnemonic:"DECFSZ",syntax:"DECFSZ INDF1, {p0}",mask:&[255,254],value:&[8,22],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L604_9",mnemonic:"DECFSZ",syntax:"DECFSZ PC, {p0}",mask:&[255,254],value:&[2,22],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L611_1",mnemonic:"DCFSNZ",syntax:"DCFSNZ {p1_0_0}, {p0}",mask:&[240,254],value:&[0,38],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic17_L611_2",mnemonic:"DCFSNZ",syntax:"DCFSNZ {p1_0_0}, {p0}",mask:&[248,254],value:&[16,38],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic17_L611_3",mnemonic:"DCFSNZ",syntax:"DCFSNZ PRODL, {p0}",mask:&[255,254],value:&[24,38],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L611_4",mnemonic:"DCFSNZ",syntax:"DCFSNZ PRODH, {p0}",mask:&[255,254],value:&[25,38],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L611_5",mnemonic:"DCFSNZ",syntax:"DCFSNZ {p1_0_0}, {p0}",mask:&[248,254],value:&[24,38],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic17_L611_6",mnemonic:"DCFSNZ",syntax:"DCFSNZ {p1_0_0}, {p0}",mask:&[0,254],value:&[0,38],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic17_L611_7",mnemonic:"DCFSNZ",syntax:"DCFSNZ INDF0, {p0}",mask:&[255,254],value:&[0,38],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L611_8",mnemonic:"DCFSNZ",syntax:"DCFSNZ INDF1, {p0}",mask:&[255,254],value:&[8,38],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L611_9",mnemonic:"DCFSNZ",syntax:"DCFSNZ PC, {p0}",mask:&[255,254],value:&[2,38],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L618_1",mnemonic:"GOTO",syntax:"GOTO {p0_1}",mask:&[0,224],value:&[0,192],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_11,constraints:&[],},
Encoding{id:"pic17_L623_1",mnemonic:"INCF",syntax:"INCF {p1_0_0}, {p0}",mask:&[240,254],value:&[0,20],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic17_L623_2",mnemonic:"INCF",syntax:"INCF {p1_0_0}, {p0}",mask:&[248,254],value:&[16,20],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic17_L623_3",mnemonic:"INCF",syntax:"INCF PRODL, {p0}",mask:&[255,254],value:&[24,20],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L623_4",mnemonic:"INCF",syntax:"INCF PRODH, {p0}",mask:&[255,254],value:&[25,20],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L623_5",mnemonic:"INCF",syntax:"INCF {p1_0_0}, {p0}",mask:&[248,254],value:&[24,20],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic17_L623_6",mnemonic:"INCF",syntax:"INCF {p1_0_0}, {p0}",mask:&[0,254],value:&[0,20],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic17_L623_7",mnemonic:"INCF",syntax:"INCF INDF0, {p0}",mask:&[255,254],value:&[0,20],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L623_8",mnemonic:"INCF",syntax:"INCF INDF1, {p0}",mask:&[255,254],value:&[8,20],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L623_9",mnemonic:"INCF",syntax:"INCF PC, {p0}",mask:&[255,254],value:&[2,20],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L632_1",mnemonic:"INCFSZ",syntax:"INCFSZ {p1_0_0}, {p0}",mask:&[240,254],value:&[0,30],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic17_L632_2",mnemonic:"INCFSZ",syntax:"INCFSZ {p1_0_0}, {p0}",mask:&[248,254],value:&[16,30],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic17_L632_3",mnemonic:"INCFSZ",syntax:"INCFSZ PRODL, {p0}",mask:&[255,254],value:&[24,30],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L632_4",mnemonic:"INCFSZ",syntax:"INCFSZ PRODH, {p0}",mask:&[255,254],value:&[25,30],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L632_5",mnemonic:"INCFSZ",syntax:"INCFSZ {p1_0_0}, {p0}",mask:&[248,254],value:&[24,30],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic17_L632_6",mnemonic:"INCFSZ",syntax:"INCFSZ {p1_0_0}, {p0}",mask:&[0,254],value:&[0,30],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic17_L632_7",mnemonic:"INCFSZ",syntax:"INCFSZ INDF0, {p0}",mask:&[255,254],value:&[0,30],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L632_8",mnemonic:"INCFSZ",syntax:"INCFSZ INDF1, {p0}",mask:&[255,254],value:&[8,30],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L632_9",mnemonic:"INCFSZ",syntax:"INCFSZ PC, {p0}",mask:&[255,254],value:&[2,30],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L639_1",mnemonic:"INFSNZ",syntax:"INFSNZ {p1_0_0}, {p0}",mask:&[240,254],value:&[0,36],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic17_L639_2",mnemonic:"INFSNZ",syntax:"INFSNZ {p1_0_0}, {p0}",mask:&[248,254],value:&[16,36],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic17_L639_3",mnemonic:"INFSNZ",syntax:"INFSNZ PRODL, {p0}",mask:&[255,254],value:&[24,36],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L639_4",mnemonic:"INFSNZ",syntax:"INFSNZ PRODH, {p0}",mask:&[255,254],value:&[25,36],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L639_5",mnemonic:"INFSNZ",syntax:"INFSNZ {p1_0_0}, {p0}",mask:&[248,254],value:&[24,36],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic17_L639_6",mnemonic:"INFSNZ",syntax:"INFSNZ {p1_0_0}, {p0}",mask:&[0,254],value:&[0,36],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic17_L639_7",mnemonic:"INFSNZ",syntax:"INFSNZ INDF0, {p0}",mask:&[255,254],value:&[0,36],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L639_8",mnemonic:"INFSNZ",syntax:"INFSNZ INDF1, {p0}",mask:&[255,254],value:&[8,36],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L639_9",mnemonic:"INFSNZ",syntax:"INFSNZ PC, {p0}",mask:&[255,254],value:&[2,36],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L646_1",mnemonic:"IORLW",syntax:"IORLW #{p0_0}",mask:&[0,255],value:&[0,179],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pic17_L653_1",mnemonic:"IORWF",syntax:"IORWF {p1_0_0}, {p0}",mask:&[240,254],value:&[0,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic17_L653_2",mnemonic:"IORWF",syntax:"IORWF {p1_0_0}, {p0}",mask:&[248,254],value:&[16,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic17_L653_3",mnemonic:"IORWF",syntax:"IORWF PRODL, {p0}",mask:&[255,254],value:&[24,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L653_4",mnemonic:"IORWF",syntax:"IORWF PRODH, {p0}",mask:&[255,254],value:&[25,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L653_5",mnemonic:"IORWF",syntax:"IORWF {p1_0_0}, {p0}",mask:&[248,254],value:&[24,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic17_L653_6",mnemonic:"IORWF",syntax:"IORWF {p1_0_0}, {p0}",mask:&[0,254],value:&[0,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic17_L653_7",mnemonic:"IORWF",syntax:"IORWF INDF0, {p0}",mask:&[255,254],value:&[0,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L653_8",mnemonic:"IORWF",syntax:"IORWF INDF1, {p0}",mask:&[255,254],value:&[8,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L653_9",mnemonic:"IORWF",syntax:"IORWF PC, {p0}",mask:&[255,254],value:&[2,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L660_1",mnemonic:"LCALL",syntax:"LCALL {p0_0}",mask:&[0,255],value:&[0,183],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_20,constraints:&[],},
Encoding{id:"pic17_L666_1",mnemonic:"MOVFP",syntax:"MOVFP {p0_0_0}, {p1_0_0}",mask:&[240,240],value:&[0,96],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_21,constraints:&[],},
Encoding{id:"pic17_L666_2",mnemonic:"MOVFP",syntax:"MOVFP {p0_0_0}, {p1_0_0}",mask:&[240,248],value:&[0,112],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_22,constraints:&[],},
Encoding{id:"pic17_L666_3",mnemonic:"MOVFP",syntax:"MOVFP {p0_0_0}, PRODL",mask:&[240,255],value:&[0,120],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_16,constraints:&[],},
Encoding{id:"pic17_L666_4",mnemonic:"MOVFP",syntax:"MOVFP {p0_0_0}, PRODH",mask:&[240,255],value:&[0,121],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_16,constraints:&[],},
Encoding{id:"pic17_L666_5",mnemonic:"MOVFP",syntax:"MOVFP {p0_0_0}, {p1_0_0}",mask:&[240,248],value:&[0,120],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_23,constraints:&[],},
Encoding{id:"pic17_L666_6",mnemonic:"MOVFP",syntax:"MOVFP {p0_0_0}, INDF0",mask:&[240,255],value:&[0,96],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_16,constraints:&[],},
Encoding{id:"pic17_L666_7",mnemonic:"MOVFP",syntax:"MOVFP {p0_0_0}, INDF1",mask:&[240,255],value:&[0,104],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_16,constraints:&[],},
Encoding{id:"pic17_L666_8",mnemonic:"MOVFP",syntax:"MOVFP {p0_0_0}, {p1_0_0}",mask:&[248,240],value:&[16,96],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_24,constraints:&[],},
Encoding{id:"pic17_L666_9",mnemonic:"MOVFP",syntax:"MOVFP {p0_0_0}, {p1_0_0}",mask:&[248,248],value:&[16,112],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_25,constraints:&[],},
Encoding{id:"pic17_L666_10",mnemonic:"MOVFP",syntax:"MOVFP {p0_0_0}, PRODL",mask:&[248,255],value:&[16,120],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_17,constraints:&[],},
Encoding{id:"pic17_L666_11",mnemonic:"MOVFP",syntax:"MOVFP {p0_0_0}, PRODH",mask:&[248,255],value:&[16,121],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_17,constraints:&[],},
Encoding{id:"pic17_L666_12",mnemonic:"MOVFP",syntax:"MOVFP {p0_0_0}, {p1_0_0}",mask:&[248,248],value:&[16,120],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_26,constraints:&[],},
Encoding{id:"pic17_L666_13",mnemonic:"MOVFP",syntax:"MOVFP {p0_0_0}, INDF0",mask:&[248,255],value:&[16,96],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_17,constraints:&[],},
Encoding{id:"pic17_L666_14",mnemonic:"MOVFP",syntax:"MOVFP {p0_0_0}, INDF1",mask:&[248,255],value:&[16,104],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_17,constraints:&[],},
Encoding{id:"pic17_L666_15",mnemonic:"MOVFP",syntax:"MOVFP PRODL, {p1_0_0}",mask:&[255,240],value:&[24,96],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_27,constraints:&[],},
Encoding{id:"pic17_L666_16",mnemonic:"MOVFP",syntax:"MOVFP PRODL, {p1_0_0}",mask:&[255,248],value:&[24,112],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_28,constraints:&[],},
Encoding{id:"pic17_L666_17",mnemonic:"MOVFP",syntax:"MOVFP PRODL, PRODL",mask:&[255,255],value:&[24,120],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L666_18",mnemonic:"MOVFP",syntax:"MOVFP PRODL, PRODH",mask:&[255,255],value:&[24,121],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L666_19",mnemonic:"MOVFP",syntax:"MOVFP PRODL, {p1_0_0}",mask:&[255,248],value:&[24,120],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_29,constraints:&[],},
Encoding{id:"pic17_L666_20",mnemonic:"MOVFP",syntax:"MOVFP PRODL, INDF0",mask:&[255,255],value:&[24,96],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L666_21",mnemonic:"MOVFP",syntax:"MOVFP PRODL, INDF1",mask:&[255,255],value:&[24,104],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L666_22",mnemonic:"MOVFP",syntax:"MOVFP PRODH, {p1_0_0}",mask:&[255,240],value:&[25,96],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_27,constraints:&[],},
Encoding{id:"pic17_L666_23",mnemonic:"MOVFP",syntax:"MOVFP PRODH, {p1_0_0}",mask:&[255,248],value:&[25,112],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_28,constraints:&[],},
Encoding{id:"pic17_L666_24",mnemonic:"MOVFP",syntax:"MOVFP PRODH, PRODL",mask:&[255,255],value:&[25,120],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L666_25",mnemonic:"MOVFP",syntax:"MOVFP PRODH, PRODH",mask:&[255,255],value:&[25,121],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L666_26",mnemonic:"MOVFP",syntax:"MOVFP PRODH, {p1_0_0}",mask:&[255,248],value:&[25,120],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_29,constraints:&[],},
Encoding{id:"pic17_L666_27",mnemonic:"MOVFP",syntax:"MOVFP PRODH, INDF0",mask:&[255,255],value:&[25,96],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L666_28",mnemonic:"MOVFP",syntax:"MOVFP PRODH, INDF1",mask:&[255,255],value:&[25,104],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L666_29",mnemonic:"MOVFP",syntax:"MOVFP {p0_0_0}, {p1_0_0}",mask:&[248,240],value:&[24,96],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_30,constraints:&[],},
Encoding{id:"pic17_L666_30",mnemonic:"MOVFP",syntax:"MOVFP {p0_0_0}, {p1_0_0}",mask:&[248,248],value:&[24,112],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_31,constraints:&[],},
Encoding{id:"pic17_L666_31",mnemonic:"MOVFP",syntax:"MOVFP {p0_0_0}, PRODL",mask:&[248,255],value:&[24,120],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_18,constraints:&[],},
Encoding{id:"pic17_L666_32",mnemonic:"MOVFP",syntax:"MOVFP {p0_0_0}, PRODH",mask:&[248,255],value:&[24,121],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_18,constraints:&[],},
Encoding{id:"pic17_L666_33",mnemonic:"MOVFP",syntax:"MOVFP {p0_0_0}, {p1_0_0}",mask:&[248,248],value:&[24,120],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_32,constraints:&[],},
Encoding{id:"pic17_L666_34",mnemonic:"MOVFP",syntax:"MOVFP {p0_0_0}, INDF0",mask:&[248,255],value:&[24,96],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_18,constraints:&[],},
Encoding{id:"pic17_L666_35",mnemonic:"MOVFP",syntax:"MOVFP {p0_0_0}, INDF1",mask:&[248,255],value:&[24,104],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_18,constraints:&[],},
Encoding{id:"pic17_L666_36",mnemonic:"MOVFP",syntax:"MOVFP {p0_0_0}, {p1_0_0}",mask:&[0,240],value:&[0,96],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_33,constraints:&[],},
Encoding{id:"pic17_L666_37",mnemonic:"MOVFP",syntax:"MOVFP {p0_0_0}, {p1_0_0}",mask:&[0,248],value:&[0,112],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_34,constraints:&[],},
Encoding{id:"pic17_L666_38",mnemonic:"MOVFP",syntax:"MOVFP {p0_0_0}, PRODL",mask:&[0,255],value:&[0,120],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_19,constraints:&[],},
Encoding{id:"pic17_L666_39",mnemonic:"MOVFP",syntax:"MOVFP {p0_0_0}, PRODH",mask:&[0,255],value:&[0,121],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_19,constraints:&[],},
Encoding{id:"pic17_L666_40",mnemonic:"MOVFP",syntax:"MOVFP {p0_0_0}, {p1_0_0}",mask:&[0,248],value:&[0,120],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_35,constraints:&[],},
Encoding{id:"pic17_L666_41",mnemonic:"MOVFP",syntax:"MOVFP {p0_0_0}, INDF0",mask:&[0,255],value:&[0,96],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_19,constraints:&[],},
Encoding{id:"pic17_L666_42",mnemonic:"MOVFP",syntax:"MOVFP {p0_0_0}, INDF1",mask:&[0,255],value:&[0,104],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_19,constraints:&[],},
Encoding{id:"pic17_L666_43",mnemonic:"MOVFP",syntax:"MOVFP INDF0, {p1_0_0}",mask:&[255,240],value:&[0,96],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_27,constraints:&[],},
Encoding{id:"pic17_L666_44",mnemonic:"MOVFP",syntax:"MOVFP INDF0, {p1_0_0}",mask:&[255,248],value:&[0,112],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_28,constraints:&[],},
Encoding{id:"pic17_L666_45",mnemonic:"MOVFP",syntax:"MOVFP INDF0, PRODL",mask:&[255,255],value:&[0,120],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L666_46",mnemonic:"MOVFP",syntax:"MOVFP INDF0, PRODH",mask:&[255,255],value:&[0,121],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L666_47",mnemonic:"MOVFP",syntax:"MOVFP INDF0, {p1_0_0}",mask:&[255,248],value:&[0,120],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_29,constraints:&[],},
Encoding{id:"pic17_L666_48",mnemonic:"MOVFP",syntax:"MOVFP INDF0, INDF0",mask:&[255,255],value:&[0,96],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L666_49",mnemonic:"MOVFP",syntax:"MOVFP INDF0, INDF1",mask:&[255,255],value:&[0,104],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L666_50",mnemonic:"MOVFP",syntax:"MOVFP INDF1, {p1_0_0}",mask:&[255,240],value:&[8,96],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_27,constraints:&[],},
Encoding{id:"pic17_L666_51",mnemonic:"MOVFP",syntax:"MOVFP INDF1, {p1_0_0}",mask:&[255,248],value:&[8,112],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_28,constraints:&[],},
Encoding{id:"pic17_L666_52",mnemonic:"MOVFP",syntax:"MOVFP INDF1, PRODL",mask:&[255,255],value:&[8,120],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L666_53",mnemonic:"MOVFP",syntax:"MOVFP INDF1, PRODH",mask:&[255,255],value:&[8,121],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L666_54",mnemonic:"MOVFP",syntax:"MOVFP INDF1, {p1_0_0}",mask:&[255,248],value:&[8,120],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_29,constraints:&[],},
Encoding{id:"pic17_L666_55",mnemonic:"MOVFP",syntax:"MOVFP INDF1, INDF0",mask:&[255,255],value:&[8,96],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L666_56",mnemonic:"MOVFP",syntax:"MOVFP INDF1, INDF1",mask:&[255,255],value:&[8,104],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L666_57",mnemonic:"MOVFP",syntax:"MOVFP PC, {p1_0_0}",mask:&[255,240],value:&[2,96],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_27,constraints:&[],},
Encoding{id:"pic17_L666_58",mnemonic:"MOVFP",syntax:"MOVFP PC, {p1_0_0}",mask:&[255,248],value:&[2,112],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_28,constraints:&[],},
Encoding{id:"pic17_L666_59",mnemonic:"MOVFP",syntax:"MOVFP PC, PRODL",mask:&[255,255],value:&[2,120],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L666_60",mnemonic:"MOVFP",syntax:"MOVFP PC, PRODH",mask:&[255,255],value:&[2,121],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L666_61",mnemonic:"MOVFP",syntax:"MOVFP PC, {p1_0_0}",mask:&[255,248],value:&[2,120],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_29,constraints:&[],},
Encoding{id:"pic17_L666_62",mnemonic:"MOVFP",syntax:"MOVFP PC, INDF0",mask:&[255,255],value:&[2,96],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L666_63",mnemonic:"MOVFP",syntax:"MOVFP PC, INDF1",mask:&[255,255],value:&[2,104],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L671_1",mnemonic:"MOVFP",syntax:"MOVFP {p0_0_0}, PC",mask:&[240,255],value:&[0,98],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_16,constraints:&[],},
Encoding{id:"pic17_L671_2",mnemonic:"MOVFP",syntax:"MOVFP {p0_0_0}, PC",mask:&[248,255],value:&[16,98],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_17,constraints:&[],},
Encoding{id:"pic17_L671_3",mnemonic:"MOVFP",syntax:"MOVFP PRODL, PC",mask:&[255,255],value:&[24,98],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L671_4",mnemonic:"MOVFP",syntax:"MOVFP PRODH, PC",mask:&[255,255],value:&[25,98],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L671_5",mnemonic:"MOVFP",syntax:"MOVFP {p0_0_0}, PC",mask:&[248,255],value:&[24,98],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_18,constraints:&[],},
Encoding{id:"pic17_L671_6",mnemonic:"MOVFP",syntax:"MOVFP {p0_0_0}, PC",mask:&[0,255],value:&[0,98],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_19,constraints:&[],},
Encoding{id:"pic17_L671_7",mnemonic:"MOVFP",syntax:"MOVFP INDF0, PC",mask:&[255,255],value:&[0,98],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L671_8",mnemonic:"MOVFP",syntax:"MOVFP INDF1, PC",mask:&[255,255],value:&[8,98],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L671_9",mnemonic:"MOVFP",syntax:"MOVFP PC, PC",mask:&[255,255],value:&[2,98],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L677_1",mnemonic:"MOVLB",syntax:"MOVLB #{p0_0}",mask:&[240,255],value:&[0,184],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_36,constraints:&[],},
Encoding{id:"pic17_L682_1",mnemonic:"MOVLR",syntax:"MOVLR #{p0_0}",mask:&[15,254],value:&[0,186],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_37,constraints:&[],},
Encoding{id:"pic17_L687_1",mnemonic:"MOVLW",syntax:"MOVLW #{p0_0}",mask:&[0,255],value:&[0,176],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pic17_L692_1",mnemonic:"MOVPF",syntax:"MOVPF {p0_0_0}, {p1_0_0}",mask:&[240,240],value:&[0,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_38,constraints:&[],},
Encoding{id:"pic17_L692_2",mnemonic:"MOVPF",syntax:"MOVPF {p0_0_0}, {p1_0_0}",mask:&[248,240],value:&[16,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_39,constraints:&[],},
Encoding{id:"pic17_L692_3",mnemonic:"MOVPF",syntax:"MOVPF {p0_0_0}, PRODL",mask:&[255,240],value:&[24,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_40,constraints:&[],},
Encoding{id:"pic17_L692_4",mnemonic:"MOVPF",syntax:"MOVPF {p0_0_0}, PRODH",mask:&[255,240],value:&[25,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_40,constraints:&[],},
Encoding{id:"pic17_L692_5",mnemonic:"MOVPF",syntax:"MOVPF {p0_0_0}, {p1_0_0}",mask:&[248,240],value:&[24,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_41,constraints:&[],},
Encoding{id:"pic17_L692_6",mnemonic:"MOVPF",syntax:"MOVPF {p0_0_0}, {p1_0_0}",mask:&[0,240],value:&[0,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_42,constraints:&[],},
Encoding{id:"pic17_L692_7",mnemonic:"MOVPF",syntax:"MOVPF {p0_0_0}, INDF0",mask:&[255,240],value:&[0,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_40,constraints:&[],},
Encoding{id:"pic17_L692_8",mnemonic:"MOVPF",syntax:"MOVPF {p0_0_0}, INDF1",mask:&[255,240],value:&[8,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_40,constraints:&[],},
Encoding{id:"pic17_L692_9",mnemonic:"MOVPF",syntax:"MOVPF {p0_0_0}, {p1_0_0}",mask:&[240,248],value:&[0,80],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_43,constraints:&[],},
Encoding{id:"pic17_L692_10",mnemonic:"MOVPF",syntax:"MOVPF {p0_0_0}, {p1_0_0}",mask:&[248,248],value:&[16,80],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_44,constraints:&[],},
Encoding{id:"pic17_L692_11",mnemonic:"MOVPF",syntax:"MOVPF {p0_0_0}, PRODL",mask:&[255,248],value:&[24,80],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_45,constraints:&[],},
Encoding{id:"pic17_L692_12",mnemonic:"MOVPF",syntax:"MOVPF {p0_0_0}, PRODH",mask:&[255,248],value:&[25,80],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_45,constraints:&[],},
Encoding{id:"pic17_L692_13",mnemonic:"MOVPF",syntax:"MOVPF {p0_0_0}, {p1_0_0}",mask:&[248,248],value:&[24,80],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_46,constraints:&[],},
Encoding{id:"pic17_L692_14",mnemonic:"MOVPF",syntax:"MOVPF {p0_0_0}, {p1_0_0}",mask:&[0,248],value:&[0,80],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_47,constraints:&[],},
Encoding{id:"pic17_L692_15",mnemonic:"MOVPF",syntax:"MOVPF {p0_0_0}, INDF0",mask:&[255,248],value:&[0,80],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_45,constraints:&[],},
Encoding{id:"pic17_L692_16",mnemonic:"MOVPF",syntax:"MOVPF {p0_0_0}, INDF1",mask:&[255,248],value:&[8,80],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_45,constraints:&[],},
Encoding{id:"pic17_L692_17",mnemonic:"MOVPF",syntax:"MOVPF PRODL, {p1_0_0}",mask:&[240,255],value:&[0,88],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_12,constraints:&[],},
Encoding{id:"pic17_L692_18",mnemonic:"MOVPF",syntax:"MOVPF PRODL, {p1_0_0}",mask:&[248,255],value:&[16,88],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_13,constraints:&[],},
Encoding{id:"pic17_L692_19",mnemonic:"MOVPF",syntax:"MOVPF PRODL, PRODL",mask:&[255,255],value:&[24,88],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L692_20",mnemonic:"MOVPF",syntax:"MOVPF PRODL, PRODH",mask:&[255,255],value:&[25,88],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L692_21",mnemonic:"MOVPF",syntax:"MOVPF PRODL, {p1_0_0}",mask:&[248,255],value:&[24,88],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"pic17_L692_22",mnemonic:"MOVPF",syntax:"MOVPF PRODL, {p1_0_0}",mask:&[0,255],value:&[0,88],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"pic17_L692_23",mnemonic:"MOVPF",syntax:"MOVPF PRODL, INDF0",mask:&[255,255],value:&[0,88],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L692_24",mnemonic:"MOVPF",syntax:"MOVPF PRODL, INDF1",mask:&[255,255],value:&[8,88],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L692_25",mnemonic:"MOVPF",syntax:"MOVPF PRODH, {p1_0_0}",mask:&[240,255],value:&[0,89],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_12,constraints:&[],},
Encoding{id:"pic17_L692_26",mnemonic:"MOVPF",syntax:"MOVPF PRODH, {p1_0_0}",mask:&[248,255],value:&[16,89],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_13,constraints:&[],},
Encoding{id:"pic17_L692_27",mnemonic:"MOVPF",syntax:"MOVPF PRODH, PRODL",mask:&[255,255],value:&[24,89],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L692_28",mnemonic:"MOVPF",syntax:"MOVPF PRODH, PRODH",mask:&[255,255],value:&[25,89],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L692_29",mnemonic:"MOVPF",syntax:"MOVPF PRODH, {p1_0_0}",mask:&[248,255],value:&[24,89],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"pic17_L692_30",mnemonic:"MOVPF",syntax:"MOVPF PRODH, {p1_0_0}",mask:&[0,255],value:&[0,89],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"pic17_L692_31",mnemonic:"MOVPF",syntax:"MOVPF PRODH, INDF0",mask:&[255,255],value:&[0,89],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L692_32",mnemonic:"MOVPF",syntax:"MOVPF PRODH, INDF1",mask:&[255,255],value:&[8,89],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L692_33",mnemonic:"MOVPF",syntax:"MOVPF {p0_0_0}, {p1_0_0}",mask:&[240,248],value:&[0,88],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_48,constraints:&[],},
Encoding{id:"pic17_L692_34",mnemonic:"MOVPF",syntax:"MOVPF {p0_0_0}, {p1_0_0}",mask:&[248,248],value:&[16,88],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_49,constraints:&[],},
Encoding{id:"pic17_L692_35",mnemonic:"MOVPF",syntax:"MOVPF {p0_0_0}, PRODL",mask:&[255,248],value:&[24,88],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_50,constraints:&[],},
Encoding{id:"pic17_L692_36",mnemonic:"MOVPF",syntax:"MOVPF {p0_0_0}, PRODH",mask:&[255,248],value:&[25,88],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_50,constraints:&[],},
Encoding{id:"pic17_L692_37",mnemonic:"MOVPF",syntax:"MOVPF {p0_0_0}, {p1_0_0}",mask:&[248,248],value:&[24,88],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_51,constraints:&[],},
Encoding{id:"pic17_L692_38",mnemonic:"MOVPF",syntax:"MOVPF {p0_0_0}, {p1_0_0}",mask:&[0,248],value:&[0,88],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_52,constraints:&[],},
Encoding{id:"pic17_L692_39",mnemonic:"MOVPF",syntax:"MOVPF {p0_0_0}, INDF0",mask:&[255,248],value:&[0,88],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_50,constraints:&[],},
Encoding{id:"pic17_L692_40",mnemonic:"MOVPF",syntax:"MOVPF {p0_0_0}, INDF1",mask:&[255,248],value:&[8,88],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_50,constraints:&[],},
Encoding{id:"pic17_L692_41",mnemonic:"MOVPF",syntax:"MOVPF INDF0, {p1_0_0}",mask:&[240,255],value:&[0,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_12,constraints:&[],},
Encoding{id:"pic17_L692_42",mnemonic:"MOVPF",syntax:"MOVPF INDF0, {p1_0_0}",mask:&[248,255],value:&[16,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_13,constraints:&[],},
Encoding{id:"pic17_L692_43",mnemonic:"MOVPF",syntax:"MOVPF INDF0, PRODL",mask:&[255,255],value:&[24,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L692_44",mnemonic:"MOVPF",syntax:"MOVPF INDF0, PRODH",mask:&[255,255],value:&[25,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L692_45",mnemonic:"MOVPF",syntax:"MOVPF INDF0, {p1_0_0}",mask:&[248,255],value:&[24,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"pic17_L692_46",mnemonic:"MOVPF",syntax:"MOVPF INDF0, {p1_0_0}",mask:&[0,255],value:&[0,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"pic17_L692_47",mnemonic:"MOVPF",syntax:"MOVPF INDF0, INDF0",mask:&[255,255],value:&[0,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L692_48",mnemonic:"MOVPF",syntax:"MOVPF INDF0, INDF1",mask:&[255,255],value:&[8,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L692_49",mnemonic:"MOVPF",syntax:"MOVPF INDF1, {p1_0_0}",mask:&[240,255],value:&[0,72],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_12,constraints:&[],},
Encoding{id:"pic17_L692_50",mnemonic:"MOVPF",syntax:"MOVPF INDF1, {p1_0_0}",mask:&[248,255],value:&[16,72],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_13,constraints:&[],},
Encoding{id:"pic17_L692_51",mnemonic:"MOVPF",syntax:"MOVPF INDF1, PRODL",mask:&[255,255],value:&[24,72],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L692_52",mnemonic:"MOVPF",syntax:"MOVPF INDF1, PRODH",mask:&[255,255],value:&[25,72],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L692_53",mnemonic:"MOVPF",syntax:"MOVPF INDF1, {p1_0_0}",mask:&[248,255],value:&[24,72],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"pic17_L692_54",mnemonic:"MOVPF",syntax:"MOVPF INDF1, {p1_0_0}",mask:&[0,255],value:&[0,72],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"pic17_L692_55",mnemonic:"MOVPF",syntax:"MOVPF INDF1, INDF0",mask:&[255,255],value:&[0,72],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L692_56",mnemonic:"MOVPF",syntax:"MOVPF INDF1, INDF1",mask:&[255,255],value:&[8,72],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L692_57",mnemonic:"MOVPF",syntax:"MOVPF PC, {p1_0_0}",mask:&[240,255],value:&[0,66],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_12,constraints:&[],},
Encoding{id:"pic17_L692_58",mnemonic:"MOVPF",syntax:"MOVPF PC, {p1_0_0}",mask:&[248,255],value:&[16,66],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_13,constraints:&[],},
Encoding{id:"pic17_L692_59",mnemonic:"MOVPF",syntax:"MOVPF PC, PRODL",mask:&[255,255],value:&[24,66],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L692_60",mnemonic:"MOVPF",syntax:"MOVPF PC, PRODH",mask:&[255,255],value:&[25,66],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L692_61",mnemonic:"MOVPF",syntax:"MOVPF PC, {p1_0_0}",mask:&[248,255],value:&[24,66],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"pic17_L692_62",mnemonic:"MOVPF",syntax:"MOVPF PC, {p1_0_0}",mask:&[0,255],value:&[0,66],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"pic17_L692_63",mnemonic:"MOVPF",syntax:"MOVPF PC, INDF0",mask:&[255,255],value:&[0,66],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L692_64",mnemonic:"MOVPF",syntax:"MOVPF PC, INDF1",mask:&[255,255],value:&[8,66],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L699_1",mnemonic:"MOVPF",syntax:"MOVPF {p0_0_0}, PC",mask:&[255,240],value:&[2,64],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_40,constraints:&[],},
Encoding{id:"pic17_L699_2",mnemonic:"MOVPF",syntax:"MOVPF {p0_0_0}, PC",mask:&[255,248],value:&[2,80],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_45,constraints:&[],},
Encoding{id:"pic17_L699_3",mnemonic:"MOVPF",syntax:"MOVPF PRODL, PC",mask:&[255,255],value:&[2,88],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L699_4",mnemonic:"MOVPF",syntax:"MOVPF PRODH, PC",mask:&[255,255],value:&[2,89],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L699_5",mnemonic:"MOVPF",syntax:"MOVPF {p0_0_0}, PC",mask:&[255,248],value:&[2,88],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_50,constraints:&[],},
Encoding{id:"pic17_L699_6",mnemonic:"MOVPF",syntax:"MOVPF INDF0, PC",mask:&[255,255],value:&[2,64],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L699_7",mnemonic:"MOVPF",syntax:"MOVPF INDF1, PC",mask:&[255,255],value:&[2,72],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L699_8",mnemonic:"MOVPF",syntax:"MOVPF PC, PC",mask:&[255,255],value:&[2,66],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L706_1",mnemonic:"MOVWF",syntax:"MOVWF {p0_0_0}",mask:&[240,255],value:&[0,1],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_16,constraints:&[],},
Encoding{id:"pic17_L706_2",mnemonic:"MOVWF",syntax:"MOVWF {p0_0_0}",mask:&[248,255],value:&[16,1],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_17,constraints:&[],},
Encoding{id:"pic17_L706_3",mnemonic:"MOVWF",syntax:"MOVWF PRODL",mask:&[255,255],value:&[24,1],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L706_4",mnemonic:"MOVWF",syntax:"MOVWF PRODH",mask:&[255,255],value:&[25,1],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L706_5",mnemonic:"MOVWF",syntax:"MOVWF {p0_0_0}",mask:&[248,255],value:&[24,1],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_18,constraints:&[],},
Encoding{id:"pic17_L706_6",mnemonic:"MOVWF",syntax:"MOVWF {p0_0_0}",mask:&[0,255],value:&[0,1],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_19,constraints:&[],},
Encoding{id:"pic17_L706_7",mnemonic:"MOVWF",syntax:"MOVWF INDF0",mask:&[255,255],value:&[0,1],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L706_8",mnemonic:"MOVWF",syntax:"MOVWF INDF1",mask:&[255,255],value:&[8,1],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L711_1",mnemonic:"MOVWF",syntax:"MOVWF PC",mask:&[255,255],value:&[2,1],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L716_1",mnemonic:"MULLW",syntax:"MULLW #{p0_0}",mask:&[0,255],value:&[0,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pic17_L721_1",mnemonic:"MULLWF",syntax:"MULLWF {p0_0_0}",mask:&[240,255],value:&[0,52],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_16,constraints:&[],},
Encoding{id:"pic17_L721_2",mnemonic:"MULLWF",syntax:"MULLWF {p0_0_0}",mask:&[248,255],value:&[16,52],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_17,constraints:&[],},
Encoding{id:"pic17_L721_3",mnemonic:"MULLWF",syntax:"MULLWF PRODL",mask:&[255,255],value:&[24,52],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L721_4",mnemonic:"MULLWF",syntax:"MULLWF PRODH",mask:&[255,255],value:&[25,52],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L721_5",mnemonic:"MULLWF",syntax:"MULLWF {p0_0_0}",mask:&[248,255],value:&[24,52],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_18,constraints:&[],},
Encoding{id:"pic17_L721_6",mnemonic:"MULLWF",syntax:"MULLWF {p0_0_0}",mask:&[0,255],value:&[0,52],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_19,constraints:&[],},
Encoding{id:"pic17_L721_7",mnemonic:"MULLWF",syntax:"MULLWF INDF0",mask:&[255,255],value:&[0,52],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L721_8",mnemonic:"MULLWF",syntax:"MULLWF INDF1",mask:&[255,255],value:&[8,52],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L721_9",mnemonic:"MULLWF",syntax:"MULLWF PC",mask:&[255,255],value:&[2,52],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L726_1",mnemonic:"NEGW",syntax:"NEGW {p1_0_0}, 0",mask:&[240,255],value:&[0,44],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_12,constraints:&[],},
Encoding{id:"pic17_L726_2",mnemonic:"NEGW",syntax:"NEGW {p1_0_0}, 0",mask:&[248,255],value:&[16,44],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_13,constraints:&[],},
Encoding{id:"pic17_L726_3",mnemonic:"NEGW",syntax:"NEGW PRODL, 0",mask:&[255,255],value:&[24,44],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L726_4",mnemonic:"NEGW",syntax:"NEGW PRODH, 0",mask:&[255,255],value:&[25,44],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L726_5",mnemonic:"NEGW",syntax:"NEGW {p1_0_0}, 0",mask:&[248,255],value:&[24,44],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"pic17_L726_6",mnemonic:"NEGW",syntax:"NEGW {p1_0_0}, 0",mask:&[0,255],value:&[0,44],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"pic17_L726_7",mnemonic:"NEGW",syntax:"NEGW INDF0, 0",mask:&[255,255],value:&[0,44],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L726_8",mnemonic:"NEGW",syntax:"NEGW INDF1, 0",mask:&[255,255],value:&[8,44],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L736_1",mnemonic:"NEGW",syntax:"NEGW {p1_0_0}, 1",mask:&[240,255],value:&[0,45],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_12,constraints:&[],},
Encoding{id:"pic17_L736_2",mnemonic:"NEGW",syntax:"NEGW {p1_0_0}, 1",mask:&[248,255],value:&[16,45],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_13,constraints:&[],},
Encoding{id:"pic17_L736_3",mnemonic:"NEGW",syntax:"NEGW PRODL, 1",mask:&[255,255],value:&[24,45],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L736_4",mnemonic:"NEGW",syntax:"NEGW PRODH, 1",mask:&[255,255],value:&[25,45],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L736_5",mnemonic:"NEGW",syntax:"NEGW {p1_0_0}, 1",mask:&[248,255],value:&[24,45],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"pic17_L736_6",mnemonic:"NEGW",syntax:"NEGW {p1_0_0}, 1",mask:&[0,255],value:&[0,45],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"pic17_L736_7",mnemonic:"NEGW",syntax:"NEGW INDF0, 1",mask:&[255,255],value:&[0,45],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L736_8",mnemonic:"NEGW",syntax:"NEGW INDF1, 1",mask:&[255,255],value:&[8,45],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L745_1",mnemonic:"NOP",syntax:"NOP",mask:&[255,255],value:&[0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L747_1",mnemonic:"RETFIE",syntax:"RETFIE",mask:&[255,255],value:&[5,0],flow_control:"return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L754_1",mnemonic:"RETLW",syntax:"RETLW #{p0_0}",mask:&[0,255],value:&[0,182],flow_control:"return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pic17_L762_1",mnemonic:"RETURN",syntax:"RETURN",mask:&[255,255],value:&[2,0],flow_control:"return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L769_1",mnemonic:"RLCF",syntax:"RLCF {p1_0_0}, {p0}",mask:&[240,254],value:&[0,26],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic17_L769_2",mnemonic:"RLCF",syntax:"RLCF {p1_0_0}, {p0}",mask:&[248,254],value:&[16,26],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic17_L769_3",mnemonic:"RLCF",syntax:"RLCF PRODL, {p0}",mask:&[255,254],value:&[24,26],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L769_4",mnemonic:"RLCF",syntax:"RLCF PRODH, {p0}",mask:&[255,254],value:&[25,26],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L769_5",mnemonic:"RLCF",syntax:"RLCF {p1_0_0}, {p0}",mask:&[248,254],value:&[24,26],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic17_L769_6",mnemonic:"RLCF",syntax:"RLCF {p1_0_0}, {p0}",mask:&[0,254],value:&[0,26],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic17_L769_7",mnemonic:"RLCF",syntax:"RLCF INDF0, {p0}",mask:&[255,254],value:&[0,26],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L769_8",mnemonic:"RLCF",syntax:"RLCF INDF1, {p0}",mask:&[255,254],value:&[8,26],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L769_9",mnemonic:"RLCF",syntax:"RLCF PC, {p0}",mask:&[255,254],value:&[2,26],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L778_1",mnemonic:"RLNCF",syntax:"RLNCF {p1_0_0}, {p0}",mask:&[240,254],value:&[0,34],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic17_L778_2",mnemonic:"RLNCF",syntax:"RLNCF {p1_0_0}, {p0}",mask:&[248,254],value:&[16,34],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic17_L778_3",mnemonic:"RLNCF",syntax:"RLNCF PRODL, {p0}",mask:&[255,254],value:&[24,34],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L778_4",mnemonic:"RLNCF",syntax:"RLNCF PRODH, {p0}",mask:&[255,254],value:&[25,34],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L778_5",mnemonic:"RLNCF",syntax:"RLNCF {p1_0_0}, {p0}",mask:&[248,254],value:&[24,34],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic17_L778_6",mnemonic:"RLNCF",syntax:"RLNCF {p1_0_0}, {p0}",mask:&[0,254],value:&[0,34],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic17_L778_7",mnemonic:"RLNCF",syntax:"RLNCF INDF0, {p0}",mask:&[255,254],value:&[0,34],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L778_8",mnemonic:"RLNCF",syntax:"RLNCF INDF1, {p0}",mask:&[255,254],value:&[8,34],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L778_9",mnemonic:"RLNCF",syntax:"RLNCF PC, {p0}",mask:&[255,254],value:&[2,34],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L784_1",mnemonic:"RRCF",syntax:"RRCF {p1_0_0}, {p0}",mask:&[240,254],value:&[0,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic17_L784_2",mnemonic:"RRCF",syntax:"RRCF {p1_0_0}, {p0}",mask:&[248,254],value:&[16,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic17_L784_3",mnemonic:"RRCF",syntax:"RRCF PRODL, {p0}",mask:&[255,254],value:&[24,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L784_4",mnemonic:"RRCF",syntax:"RRCF PRODH, {p0}",mask:&[255,254],value:&[25,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L784_5",mnemonic:"RRCF",syntax:"RRCF {p1_0_0}, {p0}",mask:&[248,254],value:&[24,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic17_L784_6",mnemonic:"RRCF",syntax:"RRCF {p1_0_0}, {p0}",mask:&[0,254],value:&[0,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic17_L784_7",mnemonic:"RRCF",syntax:"RRCF INDF0, {p0}",mask:&[255,254],value:&[0,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L784_8",mnemonic:"RRCF",syntax:"RRCF INDF1, {p0}",mask:&[255,254],value:&[8,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L784_9",mnemonic:"RRCF",syntax:"RRCF PC, {p0}",mask:&[255,254],value:&[2,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L793_1",mnemonic:"RRNCF",syntax:"RRNCF {p1_0_0}, {p0}",mask:&[240,254],value:&[0,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic17_L793_2",mnemonic:"RRNCF",syntax:"RRNCF {p1_0_0}, {p0}",mask:&[248,254],value:&[16,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic17_L793_3",mnemonic:"RRNCF",syntax:"RRNCF PRODL, {p0}",mask:&[255,254],value:&[24,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L793_4",mnemonic:"RRNCF",syntax:"RRNCF PRODH, {p0}",mask:&[255,254],value:&[25,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L793_5",mnemonic:"RRNCF",syntax:"RRNCF {p1_0_0}, {p0}",mask:&[248,254],value:&[24,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic17_L793_6",mnemonic:"RRNCF",syntax:"RRNCF {p1_0_0}, {p0}",mask:&[0,254],value:&[0,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic17_L793_7",mnemonic:"RRNCF",syntax:"RRNCF INDF0, {p0}",mask:&[255,254],value:&[0,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L793_8",mnemonic:"RRNCF",syntax:"RRNCF INDF1, {p0}",mask:&[255,254],value:&[8,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L793_9",mnemonic:"RRNCF",syntax:"RRNCF PC, {p0}",mask:&[255,254],value:&[2,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L799_1",mnemonic:"SETF",syntax:"SETF {p1_0_0}, 0",mask:&[240,255],value:&[0,42],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_12,constraints:&[],},
Encoding{id:"pic17_L799_2",mnemonic:"SETF",syntax:"SETF {p1_0_0}, 0",mask:&[248,255],value:&[16,42],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_13,constraints:&[],},
Encoding{id:"pic17_L799_3",mnemonic:"SETF",syntax:"SETF PRODL, 0",mask:&[255,255],value:&[24,42],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L799_4",mnemonic:"SETF",syntax:"SETF PRODH, 0",mask:&[255,255],value:&[25,42],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L799_5",mnemonic:"SETF",syntax:"SETF {p1_0_0}, 0",mask:&[248,255],value:&[24,42],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"pic17_L799_6",mnemonic:"SETF",syntax:"SETF {p1_0_0}, 0",mask:&[0,255],value:&[0,42],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"pic17_L799_7",mnemonic:"SETF",syntax:"SETF INDF0, 0",mask:&[255,255],value:&[0,42],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L799_8",mnemonic:"SETF",syntax:"SETF INDF1, 0",mask:&[255,255],value:&[8,42],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L805_1",mnemonic:"SETF",syntax:"SETF {p1_0_0}, 1",mask:&[240,255],value:&[0,43],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_12,constraints:&[],},
Encoding{id:"pic17_L805_2",mnemonic:"SETF",syntax:"SETF {p1_0_0}, 1",mask:&[248,255],value:&[16,43],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_13,constraints:&[],},
Encoding{id:"pic17_L805_3",mnemonic:"SETF",syntax:"SETF PRODL, 1",mask:&[255,255],value:&[24,43],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L805_4",mnemonic:"SETF",syntax:"SETF PRODH, 1",mask:&[255,255],value:&[25,43],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L805_5",mnemonic:"SETF",syntax:"SETF {p1_0_0}, 1",mask:&[248,255],value:&[24,43],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"pic17_L805_6",mnemonic:"SETF",syntax:"SETF {p1_0_0}, 1",mask:&[0,255],value:&[0,43],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"pic17_L805_7",mnemonic:"SETF",syntax:"SETF INDF0, 1",mask:&[255,255],value:&[0,43],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L805_8",mnemonic:"SETF",syntax:"SETF INDF1, 1",mask:&[255,255],value:&[8,43],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L810_1",mnemonic:"SETF",syntax:"SETF ALUSTA, 0",mask:&[255,255],value:&[4,42],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L821_1",mnemonic:"SETF",syntax:"SETF ALUSTA, 1",mask:&[255,255],value:&[4,43],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L831_1",mnemonic:"SLEEP",syntax:"SLEEP",mask:&[255,255],value:&[3,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L836_1",mnemonic:"SUBLW",syntax:"SUBLW #{p0_0}",mask:&[0,255],value:&[0,178],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pic17_L846_1",mnemonic:"SUBWF",syntax:"SUBWF {p1_0_0}, {p0}",mask:&[240,254],value:&[0,4],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic17_L846_2",mnemonic:"SUBWF",syntax:"SUBWF {p1_0_0}, {p0}",mask:&[248,254],value:&[16,4],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic17_L846_3",mnemonic:"SUBWF",syntax:"SUBWF PRODL, {p0}",mask:&[255,254],value:&[24,4],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L846_4",mnemonic:"SUBWF",syntax:"SUBWF PRODH, {p0}",mask:&[255,254],value:&[25,4],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L846_5",mnemonic:"SUBWF",syntax:"SUBWF {p1_0_0}, {p0}",mask:&[248,254],value:&[24,4],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic17_L846_6",mnemonic:"SUBWF",syntax:"SUBWF {p1_0_0}, {p0}",mask:&[0,254],value:&[0,4],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic17_L846_7",mnemonic:"SUBWF",syntax:"SUBWF INDF0, {p0}",mask:&[255,254],value:&[0,4],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L846_8",mnemonic:"SUBWF",syntax:"SUBWF INDF1, {p0}",mask:&[255,254],value:&[8,4],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L846_9",mnemonic:"SUBWF",syntax:"SUBWF PC, {p0}",mask:&[255,254],value:&[2,4],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L856_1",mnemonic:"SUBWFB",syntax:"SUBWFB {p1_0_0}, {p0}",mask:&[240,254],value:&[0,2],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic17_L856_2",mnemonic:"SUBWFB",syntax:"SUBWFB {p1_0_0}, {p0}",mask:&[248,254],value:&[16,2],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic17_L856_3",mnemonic:"SUBWFB",syntax:"SUBWFB PRODL, {p0}",mask:&[255,254],value:&[24,2],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L856_4",mnemonic:"SUBWFB",syntax:"SUBWFB PRODH, {p0}",mask:&[255,254],value:&[25,2],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L856_5",mnemonic:"SUBWFB",syntax:"SUBWFB {p1_0_0}, {p0}",mask:&[248,254],value:&[24,2],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic17_L856_6",mnemonic:"SUBWFB",syntax:"SUBWFB {p1_0_0}, {p0}",mask:&[0,254],value:&[0,2],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic17_L856_7",mnemonic:"SUBWFB",syntax:"SUBWFB INDF0, {p0}",mask:&[255,254],value:&[0,2],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L856_8",mnemonic:"SUBWFB",syntax:"SUBWFB INDF1, {p0}",mask:&[255,254],value:&[8,2],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L856_9",mnemonic:"SUBWFB",syntax:"SUBWFB PC, {p0}",mask:&[255,254],value:&[2,2],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L867_1",mnemonic:"SWAPF",syntax:"SWAPF {p1_0_0}, {p0}",mask:&[240,254],value:&[0,28],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic17_L867_2",mnemonic:"SWAPF",syntax:"SWAPF {p1_0_0}, {p0}",mask:&[248,254],value:&[16,28],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic17_L867_3",mnemonic:"SWAPF",syntax:"SWAPF PRODL, {p0}",mask:&[255,254],value:&[24,28],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L867_4",mnemonic:"SWAPF",syntax:"SWAPF PRODH, {p0}",mask:&[255,254],value:&[25,28],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L867_5",mnemonic:"SWAPF",syntax:"SWAPF {p1_0_0}, {p0}",mask:&[248,254],value:&[24,28],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic17_L867_6",mnemonic:"SWAPF",syntax:"SWAPF {p1_0_0}, {p0}",mask:&[0,254],value:&[0,28],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic17_L867_7",mnemonic:"SWAPF",syntax:"SWAPF INDF0, {p0}",mask:&[255,254],value:&[0,28],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L867_8",mnemonic:"SWAPF",syntax:"SWAPF INDF1, {p0}",mask:&[255,254],value:&[8,28],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L867_9",mnemonic:"SWAPF",syntax:"SWAPF PC, {p0}",mask:&[255,254],value:&[2,28],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L873_1",mnemonic:"TABLRD",syntax:"TABLRD {p0_0}, {p1}, {p3_0_0}",mask:&[240,252],value:&[0,168],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_53,constraints:&[],},
Encoding{id:"pic17_L873_2",mnemonic:"TABLRD",syntax:"TABLRD {p0_0}, {p1}, {p3_0_0}",mask:&[248,252],value:&[16,168],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_54,constraints:&[],},
Encoding{id:"pic17_L873_3",mnemonic:"TABLRD",syntax:"TABLRD {p0_0}, {p1}, PRODL",mask:&[255,252],value:&[24,168],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_55,constraints:&[],},
Encoding{id:"pic17_L873_4",mnemonic:"TABLRD",syntax:"TABLRD {p0_0}, {p1}, PRODH",mask:&[255,252],value:&[25,168],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_55,constraints:&[],},
Encoding{id:"pic17_L873_5",mnemonic:"TABLRD",syntax:"TABLRD {p0_0}, {p1}, {p3_0_0}",mask:&[248,252],value:&[24,168],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_56,constraints:&[],},
Encoding{id:"pic17_L873_6",mnemonic:"TABLRD",syntax:"TABLRD {p0_0}, {p1}, {p3_0_0}",mask:&[0,252],value:&[0,168],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_57,constraints:&[],},
Encoding{id:"pic17_L873_7",mnemonic:"TABLRD",syntax:"TABLRD {p0_0}, {p1}, INDF0",mask:&[255,252],value:&[0,168],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_55,constraints:&[],},
Encoding{id:"pic17_L873_8",mnemonic:"TABLRD",syntax:"TABLRD {p0_0}, {p1}, INDF1",mask:&[255,252],value:&[8,168],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_55,constraints:&[],},
Encoding{id:"pic17_L881_1",mnemonic:"TABLWT",syntax:"TABLWT {p0_0}, {p1}, {p3_0_0}",mask:&[240,252],value:&[0,172],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_53,constraints:&[],},
Encoding{id:"pic17_L881_2",mnemonic:"TABLWT",syntax:"TABLWT {p0_0}, {p1}, {p3_0_0}",mask:&[248,252],value:&[16,172],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_54,constraints:&[],},
Encoding{id:"pic17_L881_3",mnemonic:"TABLWT",syntax:"TABLWT {p0_0}, {p1}, PRODL",mask:&[255,252],value:&[24,172],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_55,constraints:&[],},
Encoding{id:"pic17_L881_4",mnemonic:"TABLWT",syntax:"TABLWT {p0_0}, {p1}, PRODH",mask:&[255,252],value:&[25,172],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_55,constraints:&[],},
Encoding{id:"pic17_L881_5",mnemonic:"TABLWT",syntax:"TABLWT {p0_0}, {p1}, {p3_0_0}",mask:&[248,252],value:&[24,172],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_56,constraints:&[],},
Encoding{id:"pic17_L881_6",mnemonic:"TABLWT",syntax:"TABLWT {p0_0}, {p1}, {p3_0_0}",mask:&[0,252],value:&[0,172],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_57,constraints:&[],},
Encoding{id:"pic17_L881_7",mnemonic:"TABLWT",syntax:"TABLWT {p0_0}, {p1}, INDF0",mask:&[255,252],value:&[0,172],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_55,constraints:&[],},
Encoding{id:"pic17_L881_8",mnemonic:"TABLWT",syntax:"TABLWT {p0_0}, {p1}, INDF1",mask:&[255,252],value:&[8,172],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_55,constraints:&[],},
Encoding{id:"pic17_L881_9",mnemonic:"TABLWT",syntax:"TABLWT {p0_0}, {p1}, PC",mask:&[255,252],value:&[2,172],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_55,constraints:&[],},
Encoding{id:"pic17_L889_1",mnemonic:"TLRD",syntax:"TLRD {p0_0}, {p1_0_0}",mask:&[240,252],value:&[0,160],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_58,constraints:&[],},
Encoding{id:"pic17_L889_2",mnemonic:"TLRD",syntax:"TLRD {p0_0}, {p1_0_0}",mask:&[248,252],value:&[16,160],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_59,constraints:&[],},
Encoding{id:"pic17_L889_3",mnemonic:"TLRD",syntax:"TLRD {p0_0}, PRODL",mask:&[255,252],value:&[24,160],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_60,constraints:&[],},
Encoding{id:"pic17_L889_4",mnemonic:"TLRD",syntax:"TLRD {p0_0}, PRODH",mask:&[255,252],value:&[25,160],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_60,constraints:&[],},
Encoding{id:"pic17_L889_5",mnemonic:"TLRD",syntax:"TLRD {p0_0}, {p1_0_0}",mask:&[248,252],value:&[24,160],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_61,constraints:&[],},
Encoding{id:"pic17_L889_6",mnemonic:"TLRD",syntax:"TLRD {p0_0}, {p1_0_0}",mask:&[0,252],value:&[0,160],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_62,constraints:&[],},
Encoding{id:"pic17_L889_7",mnemonic:"TLRD",syntax:"TLRD {p0_0}, INDF0",mask:&[255,252],value:&[0,160],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_60,constraints:&[],},
Encoding{id:"pic17_L889_8",mnemonic:"TLRD",syntax:"TLRD {p0_0}, INDF1",mask:&[255,252],value:&[8,160],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_60,constraints:&[],},
Encoding{id:"pic17_L894_1",mnemonic:"TLWT",syntax:"TLWT {p0_0}, {p1_0_0}",mask:&[240,252],value:&[0,164],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_58,constraints:&[],},
Encoding{id:"pic17_L894_2",mnemonic:"TLWT",syntax:"TLWT {p0_0}, {p1_0_0}",mask:&[248,252],value:&[16,164],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_59,constraints:&[],},
Encoding{id:"pic17_L894_3",mnemonic:"TLWT",syntax:"TLWT {p0_0}, PRODL",mask:&[255,252],value:&[24,164],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_60,constraints:&[],},
Encoding{id:"pic17_L894_4",mnemonic:"TLWT",syntax:"TLWT {p0_0}, PRODH",mask:&[255,252],value:&[25,164],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_60,constraints:&[],},
Encoding{id:"pic17_L894_5",mnemonic:"TLWT",syntax:"TLWT {p0_0}, {p1_0_0}",mask:&[248,252],value:&[24,164],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_61,constraints:&[],},
Encoding{id:"pic17_L894_6",mnemonic:"TLWT",syntax:"TLWT {p0_0}, {p1_0_0}",mask:&[0,252],value:&[0,164],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_62,constraints:&[],},
Encoding{id:"pic17_L894_7",mnemonic:"TLWT",syntax:"TLWT {p0_0}, INDF0",mask:&[255,252],value:&[0,164],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_60,constraints:&[],},
Encoding{id:"pic17_L894_8",mnemonic:"TLWT",syntax:"TLWT {p0_0}, INDF1",mask:&[255,252],value:&[8,164],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_60,constraints:&[],},
Encoding{id:"pic17_L894_9",mnemonic:"TLWT",syntax:"TLWT {p0_0}, PC",mask:&[255,252],value:&[2,164],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_60,constraints:&[],},
Encoding{id:"pic17_L899_1",mnemonic:"TSTFSZ",syntax:"TSTFSZ {p0_0_0}",mask:&[240,255],value:&[0,51],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_16,constraints:&[],},
Encoding{id:"pic17_L899_2",mnemonic:"TSTFSZ",syntax:"TSTFSZ {p0_0_0}",mask:&[248,255],value:&[16,51],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_17,constraints:&[],},
Encoding{id:"pic17_L899_3",mnemonic:"TSTFSZ",syntax:"TSTFSZ PRODL",mask:&[255,255],value:&[24,51],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L899_4",mnemonic:"TSTFSZ",syntax:"TSTFSZ PRODH",mask:&[255,255],value:&[25,51],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L899_5",mnemonic:"TSTFSZ",syntax:"TSTFSZ {p0_0_0}",mask:&[248,255],value:&[24,51],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_18,constraints:&[],},
Encoding{id:"pic17_L899_6",mnemonic:"TSTFSZ",syntax:"TSTFSZ {p0_0_0}",mask:&[0,255],value:&[0,51],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_19,constraints:&[],},
Encoding{id:"pic17_L899_7",mnemonic:"TSTFSZ",syntax:"TSTFSZ INDF0",mask:&[255,255],value:&[0,51],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L899_8",mnemonic:"TSTFSZ",syntax:"TSTFSZ INDF1",mask:&[255,255],value:&[8,51],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L899_9",mnemonic:"TSTFSZ",syntax:"TSTFSZ PC",mask:&[255,255],value:&[2,51],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"pic17_L904_1",mnemonic:"XORLW",syntax:"XORLW #{p0_0}",mask:&[0,255],value:&[0,180],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pic17_L911_1",mnemonic:"XORWF",syntax:"XORWF {p1_0_0}, {p0}",mask:&[240,254],value:&[0,12],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic17_L911_2",mnemonic:"XORWF",syntax:"XORWF {p1_0_0}, {p0}",mask:&[248,254],value:&[16,12],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic17_L911_3",mnemonic:"XORWF",syntax:"XORWF PRODL, {p0}",mask:&[255,254],value:&[24,12],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L911_4",mnemonic:"XORWF",syntax:"XORWF PRODH, {p0}",mask:&[255,254],value:&[25,12],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L911_5",mnemonic:"XORWF",syntax:"XORWF {p1_0_0}, {p0}",mask:&[248,254],value:&[24,12],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic17_L911_6",mnemonic:"XORWF",syntax:"XORWF {p1_0_0}, {p0}",mask:&[0,254],value:&[0,12],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic17_L911_7",mnemonic:"XORWF",syntax:"XORWF INDF0, {p0}",mask:&[255,254],value:&[0,12],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L911_8",mnemonic:"XORWF",syntax:"XORWF INDF1, {p0}",mask:&[255,254],value:&[8,12],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic17_L911_9",mnemonic:"XORWF",syntax:"XORWF PC, {p0}",mask:&[255,254],value:&[2,12],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
];
pub const MAX_OPERANDS: usize = 3;
static ENCODING_IDS: &[(&str,usize)] = &[
("pic17_L300_1",0),
("pic17_L310_1",1),
("pic17_L310_2",2),
("pic17_L310_3",3),
("pic17_L310_4",4),
("pic17_L310_5",5),
("pic17_L310_6",6),
("pic17_L310_7",7),
("pic17_L310_8",8),
("pic17_L310_9",9),
("pic17_L320_1",10),
("pic17_L335_1",11),
("pic17_L335_2",12),
("pic17_L335_3",13),
("pic17_L335_4",14),
("pic17_L335_5",15),
("pic17_L335_6",16),
("pic17_L335_7",17),
("pic17_L335_8",18),
("pic17_L335_9",19),
("pic17_L346_1",20),
("pic17_L353_1",21),
("pic17_L353_2",22),
("pic17_L353_3",23),
("pic17_L353_4",24),
("pic17_L353_5",25),
("pic17_L353_6",26),
("pic17_L353_7",27),
("pic17_L353_8",28),
("pic17_L353_9",29),
("pic17_L360_1",30),
("pic17_L360_2",31),
("pic17_L360_3",32),
("pic17_L360_4",33),
("pic17_L360_5",34),
("pic17_L360_6",35),
("pic17_L360_7",36),
("pic17_L360_8",37),
("pic17_L360_9",38),
("pic17_L366_1",39),
("pic17_L371_1",40),
("pic17_L376_1",41),
("pic17_L381_1",42),
("pic17_L386_1",43),
("pic17_L391_1",44),
("pic17_L396_1",45),
("pic17_L401_1",46),
("pic17_L406_1",47),
("pic17_L406_2",48),
("pic17_L406_3",49),
("pic17_L406_4",50),
("pic17_L406_5",51),
("pic17_L406_6",52),
("pic17_L406_7",53),
("pic17_L406_8",54),
("pic17_L406_9",55),
("pic17_L412_1",56),
("pic17_L417_1",57),
("pic17_L422_1",58),
("pic17_L427_1",59),
("pic17_L432_1",60),
("pic17_L437_1",61),
("pic17_L442_1",62),
("pic17_L447_1",63),
("pic17_L452_1",64),
("pic17_L452_2",65),
("pic17_L452_3",66),
("pic17_L452_4",67),
("pic17_L452_5",68),
("pic17_L452_6",69),
("pic17_L452_7",70),
("pic17_L452_8",71),
("pic17_L452_9",72),
("pic17_L459_1",73),
("pic17_L464_1",74),
("pic17_L469_1",75),
("pic17_L474_1",76),
("pic17_L479_1",77),
("pic17_L479_2",78),
("pic17_L479_3",79),
("pic17_L479_4",80),
("pic17_L479_5",81),
("pic17_L479_6",82),
("pic17_L479_7",83),
("pic17_L479_8",84),
("pic17_L479_9",85),
("pic17_L486_1",86),
("pic17_L491_1",87),
("pic17_L496_1",88),
("pic17_L501_1",89),
("pic17_L506_1",90),
("pic17_L506_2",91),
("pic17_L506_3",92),
("pic17_L506_4",93),
("pic17_L506_5",94),
("pic17_L506_6",95),
("pic17_L506_7",96),
("pic17_L506_8",97),
("pic17_L506_9",98),
("pic17_L513_1",99),
("pic17_L522_1",100),
("pic17_L522_2",101),
("pic17_L522_3",102),
("pic17_L522_4",103),
("pic17_L522_5",104),
("pic17_L522_6",105),
("pic17_L522_7",106),
("pic17_L522_8",107),
("pic17_L528_1",108),
("pic17_L528_2",109),
("pic17_L528_3",110),
("pic17_L528_4",111),
("pic17_L528_5",112),
("pic17_L528_6",113),
("pic17_L528_7",114),
("pic17_L528_8",115),
("pic17_L533_1",116),
("pic17_L544_1",117),
("pic17_L554_1",118),
("pic17_L559_1",119),
("pic17_L559_2",120),
("pic17_L559_3",121),
("pic17_L559_4",122),
("pic17_L559_5",123),
("pic17_L559_6",124),
("pic17_L559_7",125),
("pic17_L559_8",126),
("pic17_L559_9",127),
("pic17_L566_1",128),
("pic17_L566_2",129),
("pic17_L566_3",130),
("pic17_L566_4",131),
("pic17_L566_5",132),
("pic17_L566_6",133),
("pic17_L566_7",134),
("pic17_L566_8",135),
("pic17_L566_9",136),
("pic17_L571_1",137),
("pic17_L571_2",138),
("pic17_L571_3",139),
("pic17_L571_4",140),
("pic17_L571_5",141),
("pic17_L571_6",142),
("pic17_L571_7",143),
("pic17_L571_8",144),
("pic17_L571_9",145),
("pic17_L576_1",146),
("pic17_L576_2",147),
("pic17_L576_3",148),
("pic17_L576_4",149),
("pic17_L576_5",150),
("pic17_L576_6",151),
("pic17_L576_7",152),
("pic17_L576_8",153),
("pic17_L576_9",154),
("pic17_L581_1",155),
("pic17_L581_2",156),
("pic17_L581_3",157),
("pic17_L581_4",158),
("pic17_L581_5",159),
("pic17_L581_6",160),
("pic17_L581_7",161),
("pic17_L581_8",162),
("pic17_L588_1",163),
("pic17_L588_2",164),
("pic17_L588_3",165),
("pic17_L588_4",166),
("pic17_L588_5",167),
("pic17_L588_6",168),
("pic17_L588_7",169),
("pic17_L588_8",170),
("pic17_L595_1",171),
("pic17_L595_2",172),
("pic17_L595_3",173),
("pic17_L595_4",174),
("pic17_L595_5",175),
("pic17_L595_6",176),
("pic17_L595_7",177),
("pic17_L595_8",178),
("pic17_L595_9",179),
("pic17_L604_1",180),
("pic17_L604_2",181),
("pic17_L604_3",182),
("pic17_L604_4",183),
("pic17_L604_5",184),
("pic17_L604_6",185),
("pic17_L604_7",186),
("pic17_L604_8",187),
("pic17_L604_9",188),
("pic17_L611_1",189),
("pic17_L611_2",190),
("pic17_L611_3",191),
("pic17_L611_4",192),
("pic17_L611_5",193),
("pic17_L611_6",194),
("pic17_L611_7",195),
("pic17_L611_8",196),
("pic17_L611_9",197),
("pic17_L618_1",198),
("pic17_L623_1",199),
("pic17_L623_2",200),
("pic17_L623_3",201),
("pic17_L623_4",202),
("pic17_L623_5",203),
("pic17_L623_6",204),
("pic17_L623_7",205),
("pic17_L623_8",206),
("pic17_L623_9",207),
("pic17_L632_1",208),
("pic17_L632_2",209),
("pic17_L632_3",210),
("pic17_L632_4",211),
("pic17_L632_5",212),
("pic17_L632_6",213),
("pic17_L632_7",214),
("pic17_L632_8",215),
("pic17_L632_9",216),
("pic17_L639_1",217),
("pic17_L639_2",218),
("pic17_L639_3",219),
("pic17_L639_4",220),
("pic17_L639_5",221),
("pic17_L639_6",222),
("pic17_L639_7",223),
("pic17_L639_8",224),
("pic17_L639_9",225),
("pic17_L646_1",226),
("pic17_L653_1",227),
("pic17_L653_2",228),
("pic17_L653_3",229),
("pic17_L653_4",230),
("pic17_L653_5",231),
("pic17_L653_6",232),
("pic17_L653_7",233),
("pic17_L653_8",234),
("pic17_L653_9",235),
("pic17_L660_1",236),
("pic17_L666_1",237),
("pic17_L666_10",246),
("pic17_L666_11",247),
("pic17_L666_12",248),
("pic17_L666_13",249),
("pic17_L666_14",250),
("pic17_L666_15",251),
("pic17_L666_16",252),
("pic17_L666_17",253),
("pic17_L666_18",254),
("pic17_L666_19",255),
("pic17_L666_2",238),
("pic17_L666_20",256),
("pic17_L666_21",257),
("pic17_L666_22",258),
("pic17_L666_23",259),
("pic17_L666_24",260),
("pic17_L666_25",261),
("pic17_L666_26",262),
("pic17_L666_27",263),
("pic17_L666_28",264),
("pic17_L666_29",265),
("pic17_L666_3",239),
("pic17_L666_30",266),
("pic17_L666_31",267),
("pic17_L666_32",268),
("pic17_L666_33",269),
("pic17_L666_34",270),
("pic17_L666_35",271),
("pic17_L666_36",272),
("pic17_L666_37",273),
("pic17_L666_38",274),
("pic17_L666_39",275),
("pic17_L666_4",240),
("pic17_L666_40",276),
("pic17_L666_41",277),
("pic17_L666_42",278),
("pic17_L666_43",279),
("pic17_L666_44",280),
("pic17_L666_45",281),
("pic17_L666_46",282),
("pic17_L666_47",283),
("pic17_L666_48",284),
("pic17_L666_49",285),
("pic17_L666_5",241),
("pic17_L666_50",286),
("pic17_L666_51",287),
("pic17_L666_52",288),
("pic17_L666_53",289),
("pic17_L666_54",290),
("pic17_L666_55",291),
("pic17_L666_56",292),
("pic17_L666_57",293),
("pic17_L666_58",294),
("pic17_L666_59",295),
("pic17_L666_6",242),
("pic17_L666_60",296),
("pic17_L666_61",297),
("pic17_L666_62",298),
("pic17_L666_63",299),
("pic17_L666_7",243),
("pic17_L666_8",244),
("pic17_L666_9",245),
("pic17_L671_1",300),
("pic17_L671_2",301),
("pic17_L671_3",302),
("pic17_L671_4",303),
("pic17_L671_5",304),
("pic17_L671_6",305),
("pic17_L671_7",306),
("pic17_L671_8",307),
("pic17_L671_9",308),
("pic17_L677_1",309),
("pic17_L682_1",310),
("pic17_L687_1",311),
("pic17_L692_1",312),
("pic17_L692_10",321),
("pic17_L692_11",322),
("pic17_L692_12",323),
("pic17_L692_13",324),
("pic17_L692_14",325),
("pic17_L692_15",326),
("pic17_L692_16",327),
("pic17_L692_17",328),
("pic17_L692_18",329),
("pic17_L692_19",330),
("pic17_L692_2",313),
("pic17_L692_20",331),
("pic17_L692_21",332),
("pic17_L692_22",333),
("pic17_L692_23",334),
("pic17_L692_24",335),
("pic17_L692_25",336),
("pic17_L692_26",337),
("pic17_L692_27",338),
("pic17_L692_28",339),
("pic17_L692_29",340),
("pic17_L692_3",314),
("pic17_L692_30",341),
("pic17_L692_31",342),
("pic17_L692_32",343),
("pic17_L692_33",344),
("pic17_L692_34",345),
("pic17_L692_35",346),
("pic17_L692_36",347),
("pic17_L692_37",348),
("pic17_L692_38",349),
("pic17_L692_39",350),
("pic17_L692_4",315),
("pic17_L692_40",351),
("pic17_L692_41",352),
("pic17_L692_42",353),
("pic17_L692_43",354),
("pic17_L692_44",355),
("pic17_L692_45",356),
("pic17_L692_46",357),
("pic17_L692_47",358),
("pic17_L692_48",359),
("pic17_L692_49",360),
("pic17_L692_5",316),
("pic17_L692_50",361),
("pic17_L692_51",362),
("pic17_L692_52",363),
("pic17_L692_53",364),
("pic17_L692_54",365),
("pic17_L692_55",366),
("pic17_L692_56",367),
("pic17_L692_57",368),
("pic17_L692_58",369),
("pic17_L692_59",370),
("pic17_L692_6",317),
("pic17_L692_60",371),
("pic17_L692_61",372),
("pic17_L692_62",373),
("pic17_L692_63",374),
("pic17_L692_64",375),
("pic17_L692_7",318),
("pic17_L692_8",319),
("pic17_L692_9",320),
("pic17_L699_1",376),
("pic17_L699_2",377),
("pic17_L699_3",378),
("pic17_L699_4",379),
("pic17_L699_5",380),
("pic17_L699_6",381),
("pic17_L699_7",382),
("pic17_L699_8",383),
("pic17_L706_1",384),
("pic17_L706_2",385),
("pic17_L706_3",386),
("pic17_L706_4",387),
("pic17_L706_5",388),
("pic17_L706_6",389),
("pic17_L706_7",390),
("pic17_L706_8",391),
("pic17_L711_1",392),
("pic17_L716_1",393),
("pic17_L721_1",394),
("pic17_L721_2",395),
("pic17_L721_3",396),
("pic17_L721_4",397),
("pic17_L721_5",398),
("pic17_L721_6",399),
("pic17_L721_7",400),
("pic17_L721_8",401),
("pic17_L721_9",402),
("pic17_L726_1",403),
("pic17_L726_2",404),
("pic17_L726_3",405),
("pic17_L726_4",406),
("pic17_L726_5",407),
("pic17_L726_6",408),
("pic17_L726_7",409),
("pic17_L726_8",410),
("pic17_L736_1",411),
("pic17_L736_2",412),
("pic17_L736_3",413),
("pic17_L736_4",414),
("pic17_L736_5",415),
("pic17_L736_6",416),
("pic17_L736_7",417),
("pic17_L736_8",418),
("pic17_L745_1",419),
("pic17_L747_1",420),
("pic17_L754_1",421),
("pic17_L762_1",422),
("pic17_L769_1",423),
("pic17_L769_2",424),
("pic17_L769_3",425),
("pic17_L769_4",426),
("pic17_L769_5",427),
("pic17_L769_6",428),
("pic17_L769_7",429),
("pic17_L769_8",430),
("pic17_L769_9",431),
("pic17_L778_1",432),
("pic17_L778_2",433),
("pic17_L778_3",434),
("pic17_L778_4",435),
("pic17_L778_5",436),
("pic17_L778_6",437),
("pic17_L778_7",438),
("pic17_L778_8",439),
("pic17_L778_9",440),
("pic17_L784_1",441),
("pic17_L784_2",442),
("pic17_L784_3",443),
("pic17_L784_4",444),
("pic17_L784_5",445),
("pic17_L784_6",446),
("pic17_L784_7",447),
("pic17_L784_8",448),
("pic17_L784_9",449),
("pic17_L793_1",450),
("pic17_L793_2",451),
("pic17_L793_3",452),
("pic17_L793_4",453),
("pic17_L793_5",454),
("pic17_L793_6",455),
("pic17_L793_7",456),
("pic17_L793_8",457),
("pic17_L793_9",458),
("pic17_L799_1",459),
("pic17_L799_2",460),
("pic17_L799_3",461),
("pic17_L799_4",462),
("pic17_L799_5",463),
("pic17_L799_6",464),
("pic17_L799_7",465),
("pic17_L799_8",466),
("pic17_L805_1",467),
("pic17_L805_2",468),
("pic17_L805_3",469),
("pic17_L805_4",470),
("pic17_L805_5",471),
("pic17_L805_6",472),
("pic17_L805_7",473),
("pic17_L805_8",474),
("pic17_L810_1",475),
("pic17_L821_1",476),
("pic17_L831_1",477),
("pic17_L836_1",478),
("pic17_L846_1",479),
("pic17_L846_2",480),
("pic17_L846_3",481),
("pic17_L846_4",482),
("pic17_L846_5",483),
("pic17_L846_6",484),
("pic17_L846_7",485),
("pic17_L846_8",486),
("pic17_L846_9",487),
("pic17_L856_1",488),
("pic17_L856_2",489),
("pic17_L856_3",490),
("pic17_L856_4",491),
("pic17_L856_5",492),
("pic17_L856_6",493),
("pic17_L856_7",494),
("pic17_L856_8",495),
("pic17_L856_9",496),
("pic17_L867_1",497),
("pic17_L867_2",498),
("pic17_L867_3",499),
("pic17_L867_4",500),
("pic17_L867_5",501),
("pic17_L867_6",502),
("pic17_L867_7",503),
("pic17_L867_8",504),
("pic17_L867_9",505),
("pic17_L873_1",506),
("pic17_L873_2",507),
("pic17_L873_3",508),
("pic17_L873_4",509),
("pic17_L873_5",510),
("pic17_L873_6",511),
("pic17_L873_7",512),
("pic17_L873_8",513),
("pic17_L881_1",514),
("pic17_L881_2",515),
("pic17_L881_3",516),
("pic17_L881_4",517),
("pic17_L881_5",518),
("pic17_L881_6",519),
("pic17_L881_7",520),
("pic17_L881_8",521),
("pic17_L881_9",522),
("pic17_L889_1",523),
("pic17_L889_2",524),
("pic17_L889_3",525),
("pic17_L889_4",526),
("pic17_L889_5",527),
("pic17_L889_6",528),
("pic17_L889_7",529),
("pic17_L889_8",530),
("pic17_L894_1",531),
("pic17_L894_2",532),
("pic17_L894_3",533),
("pic17_L894_4",534),
("pic17_L894_5",535),
("pic17_L894_6",536),
("pic17_L894_7",537),
("pic17_L894_8",538),
("pic17_L894_9",539),
("pic17_L899_1",540),
("pic17_L899_2",541),
("pic17_L899_3",542),
("pic17_L899_4",543),
("pic17_L899_5",544),
("pic17_L899_6",545),
("pic17_L899_7",546),
("pic17_L899_8",547),
("pic17_L899_9",548),
("pic17_L904_1",549),
("pic17_L911_1",550),
("pic17_L911_2",551),
("pic17_L911_3",552),
("pic17_L911_4",553),
("pic17_L911_5",554),
("pic17_L911_6",555),
("pic17_L911_7",556),
("pic17_L911_8",557),
("pic17_L911_9",558),
];
pub static UNSUPPORTED: &[(&str,&str)] = &[
("pic17_L520","Ghidra synthetic BADCALL semantic sentinel, not a hardware instruction; 0xffff is decoded by real CALL"),
];
pub const DISPATCH_BYTE: usize = 1;
static ENCODING_FAULTS: &[EncodingFaultPattern] = &[
];
// (instruction bit, zero child/start, one child/count); u32::MAX marks a leaf.
static DECODE_TREE:&[(u32,u32,u32)]=&[
(13,1,169),
(12,2,94),
(11,3,54),
(4,4,32),
(9,5,20),
(14,6,15),
(15,7,12),
(10,8,11),
(8,9,10),
(4294967295,0,5),
(4294967295,5,5),
(4294967295,10,5),
(2,13,14),
(4294967295,15,5),
(4294967295,20,6),
(1,16,19),
(3,17,18),
(4294967295,26,7),
(4294967295,33,7),
(4294967295,40,7),
(14,21,27),
(15,22,25),
(10,23,24),
(4294967295,47,5),
(4294967295,52,5),
(2,13,26),
(4294967295,57,6),
(1,28,31),
(3,29,30),
(4294967295,63,7),
(4294967295,70,7),
(4294967295,77,7),
(14,33,43),
(9,34,39),
(15,35,38),
(10,36,37),
(4294967295,84,5),
(4294967295,89,5),
(4294967295,94,5),
(15,40,38),
(10,41,42),
(4294967295,99,5),
(4294967295,104,5),
(9,44,49),
(3,45,46),
(4294967295,109,5),
(0,47,48),
(4294967295,114,7),
(4294967295,121,7),
(3,50,51),
(4294967295,128,5),
(0,52,53),
(4294967295,133,7),
(4294967295,140,7),
(4,55,78),
(9,56,69),
(14,57,64),
(15,58,61),
(10,59,60),
(4294967295,147,5),
(4294967295,152,5),
(2,62,63),
(4294967295,157,5),
(4294967295,162,6),
(1,65,68),
(3,66,67),
(4294967295,168,7),
(4294967295,175,7),
(4294967295,182,7),
(15,70,75),
(14,71,74),
(10,72,73),
(4294967295,189,5),
(4294967295,194,6),
(4294967295,200,5),
(2,76,77),
(4294967295,205,6),
(4294967295,211,7),
(14,79,89),
(9,80,85),
(15,81,84),
(10,82,83),
(4294967295,218,5),
(4294967295,223,5),
(4294967295,228,5),
(15,86,84),
(10,87,88),
(4294967295,233,5),
(4294967295,238,5),
(3,90,91),
(4294967295,243,5),
(0,92,93),
(4294967295,248,7),
(4294967295,255,7),
(11,95,123),
(4,96,110),
(9,97,104),
(15,98,103),
(14,99,102),
(10,100,101),
(4294967295,262,5),
(4294967295,267,5),
(4294967295,272,5),
(4294967295,277,8),
(15,105,109),
(14,106,102),
(10,107,108),
(4294967295,285,5),
(4294967295,290,5),
(4294967295,295,8),
(9,111,118),
(14,112,117),
(15,113,116),
(10,114,115),
(4294967295,303,5),
(4294967295,308,5),
(4294967295,313,5),
(4294967295,318,6),
(14,119,117),
(15,120,116),
(10,121,122),
(4294967295,324,5),
(4294967295,329,5),
(4,124,147),
(14,125,136),
(9,126,131),
(15,127,130),
(10,128,129),
(4294967295,334,5),
(4294967295,339,5),
(4294967295,344,7),
(15,132,135),
(10,133,134),
(4294967295,351,5),
(4294967295,356,5),
(4294967295,361,7),
(8,137,142),
(1,138,141),
(3,139,140),
(4294967295,368,7),
(4294967295,375,7),
(4294967295,382,7),
(1,143,146),
(3,144,145),
(4294967295,389,7),
(4294967295,396,7),
(4294967295,403,7),
(14,148,158),
(9,149,154),
(15,150,153),
(10,151,152),
(4294967295,410,5),
(4294967295,415,5),
(4294967295,420,5),
(15,155,153),
(10,156,157),
(4294967295,425,5),
(4294967295,430,5),
(8,159,164),
(3,160,161),
(4294967295,435,5),
(0,162,163),
(4294967295,440,7),
(4294967295,447,7),
(3,165,166),
(4294967295,454,5),
(0,167,168),
(4294967295,459,7),
(4294967295,466,7),
(11,170,248),
(12,171,219),
(4,172,196),
(14,173,185),
(10,174,180),
(9,175,178),
(15,176,177),
(4294967295,473,5),
(4294967295,478,4),
(15,179,177),
(4294967295,482,5),
(15,181,184),
(9,182,183),
(4294967295,487,5),
(4294967295,492,5),
(4294967295,497,5),
(9,186,191),
(1,187,190),
(3,188,189),
(4294967295,502,7),
(4294967295,509,7),
(4294967295,516,7),
(1,192,195),
(3,193,194),
(4294967295,523,7),
(4294967295,530,7),
(4294967295,537,7),
(14,197,208),
(10,198,203),
(15,199,202),
(9,200,201),
(4294967295,544,5),
(4294967295,549,5),
(4294967295,554,5),
(15,204,207),
(9,205,206),
(4294967295,559,5),
(4294967295,564,5),
(4294967295,569,5),
(9,209,214),
(3,210,211),
(4294967295,574,5),
(0,212,213),
(4294967295,579,7),
(4294967295,586,7),
(3,215,216),
(4294967295,593,5),
(0,217,218),
(4294967295,598,7),
(4294967295,605,7),
(4,220,234),
(8,221,229),
(9,222,227),
(14,223,226),
(10,224,225),
(4294967295,612,6),
(4294967295,618,6),
(4294967295,624,6),
(14,228,226),
(4294967295,630,7),
(9,230,232),
(14,231,226),
(4294967295,637,7),
(14,233,226),
(4294967295,644,7),
(8,235,243),
(9,236,241),
(14,237,240),
(10,238,239),
(4294967295,651,6),
(4294967295,657,6),
(4294967295,663,6),
(14,242,240),
(4294967295,669,7),
(9,244,246),
(14,245,240),
(4294967295,676,7),
(14,247,240),
(4294967295,683,7),
(4,249,294),
(14,250,277),
(10,251,267),
(9,252,260),
(12,253,259),
(8,254,257),
(15,255,256),
(4294967295,690,5),
(4294967295,695,4),
(15,258,256),
(4294967295,699,5),
(4294967295,704,6),
(12,261,266),
(8,262,264),
(15,263,256),
(4294967295,710,5),
(15,265,256),
(4294967295,715,5),
(4294967295,720,6),
(8,268,273),
(12,269,272),
(15,270,271),
(4294967295,726,8),
(4294967295,734,5),
(4294967295,739,6),
(12,274,276),
(15,275,271),
(4294967295,745,8),
(4294967295,753,5),
(12,278,283),
(1,279,282),
(3,280,281),
(4294967295,758,7),
(4294967295,765,7),
(4294967295,772,7),
(8,284,289),
(1,285,288),
(3,286,287),
(4294967295,779,7),
(4294967295,786,7),
(4294967295,793,7),
(1,290,293),
(3,291,292),
(4294967295,800,7),
(4294967295,807,7),
(4294967295,814,7),
(14,295,323),
(10,296,310),
(9,297,304),
(12,298,303),
(15,299,302),
(8,300,301),
(4294967295,821,5),
(4294967295,826,5),
(4294967295,831,5),
(4294967295,836,5),
(12,305,309),
(15,306,302),
(8,307,308),
(4294967295,841,5),
(4294967295,846,5),
(4294967295,851,6),
(8,311,318),
(12,312,317),
(15,313,316),
(9,314,315),
(4294967295,857,5),
(4294967295,862,5),
(4294967295,867,5),
(4294967295,872,6),
(12,319,303),
(15,320,316),
(9,321,322),
(4294967295,878,5),
(4294967295,883,5),
(12,324,329),
(3,325,326),
(4294967295,888,5),
(0,327,328),
(4294967295,893,7),
(4294967295,900,7),
(8,330,335),
(3,331,332),
(4294967295,907,5),
(0,333,334),
(4294967295,912,7),
(4294967295,919,7),
(3,336,337),
(4294967295,926,5),
(0,338,339),
(4294967295,931,7),
(4294967295,938,7),
];
static DECODE_CANDIDATES:&[u32]=&[118,419,420,422,477,390,391,392,384,389,485,486,487,479,484,53,54,55,47,52,56,57,60,61,47,52,358,318,352,312,357,317,198,359,319,352,312,357,317,198,381,352,376,312,357,317,198,494,495,496,488,493,177,178,179,171,176,58,59,62,63,47,52,374,318,368,312,373,317,198,375,319,368,312,373,317,198,383,368,376,312,373,317,198,386,387,385,388,389,481,482,480,483,484,49,50,48,51,52,490,491,489,492,493,173,174,172,175,176,353,313,357,317,198,354,356,314,316,357,317,198,355,356,315,316,357,317,198,369,313,373,317,198,370,372,314,316,373,317,198,371,372,315,316,373,317,198,233,234,235,227,232,556,557,558,550,555,36,37,38,30,35,39,40,43,44,30,35,366,318,360,312,365,317,198,367,319,360,312,365,317,198,382,360,376,312,365,317,198,27,28,29,21,26,10,7,8,9,1,6,318,319,376,312,317,36,37,38,30,35,198,41,42,45,46,30,35,198,229,230,228,231,232,552,553,551,554,555,32,33,31,34,35,23,24,22,25,26,3,4,2,5,6,361,313,365,317,198,362,364,314,316,365,317,198,363,364,315,316,365,317,198,17,18,19,11,16,205,206,207,199,204,326,327,377,320,325,86,87,83,84,85,77,82,198,125,126,127,119,124,186,187,188,180,185,88,89,83,84,85,77,82,198,13,14,12,15,16,201,202,200,203,204,79,80,78,81,82,322,323,321,324,325,198,121,122,120,123,124,182,183,181,184,185,447,448,449,441,446,503,504,505,497,502,73,74,70,71,72,64,69,429,430,431,423,428,214,215,216,208,213,75,76,70,71,72,64,69,334,350,328,344,333,349,198,335,351,328,344,333,349,198,378,380,328,344,333,349,198,342,350,336,344,341,349,198,343,351,336,344,341,349,198,379,380,336,344,341,349,198,443,444,442,445,446,499,500,498,501,502,66,67,65,68,69,425,426,424,427,428,210,211,209,212,213,329,345,333,349,198,330,332,346,348,333,349,198,331,332,347,348,333,349,198,337,345,341,349,198,338,340,346,348,341,349,198,339,340,347,348,341,349,198,456,457,458,450,455,529,530,523,528,438,439,440,432,437,223,224,225,217,222,195,196,197,189,194,537,538,539,531,536,284,242,279,237,277,272,99,291,242,286,237,277,272,99,298,242,293,237,277,272,99,306,279,300,237,305,272,99,307,286,300,237,305,272,99,308,293,300,237,305,272,99,452,453,451,454,455,434,435,433,436,437,525,526,524,527,528,219,220,218,221,222,191,192,190,193,194,533,534,532,535,536,249,244,277,272,99,256,270,251,265,277,272,99,263,270,258,265,277,272,99,301,244,305,272,99,302,304,251,265,305,272,99,303,304,258,265,305,272,99,152,153,154,146,151,311,400,401,402,394,399,549,280,287,294,238,273,99,143,144,145,137,142,421,478,134,135,136,128,0,20,133,546,547,548,540,226,236,545,148,149,147,150,151,311,396,397,395,398,399,549,252,259,245,266,273,99,139,140,138,141,142,421,478,130,131,129,132,0,20,133,542,543,541,544,226,236,545,106,107,116,100,105,512,513,506,511,114,115,117,108,113,96,97,98,309,90,95,465,466,475,459,464,473,474,476,467,472,96,97,98,310,90,95,161,162,409,410,155,403,160,408,520,521,522,514,519,96,97,98,90,393,95,169,170,417,418,163,411,168,416,96,97,98,90,95,285,243,279,237,278,272,99,292,243,286,237,278,272,99,299,243,293,237,278,272,99,281,283,239,241,274,276,99,288,290,239,241,274,276,99,295,297,239,241,274,276,99,282,283,240,241,275,276,99,289,290,240,241,275,276,99,296,297,240,241,275,276,99,102,103,101,104,105,110,111,109,112,113,508,509,507,510,511,92,93,91,94,95,461,462,460,463,464,469,470,468,471,472,92,93,310,91,94,95,405,406,404,407,408,157,158,156,159,160,516,517,515,518,519,92,93,91,94,393,95,413,414,412,415,416,165,166,164,167,168,250,244,278,272,99,257,271,251,265,278,272,99,264,271,258,265,278,272,99,246,248,274,276,99,253,255,267,269,274,276,99,260,262,267,269,274,276,99,247,248,275,276,99,254,255,268,269,275,276,99,261,262,268,269,275,276,99,];
static DECODE_ORDER:&[u32]=&[10,39,40,41,42,43,44,45,46,56,57,58,59,60,61,62,63,73,74,75,76,86,87,88,89,102,103,106,107,110,111,114,115,116,117,118,130,131,134,135,136,139,140,143,144,145,148,149,152,153,154,157,158,161,162,165,166,169,170,253,254,256,257,260,261,263,264,281,282,284,285,288,289,291,292,295,296,298,299,302,303,306,307,308,330,331,334,335,338,339,342,343,354,355,358,359,362,363,366,367,370,371,374,375,378,379,381,382,383,386,387,390,391,392,396,397,400,401,402,405,406,409,410,413,414,417,418,419,420,422,461,462,465,466,469,470,473,474,475,476,477,542,543,546,547,548,3,4,7,8,9,13,14,17,18,19,23,24,27,28,29,121,122,125,126,127,173,174,177,178,179,182,183,186,187,188,191,192,195,196,197,201,202,205,206,207,210,211,214,215,216,219,220,223,224,225,229,230,233,234,235,425,426,429,430,431,434,435,438,439,440,443,444,447,448,449,452,453,456,457,458,481,482,485,486,487,490,491,494,495,496,499,500,503,504,505,552,553,556,557,558,508,509,512,513,516,517,520,521,522,525,526,529,530,533,534,537,538,539,32,33,36,37,38,49,50,53,54,55,66,67,70,71,72,79,80,83,84,85,92,93,96,97,98,101,104,109,112,129,132,138,141,147,150,156,159,164,167,246,247,249,250,252,255,259,262,267,268,270,271,280,283,287,290,294,297,301,304,322,323,326,327,329,332,337,340,346,347,350,351,353,356,361,364,369,372,377,380,385,388,395,398,404,407,412,415,460,463,468,471,541,544,2,5,12,15,22,25,100,108,120,123,128,137,146,155,163,172,175,181,184,190,193,200,203,209,212,218,221,228,231,239,240,242,243,251,258,279,286,293,300,309,314,315,318,319,328,336,352,360,368,376,384,394,403,411,424,427,433,436,442,445,451,454,459,467,480,483,489,492,498,501,540,551,554,1,11,21,119,171,180,189,199,208,217,227,310,423,432,441,450,479,488,497,507,510,515,518,524,527,532,535,550,31,34,48,51,65,68,78,81,91,94,245,248,266,269,321,324,345,348,506,514,523,531,30,47,64,77,90,238,241,244,265,313,316,320,344,0,20,105,113,133,142,151,160,168,226,236,237,274,275,277,278,305,311,312,333,341,357,365,373,389,393,399,408,416,421,464,472,478,545,549,6,16,26,124,176,185,194,204,213,222,232,428,437,446,455,484,493,502,555,511,519,528,536,35,52,69,82,95,273,276,325,349,272,317,99,198,];
static ASSEMBLY_LITERALS:&[u64]=&[2814749767109120,532,532,72075740274754196,72110374891094548,70403108242228,103079351092,72057731485270548,72057731485278740,35184372089364,35184372089364,125894081381012,125344325632532,105553154163476,35253125272340,105699145155092,9223934986809247744,1064976,1064976,72075740275818644,72110374892158996,70403109306672,103080415536,72057731486334992,4294967296,288248530978472068,52789711536132,9077572298215712,73551450400,150336438272,4612250347108302976,4612250072230396048,4612250089410265216,4612250072230396034,4612250074377879680,4612250072230396032,4612250072498831488,5188710824533819520,4611686018427387904,4899934540883034244,4611738799616098308,4620763586430632224,4611686087683871008,4611686155946033152,4612250342813597824,4612250067935690896,4612250085115560064,4612250067935690882,4612250070083174528,4612250067935690880,4612250068204126336,5188710820239114368,536875010,288813667607122054,617926340186118,9077568808571138,69524934914,563096523378690,4612250360496525442,4612250085618618514,4612250085618618498,4612250085618618498,1100048502784,288249635321974916,53894055038980,297309044203458944,288231544919822720,1237525237760,4612250343450874048,4612250068572967120,4612250085752836288,4612250068572967106,4398046511104,288252916140146820,57174873145476,585560310539223296,576482811792462080,9223376572344500224,17609365913600,1153484454560268288,1155754400610779332,1155790134738747396,1153554824382513442,1153485623865250080,1153484454560268288,1155754469330256004,1155789035227119684,1153554826529997088,1153484524353622432,5765175970589310976,5765175970588786688,562949957615618,35184372088840,35184372088840,53330608914572,52780853166092,105553137369384,35253108478248,35321819430920,14987988355982032896,14988006497924416004,14988041132540690948,15064619918391640320,15064549549647466752,14987988355982034432,10664523934793203712,10664542076735062532,10664576711351337476,10664770225397956864,10664699856653783296,10664523934793203718,10376294091217960960,10376311683404006020,10376346867776094852,10378756997264310528,10378686628520136960,10376294091217961090,33554432,4611704160402800837,4611739894530768901,72705244266754,3504727003392,33554432,4611704229122277509,4611738795019141189,72707391750400,2405215375744,281474985099264,281474985099264,299629811859588,334264428199940,351843733606688,281543704711456,281621013987328,2306124484198793216,2306124484198793216,2342171423159615620,2342206057775955972,2306194853349949696,2306124553321058560,2306194990381924352,2450098934777937920,2450098934777937920,2486150271785271428,2486184906401611780,2450169303796973824,2450099003768082688,2450173839007580160,18014402804449280,577586652210266112,577586652210266112,577604807037026436,577639441653366788,577657020958773536,577586720929878304,577586798247542784,2883429661423960064,2883429661423960064,2919758075361493124,2919792709977833476,2883500030575116544,2883429730546225408,2883781642583801856,144396663052607488,144396663052607488,180448000059940996,180482634676281348,144467032071643392,144396732042752256,144471567282249728,2199157475584,36099165763141888,36099165763141888,108174906037895556,108209540654235908,36099200127205664,36099268842492192,108156897248411904,17609366437888,4402341609472,24743306723332,59377922998276,74771085820160,4402341646592,4402341609472,31374736228484,33582349418628,68766721507460,101743480443268,31374736265604,66009352568836,68758131638284,68208375824396,136378096779524,136378096783620,74771090063616,95112323612932,129746939887876,74771090096512,74771090100608,4471061172480,24812026286348,59446642561292,74839805382912,74839805382912,4574140301312,2305867924319109124,2305902558935384068,76042396139776,5673651966208,4410931544064,31383326163076,66017942503436,74779948433664,4479651107080,2305847591943929856,288230930202492928,12884901920,144115192370825216,8800455098368,29141420212228,63776036487172,79169199440128,8800455266560,8800455098368,27011116433540,29218729623684,64403101712516,97379860779396,27011116601732,61645732773892,64394511843340,63844756029452,132014477115652,132014477119748,79169203634464,99510437183780,134145053458724,79169203634592,79169203638688,8869174743328,29210139857196,63844756132140,79237918920992,79237918920992,9006621917184,2305872356800724996,2305906991416999940,80474877886720,10106133713152,8809045032960,27019706368132,61654322708492,79178062004512,8877764677928,2305852024425545728,140741783326720,72216477763112964,72251112379387908,211144887374112,140776143196448,72198335829643264,70368744179720,70368744177674,72146109018931214,72180743635206158,70403104047402,70403104051498,72127962790494218,9007199255265280,9034137290145989,9069871418114053,9077705442722050,9008504929652992,9007199255265280,9034206009622661,9068771906486341,9077707590205696,9007405418025344,131072,2286985259515908,144119587196110848,1074300928,288239172244733952,288239172244733952,288257327071494276,288291961687834628,288309540993241376,288239240964346144,288239318282010624,576462951326679552,576462951326679552,576481106153439876,576515740769780228,576533320075186976,576463020046291744,576463097363956224,33570816,33570816,18154860331140,52789476671492,70368782078240,68753183008,146070847488,576460752576053248,576460752576053248,576478907402813572,576513542019153924,576531121320366368,576460821295665440,576460898613329920,68,18146236825796,53880364793924,105553120592230,36352603328868,68,18214956302532,52780853166148,105555268075876,35253091701220,4756365256011808836,4756365256011284548,2235530477568,72057611217799169,9007199254741121,9007199254741121,81082939529494661,81117574145835141,9077602362982817,9007302334091681,81064930740011137,9007199254773889,9007199254773889,9025349786566791,9059984402907271,9078117759095169,9007817730199937,153122533359517825,4613973002613161984,4613973002613161984,4613991217569464452,4613990667813715972,4614043371361698080,4613973071332806944,4613973208779980800,9223372045445235712,9223392386410349572,9223427021026624516,9223442414189577472,9223372045445403904,8821863350272,29162828464132,63797444739076,79190607692032,8821863518464,8821863350272,9223372036855037952,9223392377820151812,9223427012436426756,9223442405599379712,9223372036855206144,13194139533312,33535104647172,68169720922116,83562883875072,13194139701504,13202729467904,2306142076913319936,2342171423688097796,2342206058304372740,2306212446060282112,2306142077316108544,2306212445657497600,2199224584192,36099165830250496,36099165830250496,108174906105004164,108209540721344516,36099200194314528,36099268909601056,108156897315520512,];
const MAX_INSTRUCTION_BYTES:usize=2;
const MAX_SYNTAX_OPERANDS:usize=3;
struct Syntax{pattern:&'static[u8],display:&'static str,parts:&'static[(u32,u32)]}
static SYNTAXES:&[Syntax]=&[
Syntax{pattern:b"addlw#\xff\x00",display:"ADDLW #{p0_0}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"addwf\xff\x01,\xff\x00",display:"ADDWF {p1_0_0}, {p0}",parts:&[(0,6),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"addwf\xff\x01,\xff\x00",display:"ADDWF {p1_0_0}, {p0}",parts:&[(0,6),(1,u32::MAX),(14,16),(0,u32::MAX),]},
Syntax{pattern:b"addwfprodl,\xff\x00",display:"ADDWF PRODL, {p0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"addwfprodh,\xff\x00",display:"ADDWF PRODH, {p0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"addwfindf0,\xff\x00",display:"ADDWF INDF0, {p0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"addwfindf1,\xff\x00",display:"ADDWF INDF1, {p0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"addwfpc,\xff\x00",display:"ADDWF PC, {p0}",parts:&[(0,10),(0,u32::MAX),]},
Syntax{pattern:b"addwfpc,f",display:"ADDWF PC, f",parts:&[(0,11),]},
Syntax{pattern:b"addwfc\xff\x01,\xff\x00",display:"ADDWFC {p1_0_0}, {p0}",parts:&[(0,7),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"addwfc\xff\x01,\xff\x00",display:"ADDWFC {p1_0_0}, {p0}",parts:&[(0,7),(1,u32::MAX),(15,17),(0,u32::MAX),]},
Syntax{pattern:b"addwfcprodl,\xff\x00",display:"ADDWFC PRODL, {p0}",parts:&[(0,14),(0,u32::MAX),]},
Syntax{pattern:b"addwfcprodh,\xff\x00",display:"ADDWFC PRODH, {p0}",parts:&[(0,14),(0,u32::MAX),]},
Syntax{pattern:b"addwfcindf0,\xff\x00",display:"ADDWFC INDF0, {p0}",parts:&[(0,14),(0,u32::MAX),]},
Syntax{pattern:b"addwfcindf1,\xff\x00",display:"ADDWFC INDF1, {p0}",parts:&[(0,14),(0,u32::MAX),]},
Syntax{pattern:b"addwfcpc,\xff\x00",display:"ADDWFC PC, {p0}",parts:&[(0,11),(0,u32::MAX),]},
Syntax{pattern:b"andlw#\xff\x00",display:"ANDLW #{p0_0}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"andwf\xff\x01,\xff\x00",display:"ANDWF {p1_0_0}, {p0}",parts:&[(0,6),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"andwf\xff\x01,\xff\x00",display:"ANDWF {p1_0_0}, {p0}",parts:&[(0,6),(1,u32::MAX),(14,16),(0,u32::MAX),]},
Syntax{pattern:b"andwfprodl,\xff\x00",display:"ANDWF PRODL, {p0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"andwfprodh,\xff\x00",display:"ANDWF PRODH, {p0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"andwfindf0,\xff\x00",display:"ANDWF INDF0, {p0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"andwfindf1,\xff\x00",display:"ANDWF INDF1, {p0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"andwfpc,\xff\x00",display:"ANDWF PC, {p0}",parts:&[(0,10),(0,u32::MAX),]},
Syntax{pattern:b"bcf\xff\x01,#\xff\x00",display:"BCF {p1_0_0}, #{p0_0}",parts:&[(0,4),(1,u32::MAX),(12,15),(0,u32::MAX),]},
Syntax{pattern:b"bcfprodl,#\xff\x00",display:"BCF PRODL, #{p0_0}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"bcfprodh,#\xff\x00",display:"BCF PRODH, #{p0_0}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"bcfindf0,#\xff\x00",display:"BCF INDF0, #{p0_0}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"bcfindf1,#\xff\x00",display:"BCF INDF1, #{p0_0}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"bcfpc,#\xff\x00",display:"BCF PC, #{p0_0}",parts:&[(0,9),(0,u32::MAX),]},
Syntax{pattern:b"bcfalusta,#0",display:"BCF ALUSTA, #0",parts:&[(0,14),]},
Syntax{pattern:b"bcfalusta,#1",display:"BCF ALUSTA, #1",parts:&[(0,14),]},
Syntax{pattern:b"bcfalusta,#2",display:"BCF ALUSTA, #2",parts:&[(0,14),]},
Syntax{pattern:b"bcfalusta,#3",display:"BCF ALUSTA, #3",parts:&[(0,14),]},
Syntax{pattern:b"bcfalusta,#4",display:"BCF ALUSTA, #4",parts:&[(0,14),]},
Syntax{pattern:b"bcfalusta,#5",display:"BCF ALUSTA, #5",parts:&[(0,14),]},
Syntax{pattern:b"bcfalusta,#6",display:"BCF ALUSTA, #6",parts:&[(0,14),]},
Syntax{pattern:b"bcfalusta,#7",display:"BCF ALUSTA, #7",parts:&[(0,14),]},
Syntax{pattern:b"bsf\xff\x01,#\xff\x00",display:"BSF {p1_0_0}, #{p0_0}",parts:&[(0,4),(1,u32::MAX),(12,15),(0,u32::MAX),]},
Syntax{pattern:b"bsfprodl,#\xff\x00",display:"BSF PRODL, #{p0_0}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"bsfprodh,#\xff\x00",display:"BSF PRODH, #{p0_0}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"bsfindf0,#\xff\x00",display:"BSF INDF0, #{p0_0}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"bsfindf1,#\xff\x00",display:"BSF INDF1, #{p0_0}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"bsfpc,#\xff\x00",display:"BSF PC, #{p0_0}",parts:&[(0,9),(0,u32::MAX),]},
Syntax{pattern:b"bsfalusta,#0",display:"BSF ALUSTA, #0",parts:&[(0,14),]},
Syntax{pattern:b"bsfalusta,#1",display:"BSF ALUSTA, #1",parts:&[(0,14),]},
Syntax{pattern:b"bsfalusta,#2",display:"BSF ALUSTA, #2",parts:&[(0,14),]},
Syntax{pattern:b"bsfalusta,#3",display:"BSF ALUSTA, #3",parts:&[(0,14),]},
Syntax{pattern:b"bsfalusta,#4",display:"BSF ALUSTA, #4",parts:&[(0,14),]},
Syntax{pattern:b"bsfalusta,#5",display:"BSF ALUSTA, #5",parts:&[(0,14),]},
Syntax{pattern:b"bsfalusta,#6",display:"BSF ALUSTA, #6",parts:&[(0,14),]},
Syntax{pattern:b"bsfalusta,#7",display:"BSF ALUSTA, #7",parts:&[(0,14),]},
Syntax{pattern:b"btfsc\xff\x01,#\xff\x00",display:"BTFSC {p1_0_0}, #{p0_0}",parts:&[(0,6),(1,u32::MAX),(14,17),(0,u32::MAX),]},
Syntax{pattern:b"btfscprodl,#\xff\x00",display:"BTFSC PRODL, #{p0_0}",parts:&[(0,14),(0,u32::MAX),]},
Syntax{pattern:b"btfscprodh,#\xff\x00",display:"BTFSC PRODH, #{p0_0}",parts:&[(0,14),(0,u32::MAX),]},
Syntax{pattern:b"btfscindf0,#\xff\x00",display:"BTFSC INDF0, #{p0_0}",parts:&[(0,14),(0,u32::MAX),]},
Syntax{pattern:b"btfscindf1,#\xff\x00",display:"BTFSC INDF1, #{p0_0}",parts:&[(0,14),(0,u32::MAX),]},
Syntax{pattern:b"btfscpc,#\xff\x00",display:"BTFSC PC, #{p0_0}",parts:&[(0,11),(0,u32::MAX),]},
Syntax{pattern:b"btfscalusta,#0",display:"BTFSC ALUSTA, #0",parts:&[(0,16),]},
Syntax{pattern:b"btfscalusta,#1",display:"BTFSC ALUSTA, #1",parts:&[(0,16),]},
Syntax{pattern:b"btfscalusta,#2",display:"BTFSC ALUSTA, #2",parts:&[(0,16),]},
Syntax{pattern:b"btfscalusta,#3",display:"BTFSC ALUSTA, #3",parts:&[(0,16),]},
Syntax{pattern:b"btfss\xff\x01,#\xff\x00",display:"BTFSS {p1_0_0}, #{p0_0}",parts:&[(0,6),(1,u32::MAX),(14,17),(0,u32::MAX),]},
Syntax{pattern:b"btfssprodl,#\xff\x00",display:"BTFSS PRODL, #{p0_0}",parts:&[(0,14),(0,u32::MAX),]},
Syntax{pattern:b"btfssprodh,#\xff\x00",display:"BTFSS PRODH, #{p0_0}",parts:&[(0,14),(0,u32::MAX),]},
Syntax{pattern:b"btfssindf0,#\xff\x00",display:"BTFSS INDF0, #{p0_0}",parts:&[(0,14),(0,u32::MAX),]},
Syntax{pattern:b"btfssindf1,#\xff\x00",display:"BTFSS INDF1, #{p0_0}",parts:&[(0,14),(0,u32::MAX),]},
Syntax{pattern:b"btfsspc,#\xff\x00",display:"BTFSS PC, #{p0_0}",parts:&[(0,11),(0,u32::MAX),]},
Syntax{pattern:b"btfssalusta,#0",display:"BTFSS ALUSTA, #0",parts:&[(0,16),]},
Syntax{pattern:b"btfssalusta,#1",display:"BTFSS ALUSTA, #1",parts:&[(0,16),]},
Syntax{pattern:b"btfssalusta,#2",display:"BTFSS ALUSTA, #2",parts:&[(0,16),]},
Syntax{pattern:b"btfssalusta,#3",display:"BTFSS ALUSTA, #3",parts:&[(0,16),]},
Syntax{pattern:b"btg\xff\x01,#\xff\x00",display:"BTG {p1_0_0}, #{p0_0}",parts:&[(0,4),(1,u32::MAX),(12,15),(0,u32::MAX),]},
Syntax{pattern:b"btgprodl,#\xff\x00",display:"BTG PRODL, #{p0_0}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"btgprodh,#\xff\x00",display:"BTG PRODH, #{p0_0}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"btgindf0,#\xff\x00",display:"BTG INDF0, #{p0_0}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"btgindf1,#\xff\x00",display:"BTG INDF1, #{p0_0}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"btgpc,#\xff\x00",display:"BTG PC, #{p0_0}",parts:&[(0,9),(0,u32::MAX),]},
Syntax{pattern:b"call\xff\x00",display:"CALL {p0_1}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"clrf\xff\x00,0",display:"CLRF {p1_0_0}, 0",parts:&[(0,5),(0,u32::MAX),(13,16),]},
Syntax{pattern:b"clrfprodl,0",display:"CLRF PRODL, 0",parts:&[(0,13),]},
Syntax{pattern:b"clrfprodh,0",display:"CLRF PRODH, 0",parts:&[(0,13),]},
Syntax{pattern:b"clrfindf0,0",display:"CLRF INDF0, 0",parts:&[(0,13),]},
Syntax{pattern:b"clrfindf1,0",display:"CLRF INDF1, 0",parts:&[(0,13),]},
Syntax{pattern:b"clrf\xff\x00,1",display:"CLRF {p1_0_0}, 1",parts:&[(0,5),(0,u32::MAX),(13,16),]},
Syntax{pattern:b"clrfprodl,1",display:"CLRF PRODL, 1",parts:&[(0,13),]},
Syntax{pattern:b"clrfprodh,1",display:"CLRF PRODH, 1",parts:&[(0,13),]},
Syntax{pattern:b"clrfindf0,1",display:"CLRF INDF0, 1",parts:&[(0,13),]},
Syntax{pattern:b"clrfindf1,1",display:"CLRF INDF1, 1",parts:&[(0,13),]},
Syntax{pattern:b"clrfalusta,0",display:"CLRF ALUSTA, 0",parts:&[(0,14),]},
Syntax{pattern:b"clrfalusta,1",display:"CLRF ALUSTA, 1",parts:&[(0,14),]},
Syntax{pattern:b"clrwdt",display:"CLRWDT",parts:&[(0,6),]},
Syntax{pattern:b"comf\xff\x01,\xff\x00",display:"COMF {p1_0_0}, {p0}",parts:&[(0,5),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"comf\xff\x01,\xff\x00",display:"COMF {p1_0_0}, {p0}",parts:&[(0,5),(1,u32::MAX),(13,15),(0,u32::MAX),]},
Syntax{pattern:b"comfprodl,\xff\x00",display:"COMF PRODL, {p0}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"comfprodh,\xff\x00",display:"COMF PRODH, {p0}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"comfindf0,\xff\x00",display:"COMF INDF0, {p0}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"comfindf1,\xff\x00",display:"COMF INDF1, {p0}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"comfpc,\xff\x00",display:"COMF PC, {p0}",parts:&[(0,9),(0,u32::MAX),]},
Syntax{pattern:b"cpfseq\xff\x00",display:"CPFSEQ {p0_0_0}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"cpfseqprodl",display:"CPFSEQ PRODL",parts:&[(0,12),]},
Syntax{pattern:b"cpfseqprodh",display:"CPFSEQ PRODH",parts:&[(0,12),]},
Syntax{pattern:b"cpfseqindf0",display:"CPFSEQ INDF0",parts:&[(0,12),]},
Syntax{pattern:b"cpfseqindf1",display:"CPFSEQ INDF1",parts:&[(0,12),]},
Syntax{pattern:b"cpfseqpc",display:"CPFSEQ PC",parts:&[(0,9),]},
Syntax{pattern:b"cpfsgt\xff\x00",display:"CPFSGT {p0_0_0}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"cpfsgtprodl",display:"CPFSGT PRODL",parts:&[(0,12),]},
Syntax{pattern:b"cpfsgtprodh",display:"CPFSGT PRODH",parts:&[(0,12),]},
Syntax{pattern:b"cpfsgtindf0",display:"CPFSGT INDF0",parts:&[(0,12),]},
Syntax{pattern:b"cpfsgtindf1",display:"CPFSGT INDF1",parts:&[(0,12),]},
Syntax{pattern:b"cpfsgtpc",display:"CPFSGT PC",parts:&[(0,9),]},
Syntax{pattern:b"cpfslt\xff\x00",display:"CPFSLT {p0_0_0}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"cpfsltprodl",display:"CPFSLT PRODL",parts:&[(0,12),]},
Syntax{pattern:b"cpfsltprodh",display:"CPFSLT PRODH",parts:&[(0,12),]},
Syntax{pattern:b"cpfsltindf0",display:"CPFSLT INDF0",parts:&[(0,12),]},
Syntax{pattern:b"cpfsltindf1",display:"CPFSLT INDF1",parts:&[(0,12),]},
Syntax{pattern:b"cpfsltpc",display:"CPFSLT PC",parts:&[(0,9),]},
Syntax{pattern:b"daw\xff\x00,0",display:"DAW {p1_0_0}, 0",parts:&[(0,4),(0,u32::MAX),(12,15),]},
Syntax{pattern:b"dawprodl,0",display:"DAW PRODL, 0",parts:&[(0,12),]},
Syntax{pattern:b"dawprodh,0",display:"DAW PRODH, 0",parts:&[(0,12),]},
Syntax{pattern:b"dawindf0,0",display:"DAW INDF0, 0",parts:&[(0,12),]},
Syntax{pattern:b"dawindf1,0",display:"DAW INDF1, 0",parts:&[(0,12),]},
Syntax{pattern:b"daw\xff\x00,1",display:"DAW {p1_0_0}, 1",parts:&[(0,4),(0,u32::MAX),(12,15),]},
Syntax{pattern:b"dawprodl,1",display:"DAW PRODL, 1",parts:&[(0,12),]},
Syntax{pattern:b"dawprodh,1",display:"DAW PRODH, 1",parts:&[(0,12),]},
Syntax{pattern:b"dawindf0,1",display:"DAW INDF0, 1",parts:&[(0,12),]},
Syntax{pattern:b"dawindf1,1",display:"DAW INDF1, 1",parts:&[(0,12),]},
Syntax{pattern:b"decf\xff\x01,\xff\x00",display:"DECF {p1_0_0}, {p0}",parts:&[(0,5),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"decf\xff\x01,\xff\x00",display:"DECF {p1_0_0}, {p0}",parts:&[(0,5),(1,u32::MAX),(13,15),(0,u32::MAX),]},
Syntax{pattern:b"decfprodl,\xff\x00",display:"DECF PRODL, {p0}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"decfprodh,\xff\x00",display:"DECF PRODH, {p0}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"decfindf0,\xff\x00",display:"DECF INDF0, {p0}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"decfindf1,\xff\x00",display:"DECF INDF1, {p0}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"decfpc,\xff\x00",display:"DECF PC, {p0}",parts:&[(0,9),(0,u32::MAX),]},
Syntax{pattern:b"decfsz\xff\x01,\xff\x00",display:"DECFSZ {p1_0_0}, {p0}",parts:&[(0,7),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"decfsz\xff\x01,\xff\x00",display:"DECFSZ {p1_0_0}, {p0}",parts:&[(0,7),(1,u32::MAX),(15,17),(0,u32::MAX),]},
Syntax{pattern:b"decfszprodl,\xff\x00",display:"DECFSZ PRODL, {p0}",parts:&[(0,14),(0,u32::MAX),]},
Syntax{pattern:b"decfszprodh,\xff\x00",display:"DECFSZ PRODH, {p0}",parts:&[(0,14),(0,u32::MAX),]},
Syntax{pattern:b"decfszindf0,\xff\x00",display:"DECFSZ INDF0, {p0}",parts:&[(0,14),(0,u32::MAX),]},
Syntax{pattern:b"decfszindf1,\xff\x00",display:"DECFSZ INDF1, {p0}",parts:&[(0,14),(0,u32::MAX),]},
Syntax{pattern:b"decfszpc,\xff\x00",display:"DECFSZ PC, {p0}",parts:&[(0,11),(0,u32::MAX),]},
Syntax{pattern:b"dcfsnz\xff\x01,\xff\x00",display:"DCFSNZ {p1_0_0}, {p0}",parts:&[(0,7),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"dcfsnz\xff\x01,\xff\x00",display:"DCFSNZ {p1_0_0}, {p0}",parts:&[(0,7),(1,u32::MAX),(15,17),(0,u32::MAX),]},
Syntax{pattern:b"dcfsnzprodl,\xff\x00",display:"DCFSNZ PRODL, {p0}",parts:&[(0,14),(0,u32::MAX),]},
Syntax{pattern:b"dcfsnzprodh,\xff\x00",display:"DCFSNZ PRODH, {p0}",parts:&[(0,14),(0,u32::MAX),]},
Syntax{pattern:b"dcfsnzindf0,\xff\x00",display:"DCFSNZ INDF0, {p0}",parts:&[(0,14),(0,u32::MAX),]},
Syntax{pattern:b"dcfsnzindf1,\xff\x00",display:"DCFSNZ INDF1, {p0}",parts:&[(0,14),(0,u32::MAX),]},
Syntax{pattern:b"dcfsnzpc,\xff\x00",display:"DCFSNZ PC, {p0}",parts:&[(0,11),(0,u32::MAX),]},
Syntax{pattern:b"goto\xff\x00",display:"GOTO {p0_1}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"incf\xff\x01,\xff\x00",display:"INCF {p1_0_0}, {p0}",parts:&[(0,5),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"incf\xff\x01,\xff\x00",display:"INCF {p1_0_0}, {p0}",parts:&[(0,5),(1,u32::MAX),(13,15),(0,u32::MAX),]},
Syntax{pattern:b"incfprodl,\xff\x00",display:"INCF PRODL, {p0}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"incfprodh,\xff\x00",display:"INCF PRODH, {p0}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"incfindf0,\xff\x00",display:"INCF INDF0, {p0}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"incfindf1,\xff\x00",display:"INCF INDF1, {p0}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"incfpc,\xff\x00",display:"INCF PC, {p0}",parts:&[(0,9),(0,u32::MAX),]},
Syntax{pattern:b"incfsz\xff\x01,\xff\x00",display:"INCFSZ {p1_0_0}, {p0}",parts:&[(0,7),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"incfsz\xff\x01,\xff\x00",display:"INCFSZ {p1_0_0}, {p0}",parts:&[(0,7),(1,u32::MAX),(15,17),(0,u32::MAX),]},
Syntax{pattern:b"incfszprodl,\xff\x00",display:"INCFSZ PRODL, {p0}",parts:&[(0,14),(0,u32::MAX),]},
Syntax{pattern:b"incfszprodh,\xff\x00",display:"INCFSZ PRODH, {p0}",parts:&[(0,14),(0,u32::MAX),]},
Syntax{pattern:b"incfszindf0,\xff\x00",display:"INCFSZ INDF0, {p0}",parts:&[(0,14),(0,u32::MAX),]},
Syntax{pattern:b"incfszindf1,\xff\x00",display:"INCFSZ INDF1, {p0}",parts:&[(0,14),(0,u32::MAX),]},
Syntax{pattern:b"incfszpc,\xff\x00",display:"INCFSZ PC, {p0}",parts:&[(0,11),(0,u32::MAX),]},
Syntax{pattern:b"infsnz\xff\x01,\xff\x00",display:"INFSNZ {p1_0_0}, {p0}",parts:&[(0,7),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"infsnz\xff\x01,\xff\x00",display:"INFSNZ {p1_0_0}, {p0}",parts:&[(0,7),(1,u32::MAX),(15,17),(0,u32::MAX),]},
Syntax{pattern:b"infsnzprodl,\xff\x00",display:"INFSNZ PRODL, {p0}",parts:&[(0,14),(0,u32::MAX),]},
Syntax{pattern:b"infsnzprodh,\xff\x00",display:"INFSNZ PRODH, {p0}",parts:&[(0,14),(0,u32::MAX),]},
Syntax{pattern:b"infsnzindf0,\xff\x00",display:"INFSNZ INDF0, {p0}",parts:&[(0,14),(0,u32::MAX),]},
Syntax{pattern:b"infsnzindf1,\xff\x00",display:"INFSNZ INDF1, {p0}",parts:&[(0,14),(0,u32::MAX),]},
Syntax{pattern:b"infsnzpc,\xff\x00",display:"INFSNZ PC, {p0}",parts:&[(0,11),(0,u32::MAX),]},
Syntax{pattern:b"iorlw#\xff\x00",display:"IORLW #{p0_0}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"iorwf\xff\x01,\xff\x00",display:"IORWF {p1_0_0}, {p0}",parts:&[(0,6),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"iorwf\xff\x01,\xff\x00",display:"IORWF {p1_0_0}, {p0}",parts:&[(0,6),(1,u32::MAX),(14,16),(0,u32::MAX),]},
Syntax{pattern:b"iorwfprodl,\xff\x00",display:"IORWF PRODL, {p0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"iorwfprodh,\xff\x00",display:"IORWF PRODH, {p0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"iorwfindf0,\xff\x00",display:"IORWF INDF0, {p0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"iorwfindf1,\xff\x00",display:"IORWF INDF1, {p0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"iorwfpc,\xff\x00",display:"IORWF PC, {p0}",parts:&[(0,10),(0,u32::MAX),]},
Syntax{pattern:b"lcall\xff\x00",display:"LCALL {p0_0}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"movfp\xff\x00,\xff\x01",display:"MOVFP {p0_0_0}, {p1_0_0}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"movfp\xff\x00,prodl",display:"MOVFP {p0_0_0}, PRODL",parts:&[(0,6),(0,u32::MAX),(14,21),]},
Syntax{pattern:b"movfp\xff\x00,prodh",display:"MOVFP {p0_0_0}, PRODH",parts:&[(0,6),(0,u32::MAX),(14,21),]},
Syntax{pattern:b"movfp\xff\x00,indf0",display:"MOVFP {p0_0_0}, INDF0",parts:&[(0,6),(0,u32::MAX),(14,21),]},
Syntax{pattern:b"movfp\xff\x00,indf1",display:"MOVFP {p0_0_0}, INDF1",parts:&[(0,6),(0,u32::MAX),(14,21),]},
Syntax{pattern:b"movfp\xff\x00,\xff\x01",display:"MOVFP {p0_0_0}, {p1_0_0}",parts:&[(0,6),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"movfpprodl,\xff\x00",display:"MOVFP PRODL, {p1_0_0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"movfpprodl,prodl",display:"MOVFP PRODL, PRODL",parts:&[(0,18),]},
Syntax{pattern:b"movfpprodl,prodh",display:"MOVFP PRODL, PRODH",parts:&[(0,18),]},
Syntax{pattern:b"movfpprodl,indf0",display:"MOVFP PRODL, INDF0",parts:&[(0,18),]},
Syntax{pattern:b"movfpprodl,indf1",display:"MOVFP PRODL, INDF1",parts:&[(0,18),]},
Syntax{pattern:b"movfpprodh,\xff\x00",display:"MOVFP PRODH, {p1_0_0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"movfpprodh,prodl",display:"MOVFP PRODH, PRODL",parts:&[(0,18),]},
Syntax{pattern:b"movfpprodh,prodh",display:"MOVFP PRODH, PRODH",parts:&[(0,18),]},
Syntax{pattern:b"movfpprodh,indf0",display:"MOVFP PRODH, INDF0",parts:&[(0,18),]},
Syntax{pattern:b"movfpprodh,indf1",display:"MOVFP PRODH, INDF1",parts:&[(0,18),]},
Syntax{pattern:b"movfpindf0,\xff\x00",display:"MOVFP INDF0, {p1_0_0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"movfpindf0,prodl",display:"MOVFP INDF0, PRODL",parts:&[(0,18),]},
Syntax{pattern:b"movfpindf0,prodh",display:"MOVFP INDF0, PRODH",parts:&[(0,18),]},
Syntax{pattern:b"movfpindf0,indf0",display:"MOVFP INDF0, INDF0",parts:&[(0,18),]},
Syntax{pattern:b"movfpindf0,indf1",display:"MOVFP INDF0, INDF1",parts:&[(0,18),]},
Syntax{pattern:b"movfpindf1,\xff\x00",display:"MOVFP INDF1, {p1_0_0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"movfpindf1,prodl",display:"MOVFP INDF1, PRODL",parts:&[(0,18),]},
Syntax{pattern:b"movfpindf1,prodh",display:"MOVFP INDF1, PRODH",parts:&[(0,18),]},
Syntax{pattern:b"movfpindf1,indf0",display:"MOVFP INDF1, INDF0",parts:&[(0,18),]},
Syntax{pattern:b"movfpindf1,indf1",display:"MOVFP INDF1, INDF1",parts:&[(0,18),]},
Syntax{pattern:b"movfppc,\xff\x00",display:"MOVFP PC, {p1_0_0}",parts:&[(0,10),(0,u32::MAX),]},
Syntax{pattern:b"movfppc,prodl",display:"MOVFP PC, PRODL",parts:&[(0,15),]},
Syntax{pattern:b"movfppc,prodh",display:"MOVFP PC, PRODH",parts:&[(0,15),]},
Syntax{pattern:b"movfppc,indf0",display:"MOVFP PC, INDF0",parts:&[(0,15),]},
Syntax{pattern:b"movfppc,indf1",display:"MOVFP PC, INDF1",parts:&[(0,15),]},
Syntax{pattern:b"movfp\xff\x00,pc",display:"MOVFP {p0_0_0}, PC",parts:&[(0,6),(0,u32::MAX),(14,18),]},
Syntax{pattern:b"movfpprodl,pc",display:"MOVFP PRODL, PC",parts:&[(0,15),]},
Syntax{pattern:b"movfpprodh,pc",display:"MOVFP PRODH, PC",parts:&[(0,15),]},
Syntax{pattern:b"movfpindf0,pc",display:"MOVFP INDF0, PC",parts:&[(0,15),]},
Syntax{pattern:b"movfpindf1,pc",display:"MOVFP INDF1, PC",parts:&[(0,15),]},
Syntax{pattern:b"movfppc,pc",display:"MOVFP PC, PC",parts:&[(0,12),]},
Syntax{pattern:b"movlb#\xff\x00",display:"MOVLB #{p0_0}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"movlr#\xff\x00",display:"MOVLR #{p0_0}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"movlw#\xff\x00",display:"MOVLW #{p0_0}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"movpf\xff\x00,\xff\x01",display:"MOVPF {p0_0_0}, {p1_0_0}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"movpf\xff\x00,prodl",display:"MOVPF {p0_0_0}, PRODL",parts:&[(0,6),(0,u32::MAX),(14,21),]},
Syntax{pattern:b"movpf\xff\x00,prodh",display:"MOVPF {p0_0_0}, PRODH",parts:&[(0,6),(0,u32::MAX),(14,21),]},
Syntax{pattern:b"movpf\xff\x00,indf0",display:"MOVPF {p0_0_0}, INDF0",parts:&[(0,6),(0,u32::MAX),(14,21),]},
Syntax{pattern:b"movpf\xff\x00,indf1",display:"MOVPF {p0_0_0}, INDF1",parts:&[(0,6),(0,u32::MAX),(14,21),]},
Syntax{pattern:b"movpf\xff\x00,\xff\x01",display:"MOVPF {p0_0_0}, {p1_0_0}",parts:&[(0,6),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"movpfprodl,\xff\x00",display:"MOVPF PRODL, {p1_0_0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"movpfprodl,prodl",display:"MOVPF PRODL, PRODL",parts:&[(0,18),]},
Syntax{pattern:b"movpfprodl,prodh",display:"MOVPF PRODL, PRODH",parts:&[(0,18),]},
Syntax{pattern:b"movpfprodl,indf0",display:"MOVPF PRODL, INDF0",parts:&[(0,18),]},
Syntax{pattern:b"movpfprodl,indf1",display:"MOVPF PRODL, INDF1",parts:&[(0,18),]},
Syntax{pattern:b"movpfprodh,\xff\x00",display:"MOVPF PRODH, {p1_0_0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"movpfprodh,prodl",display:"MOVPF PRODH, PRODL",parts:&[(0,18),]},
Syntax{pattern:b"movpfprodh,prodh",display:"MOVPF PRODH, PRODH",parts:&[(0,18),]},
Syntax{pattern:b"movpfprodh,indf0",display:"MOVPF PRODH, INDF0",parts:&[(0,18),]},
Syntax{pattern:b"movpfprodh,indf1",display:"MOVPF PRODH, INDF1",parts:&[(0,18),]},
Syntax{pattern:b"movpfindf0,\xff\x00",display:"MOVPF INDF0, {p1_0_0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"movpfindf0,prodl",display:"MOVPF INDF0, PRODL",parts:&[(0,18),]},
Syntax{pattern:b"movpfindf0,prodh",display:"MOVPF INDF0, PRODH",parts:&[(0,18),]},
Syntax{pattern:b"movpfindf0,indf0",display:"MOVPF INDF0, INDF0",parts:&[(0,18),]},
Syntax{pattern:b"movpfindf0,indf1",display:"MOVPF INDF0, INDF1",parts:&[(0,18),]},
Syntax{pattern:b"movpfindf1,\xff\x00",display:"MOVPF INDF1, {p1_0_0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"movpfindf1,prodl",display:"MOVPF INDF1, PRODL",parts:&[(0,18),]},
Syntax{pattern:b"movpfindf1,prodh",display:"MOVPF INDF1, PRODH",parts:&[(0,18),]},
Syntax{pattern:b"movpfindf1,indf0",display:"MOVPF INDF1, INDF0",parts:&[(0,18),]},
Syntax{pattern:b"movpfindf1,indf1",display:"MOVPF INDF1, INDF1",parts:&[(0,18),]},
Syntax{pattern:b"movpfpc,\xff\x00",display:"MOVPF PC, {p1_0_0}",parts:&[(0,10),(0,u32::MAX),]},
Syntax{pattern:b"movpfpc,prodl",display:"MOVPF PC, PRODL",parts:&[(0,15),]},
Syntax{pattern:b"movpfpc,prodh",display:"MOVPF PC, PRODH",parts:&[(0,15),]},
Syntax{pattern:b"movpfpc,indf0",display:"MOVPF PC, INDF0",parts:&[(0,15),]},
Syntax{pattern:b"movpfpc,indf1",display:"MOVPF PC, INDF1",parts:&[(0,15),]},
Syntax{pattern:b"movpf\xff\x00,pc",display:"MOVPF {p0_0_0}, PC",parts:&[(0,6),(0,u32::MAX),(14,18),]},
Syntax{pattern:b"movpfprodl,pc",display:"MOVPF PRODL, PC",parts:&[(0,15),]},
Syntax{pattern:b"movpfprodh,pc",display:"MOVPF PRODH, PC",parts:&[(0,15),]},
Syntax{pattern:b"movpfindf0,pc",display:"MOVPF INDF0, PC",parts:&[(0,15),]},
Syntax{pattern:b"movpfindf1,pc",display:"MOVPF INDF1, PC",parts:&[(0,15),]},
Syntax{pattern:b"movpfpc,pc",display:"MOVPF PC, PC",parts:&[(0,12),]},
Syntax{pattern:b"movwf\xff\x00",display:"MOVWF {p0_0_0}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"movwfprodl",display:"MOVWF PRODL",parts:&[(0,11),]},
Syntax{pattern:b"movwfprodh",display:"MOVWF PRODH",parts:&[(0,11),]},
Syntax{pattern:b"movwfindf0",display:"MOVWF INDF0",parts:&[(0,11),]},
Syntax{pattern:b"movwfindf1",display:"MOVWF INDF1",parts:&[(0,11),]},
Syntax{pattern:b"movwfpc",display:"MOVWF PC",parts:&[(0,8),]},
Syntax{pattern:b"mullw#\xff\x00",display:"MULLW #{p0_0}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"mullwf\xff\x00",display:"MULLWF {p0_0_0}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"mullwfprodl",display:"MULLWF PRODL",parts:&[(0,12),]},
Syntax{pattern:b"mullwfprodh",display:"MULLWF PRODH",parts:&[(0,12),]},
Syntax{pattern:b"mullwfindf0",display:"MULLWF INDF0",parts:&[(0,12),]},
Syntax{pattern:b"mullwfindf1",display:"MULLWF INDF1",parts:&[(0,12),]},
Syntax{pattern:b"mullwfpc",display:"MULLWF PC",parts:&[(0,9),]},
Syntax{pattern:b"negw\xff\x00,0",display:"NEGW {p1_0_0}, 0",parts:&[(0,5),(0,u32::MAX),(13,16),]},
Syntax{pattern:b"negwprodl,0",display:"NEGW PRODL, 0",parts:&[(0,13),]},
Syntax{pattern:b"negwprodh,0",display:"NEGW PRODH, 0",parts:&[(0,13),]},
Syntax{pattern:b"negwindf0,0",display:"NEGW INDF0, 0",parts:&[(0,13),]},
Syntax{pattern:b"negwindf1,0",display:"NEGW INDF1, 0",parts:&[(0,13),]},
Syntax{pattern:b"negw\xff\x00,1",display:"NEGW {p1_0_0}, 1",parts:&[(0,5),(0,u32::MAX),(13,16),]},
Syntax{pattern:b"negwprodl,1",display:"NEGW PRODL, 1",parts:&[(0,13),]},
Syntax{pattern:b"negwprodh,1",display:"NEGW PRODH, 1",parts:&[(0,13),]},
Syntax{pattern:b"negwindf0,1",display:"NEGW INDF0, 1",parts:&[(0,13),]},
Syntax{pattern:b"negwindf1,1",display:"NEGW INDF1, 1",parts:&[(0,13),]},
Syntax{pattern:b"nop",display:"NOP",parts:&[(0,3),]},
Syntax{pattern:b"retfie",display:"RETFIE",parts:&[(0,6),]},
Syntax{pattern:b"retlw#\xff\x00",display:"RETLW #{p0_0}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"return",display:"RETURN",parts:&[(0,6),]},
Syntax{pattern:b"rlcf\xff\x01,\xff\x00",display:"RLCF {p1_0_0}, {p0}",parts:&[(0,5),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"rlcf\xff\x01,\xff\x00",display:"RLCF {p1_0_0}, {p0}",parts:&[(0,5),(1,u32::MAX),(13,15),(0,u32::MAX),]},
Syntax{pattern:b"rlcfprodl,\xff\x00",display:"RLCF PRODL, {p0}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"rlcfprodh,\xff\x00",display:"RLCF PRODH, {p0}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"rlcfindf0,\xff\x00",display:"RLCF INDF0, {p0}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"rlcfindf1,\xff\x00",display:"RLCF INDF1, {p0}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"rlcfpc,\xff\x00",display:"RLCF PC, {p0}",parts:&[(0,9),(0,u32::MAX),]},
Syntax{pattern:b"rlncf\xff\x01,\xff\x00",display:"RLNCF {p1_0_0}, {p0}",parts:&[(0,6),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"rlncf\xff\x01,\xff\x00",display:"RLNCF {p1_0_0}, {p0}",parts:&[(0,6),(1,u32::MAX),(14,16),(0,u32::MAX),]},
Syntax{pattern:b"rlncfprodl,\xff\x00",display:"RLNCF PRODL, {p0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"rlncfprodh,\xff\x00",display:"RLNCF PRODH, {p0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"rlncfindf0,\xff\x00",display:"RLNCF INDF0, {p0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"rlncfindf1,\xff\x00",display:"RLNCF INDF1, {p0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"rlncfpc,\xff\x00",display:"RLNCF PC, {p0}",parts:&[(0,10),(0,u32::MAX),]},
Syntax{pattern:b"rrcf\xff\x01,\xff\x00",display:"RRCF {p1_0_0}, {p0}",parts:&[(0,5),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"rrcf\xff\x01,\xff\x00",display:"RRCF {p1_0_0}, {p0}",parts:&[(0,5),(1,u32::MAX),(13,15),(0,u32::MAX),]},
Syntax{pattern:b"rrcfprodl,\xff\x00",display:"RRCF PRODL, {p0}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"rrcfprodh,\xff\x00",display:"RRCF PRODH, {p0}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"rrcfindf0,\xff\x00",display:"RRCF INDF0, {p0}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"rrcfindf1,\xff\x00",display:"RRCF INDF1, {p0}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"rrcfpc,\xff\x00",display:"RRCF PC, {p0}",parts:&[(0,9),(0,u32::MAX),]},
Syntax{pattern:b"rrncf\xff\x01,\xff\x00",display:"RRNCF {p1_0_0}, {p0}",parts:&[(0,6),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"rrncf\xff\x01,\xff\x00",display:"RRNCF {p1_0_0}, {p0}",parts:&[(0,6),(1,u32::MAX),(14,16),(0,u32::MAX),]},
Syntax{pattern:b"rrncfprodl,\xff\x00",display:"RRNCF PRODL, {p0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"rrncfprodh,\xff\x00",display:"RRNCF PRODH, {p0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"rrncfindf0,\xff\x00",display:"RRNCF INDF0, {p0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"rrncfindf1,\xff\x00",display:"RRNCF INDF1, {p0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"rrncfpc,\xff\x00",display:"RRNCF PC, {p0}",parts:&[(0,10),(0,u32::MAX),]},
Syntax{pattern:b"setf\xff\x00,0",display:"SETF {p1_0_0}, 0",parts:&[(0,5),(0,u32::MAX),(13,16),]},
Syntax{pattern:b"setfprodl,0",display:"SETF PRODL, 0",parts:&[(0,13),]},
Syntax{pattern:b"setfprodh,0",display:"SETF PRODH, 0",parts:&[(0,13),]},
Syntax{pattern:b"setfindf0,0",display:"SETF INDF0, 0",parts:&[(0,13),]},
Syntax{pattern:b"setfindf1,0",display:"SETF INDF1, 0",parts:&[(0,13),]},
Syntax{pattern:b"setf\xff\x00,1",display:"SETF {p1_0_0}, 1",parts:&[(0,5),(0,u32::MAX),(13,16),]},
Syntax{pattern:b"setfprodl,1",display:"SETF PRODL, 1",parts:&[(0,13),]},
Syntax{pattern:b"setfprodh,1",display:"SETF PRODH, 1",parts:&[(0,13),]},
Syntax{pattern:b"setfindf0,1",display:"SETF INDF0, 1",parts:&[(0,13),]},
Syntax{pattern:b"setfindf1,1",display:"SETF INDF1, 1",parts:&[(0,13),]},
Syntax{pattern:b"setfalusta,0",display:"SETF ALUSTA, 0",parts:&[(0,14),]},
Syntax{pattern:b"setfalusta,1",display:"SETF ALUSTA, 1",parts:&[(0,14),]},
Syntax{pattern:b"sleep",display:"SLEEP",parts:&[(0,5),]},
Syntax{pattern:b"sublw#\xff\x00",display:"SUBLW #{p0_0}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"subwf\xff\x01,\xff\x00",display:"SUBWF {p1_0_0}, {p0}",parts:&[(0,6),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"subwf\xff\x01,\xff\x00",display:"SUBWF {p1_0_0}, {p0}",parts:&[(0,6),(1,u32::MAX),(14,16),(0,u32::MAX),]},
Syntax{pattern:b"subwfprodl,\xff\x00",display:"SUBWF PRODL, {p0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"subwfprodh,\xff\x00",display:"SUBWF PRODH, {p0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"subwfindf0,\xff\x00",display:"SUBWF INDF0, {p0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"subwfindf1,\xff\x00",display:"SUBWF INDF1, {p0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"subwfpc,\xff\x00",display:"SUBWF PC, {p0}",parts:&[(0,10),(0,u32::MAX),]},
Syntax{pattern:b"subwfb\xff\x01,\xff\x00",display:"SUBWFB {p1_0_0}, {p0}",parts:&[(0,7),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"subwfb\xff\x01,\xff\x00",display:"SUBWFB {p1_0_0}, {p0}",parts:&[(0,7),(1,u32::MAX),(15,17),(0,u32::MAX),]},
Syntax{pattern:b"subwfbprodl,\xff\x00",display:"SUBWFB PRODL, {p0}",parts:&[(0,14),(0,u32::MAX),]},
Syntax{pattern:b"subwfbprodh,\xff\x00",display:"SUBWFB PRODH, {p0}",parts:&[(0,14),(0,u32::MAX),]},
Syntax{pattern:b"subwfbindf0,\xff\x00",display:"SUBWFB INDF0, {p0}",parts:&[(0,14),(0,u32::MAX),]},
Syntax{pattern:b"subwfbindf1,\xff\x00",display:"SUBWFB INDF1, {p0}",parts:&[(0,14),(0,u32::MAX),]},
Syntax{pattern:b"subwfbpc,\xff\x00",display:"SUBWFB PC, {p0}",parts:&[(0,11),(0,u32::MAX),]},
Syntax{pattern:b"swapf\xff\x01,\xff\x00",display:"SWAPF {p1_0_0}, {p0}",parts:&[(0,6),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"swapf\xff\x01,\xff\x00",display:"SWAPF {p1_0_0}, {p0}",parts:&[(0,6),(1,u32::MAX),(14,16),(0,u32::MAX),]},
Syntax{pattern:b"swapfprodl,\xff\x00",display:"SWAPF PRODL, {p0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"swapfprodh,\xff\x00",display:"SWAPF PRODH, {p0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"swapfindf0,\xff\x00",display:"SWAPF INDF0, {p0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"swapfindf1,\xff\x00",display:"SWAPF INDF1, {p0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"swapfpc,\xff\x00",display:"SWAPF PC, {p0}",parts:&[(0,10),(0,u32::MAX),]},
Syntax{pattern:b"tablrd\xff\x00,\xff\x01,\xff\x02",display:"TABLRD {p0_0}, {p1}, {p3_0_0}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"tablrd\xff\x00,\xff\x01,prodl",display:"TABLRD {p0_0}, {p1}, PRODL",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),(19,26),]},
Syntax{pattern:b"tablrd\xff\x00,\xff\x01,prodh",display:"TABLRD {p0_0}, {p1}, PRODH",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),(19,26),]},
Syntax{pattern:b"tablrd\xff\x00,\xff\x01,indf0",display:"TABLRD {p0_0}, {p1}, INDF0",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),(19,26),]},
Syntax{pattern:b"tablrd\xff\x00,\xff\x01,indf1",display:"TABLRD {p0_0}, {p1}, INDF1",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),(19,26),]},
Syntax{pattern:b"tablwt\xff\x00,\xff\x01,\xff\x02",display:"TABLWT {p0_0}, {p1}, {p3_0_0}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX-1),(2,u32::MAX),]},
Syntax{pattern:b"tablwt\xff\x00,\xff\x01,prodl",display:"TABLWT {p0_0}, {p1}, PRODL",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),(19,26),]},
Syntax{pattern:b"tablwt\xff\x00,\xff\x01,prodh",display:"TABLWT {p0_0}, {p1}, PRODH",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),(19,26),]},
Syntax{pattern:b"tablwt\xff\x00,\xff\x01,indf0",display:"TABLWT {p0_0}, {p1}, INDF0",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),(19,26),]},
Syntax{pattern:b"tablwt\xff\x00,\xff\x01,indf1",display:"TABLWT {p0_0}, {p1}, INDF1",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),(19,26),]},
Syntax{pattern:b"tablwt\xff\x00,\xff\x01,pc",display:"TABLWT {p0_0}, {p1}, PC",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),(19,23),]},
Syntax{pattern:b"tlrd\xff\x00,\xff\x01",display:"TLRD {p0_0}, {p1_0_0}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"tlrd\xff\x00,prodl",display:"TLRD {p0_0}, PRODL",parts:&[(0,5),(0,u32::MAX),(11,18),]},
Syntax{pattern:b"tlrd\xff\x00,prodh",display:"TLRD {p0_0}, PRODH",parts:&[(0,5),(0,u32::MAX),(11,18),]},
Syntax{pattern:b"tlrd\xff\x00,indf0",display:"TLRD {p0_0}, INDF0",parts:&[(0,5),(0,u32::MAX),(11,18),]},
Syntax{pattern:b"tlrd\xff\x00,indf1",display:"TLRD {p0_0}, INDF1",parts:&[(0,5),(0,u32::MAX),(11,18),]},
Syntax{pattern:b"tlwt\xff\x00,\xff\x01",display:"TLWT {p0_0}, {p1_0_0}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"tlwt\xff\x00,prodl",display:"TLWT {p0_0}, PRODL",parts:&[(0,5),(0,u32::MAX),(11,18),]},
Syntax{pattern:b"tlwt\xff\x00,prodh",display:"TLWT {p0_0}, PRODH",parts:&[(0,5),(0,u32::MAX),(11,18),]},
Syntax{pattern:b"tlwt\xff\x00,indf0",display:"TLWT {p0_0}, INDF0",parts:&[(0,5),(0,u32::MAX),(11,18),]},
Syntax{pattern:b"tlwt\xff\x00,indf1",display:"TLWT {p0_0}, INDF1",parts:&[(0,5),(0,u32::MAX),(11,18),]},
Syntax{pattern:b"tlwt\xff\x00,pc",display:"TLWT {p0_0}, PC",parts:&[(0,5),(0,u32::MAX),(11,15),]},
Syntax{pattern:b"tstfsz\xff\x00",display:"TSTFSZ {p0_0_0}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"tstfszprodl",display:"TSTFSZ PRODL",parts:&[(0,12),]},
Syntax{pattern:b"tstfszprodh",display:"TSTFSZ PRODH",parts:&[(0,12),]},
Syntax{pattern:b"tstfszindf0",display:"TSTFSZ INDF0",parts:&[(0,12),]},
Syntax{pattern:b"tstfszindf1",display:"TSTFSZ INDF1",parts:&[(0,12),]},
Syntax{pattern:b"tstfszpc",display:"TSTFSZ PC",parts:&[(0,9),]},
Syntax{pattern:b"xorlw#\xff\x00",display:"XORLW #{p0_0}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"xorwf\xff\x01,\xff\x00",display:"XORWF {p1_0_0}, {p0}",parts:&[(0,6),(1,u32::MAX-1),(0,u32::MAX),]},
Syntax{pattern:b"xorwf\xff\x01,\xff\x00",display:"XORWF {p1_0_0}, {p0}",parts:&[(0,6),(1,u32::MAX),(14,16),(0,u32::MAX),]},
Syntax{pattern:b"xorwfprodl,\xff\x00",display:"XORWF PRODL, {p0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"xorwfprodh,\xff\x00",display:"XORWF PRODH, {p0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"xorwfindf0,\xff\x00",display:"XORWF INDF0, {p0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"xorwfindf1,\xff\x00",display:"XORWF INDF1, {p0}",parts:&[(0,13),(0,u32::MAX),]},
Syntax{pattern:b"xorwfpc,\xff\x00",display:"XORWF PC, {p0}",parts:&[(0,10),(0,u32::MAX),]},
];
static SYNTAX_INDEX:&[u32]=&[0,1,2,3,4,2,2,5,6,7,8,9,10,11,12,10,10,13,14,15,16,17,18,19,20,18,18,21,22,23,24,24,25,26,24,24,27,28,29,30,31,32,33,34,35,36,37,38,38,39,40,38,38,41,42,43,44,45,46,47,48,49,50,51,52,52,53,54,52,52,55,56,57,58,59,60,61,62,62,63,64,62,62,65,66,67,68,69,70,71,72,72,73,74,72,72,75,76,77,78,79,79,80,81,79,79,82,83,84,84,85,86,84,84,87,88,89,90,91,92,93,94,95,93,93,96,97,98,99,99,100,101,99,99,102,103,104,105,105,106,107,105,105,108,109,110,111,111,112,113,111,111,114,115,116,117,117,118,119,117,117,120,121,122,122,123,124,122,122,125,126,127,128,129,130,128,128,131,132,133,134,135,136,137,135,135,138,139,140,141,142,143,144,142,142,145,146,147,148,149,150,151,152,150,150,153,154,155,156,157,158,159,157,157,160,161,162,163,164,165,166,164,164,167,168,169,170,171,172,173,174,172,172,175,176,177,178,179,179,180,181,179,182,183,184,184,180,181,184,182,183,185,185,186,187,185,188,189,190,190,191,192,190,193,194,184,184,180,181,184,182,183,184,184,180,181,184,182,183,195,195,196,197,195,198,199,200,200,201,202,200,203,204,205,205,206,207,205,208,209,210,210,211,212,210,210,213,214,215,216,217,218,219,219,220,221,219,219,222,223,224,224,220,221,224,224,222,223,225,225,226,227,225,225,228,229,230,230,231,232,230,230,233,234,224,224,220,221,224,224,222,223,235,235,236,237,235,235,238,239,240,240,241,242,240,240,243,244,245,245,246,247,245,245,248,249,250,250,251,252,250,253,254,255,256,256,257,258,256,256,259,260,261,262,263,263,264,265,263,263,266,267,268,269,269,270,271,269,269,272,273,274,274,275,276,274,274,277,278,279,280,281,282,283,284,285,286,284,284,287,288,289,290,291,292,293,291,291,294,295,296,297,298,299,300,298,298,301,302,303,304,305,306,307,305,305,308,309,310,311,311,312,313,311,311,314,315,316,316,317,318,316,316,319,320,321,322,323,324,325,326,327,328,326,326,329,330,331,332,333,334,335,333,333,336,337,338,339,340,341,342,340,340,343,344,345,346,346,347,348,346,346,349,350,351,351,352,353,351,351,354,355,356,357,357,358,359,357,357,360,361,362,362,363,364,362,362,365,366,367,368,368,369,370,368,368,371,372,373,374,375,376,377,378,376,376,379,380,381,];
static MNEMONICS: &[(&str,&[u32],&[u32])] = &[
("addlw",&[0,],&[]),
("addwf",&[1,2,3,4,5,6,7,8,9,10,],&[]),
("addwfc",&[11,12,13,14,15,16,17,18,19,],&[]),
("andlw",&[20,],&[]),
("andwf",&[21,22,23,24,25,26,27,28,29,],&[]),
("bcf",&[30,31,32,33,34,35,36,37,38,39,40,41,42,43,44,45,46,],&[]),
("bsf",&[47,48,49,50,51,52,53,54,55,56,57,58,59,60,61,62,63,],&[]),
("btfsc",&[64,65,66,67,68,69,70,71,72,73,74,75,76,],&[]),
("btfss",&[77,78,79,80,81,82,83,84,85,86,87,88,89,],&[]),
("btg",&[90,91,92,93,94,95,96,97,98,],&[]),
("call",&[99,],&[]),
("clrf",&[100,101,102,103,104,105,106,107,108,109,110,111,112,113,114,115,116,117,],&[]),
("clrwdt",&[118,],&[]),
("comf",&[119,120,121,122,123,124,125,126,127,],&[]),
("cpfseq",&[128,129,130,131,132,133,134,135,136,],&[]),
("cpfsgt",&[137,138,139,140,141,142,143,144,145,],&[]),
("cpfslt",&[146,147,148,149,150,151,152,153,154,],&[]),
("daw",&[155,156,157,158,159,160,161,162,163,164,165,166,167,168,169,170,],&[]),
("dcfsnz",&[189,190,191,192,193,194,195,196,197,],&[]),
("decf",&[171,172,173,174,175,176,177,178,179,],&[]),
("decfsz",&[180,181,182,183,184,185,186,187,188,],&[]),
("goto",&[198,],&[]),
("incf",&[199,200,201,202,203,204,205,206,207,],&[]),
("incfsz",&[208,209,210,211,212,213,214,215,216,],&[]),
("infsnz",&[217,218,219,220,221,222,223,224,225,],&[]),
("iorlw",&[226,],&[]),
("iorwf",&[227,228,229,230,231,232,233,234,235,],&[]),
("lcall",&[236,],&[]),
("movfp",&[237,238,239,240,241,242,243,244,245,246,247,248,249,250,251,252,253,254,255,256,257,258,259,260,261,262,263,264,265,266,267,268,269,270,271,272,273,274,275,276,277,278,279,280,281,282,283,284,285,286,287,288,289,290,291,292,293,294,295,296,297,298,299,300,301,302,303,304,305,306,307,308,],&[]),
("movlb",&[309,],&[]),
("movlr",&[310,],&[]),
("movlw",&[311,],&[]),
("movpf",&[312,313,314,315,316,317,318,319,320,321,322,323,324,325,326,327,328,329,330,331,332,333,334,335,336,337,338,339,340,341,342,343,344,345,346,347,348,349,350,351,352,353,354,355,356,357,358,359,360,361,362,363,364,365,366,367,368,369,370,371,372,373,374,375,376,377,378,379,380,381,382,383,],&[]),
("movwf",&[384,385,386,387,388,389,390,391,392,],&[]),
("mullw",&[393,],&[]),
("mullwf",&[394,395,396,397,398,399,400,401,402,],&[]),
("negw",&[403,404,405,406,407,408,409,410,411,412,413,414,415,416,417,418,],&[]),
("nop",&[419,],&[]),
("retfie",&[420,],&[]),
("retlw",&[421,],&[]),
("return",&[422,],&[]),
("rlcf",&[423,424,425,426,427,428,429,430,431,],&[]),
("rlncf",&[432,433,434,435,436,437,438,439,440,],&[]),
("rrcf",&[441,442,443,444,445,446,447,448,449,],&[]),
("rrncf",&[450,451,452,453,454,455,456,457,458,],&[]),
("setf",&[459,460,461,462,463,464,465,466,467,468,469,470,471,472,473,474,475,476,],&[]),
("sleep",&[477,],&[]),
("sublw",&[478,],&[]),
("subwf",&[479,480,481,482,483,484,485,486,487,],&[]),
("subwfb",&[488,489,490,491,492,493,494,495,496,],&[]),
("swapf",&[497,498,499,500,501,502,503,504,505,],&[]),
("tablrd",&[506,507,508,509,510,511,512,513,],&[]),
("tablwt",&[514,515,516,517,518,519,520,521,522,],&[]),
("tlrd",&[523,524,525,526,527,528,529,530,],&[]),
("tlwt",&[531,532,533,534,535,536,537,538,539,],&[]),
("tstfsz",&[540,541,542,543,544,545,546,547,548,],&[]),
("xorlw",&[549,],&[]),
("xorwf",&[550,551,552,553,554,555,556,557,558,],&[]),
];
static DYNAMIC_MNEMONICS:&[u32]=&[];
static DYNAMIC_MNEMONICS_SHORTEST:&[u32]=&[];
pub static FEATURE_SETS: &[(&str,&[&str])] = &[
("default",&["pic-pic17",]),
("pic17",&["pic-pic17",]),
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
