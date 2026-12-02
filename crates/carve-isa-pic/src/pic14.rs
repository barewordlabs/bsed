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
Domain{min:0,max:7,step:1,exact:true},
Domain{min:0,max:127,step:1,exact:true},
Domain{min:0,max:1,step:1,exact:true},
Domain{min:0,max:3,step:1,exact:true},
Domain{min:112,max:127,step:1,exact:true},
Domain{min:0,max:11,step:1,exact:false},
Domain{min:0,max:2047,step:1,exact:true},
Domain{min:0,max:15,step:1,exact:true},
Domain{min:0,max:4094,step:2,exact:true},
Domain{min:1,max:3,step:1,exact:true},
Domain{min:-32,max:31,step:1,exact:true},
Domain{min:0,max:11,step:1,exact:true},
Domain{min:-512,max:510,step:2,exact:true},
Domain{min:0,max:31,step:1,exact:true},
Domain{min:0,max:63,step:1,exact:true},
];
static OPERAND_NAMES:&[&[(&str,u64)]]=&[
&[],
&[("f",1),("w",0),],
&[("fsr",4),("indf",0),("intcon",11),("pcl",2),("pclath",10),("status",3),],
&[("5",1),("6",2),("7",3),],
&[("fsr0",0),("fsr1",1),],
&[("bsr",8),("fsr0h",5),("fsr0l",4),("fsr1h",7),("fsr1l",6),("indf0",0),("indf1",1),("intcon",11),("pcl",2),("pclath",10),("status",3),("w",9),],
&[("gie",7),("inte",4),("intf",1),("iocie",3),("iocif",0),("peie",6),("tmr0ie",5),("tmr0if",2),],
];
static COMMA_NAMES:&[&[&str]]=&[
&[],
&["w, ","f, ",],
&["INDF, ","","PCL, ","STATUS, ","FSR, ","","","","","","PCLATH, ","INTCON, ","","","","",],
&["","5, ","6, ","7, ",],
&["FSR0, ","FSR1, ",],
&["INDF0, ","INDF1, ","PCL, ","STATUS, ","FSR0L, ","FSR0H, ","FSR1L, ","FSR1H, ","BSR, ","W, ","PCLATH, ","INTCON, ","","","","",],
&["IOCIF, ","INTF, ","TMR0IF, ","IOCIE, ","INTE, ","TMR0IE, ","PEIE, ","GIE, ",],
];
static REGISTER_NAMES_0:&[&str]=&["w","f",];
static REGISTER_NAMES_1:&[&str]=&["INDF","","PCL","STATUS","FSR","","","","","","PCLATH","INTCON","","","","",];
static REGISTER_NAMES_2:&[&str]=&["","5","6","7",];
static REGISTER_NAMES_3:&[&str]=&["FSR0","FSR1",];
static REGISTER_NAMES_4:&[&str]=&["INDF0","INDF1","PCL","STATUS","FSR0L","FSR0H","FSR1L","FSR1H","BSR","W","PCLATH","INTCON","","","","",];
static REGISTER_NAMES_5:&[&str]=&["IOCIF","INTF","TMR0IF","IOCIE","INTE","TMR0IE","PEIE","GIE",];
static FEATURES_0:&[&str]=&["pic-pic14",];
static FEATURES_1:&[&str]=&["pic-pic14-enhanced",];
static FEATURES_2:&[&str]=&["pic-pic14","ghidra-macros",];
static FEATURES_3:&[&str]=&["pic-pic14-enhanced","ghidra-macros",];
static OPERANDS_0:&[Operand]=&[Operand{name:"p0_0",kind:"immediate",class:"k8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:1},BitSlice{instruction:14,value:1,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:1},];
static OPERANDS_1:&[Operand]=&[Operand{name:"p0_0",kind:"immediate",class:"f7",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:7},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:7,domain_index:2},Operand{name:"p1",kind:"register",class:"sleigh-enumeration",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:7,value:0,width:1},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:1,domain_index:3},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:4},];
static OPERANDS_2:&[Operand]=&[Operand{name:"p0_1",kind:"immediate",class:"fv",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:112,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:4},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:4,domain_index:5},Operand{name:"p1",kind:"register",class:"sleigh-enumeration",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:7,value:0,width:1},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:1,domain_index:3},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:4},];
static OPERANDS_3:&[Operand]=&[Operand{name:"p1",kind:"register",class:"sleigh-enumeration",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:7,value:0,width:1},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:1,domain_index:3},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:4},];
static OPERANDS_4:&[Operand]=&[Operand{name:"p0",kind:"register",class:"sleigh-enumeration",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:6},Operand{name:"p1",kind:"register",class:"sleigh-enumeration",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:7,value:0,width:1},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:1,domain_index:3},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:4},];
static OPERANDS_5:&[Operand]=&[Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:4},];
static OPERANDS_6:&[Operand]=&[Operand{name:"p0_0",kind:"immediate",class:"k8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:4},];
static OPERANDS_7:&[Operand]=&[Operand{name:"p0_0",kind:"immediate",class:"f7",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:7},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:7,domain_index:2},Operand{name:"p1_0",kind:"immediate",class:"b3",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:7,value:0,width:1},BitSlice{instruction:8,value:1,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:1},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:4},];
static OPERANDS_8:&[Operand]=&[Operand{name:"p0_1",kind:"immediate",class:"fv",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:112,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:4},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:4,domain_index:5},Operand{name:"p1_0",kind:"immediate",class:"b3",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:7,value:0,width:1},BitSlice{instruction:8,value:1,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:1},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:4},];
static OPERANDS_9:&[Operand]=&[Operand{name:"p1_0",kind:"immediate",class:"b3",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:7,value:0,width:1},BitSlice{instruction:8,value:1,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:1},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:4},];
static OPERANDS_10:&[Operand]=&[Operand{name:"p0",kind:"register",class:"sleigh-enumeration",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:6},Operand{name:"p1_0",kind:"immediate",class:"b3",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:7,value:0,width:1},BitSlice{instruction:8,value:1,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:1},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:4},];
static OPERANDS_11:&[Operand]=&[Operand{name:"p2",kind:"immediate",class:"IntConBits",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:7,value:0,width:1},BitSlice{instruction:8,value:1,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:1},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:4},];
static OPERANDS_12:&[Operand]=&[Operand{name:"p0_0",kind:"immediate",class:"b3",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:7,value:0,width:1},BitSlice{instruction:8,value:1,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:1},Operand{name:"p1_0",kind:"immediate",class:"f7",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:7},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:7,domain_index:2},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:4},];
static OPERANDS_13:&[Operand]=&[Operand{name:"p0_0",kind:"immediate",class:"b3",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:7,value:0,width:1},BitSlice{instruction:8,value:1,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:1},Operand{name:"p1_1",kind:"immediate",class:"fv",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:112,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:4},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:4,domain_index:5},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:4},];
static OPERANDS_14:&[Operand]=&[Operand{name:"p0_0",kind:"immediate",class:"b3",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:7,value:0,width:1},BitSlice{instruction:8,value:1,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:1},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:4},];
static OPERANDS_15:&[Operand]=&[Operand{name:"p0_0",kind:"immediate",class:"b3",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:7,value:0,width:1},BitSlice{instruction:8,value:1,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:1},Operand{name:"p1",kind:"register",class:"sleigh-enumeration",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:6},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:4},];
static OPERANDS_16:&[Operand]=&[Operand{name:"p1_0",kind:"immediate",class:"k11",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:11,domain_index:7},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:2},BitSlice{instruction:30,value:2,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:4,domain_index:8},];
static OPERANDS_17:&[Operand]=&[Operand{name:"p0_0",kind:"address",class:"k11",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:2,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:12,pc_wrap_bits:14,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:8},BitSlice{instruction:8,value:8,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:11,domain_index:9},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:4},];
static OPERANDS_18:&[Operand]=&[Operand{name:"p0_0",kind:"immediate",class:"f7",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:7},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:7,domain_index:2},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:4},];
static OPERANDS_19:&[Operand]=&[Operand{name:"p0_1",kind:"immediate",class:"fv",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:112,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:4},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:4,domain_index:5},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:4},];
static OPERANDS_20:&[Operand]=&[Operand{name:"p0",kind:"register",class:"sleigh-enumeration",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:4},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:4,domain_index:6},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:4},];
static OPERANDS_21:&[Operand]=&[Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:2},BitSlice{instruction:14,value:2,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:4,domain_index:8},];
static OPERANDS_22:&[Operand]=&[Operand{name:"p0_0",kind:"immediate",class:"k11",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:8},BitSlice{instruction:8,value:8,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:11,domain_index:7},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:4},];
static OPERANDS_23:&[Operand]=&[Operand{name:"p0_0",kind:"immediate",class:"k8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:2},BitSlice{instruction:14,value:2,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:4,domain_index:8},];
static OPERANDS_24:&[Operand]=&[Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:5,value:0,width:2},BitSlice{instruction:14,value:2,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:4,domain_index:8},];
static OPERANDS_25:&[Operand]=&[Operand{name:"p0",kind:"register",class:"sleigh-enumeration",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:2},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[],name_index:3,comma_names:3,encoded_width:2,domain_index:10},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:4},];
static OPERANDS_26:&[Operand]=&[Operand{name:"p0",kind:"register",class:"fsrk",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:6,value:0,width:1},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[],name_index:4,comma_names:4,encoded_width:1,domain_index:3},Operand{name:"p1",kind:"immediate",class:"sk6",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:6},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:6,domain_index:11},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:4},];
static OPERANDS_27:&[Operand]=&[Operand{name:"p0",kind:"register",class:"sleigh-enumeration",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:4},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:4,domain_index:12},Operand{name:"p1",kind:"register",class:"sleigh-enumeration",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:7,value:0,width:1},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:1,domain_index:3},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:4},];
static OPERANDS_28:&[Operand]=&[Operand{name:"p0",kind:"register",class:"sleigh-enumeration",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:4},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:4,domain_index:12},Operand{name:"p1_0",kind:"immediate",class:"b3",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:7,value:0,width:1},BitSlice{instruction:8,value:1,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:1},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:4},];
static OPERANDS_29:&[Operand]=&[Operand{name:"p2",kind:"register",class:"IntConBits",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:7,value:0,width:1},BitSlice{instruction:8,value:1,width:2},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[],name_index:6,comma_names:6,encoded_width:3,domain_index:1},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:4},];
static OPERANDS_30:&[Operand]=&[Operand{name:"p0_0",kind:"immediate",class:"b3",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:7,value:0,width:1},BitSlice{instruction:8,value:1,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:1},Operand{name:"p1",kind:"register",class:"sleigh-enumeration",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:4},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:4,domain_index:12},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:4},];
static OPERANDS_31:&[Operand]=&[Operand{name:"p0_1",kind:"address",class:"addr",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:2,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:2,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:16,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:8},BitSlice{instruction:8,value:8,width:1},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:9,domain_index:13},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:4},];
static OPERANDS_32:&[Operand]=&[Operand{name:"p0_0",kind:"address",class:"k11",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:2,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:12,pc_wrap_bits:16,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:8},BitSlice{instruction:8,value:8,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:11,domain_index:9},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:4},];
static OPERANDS_33:&[Operand]=&[Operand{name:"p0",kind:"register",class:"sleigh-enumeration",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:4},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:4,domain_index:12},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:4},];
static OPERANDS_34:&[Operand]=&[Operand{name:"p0_0",kind:"register",class:"fsr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:2,value:0,width:1},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[],name_index:4,comma_names:4,encoded_width:1,domain_index:3},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:4},];
static OPERANDS_35:&[Operand]=&[Operand{name:"p0_0",kind:"register",class:"fsrk",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:6,value:0,width:1},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[],name_index:4,comma_names:4,encoded_width:1,domain_index:3},Operand{name:"p0_1",kind:"immediate",class:"sk6",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:6},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:6,domain_index:11},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:4},];
static OPERANDS_36:&[Operand]=&[Operand{name:"p0_0",kind:"immediate",class:"k5",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:5},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:14},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:4},];
static OPERANDS_37:&[Operand]=&[Operand{name:"p0_0",kind:"immediate",class:"k6",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:6},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:6,domain_index:15},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:4},];
static OPERANDS_38:&[Operand]=&[Operand{name:"p0_0",kind:"immediate",class:"k7",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:7},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:7,domain_index:2},Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:14,value:0,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:2,domain_index:4},];
static OPERANDS_39:&[Operand]=&[Operand{name:"raw",kind:"immediate",class:"source-unconstrained",signed:false,input_signed_bits:0,implicit:false,optional:true,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:5,value:0,width:1},BitSlice{instruction:14,value:1,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:1},];
pub const ARCHITECTURE: &str = "pic14";
pub static ENCODINGS: &[Encoding] = &[
Encoding{id:"pic14_L308_1",mnemonic:"ADDLW",syntax:"ADDLW #{p0_0}",mask:&[0,62],value:&[0,62],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pic14_L316_1",mnemonic:"ADDWF",syntax:"ADDWF {p0_0}, {p1}",mask:&[0,63],value:&[0,7],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14_L316_2",mnemonic:"ADDWF",syntax:"ADDWF {p0_1}, {p1}",mask:&[112,63],value:&[112,7],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14_L316_3",mnemonic:"ADDWF",syntax:"ADDWF 1, {p1}",mask:&[127,63],value:&[1,7],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic14_L316_4",mnemonic:"ADDWF",syntax:"ADDWF {p0}, {p1}",mask:&[112,63],value:&[0,7],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic14_L329_1",mnemonic:"ADDWF",syntax:"ADDWF PC, f",mask:&[255,63],value:&[130,7],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14_L343_1",mnemonic:"ADDWFC",syntax:"ADDWFC {p0_0}, {p1}",mask:&[0,63],value:&[0,61],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14_L343_2",mnemonic:"ADDWFC",syntax:"ADDWFC {p0_1}, {p1}",mask:&[112,63],value:&[112,61],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14_L343_3",mnemonic:"ADDWFC",syntax:"ADDWFC 1, {p1}",mask:&[127,63],value:&[1,61],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic14_L343_4",mnemonic:"ADDWFC",syntax:"ADDWFC {p0}, {p1}",mask:&[112,63],value:&[0,61],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic14_L359_1",mnemonic:"ADDWFC",syntax:"ADDWFC PC, f",mask:&[255,63],value:&[130,61],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14_L381_1",mnemonic:"ANDLW",syntax:"ANDLW #{p0_0}",mask:&[0,63],value:&[0,57],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"pic14_L388_1",mnemonic:"ANDWF",syntax:"ANDWF {p0_0}, {p1}",mask:&[0,63],value:&[0,5],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14_L388_2",mnemonic:"ANDWF",syntax:"ANDWF {p0_1}, {p1}",mask:&[112,63],value:&[112,5],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14_L388_3",mnemonic:"ANDWF",syntax:"ANDWF 1, {p1}",mask:&[127,63],value:&[1,5],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic14_L388_4",mnemonic:"ANDWF",syntax:"ANDWF {p0}, {p1}",mask:&[112,63],value:&[0,5],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic14_L400_1",mnemonic:"ASRF",syntax:"ASRF {p0_0}, {p1}",mask:&[0,63],value:&[0,55],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14_L400_2",mnemonic:"ASRF",syntax:"ASRF {p0_1}, {p1}",mask:&[112,63],value:&[112,55],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14_L400_3",mnemonic:"ASRF",syntax:"ASRF 1, {p1}",mask:&[127,63],value:&[1,55],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic14_L400_4",mnemonic:"ASRF",syntax:"ASRF {p0}, {p1}",mask:&[112,63],value:&[0,55],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic14_L408_1",mnemonic:"BCF",syntax:"BCF {p0_0}, #{p1_0}",mask:&[0,60],value:&[0,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"pic14_L408_2",mnemonic:"BCF",syntax:"BCF {p0_1}, #{p1_0}",mask:&[112,60],value:&[112,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pic14_L408_3",mnemonic:"BCF",syntax:"BCF 1, #{p1_0}",mask:&[127,60],value:&[1,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"pic14_L408_4",mnemonic:"BCF",syntax:"BCF {p0}, #{p1_0}",mask:&[112,60],value:&[0,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"pic14_L417_1",mnemonic:"BCF",syntax:"BCF 11, {p2}",mask:&[127,60],value:&[11,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_11,constraints:&[],},
Encoding{id:"pic14_L417_2",mnemonic:"BCF",syntax:"BCF INTCON, {p2}",mask:&[127,60],value:&[11,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_11,constraints:&[],},
Encoding{id:"pic14_L422_1",mnemonic:"BCF",syntax:"BCF STATUS, C",mask:&[255,63],value:&[3,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14_L428_1",mnemonic:"BCF",syntax:"BCF STATUS, DC",mask:&[255,63],value:&[131,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14_L435_1",mnemonic:"BCF",syntax:"BCF STATUS, Z",mask:&[255,63],value:&[3,17],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14_L442_1",mnemonic:"BCF",syntax:"BCF STATUS, RP0",mask:&[255,63],value:&[131,18],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14_L451_1",mnemonic:"BCF",syntax:"BCF STATUS, RP1",mask:&[255,63],value:&[3,19],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14_L460_1",mnemonic:"BCF",syntax:"BCF STATUS, IRP",mask:&[255,63],value:&[131,19],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14_L468_1",mnemonic:"BSF",syntax:"BSF {p1_0}, #{p0_0}",mask:&[0,60],value:&[0,20],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_12,constraints:&[],},
Encoding{id:"pic14_L468_2",mnemonic:"BSF",syntax:"BSF {p1_1}, #{p0_0}",mask:&[112,60],value:&[112,20],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_13,constraints:&[],},
Encoding{id:"pic14_L468_3",mnemonic:"BSF",syntax:"BSF 1, #{p0_0}",mask:&[127,60],value:&[1,20],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"pic14_L468_4",mnemonic:"BSF",syntax:"BSF {p1}, #{p0_0}",mask:&[112,60],value:&[0,20],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"pic14_L476_1",mnemonic:"BSF",syntax:"BSF 11, {p2}",mask:&[127,60],value:&[11,20],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_11,constraints:&[],},
Encoding{id:"pic14_L476_2",mnemonic:"BSF",syntax:"BSF INTCON, {p2}",mask:&[127,60],value:&[11,20],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_11,constraints:&[],},
Encoding{id:"pic14_L481_1",mnemonic:"BSF",syntax:"BSF STATUS, C",mask:&[255,63],value:&[3,20],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14_L487_1",mnemonic:"BSF",syntax:"BSF STATUS, DC",mask:&[255,63],value:&[131,20],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14_L493_1",mnemonic:"BSF",syntax:"BSF STATUS, Z",mask:&[255,63],value:&[3,21],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14_L499_1",mnemonic:"BSF",syntax:"BSF STATUS, RP0",mask:&[255,63],value:&[131,22],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14_L507_1",mnemonic:"BSF",syntax:"BSF STATUS, RP1",mask:&[255,63],value:&[3,23],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14_L516_1",mnemonic:"BSF",syntax:"BSF STATUS, IRP",mask:&[255,63],value:&[131,23],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14_L524_1",mnemonic:"BTFSC",syntax:"BTFSC {p1_0}, #{p0_0}",mask:&[0,60],value:&[0,24],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_12,constraints:&[],},
Encoding{id:"pic14_L524_2",mnemonic:"BTFSC",syntax:"BTFSC {p1_1}, #{p0_0}",mask:&[112,60],value:&[112,24],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_13,constraints:&[],},
Encoding{id:"pic14_L524_3",mnemonic:"BTFSC",syntax:"BTFSC 1, #{p0_0}",mask:&[127,60],value:&[1,24],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"pic14_L524_4",mnemonic:"BTFSC",syntax:"BTFSC {p1}, #{p0_0}",mask:&[112,60],value:&[0,24],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"pic14_L533_1",mnemonic:"BC",syntax:"BC {p1_0}",mask:&[255,63,0,56],value:&[3,24,0,40],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_16,constraints:&[],},
Encoding{id:"pic14_L552_1",mnemonic:"BTFSC",syntax:"BTFSC STATUS, #0",mask:&[255,63],value:&[3,24],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14_L558_1",mnemonic:"SKPC",syntax:"SKPC",mask:&[255,63],value:&[3,24],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14_L562_1",mnemonic:"SKPNC",syntax:"SKPNC",mask:&[255,63],value:&[3,28],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14_L566_1",mnemonic:"SKPZ",syntax:"SKPZ",mask:&[255,63],value:&[3,25],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14_L570_1",mnemonic:"SKPNZ",syntax:"SKPNZ",mask:&[255,63],value:&[3,29],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14_L574_1",mnemonic:"BTFSC",syntax:"BTFSC STATUS, #1",mask:&[255,63],value:&[131,24],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14_L580_1",mnemonic:"BZ",syntax:"BZ {p1_0}",mask:&[255,63,0,56],value:&[3,25,0,40],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_16,constraints:&[],},
Encoding{id:"pic14_L585_1",mnemonic:"BTFSC",syntax:"BTFSC STATUS, #2",mask:&[255,63],value:&[3,25],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14_L591_1",mnemonic:"BTFSS",syntax:"BTFSS {p1_0}, #{p0_0}",mask:&[0,60],value:&[0,28],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_12,constraints:&[],},
Encoding{id:"pic14_L591_2",mnemonic:"BTFSS",syntax:"BTFSS {p1_1}, #{p0_0}",mask:&[112,60],value:&[112,28],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_13,constraints:&[],},
Encoding{id:"pic14_L591_3",mnemonic:"BTFSS",syntax:"BTFSS 1, #{p0_0}",mask:&[127,60],value:&[1,28],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"pic14_L591_4",mnemonic:"BTFSS",syntax:"BTFSS {p1}, #{p0_0}",mask:&[112,60],value:&[0,28],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"pic14_L600_1",mnemonic:"BNC",syntax:"BNC {p1_0}",mask:&[255,63,0,56],value:&[3,28,0,40],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_16,constraints:&[],},
Encoding{id:"pic14_L605_1",mnemonic:"BTFSS",syntax:"BTFSS STATUS, #0",mask:&[255,63],value:&[3,28],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14_L611_1",mnemonic:"BTFSS",syntax:"BTFSS STATUS, #1",mask:&[255,63],value:&[131,28],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14_L617_1",mnemonic:"BNZ",syntax:"BNZ {p1_0}",mask:&[255,63,0,56],value:&[3,29,0,40],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_16,constraints:&[],},
Encoding{id:"pic14_L622_1",mnemonic:"BTFSS",syntax:"BTFSS STATUS, #2",mask:&[255,63],value:&[3,29],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14_L628_1",mnemonic:"CALL",syntax:"CALL {p0_0}",mask:&[0,56],value:&[0,32],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_17,constraints:&[],},
Encoding{id:"pic14_L636_1",mnemonic:"CALLW",syntax:"CALLW",mask:&[255,63],value:&[10,0],flow_control:"indirect_call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14_L642_1",mnemonic:"CLRF",syntax:"CLRF {p0_0}",mask:&[128,63],value:&[128,1],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_18,constraints:&[],},
Encoding{id:"pic14_L642_2",mnemonic:"CLRF",syntax:"CLRF {p0_1}",mask:&[240,63],value:&[240,1],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_19,constraints:&[],},
Encoding{id:"pic14_L642_3",mnemonic:"CLRF",syntax:"CLRF 1",mask:&[255,63],value:&[129,1],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14_L642_4",mnemonic:"CLRF",syntax:"CLRF {p0}",mask:&[240,63],value:&[128,1],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_20,constraints:&[],},
Encoding{id:"pic14_L650_1",mnemonic:"CLRF",syntax:"CLRF STATUS",mask:&[255,63],value:&[131,1],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14_L661_1",mnemonic:"CLRW",syntax:"CLRW",mask:&[252,63],value:&[0,1],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_21,constraints:&[],},
Encoding{id:"pic14_L668_1",mnemonic:"CLRWDT",syntax:"CLRWDT",mask:&[255,63],value:&[100,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14_L674_1",mnemonic:"COMF",syntax:"COMF {p0_0}, {p1}",mask:&[0,63],value:&[0,9],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14_L674_2",mnemonic:"COMF",syntax:"COMF {p0_1}, {p1}",mask:&[112,63],value:&[112,9],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14_L674_3",mnemonic:"COMF",syntax:"COMF 1, {p1}",mask:&[127,63],value:&[1,9],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic14_L674_4",mnemonic:"COMF",syntax:"COMF {p0}, {p1}",mask:&[112,63],value:&[0,9],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic14_L685_1",mnemonic:"DECF",syntax:"DECF {p0_0}, {p1}",mask:&[0,63],value:&[0,3],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14_L685_2",mnemonic:"DECF",syntax:"DECF {p0_1}, {p1}",mask:&[112,63],value:&[112,3],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14_L685_3",mnemonic:"DECF",syntax:"DECF 1, {p1}",mask:&[127,63],value:&[1,3],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic14_L685_4",mnemonic:"DECF",syntax:"DECF {p0}, {p1}",mask:&[112,63],value:&[0,3],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic14_L696_1",mnemonic:"DECFSZ",syntax:"DECFSZ {p0_0}, {p1}",mask:&[0,63],value:&[0,11],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14_L696_2",mnemonic:"DECFSZ",syntax:"DECFSZ {p0_1}, {p1}",mask:&[112,63],value:&[112,11],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14_L696_3",mnemonic:"DECFSZ",syntax:"DECFSZ 1, {p1}",mask:&[127,63],value:&[1,11],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic14_L696_4",mnemonic:"DECFSZ",syntax:"DECFSZ {p0}, {p1}",mask:&[112,63],value:&[0,11],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic14_L707_1",mnemonic:"GOTO",syntax:"GOTO {p0_0}",mask:&[0,56],value:&[0,40],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_22,constraints:&[],},
Encoding{id:"pic14_L714_1",mnemonic:"INCF",syntax:"INCF {p0_0}, {p1}",mask:&[0,63],value:&[0,10],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14_L714_2",mnemonic:"INCF",syntax:"INCF {p0_1}, {p1}",mask:&[112,63],value:&[112,10],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14_L714_3",mnemonic:"INCF",syntax:"INCF 1, {p1}",mask:&[127,63],value:&[1,10],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic14_L714_4",mnemonic:"INCF",syntax:"INCF {p0}, {p1}",mask:&[112,63],value:&[0,10],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic14_L725_1",mnemonic:"INCFSZ",syntax:"INCFSZ {p0_0}, {p1}",mask:&[0,63],value:&[0,15],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14_L725_2",mnemonic:"INCFSZ",syntax:"INCFSZ {p0_1}, {p1}",mask:&[112,63],value:&[112,15],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14_L725_3",mnemonic:"INCFSZ",syntax:"INCFSZ 1, {p1}",mask:&[127,63],value:&[1,15],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic14_L725_4",mnemonic:"INCFSZ",syntax:"INCFSZ {p0}, {p1}",mask:&[112,63],value:&[0,15],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic14_L736_1",mnemonic:"IORLW",syntax:"IORLW #{p0_0}",mask:&[0,63],value:&[0,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"pic14_L743_1",mnemonic:"IORWF",syntax:"IORWF {p0_0}, {p1}",mask:&[0,63],value:&[0,4],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14_L743_2",mnemonic:"IORWF",syntax:"IORWF {p0_1}, {p1}",mask:&[112,63],value:&[112,4],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14_L743_3",mnemonic:"IORWF",syntax:"IORWF 1, {p1}",mask:&[127,63],value:&[1,4],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic14_L743_4",mnemonic:"IORWF",syntax:"IORWF {p0}, {p1}",mask:&[112,63],value:&[0,4],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic14_L813_1",mnemonic:"MOVLW",syntax:"MOVLW #{p0_0}",mask:&[0,60],value:&[0,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_23,constraints:&[],},
Encoding{id:"pic14_L819_1",mnemonic:"MOVF",syntax:"MOVF {p0_0}, {p1}",mask:&[0,63],value:&[0,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14_L819_2",mnemonic:"MOVF",syntax:"MOVF {p0_1}, {p1}",mask:&[112,63],value:&[112,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14_L819_3",mnemonic:"MOVF",syntax:"MOVF 1, {p1}",mask:&[127,63],value:&[1,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic14_L819_4",mnemonic:"MOVF",syntax:"MOVF {p0}, {p1}",mask:&[112,63],value:&[0,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic14_L830_1",mnemonic:"MOVWF",syntax:"MOVWF {p0_0}",mask:&[128,63],value:&[128,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_18,constraints:&[],},
Encoding{id:"pic14_L830_2",mnemonic:"MOVWF",syntax:"MOVWF {p0_1}",mask:&[240,63],value:&[240,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_19,constraints:&[],},
Encoding{id:"pic14_L830_3",mnemonic:"MOVWF",syntax:"MOVWF 1",mask:&[255,63],value:&[129,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14_L830_4",mnemonic:"MOVWF",syntax:"MOVWF {p0}",mask:&[240,63],value:&[128,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_20,constraints:&[],},
Encoding{id:"pic14_L837_1",mnemonic:"MOVWF",syntax:"MOVWF PC",mask:&[255,63],value:&[130,0],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14_L845_1",mnemonic:"NOP",syntax:"NOP",mask:&[159,63],value:&[0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_24,constraints:&[],},
Encoding{id:"pic14_L849_1",mnemonic:"OPTION",syntax:"OPTION",mask:&[255,63],value:&[98,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14_L854_1",mnemonic:"RESET",syntax:"RESET",mask:&[255,63],value:&[1,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14_L859_1",mnemonic:"RETFIE",syntax:"RETFIE",mask:&[255,63],value:&[9,0],flow_control:"return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14_L867_1",mnemonic:"RETLW",syntax:"RETLW #{p0_0}",mask:&[0,60],value:&[0,52],flow_control:"return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_23,constraints:&[],},
Encoding{id:"pic14_L876_1",mnemonic:"RETURN",syntax:"RETURN",mask:&[255,63],value:&[8,0],flow_control:"return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14_L883_1",mnemonic:"RLF",syntax:"RLF {p0_0}, {p1}",mask:&[0,63],value:&[0,13],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14_L883_2",mnemonic:"RLF",syntax:"RLF {p0_1}, {p1}",mask:&[112,63],value:&[112,13],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14_L883_3",mnemonic:"RLF",syntax:"RLF 1, {p1}",mask:&[127,63],value:&[1,13],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic14_L883_4",mnemonic:"RLF",syntax:"RLF {p0}, {p1}",mask:&[112,63],value:&[0,13],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic14_L897_1",mnemonic:"RRF",syntax:"RRF {p0_0}, {p1}",mask:&[0,63],value:&[0,12],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14_L897_2",mnemonic:"RRF",syntax:"RRF {p0_1}, {p1}",mask:&[112,63],value:&[112,12],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14_L897_3",mnemonic:"RRF",syntax:"RRF 1, {p1}",mask:&[127,63],value:&[1,12],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic14_L897_4",mnemonic:"RRF",syntax:"RRF {p0}, {p1}",mask:&[112,63],value:&[0,12],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic14_L911_1",mnemonic:"SLEEP",syntax:"SLEEP",mask:&[255,63],value:&[99,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14_L917_1",mnemonic:"SUBLW",syntax:"SUBLW #{p0_0}",mask:&[0,62],value:&[0,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"pic14_L925_1",mnemonic:"SUBWF",syntax:"SUBWF {p0_0}, {p1}",mask:&[0,63],value:&[0,2],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14_L925_2",mnemonic:"SUBWF",syntax:"SUBWF {p0_1}, {p1}",mask:&[112,63],value:&[112,2],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14_L925_3",mnemonic:"SUBWF",syntax:"SUBWF 1, {p1}",mask:&[127,63],value:&[1,2],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic14_L925_4",mnemonic:"SUBWF",syntax:"SUBWF {p0}, {p1}",mask:&[112,63],value:&[0,2],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic14_L938_1",mnemonic:"SUBWFB",syntax:"SUBWFB {p0_0}, {p1}",mask:&[0,63],value:&[0,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14_L938_2",mnemonic:"SUBWFB",syntax:"SUBWFB {p0_1}, {p1}",mask:&[112,63],value:&[112,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14_L938_3",mnemonic:"SUBWFB",syntax:"SUBWFB 1, {p1}",mask:&[127,63],value:&[1,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic14_L938_4",mnemonic:"SUBWFB",syntax:"SUBWFB {p0}, {p1}",mask:&[112,63],value:&[0,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic14_L955_1",mnemonic:"SWAPF",syntax:"SWAPF {p0_0}, {p1}",mask:&[0,63],value:&[0,14],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14_L955_2",mnemonic:"SWAPF",syntax:"SWAPF {p0_1}, {p1}",mask:&[112,63],value:&[112,14],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14_L955_3",mnemonic:"SWAPF",syntax:"SWAPF 1, {p1}",mask:&[127,63],value:&[1,14],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic14_L955_4",mnemonic:"SWAPF",syntax:"SWAPF {p0}, {p1}",mask:&[112,63],value:&[0,14],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic14_L965_1",mnemonic:"TRIS",syntax:"TRIS {p0}",mask:&[252,63],value:&[100,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_25,constraints:&[],},
Encoding{id:"pic14_L971_1",mnemonic:"XORLW",syntax:"XORLW #{p0_0}",mask:&[0,63],value:&[0,58],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"pic14_L978_1",mnemonic:"XORWF",syntax:"XORWF {p0_0}, {p1}",mask:&[0,63],value:&[0,6],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14_L978_2",mnemonic:"XORWF",syntax:"XORWF {p0_1}, {p1}",mask:&[112,63],value:&[112,6],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14_L978_3",mnemonic:"XORWF",syntax:"XORWF 1, {p1}",mask:&[127,63],value:&[1,6],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"pic14_L978_4",mnemonic:"XORWF",syntax:"XORWF {p0}, {p1}",mask:&[112,63],value:&[0,6],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"pic14-enhanced_L303_1",mnemonic:"ADDFSR",syntax:"ADDFSR {p0}, {p1}",mask:&[128,63],value:&[0,49],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_26,constraints:&[],},
Encoding{id:"pic14-enhanced_L308_1",mnemonic:"ADDLW",syntax:"ADDLW #{p0_0}",mask:&[0,63],value:&[0,62],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"pic14-enhanced_L316_1",mnemonic:"ADDWF",syntax:"ADDWF {p0_0}, {p1}",mask:&[0,63],value:&[0,7],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14-enhanced_L316_2",mnemonic:"ADDWF",syntax:"ADDWF {p0_1}, {p1}",mask:&[112,63],value:&[112,7],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14-enhanced_L316_3",mnemonic:"ADDWF",syntax:"ADDWF {p0}, {p1}",mask:&[112,63],value:&[0,7],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_27,constraints:&[],},
Encoding{id:"pic14-enhanced_L329_1",mnemonic:"ADDWF",syntax:"ADDWF PC, f",mask:&[255,63],value:&[130,7],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14-enhanced_L343_1",mnemonic:"ADDWFC",syntax:"ADDWFC {p0_0}, {p1}",mask:&[0,63],value:&[0,61],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14-enhanced_L343_2",mnemonic:"ADDWFC",syntax:"ADDWFC {p0_1}, {p1}",mask:&[112,63],value:&[112,61],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14-enhanced_L343_3",mnemonic:"ADDWFC",syntax:"ADDWFC {p0}, {p1}",mask:&[112,63],value:&[0,61],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_27,constraints:&[],},
Encoding{id:"pic14-enhanced_L359_1",mnemonic:"ADDWFC",syntax:"ADDWFC PC, f",mask:&[255,63],value:&[130,61],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14-enhanced_L381_1",mnemonic:"ANDLW",syntax:"ANDLW #{p0_0}",mask:&[0,63],value:&[0,57],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"pic14-enhanced_L388_1",mnemonic:"ANDWF",syntax:"ANDWF {p0_0}, {p1}",mask:&[0,63],value:&[0,5],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14-enhanced_L388_2",mnemonic:"ANDWF",syntax:"ANDWF {p0_1}, {p1}",mask:&[112,63],value:&[112,5],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14-enhanced_L388_3",mnemonic:"ANDWF",syntax:"ANDWF {p0}, {p1}",mask:&[112,63],value:&[0,5],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_27,constraints:&[],},
Encoding{id:"pic14-enhanced_L400_1",mnemonic:"ASRF",syntax:"ASRF {p0_0}, {p1}",mask:&[0,63],value:&[0,55],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14-enhanced_L400_2",mnemonic:"ASRF",syntax:"ASRF {p0_1}, {p1}",mask:&[112,63],value:&[112,55],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14-enhanced_L400_3",mnemonic:"ASRF",syntax:"ASRF {p0}, {p1}",mask:&[112,63],value:&[0,55],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_27,constraints:&[],},
Encoding{id:"pic14-enhanced_L408_1",mnemonic:"BCF",syntax:"BCF {p0_0}, #{p1_0}",mask:&[0,60],value:&[0,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"pic14-enhanced_L408_2",mnemonic:"BCF",syntax:"BCF {p0_1}, #{p1_0}",mask:&[112,60],value:&[112,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"pic14-enhanced_L408_3",mnemonic:"BCF",syntax:"BCF {p0}, #{p1_0}",mask:&[112,60],value:&[0,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_28,constraints:&[],},
Encoding{id:"pic14-enhanced_L417_1",mnemonic:"BCF",syntax:"BCF 11, {p2}",mask:&[127,60],value:&[11,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_29,constraints:&[],},
Encoding{id:"pic14-enhanced_L417_2",mnemonic:"BCF",syntax:"BCF INTCON, {p2}",mask:&[127,60],value:&[11,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_29,constraints:&[],},
Encoding{id:"pic14-enhanced_L422_1",mnemonic:"BCF",syntax:"BCF STATUS, C",mask:&[255,63],value:&[3,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14-enhanced_L428_1",mnemonic:"BCF",syntax:"BCF STATUS, DC",mask:&[255,63],value:&[131,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14-enhanced_L435_1",mnemonic:"BCF",syntax:"BCF STATUS, Z",mask:&[255,63],value:&[3,17],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14-enhanced_L442_1",mnemonic:"BCF",syntax:"BCF STATUS, RP0",mask:&[255,63],value:&[131,18],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14-enhanced_L451_1",mnemonic:"BCF",syntax:"BCF STATUS, RP1",mask:&[255,63],value:&[3,19],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14-enhanced_L460_1",mnemonic:"BCF",syntax:"BCF STATUS, IRP",mask:&[255,63],value:&[131,19],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14-enhanced_L468_1",mnemonic:"BSF",syntax:"BSF {p1_0}, #{p0_0}",mask:&[0,60],value:&[0,20],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_12,constraints:&[],},
Encoding{id:"pic14-enhanced_L468_2",mnemonic:"BSF",syntax:"BSF {p1_1}, #{p0_0}",mask:&[112,60],value:&[112,20],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_13,constraints:&[],},
Encoding{id:"pic14-enhanced_L468_3",mnemonic:"BSF",syntax:"BSF {p1}, #{p0_0}",mask:&[112,60],value:&[0,20],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_30,constraints:&[],},
Encoding{id:"pic14-enhanced_L476_1",mnemonic:"BSF",syntax:"BSF 11, {p2}",mask:&[127,60],value:&[11,20],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_29,constraints:&[],},
Encoding{id:"pic14-enhanced_L476_2",mnemonic:"BSF",syntax:"BSF INTCON, {p2}",mask:&[127,60],value:&[11,20],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_29,constraints:&[],},
Encoding{id:"pic14-enhanced_L481_1",mnemonic:"BSF",syntax:"BSF STATUS, C",mask:&[255,63],value:&[3,20],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14-enhanced_L487_1",mnemonic:"BSF",syntax:"BSF STATUS, DC",mask:&[255,63],value:&[131,20],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14-enhanced_L493_1",mnemonic:"BSF",syntax:"BSF STATUS, Z",mask:&[255,63],value:&[3,21],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14-enhanced_L499_1",mnemonic:"BSF",syntax:"BSF STATUS, RP0",mask:&[255,63],value:&[131,22],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14-enhanced_L507_1",mnemonic:"BSF",syntax:"BSF STATUS, RP1",mask:&[255,63],value:&[3,23],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14-enhanced_L516_1",mnemonic:"BSF",syntax:"BSF STATUS, IRP",mask:&[255,63],value:&[131,23],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14-enhanced_L524_1",mnemonic:"BTFSC",syntax:"BTFSC {p1_0}, #{p0_0}",mask:&[0,60],value:&[0,24],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_12,constraints:&[],},
Encoding{id:"pic14-enhanced_L524_2",mnemonic:"BTFSC",syntax:"BTFSC {p1_1}, #{p0_0}",mask:&[112,60],value:&[112,24],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_13,constraints:&[],},
Encoding{id:"pic14-enhanced_L524_3",mnemonic:"BTFSC",syntax:"BTFSC {p1}, #{p0_0}",mask:&[112,60],value:&[0,24],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_30,constraints:&[],},
Encoding{id:"pic14-enhanced_L533_1",mnemonic:"BC",syntax:"BC {p1_0}",mask:&[255,63,0,56],value:&[3,24,0,40],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_16,constraints:&[],},
Encoding{id:"pic14-enhanced_L540_1",mnemonic:"BRA",syntax:"BRA {p0_1}",mask:&[0,62],value:&[0,50],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_31,constraints:&[],},
Encoding{id:"pic14-enhanced_L544_1",mnemonic:"BRW",syntax:"BRW",mask:&[255,63],value:&[11,0],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14-enhanced_L552_1",mnemonic:"BTFSC",syntax:"BTFSC STATUS, #0",mask:&[255,63],value:&[3,24],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14-enhanced_L558_1",mnemonic:"SKPC",syntax:"SKPC",mask:&[255,63],value:&[3,24],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14-enhanced_L562_1",mnemonic:"SKPNC",syntax:"SKPNC",mask:&[255,63],value:&[3,28],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14-enhanced_L566_1",mnemonic:"SKPZ",syntax:"SKPZ",mask:&[255,63],value:&[3,25],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14-enhanced_L570_1",mnemonic:"SKPNZ",syntax:"SKPNZ",mask:&[255,63],value:&[3,29],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14-enhanced_L574_1",mnemonic:"BTFSC",syntax:"BTFSC STATUS, #1",mask:&[255,63],value:&[131,24],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14-enhanced_L580_1",mnemonic:"BZ",syntax:"BZ {p1_0}",mask:&[255,63,0,56],value:&[3,25,0,40],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_16,constraints:&[],},
Encoding{id:"pic14-enhanced_L585_1",mnemonic:"BTFSC",syntax:"BTFSC STATUS, #2",mask:&[255,63],value:&[3,25],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14-enhanced_L591_1",mnemonic:"BTFSS",syntax:"BTFSS {p1_0}, #{p0_0}",mask:&[0,60],value:&[0,28],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_12,constraints:&[],},
Encoding{id:"pic14-enhanced_L591_2",mnemonic:"BTFSS",syntax:"BTFSS {p1_1}, #{p0_0}",mask:&[112,60],value:&[112,28],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_13,constraints:&[],},
Encoding{id:"pic14-enhanced_L591_3",mnemonic:"BTFSS",syntax:"BTFSS {p1}, #{p0_0}",mask:&[112,60],value:&[0,28],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_30,constraints:&[],},
Encoding{id:"pic14-enhanced_L600_1",mnemonic:"BNC",syntax:"BNC {p1_0}",mask:&[255,63,0,56],value:&[3,28,0,40],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_16,constraints:&[],},
Encoding{id:"pic14-enhanced_L605_1",mnemonic:"BTFSS",syntax:"BTFSS STATUS, #0",mask:&[255,63],value:&[3,28],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14-enhanced_L611_1",mnemonic:"BTFSS",syntax:"BTFSS STATUS, #1",mask:&[255,63],value:&[131,28],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14-enhanced_L617_1",mnemonic:"BNZ",syntax:"BNZ {p1_0}",mask:&[255,63,0,56],value:&[3,29,0,40],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_16,constraints:&[],},
Encoding{id:"pic14-enhanced_L622_1",mnemonic:"BTFSS",syntax:"BTFSS STATUS, #2",mask:&[255,63],value:&[3,29],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14-enhanced_L628_1",mnemonic:"CALL",syntax:"CALL {p0_0}",mask:&[0,56],value:&[0,32],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_32,constraints:&[],},
Encoding{id:"pic14-enhanced_L636_1",mnemonic:"CALLW",syntax:"CALLW",mask:&[255,63],value:&[10,0],flow_control:"indirect_call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14-enhanced_L642_1",mnemonic:"CLRF",syntax:"CLRF {p0_0}",mask:&[128,63],value:&[128,1],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_18,constraints:&[],},
Encoding{id:"pic14-enhanced_L642_2",mnemonic:"CLRF",syntax:"CLRF {p0_1}",mask:&[240,63],value:&[240,1],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_19,constraints:&[],},
Encoding{id:"pic14-enhanced_L642_3",mnemonic:"CLRF",syntax:"CLRF {p0}",mask:&[240,63],value:&[128,1],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_33,constraints:&[],},
Encoding{id:"pic14-enhanced_L650_1",mnemonic:"CLRF",syntax:"CLRF STATUS",mask:&[255,63],value:&[131,1],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14-enhanced_L661_1",mnemonic:"CLRW",syntax:"CLRW",mask:&[252,63],value:&[0,1],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_21,constraints:&[],},
Encoding{id:"pic14-enhanced_L668_1",mnemonic:"CLRWDT",syntax:"CLRWDT",mask:&[255,63],value:&[100,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14-enhanced_L674_1",mnemonic:"COMF",syntax:"COMF {p0_0}, {p1}",mask:&[0,63],value:&[0,9],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14-enhanced_L674_2",mnemonic:"COMF",syntax:"COMF {p0_1}, {p1}",mask:&[112,63],value:&[112,9],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14-enhanced_L674_3",mnemonic:"COMF",syntax:"COMF {p0}, {p1}",mask:&[112,63],value:&[0,9],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_27,constraints:&[],},
Encoding{id:"pic14-enhanced_L685_1",mnemonic:"DECF",syntax:"DECF {p0_0}, {p1}",mask:&[0,63],value:&[0,3],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14-enhanced_L685_2",mnemonic:"DECF",syntax:"DECF {p0_1}, {p1}",mask:&[112,63],value:&[112,3],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14-enhanced_L685_3",mnemonic:"DECF",syntax:"DECF {p0}, {p1}",mask:&[112,63],value:&[0,3],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_27,constraints:&[],},
Encoding{id:"pic14-enhanced_L696_1",mnemonic:"DECFSZ",syntax:"DECFSZ {p0_0}, {p1}",mask:&[0,63],value:&[0,11],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14-enhanced_L696_2",mnemonic:"DECFSZ",syntax:"DECFSZ {p0_1}, {p1}",mask:&[112,63],value:&[112,11],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14-enhanced_L696_3",mnemonic:"DECFSZ",syntax:"DECFSZ {p0}, {p1}",mask:&[112,63],value:&[0,11],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_27,constraints:&[],},
Encoding{id:"pic14-enhanced_L707_1",mnemonic:"GOTO",syntax:"GOTO {p0_0}",mask:&[0,56],value:&[0,40],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_22,constraints:&[],},
Encoding{id:"pic14-enhanced_L714_1",mnemonic:"INCF",syntax:"INCF {p0_0}, {p1}",mask:&[0,63],value:&[0,10],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14-enhanced_L714_2",mnemonic:"INCF",syntax:"INCF {p0_1}, {p1}",mask:&[112,63],value:&[112,10],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14-enhanced_L714_3",mnemonic:"INCF",syntax:"INCF {p0}, {p1}",mask:&[112,63],value:&[0,10],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_27,constraints:&[],},
Encoding{id:"pic14-enhanced_L725_1",mnemonic:"INCFSZ",syntax:"INCFSZ {p0_0}, {p1}",mask:&[0,63],value:&[0,15],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14-enhanced_L725_2",mnemonic:"INCFSZ",syntax:"INCFSZ {p0_1}, {p1}",mask:&[112,63],value:&[112,15],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14-enhanced_L725_3",mnemonic:"INCFSZ",syntax:"INCFSZ {p0}, {p1}",mask:&[112,63],value:&[0,15],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_27,constraints:&[],},
Encoding{id:"pic14-enhanced_L736_1",mnemonic:"IORLW",syntax:"IORLW #{p0_0}",mask:&[0,63],value:&[0,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"pic14-enhanced_L743_1",mnemonic:"IORWF",syntax:"IORWF {p0_0}, {p1}",mask:&[0,63],value:&[0,4],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14-enhanced_L743_2",mnemonic:"IORWF",syntax:"IORWF {p0_1}, {p1}",mask:&[112,63],value:&[112,4],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14-enhanced_L743_3",mnemonic:"IORWF",syntax:"IORWF {p0}, {p1}",mask:&[112,63],value:&[0,4],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_27,constraints:&[],},
Encoding{id:"pic14-enhanced_L765_1",mnemonic:"LSLF",syntax:"LSLF {p0_0}, {p1}",mask:&[0,63],value:&[0,53],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14-enhanced_L765_2",mnemonic:"LSLF",syntax:"LSLF {p0_1}, {p1}",mask:&[112,63],value:&[112,53],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14-enhanced_L765_3",mnemonic:"LSLF",syntax:"LSLF {p0}, {p1}",mask:&[112,63],value:&[0,53],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_27,constraints:&[],},
Encoding{id:"pic14-enhanced_L773_1",mnemonic:"LSRF",syntax:"LSRF {p0_0}, {p1}",mask:&[0,63],value:&[0,54],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14-enhanced_L773_2",mnemonic:"LSRF",syntax:"LSRF {p0_1}, {p1}",mask:&[112,63],value:&[112,54],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14-enhanced_L773_3",mnemonic:"LSRF",syntax:"LSRF {p0}, {p1}",mask:&[112,63],value:&[0,54],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_27,constraints:&[],},
Encoding{id:"pic14-enhanced_L781_1",mnemonic:"MOVIW",syntax:"MOVIW ++{p0_0}",mask:&[251,63],value:&[16,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_34,constraints:&[],},
Encoding{id:"pic14-enhanced_L781_2",mnemonic:"MOVIW",syntax:"MOVIW --{p0_0}",mask:&[251,63],value:&[17,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_34,constraints:&[],},
Encoding{id:"pic14-enhanced_L781_3",mnemonic:"MOVIW",syntax:"MOVIW {p0_0}++",mask:&[251,63],value:&[18,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_34,constraints:&[],},
Encoding{id:"pic14-enhanced_L781_4",mnemonic:"MOVIW",syntax:"MOVIW {p0_0}--",mask:&[251,63],value:&[19,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_34,constraints:&[],},
Encoding{id:"pic14-enhanced_L786_1",mnemonic:"MOVIW",syntax:"MOVIW {p0_1}[{p0_0}]",mask:&[128,63],value:&[0,63],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_35,constraints:&[],},
Encoding{id:"pic14-enhanced_L791_1",mnemonic:"MOVWI",syntax:"MOVWI ++{p0_0}",mask:&[251,63],value:&[24,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_34,constraints:&[],},
Encoding{id:"pic14-enhanced_L791_2",mnemonic:"MOVWI",syntax:"MOVWI --{p0_0}",mask:&[251,63],value:&[25,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_34,constraints:&[],},
Encoding{id:"pic14-enhanced_L791_3",mnemonic:"MOVWI",syntax:"MOVWI {p0_0}++",mask:&[251,63],value:&[26,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_34,constraints:&[],},
Encoding{id:"pic14-enhanced_L791_4",mnemonic:"MOVWI",syntax:"MOVWI {p0_0}--",mask:&[251,63],value:&[27,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_34,constraints:&[],},
Encoding{id:"pic14-enhanced_L795_1",mnemonic:"MOVWI",syntax:"MOVWI {p0_1}[{p0_0}]",mask:&[128,63],value:&[128,63],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_35,constraints:&[],},
Encoding{id:"pic14-enhanced_L799_1",mnemonic:"MOVLB",syntax:"MOVLB #{p0_0}",mask:&[224,63],value:&[32,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_36,constraints:&[],},
Encoding{id:"pic14-enhanced_L804_1",mnemonic:"MOVLB",syntax:"MOVLB #{p0_0}",mask:&[192,63],value:&[64,1],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_37,constraints:&[],},
Encoding{id:"pic14-enhanced_L808_1",mnemonic:"MOVLP",syntax:"MOVLP #{p0_0}",mask:&[128,63],value:&[128,49],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_38,constraints:&[],},
Encoding{id:"pic14-enhanced_L813_1",mnemonic:"MOVLW",syntax:"MOVLW #{p0_0}",mask:&[0,63],value:&[0,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"pic14-enhanced_L819_1",mnemonic:"MOVF",syntax:"MOVF {p0_0}, {p1}",mask:&[0,63],value:&[0,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14-enhanced_L819_2",mnemonic:"MOVF",syntax:"MOVF {p0_1}, {p1}",mask:&[112,63],value:&[112,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14-enhanced_L819_3",mnemonic:"MOVF",syntax:"MOVF {p0}, {p1}",mask:&[112,63],value:&[0,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_27,constraints:&[],},
Encoding{id:"pic14-enhanced_L830_1",mnemonic:"MOVWF",syntax:"MOVWF {p0_0}",mask:&[128,63],value:&[128,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_18,constraints:&[],},
Encoding{id:"pic14-enhanced_L830_2",mnemonic:"MOVWF",syntax:"MOVWF {p0_1}",mask:&[240,63],value:&[240,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_19,constraints:&[],},
Encoding{id:"pic14-enhanced_L830_3",mnemonic:"MOVWF",syntax:"MOVWF {p0}",mask:&[240,63],value:&[128,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_33,constraints:&[],},
Encoding{id:"pic14-enhanced_L837_1",mnemonic:"MOVWF",syntax:"MOVWF PC",mask:&[255,63],value:&[130,0],flow_control:"indirect_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14-enhanced_L845_1",mnemonic:"NOP",syntax:"NOP",mask:&[255,63],value:&[0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14-enhanced_L845_2",mnemonic:"NOP",syntax:"NOP",mask:&[223,63],value:&[64,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_39,constraints:&[],},
Encoding{id:"pic14-enhanced_L849_1",mnemonic:"OPTION",syntax:"OPTION",mask:&[255,63],value:&[98,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14-enhanced_L854_1",mnemonic:"RESET",syntax:"RESET",mask:&[255,63],value:&[1,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14-enhanced_L859_1",mnemonic:"RETFIE",syntax:"RETFIE",mask:&[255,63],value:&[9,0],flow_control:"return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14-enhanced_L867_1",mnemonic:"RETLW",syntax:"RETLW #{p0_0}",mask:&[0,60],value:&[0,52],flow_control:"return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_23,constraints:&[],},
Encoding{id:"pic14-enhanced_L876_1",mnemonic:"RETURN",syntax:"RETURN",mask:&[255,63],value:&[8,0],flow_control:"return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14-enhanced_L883_1",mnemonic:"RLF",syntax:"RLF {p0_0}, {p1}",mask:&[0,63],value:&[0,13],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14-enhanced_L883_2",mnemonic:"RLF",syntax:"RLF {p0_1}, {p1}",mask:&[112,63],value:&[112,13],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14-enhanced_L883_3",mnemonic:"RLF",syntax:"RLF {p0}, {p1}",mask:&[112,63],value:&[0,13],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_27,constraints:&[],},
Encoding{id:"pic14-enhanced_L897_1",mnemonic:"RRF",syntax:"RRF {p0_0}, {p1}",mask:&[0,63],value:&[0,12],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14-enhanced_L897_2",mnemonic:"RRF",syntax:"RRF {p0_1}, {p1}",mask:&[112,63],value:&[112,12],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14-enhanced_L897_3",mnemonic:"RRF",syntax:"RRF {p0}, {p1}",mask:&[112,63],value:&[0,12],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_27,constraints:&[],},
Encoding{id:"pic14-enhanced_L911_1",mnemonic:"SLEEP",syntax:"SLEEP",mask:&[255,63],value:&[99,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"pic14-enhanced_L917_1",mnemonic:"SUBLW",syntax:"SUBLW #{p0_0}",mask:&[0,63],value:&[0,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"pic14-enhanced_L925_1",mnemonic:"SUBWF",syntax:"SUBWF {p0_0}, {p1}",mask:&[0,63],value:&[0,2],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14-enhanced_L925_2",mnemonic:"SUBWF",syntax:"SUBWF {p0_1}, {p1}",mask:&[112,63],value:&[112,2],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14-enhanced_L925_3",mnemonic:"SUBWF",syntax:"SUBWF {p0}, {p1}",mask:&[112,63],value:&[0,2],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_27,constraints:&[],},
Encoding{id:"pic14-enhanced_L938_1",mnemonic:"SUBWFB",syntax:"SUBWFB {p0_0}, {p1}",mask:&[0,63],value:&[0,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14-enhanced_L938_2",mnemonic:"SUBWFB",syntax:"SUBWFB {p0_1}, {p1}",mask:&[112,63],value:&[112,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14-enhanced_L938_3",mnemonic:"SUBWFB",syntax:"SUBWFB {p0}, {p1}",mask:&[112,63],value:&[0,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_27,constraints:&[],},
Encoding{id:"pic14-enhanced_L955_1",mnemonic:"SWAPF",syntax:"SWAPF {p0_0}, {p1}",mask:&[0,63],value:&[0,14],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14-enhanced_L955_2",mnemonic:"SWAPF",syntax:"SWAPF {p0_1}, {p1}",mask:&[112,63],value:&[112,14],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14-enhanced_L955_3",mnemonic:"SWAPF",syntax:"SWAPF {p0}, {p1}",mask:&[112,63],value:&[0,14],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_27,constraints:&[],},
Encoding{id:"pic14-enhanced_L965_1",mnemonic:"TRIS",syntax:"TRIS {p0}",mask:&[252,63],value:&[100,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_25,constraints:&[],},
Encoding{id:"pic14-enhanced_L971_1",mnemonic:"XORLW",syntax:"XORLW #{p0_0}",mask:&[0,63],value:&[0,58],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"pic14-enhanced_L978_1",mnemonic:"XORWF",syntax:"XORWF {p0_0}, {p1}",mask:&[0,63],value:&[0,6],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"pic14-enhanced_L978_2",mnemonic:"XORWF",syntax:"XORWF {p0_1}, {p1}",mask:&[112,63],value:&[112,6],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pic14-enhanced_L978_3",mnemonic:"XORWF",syntax:"XORWF {p0}, {p1}",mask:&[112,63],value:&[0,6],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_27,constraints:&[],},
];
pub const MAX_OPERANDS: usize = 3;
static ENCODING_IDS: &[(&str,usize)] = &[
("pic14-enhanced_L303_1",145),
("pic14-enhanced_L308_1",146),
("pic14-enhanced_L316_1",147),
("pic14-enhanced_L316_2",148),
("pic14-enhanced_L316_3",149),
("pic14-enhanced_L329_1",150),
("pic14-enhanced_L343_1",151),
("pic14-enhanced_L343_2",152),
("pic14-enhanced_L343_3",153),
("pic14-enhanced_L359_1",154),
("pic14-enhanced_L381_1",155),
("pic14-enhanced_L388_1",156),
("pic14-enhanced_L388_2",157),
("pic14-enhanced_L388_3",158),
("pic14-enhanced_L400_1",159),
("pic14-enhanced_L400_2",160),
("pic14-enhanced_L400_3",161),
("pic14-enhanced_L408_1",162),
("pic14-enhanced_L408_2",163),
("pic14-enhanced_L408_3",164),
("pic14-enhanced_L417_1",165),
("pic14-enhanced_L417_2",166),
("pic14-enhanced_L422_1",167),
("pic14-enhanced_L428_1",168),
("pic14-enhanced_L435_1",169),
("pic14-enhanced_L442_1",170),
("pic14-enhanced_L451_1",171),
("pic14-enhanced_L460_1",172),
("pic14-enhanced_L468_1",173),
("pic14-enhanced_L468_2",174),
("pic14-enhanced_L468_3",175),
("pic14-enhanced_L476_1",176),
("pic14-enhanced_L476_2",177),
("pic14-enhanced_L481_1",178),
("pic14-enhanced_L487_1",179),
("pic14-enhanced_L493_1",180),
("pic14-enhanced_L499_1",181),
("pic14-enhanced_L507_1",182),
("pic14-enhanced_L516_1",183),
("pic14-enhanced_L524_1",184),
("pic14-enhanced_L524_2",185),
("pic14-enhanced_L524_3",186),
("pic14-enhanced_L533_1",187),
("pic14-enhanced_L540_1",188),
("pic14-enhanced_L544_1",189),
("pic14-enhanced_L552_1",190),
("pic14-enhanced_L558_1",191),
("pic14-enhanced_L562_1",192),
("pic14-enhanced_L566_1",193),
("pic14-enhanced_L570_1",194),
("pic14-enhanced_L574_1",195),
("pic14-enhanced_L580_1",196),
("pic14-enhanced_L585_1",197),
("pic14-enhanced_L591_1",198),
("pic14-enhanced_L591_2",199),
("pic14-enhanced_L591_3",200),
("pic14-enhanced_L600_1",201),
("pic14-enhanced_L605_1",202),
("pic14-enhanced_L611_1",203),
("pic14-enhanced_L617_1",204),
("pic14-enhanced_L622_1",205),
("pic14-enhanced_L628_1",206),
("pic14-enhanced_L636_1",207),
("pic14-enhanced_L642_1",208),
("pic14-enhanced_L642_2",209),
("pic14-enhanced_L642_3",210),
("pic14-enhanced_L650_1",211),
("pic14-enhanced_L661_1",212),
("pic14-enhanced_L668_1",213),
("pic14-enhanced_L674_1",214),
("pic14-enhanced_L674_2",215),
("pic14-enhanced_L674_3",216),
("pic14-enhanced_L685_1",217),
("pic14-enhanced_L685_2",218),
("pic14-enhanced_L685_3",219),
("pic14-enhanced_L696_1",220),
("pic14-enhanced_L696_2",221),
("pic14-enhanced_L696_3",222),
("pic14-enhanced_L707_1",223),
("pic14-enhanced_L714_1",224),
("pic14-enhanced_L714_2",225),
("pic14-enhanced_L714_3",226),
("pic14-enhanced_L725_1",227),
("pic14-enhanced_L725_2",228),
("pic14-enhanced_L725_3",229),
("pic14-enhanced_L736_1",230),
("pic14-enhanced_L743_1",231),
("pic14-enhanced_L743_2",232),
("pic14-enhanced_L743_3",233),
("pic14-enhanced_L765_1",234),
("pic14-enhanced_L765_2",235),
("pic14-enhanced_L765_3",236),
("pic14-enhanced_L773_1",237),
("pic14-enhanced_L773_2",238),
("pic14-enhanced_L773_3",239),
("pic14-enhanced_L781_1",240),
("pic14-enhanced_L781_2",241),
("pic14-enhanced_L781_3",242),
("pic14-enhanced_L781_4",243),
("pic14-enhanced_L786_1",244),
("pic14-enhanced_L791_1",245),
("pic14-enhanced_L791_2",246),
("pic14-enhanced_L791_3",247),
("pic14-enhanced_L791_4",248),
("pic14-enhanced_L795_1",249),
("pic14-enhanced_L799_1",250),
("pic14-enhanced_L804_1",251),
("pic14-enhanced_L808_1",252),
("pic14-enhanced_L813_1",253),
("pic14-enhanced_L819_1",254),
("pic14-enhanced_L819_2",255),
("pic14-enhanced_L819_3",256),
("pic14-enhanced_L830_1",257),
("pic14-enhanced_L830_2",258),
("pic14-enhanced_L830_3",259),
("pic14-enhanced_L837_1",260),
("pic14-enhanced_L845_1",261),
("pic14-enhanced_L845_2",262),
("pic14-enhanced_L849_1",263),
("pic14-enhanced_L854_1",264),
("pic14-enhanced_L859_1",265),
("pic14-enhanced_L867_1",266),
("pic14-enhanced_L876_1",267),
("pic14-enhanced_L883_1",268),
("pic14-enhanced_L883_2",269),
("pic14-enhanced_L883_3",270),
("pic14-enhanced_L897_1",271),
("pic14-enhanced_L897_2",272),
("pic14-enhanced_L897_3",273),
("pic14-enhanced_L911_1",274),
("pic14-enhanced_L917_1",275),
("pic14-enhanced_L925_1",276),
("pic14-enhanced_L925_2",277),
("pic14-enhanced_L925_3",278),
("pic14-enhanced_L938_1",279),
("pic14-enhanced_L938_2",280),
("pic14-enhanced_L938_3",281),
("pic14-enhanced_L955_1",282),
("pic14-enhanced_L955_2",283),
("pic14-enhanced_L955_3",284),
("pic14-enhanced_L965_1",285),
("pic14-enhanced_L971_1",286),
("pic14-enhanced_L978_1",287),
("pic14-enhanced_L978_2",288),
("pic14-enhanced_L978_3",289),
("pic14_L308_1",0),
("pic14_L316_1",1),
("pic14_L316_2",2),
("pic14_L316_3",3),
("pic14_L316_4",4),
("pic14_L329_1",5),
("pic14_L343_1",6),
("pic14_L343_2",7),
("pic14_L343_3",8),
("pic14_L343_4",9),
("pic14_L359_1",10),
("pic14_L381_1",11),
("pic14_L388_1",12),
("pic14_L388_2",13),
("pic14_L388_3",14),
("pic14_L388_4",15),
("pic14_L400_1",16),
("pic14_L400_2",17),
("pic14_L400_3",18),
("pic14_L400_4",19),
("pic14_L408_1",20),
("pic14_L408_2",21),
("pic14_L408_3",22),
("pic14_L408_4",23),
("pic14_L417_1",24),
("pic14_L417_2",25),
("pic14_L422_1",26),
("pic14_L428_1",27),
("pic14_L435_1",28),
("pic14_L442_1",29),
("pic14_L451_1",30),
("pic14_L460_1",31),
("pic14_L468_1",32),
("pic14_L468_2",33),
("pic14_L468_3",34),
("pic14_L468_4",35),
("pic14_L476_1",36),
("pic14_L476_2",37),
("pic14_L481_1",38),
("pic14_L487_1",39),
("pic14_L493_1",40),
("pic14_L499_1",41),
("pic14_L507_1",42),
("pic14_L516_1",43),
("pic14_L524_1",44),
("pic14_L524_2",45),
("pic14_L524_3",46),
("pic14_L524_4",47),
("pic14_L533_1",48),
("pic14_L552_1",49),
("pic14_L558_1",50),
("pic14_L562_1",51),
("pic14_L566_1",52),
("pic14_L570_1",53),
("pic14_L574_1",54),
("pic14_L580_1",55),
("pic14_L585_1",56),
("pic14_L591_1",57),
("pic14_L591_2",58),
("pic14_L591_3",59),
("pic14_L591_4",60),
("pic14_L600_1",61),
("pic14_L605_1",62),
("pic14_L611_1",63),
("pic14_L617_1",64),
("pic14_L622_1",65),
("pic14_L628_1",66),
("pic14_L636_1",67),
("pic14_L642_1",68),
("pic14_L642_2",69),
("pic14_L642_3",70),
("pic14_L642_4",71),
("pic14_L650_1",72),
("pic14_L661_1",73),
("pic14_L668_1",74),
("pic14_L674_1",75),
("pic14_L674_2",76),
("pic14_L674_3",77),
("pic14_L674_4",78),
("pic14_L685_1",79),
("pic14_L685_2",80),
("pic14_L685_3",81),
("pic14_L685_4",82),
("pic14_L696_1",83),
("pic14_L696_2",84),
("pic14_L696_3",85),
("pic14_L696_4",86),
("pic14_L707_1",87),
("pic14_L714_1",88),
("pic14_L714_2",89),
("pic14_L714_3",90),
("pic14_L714_4",91),
("pic14_L725_1",92),
("pic14_L725_2",93),
("pic14_L725_3",94),
("pic14_L725_4",95),
("pic14_L736_1",96),
("pic14_L743_1",97),
("pic14_L743_2",98),
("pic14_L743_3",99),
("pic14_L743_4",100),
("pic14_L813_1",101),
("pic14_L819_1",102),
("pic14_L819_2",103),
("pic14_L819_3",104),
("pic14_L819_4",105),
("pic14_L830_1",106),
("pic14_L830_2",107),
("pic14_L830_3",108),
("pic14_L830_4",109),
("pic14_L837_1",110),
("pic14_L845_1",111),
("pic14_L849_1",112),
("pic14_L854_1",113),
("pic14_L859_1",114),
("pic14_L867_1",115),
("pic14_L876_1",116),
("pic14_L883_1",117),
("pic14_L883_2",118),
("pic14_L883_3",119),
("pic14_L883_4",120),
("pic14_L897_1",121),
("pic14_L897_2",122),
("pic14_L897_3",123),
("pic14_L897_4",124),
("pic14_L911_1",125),
("pic14_L917_1",126),
("pic14_L925_1",127),
("pic14_L925_2",128),
("pic14_L925_3",129),
("pic14_L925_4",130),
("pic14_L938_1",131),
("pic14_L938_2",132),
("pic14_L938_3",133),
("pic14_L938_4",134),
("pic14_L955_1",135),
("pic14_L955_2",136),
("pic14_L955_3",137),
("pic14_L955_4",138),
("pic14_L965_1",139),
("pic14_L971_1",140),
("pic14_L978_1",141),
("pic14_L978_2",142),
("pic14_L978_3",143),
("pic14_L978_4",144),
];
pub static UNSUPPORTED: &[(&str,&str)] = &[
];
pub const DISPATCH_BYTE: usize = 1;
static ENCODING_FAULTS: &[EncodingFaultPattern] = &[
];
// (instruction bit, zero child/start, one child/count); u32::MAX marks a leaf.
static DECODE_TREE:&[(u32,u32,u32)]=&[
(12,1,83),
(8,2,53),
(11,3,41),
(6,4,30),
(0,5,19),
(9,6,16),
(7,7,14),
(10,8,13),
(1,9,12),
(3,10,11),
(4294967295,0,6),
(4294967295,6,6),
(4294967295,12,7),
(4294967295,19,6),
(10,15,13),
(4294967295,25,8),
(10,17,18),
(4294967295,33,6),
(4294967295,39,6),
(9,20,27),
(10,21,26),
(7,22,25),
(3,23,24),
(4294967295,45,7),
(4294967295,52,8),
(4294967295,60,7),
(4294967295,67,7),
(10,28,29),
(4294967295,74,7),
(4294967295,81,7),
(9,31,38),
(10,32,37),
(7,33,36),
(2,34,35),
(4294967295,88,8),
(4294967295,96,6),
(4294967295,102,6),
(4294967295,108,6),
(10,39,40),
(4294967295,114,6),
(4294967295,120,6),
(9,42,48),
(10,43,46),
(13,44,45),
(4294967295,126,7),
(4294967295,133,2),
(13,47,45),
(4294967295,135,7),
(10,49,51),
(13,50,45),
(4294967295,142,7),
(13,52,45),
(4294967295,149,7),
(11,54,72),
(9,55,65),
(10,56,63),
(7,57,58),
(4294967295,156,5),
(13,59,62),
(4,60,61),
(4294967295,161,7),
(4294967295,168,4),
(4294967295,172,2),
(13,64,62),
(4294967295,174,7),
(10,66,68),
(13,67,62),
(4294967295,181,7),
(13,69,62),
(4,70,71),
(4294967295,188,7),
(4294967295,195,4),
(9,73,78),
(10,74,76),
(13,75,45),
(4294967295,199,7),
(13,77,45),
(4294967295,206,7),
(10,79,81),
(13,80,45),
(4294967295,213,7),
(13,82,45),
(4294967295,220,7),
(11,84,136),
(10,85,108),
(9,86,98),
(13,87,97),
(3,88,95),
(4,89,94),
(7,90,93),
(8,91,92),
(4294967295,227,7),
(4294967295,234,7),
(4294967295,241,7),
(4294967295,248,4),
(4,96,94),
(4294967295,252,8),
(4294967295,260,4),
(3,99,107),
(13,100,106),
(4,101,94),
(7,102,103),
(4294967295,264,7),
(8,104,105),
(4294967295,271,7),
(4294967295,278,7),
(4294967295,285,2),
(13,95,106),
(13,109,127),
(7,110,120),
(3,111,118),
(4,112,117),
(8,113,114),
(4294967295,287,7),
(9,115,116),
(4294967295,294,7),
(4294967295,301,7),
(4294967295,308,4),
(4,119,117),
(4294967295,312,8),
(3,121,118),
(4,122,117),
(8,123,126),
(9,124,125),
(4294967295,320,7),
(4294967295,327,7),
(4294967295,334,7),
(4,128,133),
(8,129,130),
(4294967295,341,4),
(9,131,132),
(4294967295,345,4),
(4294967295,349,7),
(8,134,135),
(4294967295,356,4),
(4294967295,360,8),
(10,137,154),
(13,138,149),
(8,139,146),
(4,140,145),
(7,141,144),
(1,142,143),
(4294967295,368,5),
(4294967295,373,10),
(4294967295,383,7),
(4294967295,390,4),
(4,147,145),
(1,142,148),
(4294967295,394,10),
(8,150,151),
(4294967295,404,4),
(9,152,153),
(4294967295,408,2),
(4294967295,410,7),
(13,155,166),
(8,156,163),
(4,157,162),
(7,158,161),
(1,159,160),
(4294967295,417,5),
(4294967295,422,10),
(4294967295,432,7),
(4294967295,439,4),
(4,164,162),
(1,159,165),
(4294967295,443,10),
(9,167,172),
(4,168,171),
(8,169,170),
(4294967295,453,2),
(4294967295,455,8),
(4294967295,463,6),
(4294967295,469,4),
];
static DECODE_CANDIDATES:&[u32]=&[261,240,111,250,66,206,116,267,245,250,66,206,67,207,242,247,250,66,206,100,233,97,231,66,206,110,260,109,259,106,257,66,206,130,278,127,276,66,206,144,289,141,287,66,206,113,264,241,243,250,66,206,114,189,265,246,248,250,66,206,108,109,259,106,257,66,206,99,100,233,97,231,66,206,129,130,278,127,276,66,206,143,144,289,141,287,66,206,112,125,263,274,262,111,66,206,74,213,139,285,66,206,107,258,106,257,66,206,98,232,97,231,66,206,128,277,127,276,66,206,142,288,141,287,66,206,104,103,105,255,256,102,254,87,223,123,122,124,272,273,121,271,90,89,91,225,226,88,224,137,136,138,283,284,135,282,73,212,251,66,206,70,72,211,71,210,68,208,69,209,68,208,66,206,14,13,15,157,158,12,156,81,80,82,218,219,79,217,5,150,3,4,149,1,147,2,148,1,147,77,76,78,215,216,75,214,119,118,120,269,270,117,268,85,84,86,221,222,83,220,94,93,95,228,229,92,227,26,167,22,23,164,20,162,28,169,22,23,164,20,162,27,168,22,23,164,20,162,21,163,20,162,24,25,165,166,23,164,20,162,145,252,253,101,30,171,22,23,164,20,162,29,170,22,23,164,20,162,31,172,22,23,164,20,162,188,101,38,178,34,35,175,32,173,40,180,34,35,175,32,173,42,182,34,35,175,32,173,33,174,32,173,36,37,176,177,35,175,32,173,39,179,34,35,175,32,173,41,181,34,35,175,32,173,43,183,34,35,175,32,173,239,237,115,266,236,234,115,266,18,19,161,16,159,115,266,238,237,115,266,17,160,235,16,159,234,115,266,46,47,186,44,184,48,187,49,50,190,191,47,186,44,184,54,195,46,47,186,44,184,45,185,44,184,55,196,52,56,193,197,47,186,44,184,96,140,230,286,11,155,133,132,134,280,281,131,279,59,60,200,57,198,61,201,51,62,192,202,60,200,57,198,63,203,59,60,200,57,198,58,199,57,198,64,204,53,65,194,205,60,200,57,198,275,126,10,154,8,9,153,6,151,126,7,152,6,151,275,126,244,249,146,0,];
static DECODE_ORDER:&[u32]=&[48,55,61,64,187,196,201,204,5,10,26,27,28,29,30,31,38,39,40,41,42,43,49,50,51,52,53,54,56,62,63,65,67,70,72,74,108,110,112,113,114,116,125,150,154,167,168,169,170,171,172,178,179,180,181,182,183,189,190,191,192,193,194,195,197,202,203,205,207,211,213,260,261,263,264,265,267,274,3,8,14,18,77,81,85,90,94,99,104,119,123,129,133,137,143,240,241,242,243,245,246,247,248,262,73,111,139,212,285,22,24,25,34,36,37,46,59,165,166,176,177,69,71,107,109,209,210,258,259,2,4,7,9,13,15,17,19,76,78,80,82,84,86,89,91,93,95,98,100,103,105,118,120,122,124,128,130,132,134,136,138,142,144,148,149,152,153,157,158,160,161,215,216,218,219,221,222,225,226,228,229,232,233,235,236,238,239,250,255,256,269,270,272,273,277,278,280,281,283,284,288,289,251,21,23,33,35,45,47,58,60,68,106,145,163,164,174,175,185,186,199,200,208,244,249,252,257,1,6,11,12,16,75,79,83,88,92,96,97,102,117,121,127,131,135,140,141,146,147,151,155,156,159,214,217,220,224,227,230,231,234,237,253,254,268,271,275,276,279,282,286,287,0,126,188,20,32,44,57,101,115,162,173,184,198,266,66,87,206,223,];
static ASSEMBLY_LITERALS:&[u64]=&[];
const MAX_INSTRUCTION_BYTES:usize=4;
const MAX_SYNTAX_OPERANDS:usize=2;
struct Syntax{pattern:&'static[u8],display:&'static str,parts:&'static[(u32,u32)]}
static SYNTAXES:&[Syntax]=&[
Syntax{pattern:b"addlw#\xff\x00",display:"ADDLW #{p0_0}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"addwf\xff\x00,\xff\x01",display:"ADDWF {p0_0}, {p1}",parts:&[(0,6),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"addwf\xff\x00,\xff\x01",display:"ADDWF {p0_1}, {p1}",parts:&[(0,6),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"addwf1,\xff\x00",display:"ADDWF 1, {p1}",parts:&[(0,9),(0,u32::MAX),]},
Syntax{pattern:b"addwf\xff\x00,\xff\x01",display:"ADDWF {p0}, {p1}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"addwfpc,f",display:"ADDWF PC, f",parts:&[(0,11),]},
Syntax{pattern:b"addwfc\xff\x00,\xff\x01",display:"ADDWFC {p0_0}, {p1}",parts:&[(0,7),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"addwfc\xff\x00,\xff\x01",display:"ADDWFC {p0_1}, {p1}",parts:&[(0,7),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"addwfc1,\xff\x00",display:"ADDWFC 1, {p1}",parts:&[(0,10),(0,u32::MAX),]},
Syntax{pattern:b"addwfc\xff\x00,\xff\x01",display:"ADDWFC {p0}, {p1}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"addwfcpc,f",display:"ADDWFC PC, f",parts:&[(0,12),]},
Syntax{pattern:b"andlw#\xff\x00",display:"ANDLW #{p0_0}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"andwf\xff\x00,\xff\x01",display:"ANDWF {p0_0}, {p1}",parts:&[(0,6),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"andwf\xff\x00,\xff\x01",display:"ANDWF {p0_1}, {p1}",parts:&[(0,6),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"andwf1,\xff\x00",display:"ANDWF 1, {p1}",parts:&[(0,9),(0,u32::MAX),]},
Syntax{pattern:b"andwf\xff\x00,\xff\x01",display:"ANDWF {p0}, {p1}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"asrf\xff\x00,\xff\x01",display:"ASRF {p0_0}, {p1}",parts:&[(0,5),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"asrf\xff\x00,\xff\x01",display:"ASRF {p0_1}, {p1}",parts:&[(0,5),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"asrf1,\xff\x00",display:"ASRF 1, {p1}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"asrf\xff\x00,\xff\x01",display:"ASRF {p0}, {p1}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"bcf\xff\x00,#\xff\x01",display:"BCF {p0_0}, #{p1_0}",parts:&[(0,4),(0,u32::MAX),(10,13),(1,u32::MAX),]},
Syntax{pattern:b"bcf\xff\x00,#\xff\x01",display:"BCF {p0_1}, #{p1_0}",parts:&[(0,4),(0,u32::MAX),(10,13),(1,u32::MAX),]},
Syntax{pattern:b"bcf1,#\xff\x00",display:"BCF 1, #{p1_0}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"bcf\xff\x00,#\xff\x01",display:"BCF {p0}, #{p1_0}",parts:&[(0,4),(0,u32::MAX),(8,11),(1,u32::MAX),]},
Syntax{pattern:b"bcf11,\xff\x00",display:"BCF 11, {p2}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"bcfintcon,\xff\x00",display:"BCF INTCON, {p2}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"bcfstatus,c",display:"BCF STATUS, C",parts:&[(0,13),]},
Syntax{pattern:b"bcfstatus,dc",display:"BCF STATUS, DC",parts:&[(0,14),]},
Syntax{pattern:b"bcfstatus,z",display:"BCF STATUS, Z",parts:&[(0,13),]},
Syntax{pattern:b"bcfstatus,rp0",display:"BCF STATUS, RP0",parts:&[(0,15),]},
Syntax{pattern:b"bcfstatus,rp1",display:"BCF STATUS, RP1",parts:&[(0,15),]},
Syntax{pattern:b"bcfstatus,irp",display:"BCF STATUS, IRP",parts:&[(0,15),]},
Syntax{pattern:b"bsf\xff\x01,#\xff\x00",display:"BSF {p1_0}, #{p0_0}",parts:&[(0,4),(1,u32::MAX),(10,13),(0,u32::MAX),]},
Syntax{pattern:b"bsf\xff\x01,#\xff\x00",display:"BSF {p1_1}, #{p0_0}",parts:&[(0,4),(1,u32::MAX),(10,13),(0,u32::MAX),]},
Syntax{pattern:b"bsf1,#\xff\x00",display:"BSF 1, #{p0_0}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"bsf\xff\x01,#\xff\x00",display:"BSF {p1}, #{p0_0}",parts:&[(0,4),(1,u32::MAX),(8,11),(0,u32::MAX),]},
Syntax{pattern:b"bsf11,\xff\x00",display:"BSF 11, {p2}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"bsfintcon,\xff\x00",display:"BSF INTCON, {p2}",parts:&[(0,12),(0,u32::MAX),]},
Syntax{pattern:b"bsfstatus,c",display:"BSF STATUS, C",parts:&[(0,13),]},
Syntax{pattern:b"bsfstatus,dc",display:"BSF STATUS, DC",parts:&[(0,14),]},
Syntax{pattern:b"bsfstatus,z",display:"BSF STATUS, Z",parts:&[(0,13),]},
Syntax{pattern:b"bsfstatus,rp0",display:"BSF STATUS, RP0",parts:&[(0,15),]},
Syntax{pattern:b"bsfstatus,rp1",display:"BSF STATUS, RP1",parts:&[(0,15),]},
Syntax{pattern:b"bsfstatus,irp",display:"BSF STATUS, IRP",parts:&[(0,15),]},
Syntax{pattern:b"btfsc\xff\x01,#\xff\x00",display:"BTFSC {p1_0}, #{p0_0}",parts:&[(0,6),(1,u32::MAX),(12,15),(0,u32::MAX),]},
Syntax{pattern:b"btfsc\xff\x01,#\xff\x00",display:"BTFSC {p1_1}, #{p0_0}",parts:&[(0,6),(1,u32::MAX),(12,15),(0,u32::MAX),]},
Syntax{pattern:b"btfsc1,#\xff\x00",display:"BTFSC 1, #{p0_0}",parts:&[(0,10),(0,u32::MAX),]},
Syntax{pattern:b"btfsc\xff\x01,#\xff\x00",display:"BTFSC {p1}, #{p0_0}",parts:&[(0,6),(1,u32::MAX),(10,13),(0,u32::MAX),]},
Syntax{pattern:b"bc\xff\x00",display:"BC {p1_0}",parts:&[(0,3),(0,u32::MAX),]},
Syntax{pattern:b"btfscstatus,#0",display:"BTFSC STATUS, #0",parts:&[(0,16),]},
Syntax{pattern:b"skpc",display:"SKPC",parts:&[(0,4),]},
Syntax{pattern:b"skpnc",display:"SKPNC",parts:&[(0,5),]},
Syntax{pattern:b"skpz",display:"SKPZ",parts:&[(0,4),]},
Syntax{pattern:b"skpnz",display:"SKPNZ",parts:&[(0,5),]},
Syntax{pattern:b"btfscstatus,#1",display:"BTFSC STATUS, #1",parts:&[(0,16),]},
Syntax{pattern:b"bz\xff\x00",display:"BZ {p1_0}",parts:&[(0,3),(0,u32::MAX),]},
Syntax{pattern:b"btfscstatus,#2",display:"BTFSC STATUS, #2",parts:&[(0,16),]},
Syntax{pattern:b"btfss\xff\x01,#\xff\x00",display:"BTFSS {p1_0}, #{p0_0}",parts:&[(0,6),(1,u32::MAX),(12,15),(0,u32::MAX),]},
Syntax{pattern:b"btfss\xff\x01,#\xff\x00",display:"BTFSS {p1_1}, #{p0_0}",parts:&[(0,6),(1,u32::MAX),(12,15),(0,u32::MAX),]},
Syntax{pattern:b"btfss1,#\xff\x00",display:"BTFSS 1, #{p0_0}",parts:&[(0,10),(0,u32::MAX),]},
Syntax{pattern:b"btfss\xff\x01,#\xff\x00",display:"BTFSS {p1}, #{p0_0}",parts:&[(0,6),(1,u32::MAX),(10,13),(0,u32::MAX),]},
Syntax{pattern:b"bnc\xff\x00",display:"BNC {p1_0}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"btfssstatus,#0",display:"BTFSS STATUS, #0",parts:&[(0,16),]},
Syntax{pattern:b"btfssstatus,#1",display:"BTFSS STATUS, #1",parts:&[(0,16),]},
Syntax{pattern:b"bnz\xff\x00",display:"BNZ {p1_0}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"btfssstatus,#2",display:"BTFSS STATUS, #2",parts:&[(0,16),]},
Syntax{pattern:b"call\xff\x00",display:"CALL {p0_0}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"callw",display:"CALLW",parts:&[(0,5),]},
Syntax{pattern:b"clrf\xff\x00",display:"CLRF {p0_0}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"clrf\xff\x00",display:"CLRF {p0_1}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"clrf1",display:"CLRF 1",parts:&[(0,6),]},
Syntax{pattern:b"clrf\xff\x00",display:"CLRF {p0}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"clrfstatus",display:"CLRF STATUS",parts:&[(0,11),]},
Syntax{pattern:b"clrw",display:"CLRW",parts:&[(0,4),]},
Syntax{pattern:b"clrwdt",display:"CLRWDT",parts:&[(0,6),]},
Syntax{pattern:b"comf\xff\x00,\xff\x01",display:"COMF {p0_0}, {p1}",parts:&[(0,5),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"comf\xff\x00,\xff\x01",display:"COMF {p0_1}, {p1}",parts:&[(0,5),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"comf1,\xff\x00",display:"COMF 1, {p1}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"comf\xff\x00,\xff\x01",display:"COMF {p0}, {p1}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"decf\xff\x00,\xff\x01",display:"DECF {p0_0}, {p1}",parts:&[(0,5),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"decf\xff\x00,\xff\x01",display:"DECF {p0_1}, {p1}",parts:&[(0,5),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"decf1,\xff\x00",display:"DECF 1, {p1}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"decf\xff\x00,\xff\x01",display:"DECF {p0}, {p1}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"decfsz\xff\x00,\xff\x01",display:"DECFSZ {p0_0}, {p1}",parts:&[(0,7),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"decfsz\xff\x00,\xff\x01",display:"DECFSZ {p0_1}, {p1}",parts:&[(0,7),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"decfsz1,\xff\x00",display:"DECFSZ 1, {p1}",parts:&[(0,10),(0,u32::MAX),]},
Syntax{pattern:b"decfsz\xff\x00,\xff\x01",display:"DECFSZ {p0}, {p1}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"goto\xff\x00",display:"GOTO {p0_0}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"incf\xff\x00,\xff\x01",display:"INCF {p0_0}, {p1}",parts:&[(0,5),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"incf\xff\x00,\xff\x01",display:"INCF {p0_1}, {p1}",parts:&[(0,5),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"incf1,\xff\x00",display:"INCF 1, {p1}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"incf\xff\x00,\xff\x01",display:"INCF {p0}, {p1}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"incfsz\xff\x00,\xff\x01",display:"INCFSZ {p0_0}, {p1}",parts:&[(0,7),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"incfsz\xff\x00,\xff\x01",display:"INCFSZ {p0_1}, {p1}",parts:&[(0,7),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"incfsz1,\xff\x00",display:"INCFSZ 1, {p1}",parts:&[(0,10),(0,u32::MAX),]},
Syntax{pattern:b"incfsz\xff\x00,\xff\x01",display:"INCFSZ {p0}, {p1}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"iorlw#\xff\x00",display:"IORLW #{p0_0}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"iorwf\xff\x00,\xff\x01",display:"IORWF {p0_0}, {p1}",parts:&[(0,6),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"iorwf\xff\x00,\xff\x01",display:"IORWF {p0_1}, {p1}",parts:&[(0,6),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"iorwf1,\xff\x00",display:"IORWF 1, {p1}",parts:&[(0,9),(0,u32::MAX),]},
Syntax{pattern:b"iorwf\xff\x00,\xff\x01",display:"IORWF {p0}, {p1}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"movlw#\xff\x00",display:"MOVLW #{p0_0}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"movf\xff\x00,\xff\x01",display:"MOVF {p0_0}, {p1}",parts:&[(0,5),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"movf\xff\x00,\xff\x01",display:"MOVF {p0_1}, {p1}",parts:&[(0,5),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"movf1,\xff\x00",display:"MOVF 1, {p1}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"movf\xff\x00,\xff\x01",display:"MOVF {p0}, {p1}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"movwf\xff\x00",display:"MOVWF {p0_0}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"movwf\xff\x00",display:"MOVWF {p0_1}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"movwf1",display:"MOVWF 1",parts:&[(0,7),]},
Syntax{pattern:b"movwf\xff\x00",display:"MOVWF {p0}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"movwfpc",display:"MOVWF PC",parts:&[(0,8),]},
Syntax{pattern:b"nop",display:"NOP",parts:&[(0,3),]},
Syntax{pattern:b"option",display:"OPTION",parts:&[(0,6),]},
Syntax{pattern:b"reset",display:"RESET",parts:&[(0,5),]},
Syntax{pattern:b"retfie",display:"RETFIE",parts:&[(0,6),]},
Syntax{pattern:b"retlw#\xff\x00",display:"RETLW #{p0_0}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"return",display:"RETURN",parts:&[(0,6),]},
Syntax{pattern:b"rlf\xff\x00,\xff\x01",display:"RLF {p0_0}, {p1}",parts:&[(0,4),(0,u32::MAX),(10,12),(1,u32::MAX),]},
Syntax{pattern:b"rlf\xff\x00,\xff\x01",display:"RLF {p0_1}, {p1}",parts:&[(0,4),(0,u32::MAX),(10,12),(1,u32::MAX),]},
Syntax{pattern:b"rlf1,\xff\x00",display:"RLF 1, {p1}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"rlf\xff\x00,\xff\x01",display:"RLF {p0}, {p1}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"rrf\xff\x00,\xff\x01",display:"RRF {p0_0}, {p1}",parts:&[(0,4),(0,u32::MAX),(10,12),(1,u32::MAX),]},
Syntax{pattern:b"rrf\xff\x00,\xff\x01",display:"RRF {p0_1}, {p1}",parts:&[(0,4),(0,u32::MAX),(10,12),(1,u32::MAX),]},
Syntax{pattern:b"rrf1,\xff\x00",display:"RRF 1, {p1}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"rrf\xff\x00,\xff\x01",display:"RRF {p0}, {p1}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"sleep",display:"SLEEP",parts:&[(0,5),]},
Syntax{pattern:b"sublw#\xff\x00",display:"SUBLW #{p0_0}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"subwf\xff\x00,\xff\x01",display:"SUBWF {p0_0}, {p1}",parts:&[(0,6),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"subwf\xff\x00,\xff\x01",display:"SUBWF {p0_1}, {p1}",parts:&[(0,6),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"subwf1,\xff\x00",display:"SUBWF 1, {p1}",parts:&[(0,9),(0,u32::MAX),]},
Syntax{pattern:b"subwf\xff\x00,\xff\x01",display:"SUBWF {p0}, {p1}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"subwfb\xff\x00,\xff\x01",display:"SUBWFB {p0_0}, {p1}",parts:&[(0,7),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"subwfb\xff\x00,\xff\x01",display:"SUBWFB {p0_1}, {p1}",parts:&[(0,7),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"subwfb1,\xff\x00",display:"SUBWFB 1, {p1}",parts:&[(0,10),(0,u32::MAX),]},
Syntax{pattern:b"subwfb\xff\x00,\xff\x01",display:"SUBWFB {p0}, {p1}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"swapf\xff\x00,\xff\x01",display:"SWAPF {p0_0}, {p1}",parts:&[(0,6),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"swapf\xff\x00,\xff\x01",display:"SWAPF {p0_1}, {p1}",parts:&[(0,6),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"swapf1,\xff\x00",display:"SWAPF 1, {p1}",parts:&[(0,9),(0,u32::MAX),]},
Syntax{pattern:b"swapf\xff\x00,\xff\x01",display:"SWAPF {p0}, {p1}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"tris\xff\x00",display:"TRIS {p0}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"xorlw#\xff\x00",display:"XORLW #{p0_0}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"xorwf\xff\x00,\xff\x01",display:"XORWF {p0_0}, {p1}",parts:&[(0,6),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"xorwf\xff\x00,\xff\x01",display:"XORWF {p0_1}, {p1}",parts:&[(0,6),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"xorwf1,\xff\x00",display:"XORWF 1, {p1}",parts:&[(0,9),(0,u32::MAX),]},
Syntax{pattern:b"xorwf\xff\x00,\xff\x01",display:"XORWF {p0}, {p1}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"addfsr\xff\x00,\xff\x01",display:"ADDFSR {p0}, {p1}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"bra\xff\x00",display:"BRA {p0_1}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"brw",display:"BRW",parts:&[(0,3),]},
Syntax{pattern:b"lslf\xff\x00,\xff\x01",display:"LSLF {p0_0}, {p1}",parts:&[(0,5),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"lslf\xff\x00,\xff\x01",display:"LSLF {p0_1}, {p1}",parts:&[(0,5),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"lslf\xff\x00,\xff\x01",display:"LSLF {p0}, {p1}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"lsrf\xff\x00,\xff\x01",display:"LSRF {p0_0}, {p1}",parts:&[(0,5),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"lsrf\xff\x00,\xff\x01",display:"LSRF {p0_1}, {p1}",parts:&[(0,5),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"lsrf\xff\x00,\xff\x01",display:"LSRF {p0}, {p1}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"moviw++\xff\x00",display:"MOVIW ++{p0_0}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"moviw--\xff\x00",display:"MOVIW --{p0_0}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"moviw\xff\x00++",display:"MOVIW {p0_0}++",parts:&[(0,6),(0,u32::MAX),(12,14),]},
Syntax{pattern:b"moviw\xff\x00--",display:"MOVIW {p0_0}--",parts:&[(0,6),(0,u32::MAX),(12,14),]},
Syntax{pattern:b"moviw\xff\x01[\xff\x00]",display:"MOVIW {p0_1}[{p0_0}]",parts:&[(0,6),(1,u32::MAX),(12,13),(0,u32::MAX),(19,20),]},
Syntax{pattern:b"movwi++\xff\x00",display:"MOVWI ++{p0_0}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"movwi--\xff\x00",display:"MOVWI --{p0_0}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"movwi\xff\x00++",display:"MOVWI {p0_0}++",parts:&[(0,6),(0,u32::MAX),(12,14),]},
Syntax{pattern:b"movwi\xff\x00--",display:"MOVWI {p0_0}--",parts:&[(0,6),(0,u32::MAX),(12,14),]},
Syntax{pattern:b"movwi\xff\x01[\xff\x00]",display:"MOVWI {p0_1}[{p0_0}]",parts:&[(0,6),(1,u32::MAX),(12,13),(0,u32::MAX),(19,20),]},
Syntax{pattern:b"movlb#\xff\x00",display:"MOVLB #{p0_0}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"movlp#\xff\x00",display:"MOVLP #{p0_0}",parts:&[(0,7),(0,u32::MAX),]},
];
static SYNTAX_INDEX:&[u32]=&[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32,33,34,35,36,37,38,39,40,41,42,43,44,45,46,47,48,49,50,51,52,53,54,55,56,57,58,59,60,61,62,63,64,65,66,67,68,69,70,71,72,73,74,75,76,77,78,79,80,81,82,83,84,85,86,87,88,89,90,91,92,93,94,95,96,97,98,99,100,101,102,103,104,105,106,107,108,109,110,111,112,113,114,115,116,117,118,119,120,121,122,123,124,125,126,127,128,129,130,131,132,133,134,135,136,137,138,139,140,141,142,143,144,145,0,1,2,4,5,6,7,9,10,11,12,13,15,16,17,19,20,21,23,24,25,26,27,28,29,30,31,32,33,35,36,37,38,39,40,41,42,43,44,45,47,48,146,147,49,50,51,52,53,54,55,56,57,58,60,61,62,63,64,65,66,67,68,69,71,72,73,74,75,76,78,79,80,82,83,84,86,87,88,89,91,92,93,95,96,97,98,100,148,149,150,151,152,153,154,155,156,157,158,159,160,161,162,163,164,164,165,101,102,103,105,106,107,109,110,111,111,112,113,114,115,116,117,118,120,121,122,124,125,126,127,128,130,131,132,134,135,136,138,139,140,141,142,144,];
static MNEMONICS: &[(&str,&[u32],&[u32])] = &[
("addfsr",&[145,],&[]),
("addlw",&[0,146,],&[]),
("addwf",&[1,2,3,4,5,147,148,149,150,],&[]),
("addwfc",&[6,7,8,9,10,151,152,153,154,],&[]),
("andlw",&[11,155,],&[]),
("andwf",&[12,13,14,15,156,157,158,],&[]),
("asrf",&[16,17,18,19,159,160,161,],&[]),
("bc",&[48,187,],&[]),
("bcf",&[20,21,22,23,24,25,26,27,28,29,30,31,162,163,164,165,166,167,168,169,170,171,172,],&[]),
("bnc",&[61,201,],&[]),
("bnz",&[64,204,],&[]),
("bra",&[188,],&[]),
("brw",&[189,],&[]),
("bsf",&[32,33,34,35,36,37,38,39,40,41,42,43,173,174,175,176,177,178,179,180,181,182,183,],&[]),
("btfsc",&[44,45,46,47,49,54,56,184,185,186,190,195,197,],&[]),
("btfss",&[57,58,59,60,62,63,65,198,199,200,202,203,205,],&[]),
("bz",&[55,196,],&[]),
("call",&[66,206,],&[]),
("callw",&[67,207,],&[]),
("clrf",&[68,69,70,71,72,208,209,210,211,],&[]),
("clrw",&[73,212,],&[]),
("clrwdt",&[74,213,],&[]),
("comf",&[75,76,77,78,214,215,216,],&[]),
("decf",&[79,80,81,82,217,218,219,],&[]),
("decfsz",&[83,84,85,86,220,221,222,],&[]),
("goto",&[87,223,],&[]),
("incf",&[88,89,90,91,224,225,226,],&[]),
("incfsz",&[92,93,94,95,227,228,229,],&[]),
("iorlw",&[96,230,],&[]),
("iorwf",&[97,98,99,100,231,232,233,],&[]),
("lslf",&[234,235,236,],&[]),
("lsrf",&[237,238,239,],&[]),
("movf",&[102,103,104,105,254,255,256,],&[]),
("moviw",&[240,241,242,243,244,],&[]),
("movlb",&[250,251,],&[]),
("movlp",&[252,],&[]),
("movlw",&[101,253,],&[]),
("movwf",&[106,107,108,109,110,257,258,259,260,],&[]),
("movwi",&[245,246,247,248,249,],&[]),
("nop",&[111,261,262,],&[]),
("option",&[112,263,],&[]),
("reset",&[113,264,],&[]),
("retfie",&[114,265,],&[]),
("retlw",&[115,266,],&[]),
("return",&[116,267,],&[]),
("rlf",&[117,118,119,120,268,269,270,],&[]),
("rrf",&[121,122,123,124,271,272,273,],&[]),
("skpc",&[50,191,],&[]),
("skpnc",&[51,192,],&[]),
("skpnz",&[53,194,],&[]),
("skpz",&[52,193,],&[]),
("sleep",&[125,274,],&[]),
("sublw",&[126,275,],&[]),
("subwf",&[127,128,129,130,276,277,278,],&[]),
("subwfb",&[131,132,133,134,279,280,281,],&[]),
("swapf",&[135,136,137,138,282,283,284,],&[]),
("tris",&[139,285,],&[]),
("xorlw",&[140,286,],&[]),
("xorwf",&[141,142,143,144,287,288,289,],&[]),
];
static DYNAMIC_MNEMONICS:&[u32]=&[];
static DYNAMIC_MNEMONICS_SHORTEST:&[u32]=&[];
pub static FEATURE_SETS: &[(&str,&[&str])] = &[
("default",&["pic-pic14",]),
("pic14",&["pic-pic14",]),
("pic14-enhanced",&["pic-pic14-enhanced",]),
("pic14-enhanced-macros",&["pic-pic14-enhanced","ghidra-macros",]),
("pic14-macros",&["pic-pic14","ghidra-macros",]),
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
