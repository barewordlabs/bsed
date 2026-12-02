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
Domain{min:-128,max:127,step:1,exact:true},
];
static OPERAND_NAMES:&[&[(&str,u64)]]=&[
&[],
];
static COMMA_NAMES:&[&[&str]]=&[
&[],
];
static FEATURES_0:&[&str]=&["mos_63",];
static FEATURES_1:&[&str]=&["mos_2","undocumented",];
static FEATURES_2:&[&str]=&["mos_60",];
static FEATURES_3:&[&str]=&["mos_56",];
static FEATURES_4:&[&str]=&["mos_48",];
static FEATURES_5:&[&str]=&["mos_32","reserved-nop",];
static OPERANDS_0:&[Operand]=&[Operand{name:"signature",kind:"immediate",class:"Signature",signed:false,input_signed_bits:8,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},];
static OPERANDS_1:&[Operand]=&[Operand{name:"address",kind:"address",class:"DirectXIndirect",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},];
static OPERANDS_2:&[Operand]=&[Operand{name:"address",kind:"address",class:"Direct",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},];
static OPERANDS_3:&[Operand]=&[Operand{name:"value",kind:"immediate",class:"Immediate",signed:false,input_signed_bits:8,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},];
static OPERANDS_4:&[Operand]=&[Operand{name:"address",kind:"address",class:"Absolute",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},BitSlice{instruction:16,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:1},];
static OPERANDS_5:&[Operand]=&[Operand{name:"target",kind:"address",class:"Relative",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:2,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:16,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:2},];
static OPERANDS_6:&[Operand]=&[Operand{name:"address",kind:"address",class:"DirectIndirectY",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},];
static OPERANDS_7:&[Operand]=&[Operand{name:"address",kind:"address",class:"DirectX",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},];
static OPERANDS_8:&[Operand]=&[Operand{name:"address",kind:"address",class:"AbsoluteY",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},BitSlice{instruction:16,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:1},];
static OPERANDS_9:&[Operand]=&[Operand{name:"address",kind:"address",class:"AbsoluteX",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},BitSlice{instruction:16,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:1},];
static OPERANDS_10:&[Operand]=&[Operand{name:"address",kind:"address",class:"JmpAbsoluteIndirect",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},BitSlice{instruction:16,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:1},];
static OPERANDS_11:&[Operand]=&[Operand{name:"address",kind:"address",class:"DirectY",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},];
static OPERANDS_12:&[Operand]=&[Operand{name:"address",kind:"address",class:"DirectIndirect",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},];
static OPERANDS_13:&[Operand]=&[Operand{name:"address",kind:"address",class:"AbsoluteXIndirect",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},BitSlice{instruction:16,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:1},];
static OPERANDS_14:&[Operand]=&[Operand{name:"address",kind:"address",class:"BitBranch",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},Operand{name:"target",kind:"address",class:"BitBranch",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:3,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:16,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:2},];
static OPERANDS_15:&[Operand]=&[Operand{name:"padding",kind:"immediate",class:"Padding8",signed:false,input_signed_bits:8,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:0},];
static OPERANDS_16:&[Operand]=&[Operand{name:"padding",kind:"immediate",class:"Padding16",signed:false,input_signed_bits:16,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},BitSlice{instruction:16,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:1},];
pub const ARCHITECTURE: &str = "mos6502";
pub static ENCODINGS: &[Encoding] = &[
Encoding{id:"brk_00_Signature",mnemonic:"brk",syntax:"brk #{signature}",mask:&[255,0],value:&[0,0],flow_control:"trap",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"ora_01_DirectXIndirect",mnemonic:"ora",syntax:"ora ({address},x)",mask:&[255,0],value:&[1,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"ora_05_Direct",mnemonic:"ora",syntax:"ora {address}",mask:&[255,0],value:&[5,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"asl_06_Direct",mnemonic:"asl",syntax:"asl {address}",mask:&[255,0],value:&[6,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"php_08_Implicit",mnemonic:"php",syntax:"php",mask:&[255],value:&[8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ora_09_Immediate",mnemonic:"ora",syntax:"ora #{value}",mask:&[255,0],value:&[9,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"asl_0a_Accumulator",mnemonic:"asl",syntax:"asl a",mask:&[255],value:&[10],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ora_0d_Absolute",mnemonic:"ora",syntax:"ora {address}",mask:&[255,0,0],value:&[13,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"asl_0e_Absolute",mnemonic:"asl",syntax:"asl {address}",mask:&[255,0,0],value:&[14,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"bpl_10_Relative",mnemonic:"bpl",syntax:"bpl {target}",mask:&[255,0],value:&[16,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"ora_11_DirectIndirectY",mnemonic:"ora",syntax:"ora ({address}),y",mask:&[255,0],value:&[17,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"ora_15_DirectX",mnemonic:"ora",syntax:"ora {address},x",mask:&[255,0],value:&[21,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"asl_16_DirectX",mnemonic:"asl",syntax:"asl {address},x",mask:&[255,0],value:&[22,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"clc_18_Implicit",mnemonic:"clc",syntax:"clc",mask:&[255],value:&[24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ora_19_AbsoluteY",mnemonic:"ora",syntax:"ora {address},y",mask:&[255,0,0],value:&[25,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"ora_1d_AbsoluteX",mnemonic:"ora",syntax:"ora {address},x",mask:&[255,0,0],value:&[29,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"asl_1e_AbsoluteX",mnemonic:"asl",syntax:"asl {address},x",mask:&[255,0,0],value:&[30,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"jsr_20_Absolute",mnemonic:"jsr",syntax:"jsr {address}",mask:&[255,0,0],value:&[32,0,0],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"and_21_DirectXIndirect",mnemonic:"and",syntax:"and ({address},x)",mask:&[255,0],value:&[33,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"bit_24_Direct",mnemonic:"bit",syntax:"bit {address}",mask:&[255,0],value:&[36,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"and_25_Direct",mnemonic:"and",syntax:"and {address}",mask:&[255,0],value:&[37,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"rol_26_Direct",mnemonic:"rol",syntax:"rol {address}",mask:&[255,0],value:&[38,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"plp_28_Implicit",mnemonic:"plp",syntax:"plp",mask:&[255],value:&[40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"and_29_Immediate",mnemonic:"and",syntax:"and #{value}",mask:&[255,0],value:&[41,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"rol_2a_Accumulator",mnemonic:"rol",syntax:"rol a",mask:&[255],value:&[42],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"bit_2c_Absolute",mnemonic:"bit",syntax:"bit {address}",mask:&[255,0,0],value:&[44,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"and_2d_Absolute",mnemonic:"and",syntax:"and {address}",mask:&[255,0,0],value:&[45,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"rol_2e_Absolute",mnemonic:"rol",syntax:"rol {address}",mask:&[255,0,0],value:&[46,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"bmi_30_Relative",mnemonic:"bmi",syntax:"bmi {target}",mask:&[255,0],value:&[48,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"and_31_DirectIndirectY",mnemonic:"and",syntax:"and ({address}),y",mask:&[255,0],value:&[49,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"and_35_DirectX",mnemonic:"and",syntax:"and {address},x",mask:&[255,0],value:&[53,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"rol_36_DirectX",mnemonic:"rol",syntax:"rol {address},x",mask:&[255,0],value:&[54,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"sec_38_Implicit",mnemonic:"sec",syntax:"sec",mask:&[255],value:&[56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"and_39_AbsoluteY",mnemonic:"and",syntax:"and {address},y",mask:&[255,0,0],value:&[57,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"and_3d_AbsoluteX",mnemonic:"and",syntax:"and {address},x",mask:&[255,0,0],value:&[61,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"rol_3e_AbsoluteX",mnemonic:"rol",syntax:"rol {address},x",mask:&[255,0,0],value:&[62,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"rti_40_Implicit",mnemonic:"rti",syntax:"rti",mask:&[255],value:&[64],flow_control:"return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"eor_41_DirectXIndirect",mnemonic:"eor",syntax:"eor ({address},x)",mask:&[255,0],value:&[65,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"eor_45_Direct",mnemonic:"eor",syntax:"eor {address}",mask:&[255,0],value:&[69,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"lsr_46_Direct",mnemonic:"lsr",syntax:"lsr {address}",mask:&[255,0],value:&[70,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pha_48_Implicit",mnemonic:"pha",syntax:"pha",mask:&[255],value:&[72],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"eor_49_Immediate",mnemonic:"eor",syntax:"eor #{value}",mask:&[255,0],value:&[73,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"lsr_4a_Accumulator",mnemonic:"lsr",syntax:"lsr a",mask:&[255],value:&[74],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"jmp_4c_Absolute",mnemonic:"jmp",syntax:"jmp {address}",mask:&[255,0,0],value:&[76,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"eor_4d_Absolute",mnemonic:"eor",syntax:"eor {address}",mask:&[255,0,0],value:&[77,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"lsr_4e_Absolute",mnemonic:"lsr",syntax:"lsr {address}",mask:&[255,0,0],value:&[78,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"bvc_50_Relative",mnemonic:"bvc",syntax:"bvc {target}",mask:&[255,0],value:&[80,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"eor_51_DirectIndirectY",mnemonic:"eor",syntax:"eor ({address}),y",mask:&[255,0],value:&[81,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"eor_55_DirectX",mnemonic:"eor",syntax:"eor {address},x",mask:&[255,0],value:&[85,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"lsr_56_DirectX",mnemonic:"lsr",syntax:"lsr {address},x",mask:&[255,0],value:&[86,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"cli_58_Implicit",mnemonic:"cli",syntax:"cli",mask:&[255],value:&[88],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"eor_59_AbsoluteY",mnemonic:"eor",syntax:"eor {address},y",mask:&[255,0,0],value:&[89,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"eor_5d_AbsoluteX",mnemonic:"eor",syntax:"eor {address},x",mask:&[255,0,0],value:&[93,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"lsr_5e_AbsoluteX",mnemonic:"lsr",syntax:"lsr {address},x",mask:&[255,0,0],value:&[94,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"rts_60_Implicit",mnemonic:"rts",syntax:"rts",mask:&[255],value:&[96],flow_control:"return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"adc_61_DirectXIndirect",mnemonic:"adc",syntax:"adc ({address},x)",mask:&[255,0],value:&[97,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"adc_65_Direct",mnemonic:"adc",syntax:"adc {address}",mask:&[255,0],value:&[101,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"ror_66_Direct",mnemonic:"ror",syntax:"ror {address}",mask:&[255,0],value:&[102,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"pla_68_Implicit",mnemonic:"pla",syntax:"pla",mask:&[255],value:&[104],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"adc_69_Immediate",mnemonic:"adc",syntax:"adc #{value}",mask:&[255,0],value:&[105,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"ror_6a_Accumulator",mnemonic:"ror",syntax:"ror a",mask:&[255],value:&[106],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"jmp_6c_JmpAbsoluteIndirect",mnemonic:"jmp",syntax:"jmp ({address})",mask:&[255,0,0],value:&[108,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"adc_6d_Absolute",mnemonic:"adc",syntax:"adc {address}",mask:&[255,0,0],value:&[109,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"ror_6e_Absolute",mnemonic:"ror",syntax:"ror {address}",mask:&[255,0,0],value:&[110,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"bvs_70_Relative",mnemonic:"bvs",syntax:"bvs {target}",mask:&[255,0],value:&[112,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"adc_71_DirectIndirectY",mnemonic:"adc",syntax:"adc ({address}),y",mask:&[255,0],value:&[113,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"adc_75_DirectX",mnemonic:"adc",syntax:"adc {address},x",mask:&[255,0],value:&[117,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"ror_76_DirectX",mnemonic:"ror",syntax:"ror {address},x",mask:&[255,0],value:&[118,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"sei_78_Implicit",mnemonic:"sei",syntax:"sei",mask:&[255],value:&[120],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"adc_79_AbsoluteY",mnemonic:"adc",syntax:"adc {address},y",mask:&[255,0,0],value:&[121,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"adc_7d_AbsoluteX",mnemonic:"adc",syntax:"adc {address},x",mask:&[255,0,0],value:&[125,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"ror_7e_AbsoluteX",mnemonic:"ror",syntax:"ror {address},x",mask:&[255,0,0],value:&[126,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"sta_81_DirectXIndirect",mnemonic:"sta",syntax:"sta ({address},x)",mask:&[255,0],value:&[129,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"sty_84_Direct",mnemonic:"sty",syntax:"sty {address}",mask:&[255,0],value:&[132,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"sta_85_Direct",mnemonic:"sta",syntax:"sta {address}",mask:&[255,0],value:&[133,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"stx_86_Direct",mnemonic:"stx",syntax:"stx {address}",mask:&[255,0],value:&[134,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"dey_88_Implicit",mnemonic:"dey",syntax:"dey",mask:&[255],value:&[136],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"txa_8a_Implicit",mnemonic:"txa",syntax:"txa",mask:&[255],value:&[138],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"sty_8c_Absolute",mnemonic:"sty",syntax:"sty {address}",mask:&[255,0,0],value:&[140,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"sta_8d_Absolute",mnemonic:"sta",syntax:"sta {address}",mask:&[255,0,0],value:&[141,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"stx_8e_Absolute",mnemonic:"stx",syntax:"stx {address}",mask:&[255,0,0],value:&[142,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"bcc_90_Relative",mnemonic:"bcc",syntax:"bcc {target}",mask:&[255,0],value:&[144,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"sta_91_DirectIndirectY",mnemonic:"sta",syntax:"sta ({address}),y",mask:&[255,0],value:&[145,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"sty_94_DirectX",mnemonic:"sty",syntax:"sty {address},x",mask:&[255,0],value:&[148,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"sta_95_DirectX",mnemonic:"sta",syntax:"sta {address},x",mask:&[255,0],value:&[149,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"stx_96_DirectY",mnemonic:"stx",syntax:"stx {address},y",mask:&[255,0],value:&[150,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_11,constraints:&[],},
Encoding{id:"tya_98_Implicit",mnemonic:"tya",syntax:"tya",mask:&[255],value:&[152],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"sta_99_AbsoluteY",mnemonic:"sta",syntax:"sta {address},y",mask:&[255,0,0],value:&[153,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"txs_9a_Implicit",mnemonic:"txs",syntax:"txs",mask:&[255],value:&[154],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"sta_9d_AbsoluteX",mnemonic:"sta",syntax:"sta {address},x",mask:&[255,0,0],value:&[157,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"ldy_a0_Immediate",mnemonic:"ldy",syntax:"ldy #{value}",mask:&[255,0],value:&[160,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"lda_a1_DirectXIndirect",mnemonic:"lda",syntax:"lda ({address},x)",mask:&[255,0],value:&[161,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"ldx_a2_Immediate",mnemonic:"ldx",syntax:"ldx #{value}",mask:&[255,0],value:&[162,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"ldy_a4_Direct",mnemonic:"ldy",syntax:"ldy {address}",mask:&[255,0],value:&[164,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"lda_a5_Direct",mnemonic:"lda",syntax:"lda {address}",mask:&[255,0],value:&[165,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"ldx_a6_Direct",mnemonic:"ldx",syntax:"ldx {address}",mask:&[255,0],value:&[166,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"tay_a8_Implicit",mnemonic:"tay",syntax:"tay",mask:&[255],value:&[168],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"lda_a9_Immediate",mnemonic:"lda",syntax:"lda #{value}",mask:&[255,0],value:&[169,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"tax_aa_Implicit",mnemonic:"tax",syntax:"tax",mask:&[255],value:&[170],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ldy_ac_Absolute",mnemonic:"ldy",syntax:"ldy {address}",mask:&[255,0,0],value:&[172,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"lda_ad_Absolute",mnemonic:"lda",syntax:"lda {address}",mask:&[255,0,0],value:&[173,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"ldx_ae_Absolute",mnemonic:"ldx",syntax:"ldx {address}",mask:&[255,0,0],value:&[174,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"bcs_b0_Relative",mnemonic:"bcs",syntax:"bcs {target}",mask:&[255,0],value:&[176,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"lda_b1_DirectIndirectY",mnemonic:"lda",syntax:"lda ({address}),y",mask:&[255,0],value:&[177,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"ldy_b4_DirectX",mnemonic:"ldy",syntax:"ldy {address},x",mask:&[255,0],value:&[180,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"lda_b5_DirectX",mnemonic:"lda",syntax:"lda {address},x",mask:&[255,0],value:&[181,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"ldx_b6_DirectY",mnemonic:"ldx",syntax:"ldx {address},y",mask:&[255,0],value:&[182,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_11,constraints:&[],},
Encoding{id:"clv_b8_Implicit",mnemonic:"clv",syntax:"clv",mask:&[255],value:&[184],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"lda_b9_AbsoluteY",mnemonic:"lda",syntax:"lda {address},y",mask:&[255,0,0],value:&[185,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"tsx_ba_Implicit",mnemonic:"tsx",syntax:"tsx",mask:&[255],value:&[186],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ldy_bc_AbsoluteX",mnemonic:"ldy",syntax:"ldy {address},x",mask:&[255,0,0],value:&[188,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"lda_bd_AbsoluteX",mnemonic:"lda",syntax:"lda {address},x",mask:&[255,0,0],value:&[189,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"ldx_be_AbsoluteY",mnemonic:"ldx",syntax:"ldx {address},y",mask:&[255,0,0],value:&[190,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"cpy_c0_Immediate",mnemonic:"cpy",syntax:"cpy #{value}",mask:&[255,0],value:&[192,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"cmp_c1_DirectXIndirect",mnemonic:"cmp",syntax:"cmp ({address},x)",mask:&[255,0],value:&[193,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"cpy_c4_Direct",mnemonic:"cpy",syntax:"cpy {address}",mask:&[255,0],value:&[196,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"cmp_c5_Direct",mnemonic:"cmp",syntax:"cmp {address}",mask:&[255,0],value:&[197,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"dec_c6_Direct",mnemonic:"dec",syntax:"dec {address}",mask:&[255,0],value:&[198,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"iny_c8_Implicit",mnemonic:"iny",syntax:"iny",mask:&[255],value:&[200],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cmp_c9_Immediate",mnemonic:"cmp",syntax:"cmp #{value}",mask:&[255,0],value:&[201,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"dex_ca_Implicit",mnemonic:"dex",syntax:"dex",mask:&[255],value:&[202],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cpy_cc_Absolute",mnemonic:"cpy",syntax:"cpy {address}",mask:&[255,0,0],value:&[204,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"cmp_cd_Absolute",mnemonic:"cmp",syntax:"cmp {address}",mask:&[255,0,0],value:&[205,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"dec_ce_Absolute",mnemonic:"dec",syntax:"dec {address}",mask:&[255,0,0],value:&[206,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"bne_d0_Relative",mnemonic:"bne",syntax:"bne {target}",mask:&[255,0],value:&[208,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"cmp_d1_DirectIndirectY",mnemonic:"cmp",syntax:"cmp ({address}),y",mask:&[255,0],value:&[209,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"cmp_d5_DirectX",mnemonic:"cmp",syntax:"cmp {address},x",mask:&[255,0],value:&[213,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"dec_d6_DirectX",mnemonic:"dec",syntax:"dec {address},x",mask:&[255,0],value:&[214,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"cld_d8_Implicit",mnemonic:"cld",syntax:"cld",mask:&[255],value:&[216],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cmp_d9_AbsoluteY",mnemonic:"cmp",syntax:"cmp {address},y",mask:&[255,0,0],value:&[217,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"cmp_dd_AbsoluteX",mnemonic:"cmp",syntax:"cmp {address},x",mask:&[255,0,0],value:&[221,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"dec_de_AbsoluteX",mnemonic:"dec",syntax:"dec {address},x",mask:&[255,0,0],value:&[222,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"cpx_e0_Immediate",mnemonic:"cpx",syntax:"cpx #{value}",mask:&[255,0],value:&[224,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"sbc_e1_DirectXIndirect",mnemonic:"sbc",syntax:"sbc ({address},x)",mask:&[255,0],value:&[225,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"cpx_e4_Direct",mnemonic:"cpx",syntax:"cpx {address}",mask:&[255,0],value:&[228,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"sbc_e5_Direct",mnemonic:"sbc",syntax:"sbc {address}",mask:&[255,0],value:&[229,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"inc_e6_Direct",mnemonic:"inc",syntax:"inc {address}",mask:&[255,0],value:&[230,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"inx_e8_Implicit",mnemonic:"inx",syntax:"inx",mask:&[255],value:&[232],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"sbc_e9_Immediate",mnemonic:"sbc",syntax:"sbc #{value}",mask:&[255,0],value:&[233,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"nop_ea_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[234],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cpx_ec_Absolute",mnemonic:"cpx",syntax:"cpx {address}",mask:&[255,0,0],value:&[236,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"sbc_ed_Absolute",mnemonic:"sbc",syntax:"sbc {address}",mask:&[255,0,0],value:&[237,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"inc_ee_Absolute",mnemonic:"inc",syntax:"inc {address}",mask:&[255,0,0],value:&[238,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"beq_f0_Relative",mnemonic:"beq",syntax:"beq {target}",mask:&[255,0],value:&[240,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"sbc_f1_DirectIndirectY",mnemonic:"sbc",syntax:"sbc ({address}),y",mask:&[255,0],value:&[241,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"sbc_f5_DirectX",mnemonic:"sbc",syntax:"sbc {address},x",mask:&[255,0],value:&[245,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"inc_f6_DirectX",mnemonic:"inc",syntax:"inc {address},x",mask:&[255,0],value:&[246,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"sed_f8_Implicit",mnemonic:"sed",syntax:"sed",mask:&[255],value:&[248],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"sbc_f9_AbsoluteY",mnemonic:"sbc",syntax:"sbc {address},y",mask:&[255,0,0],value:&[249,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"sbc_fd_AbsoluteX",mnemonic:"sbc",syntax:"sbc {address},x",mask:&[255,0,0],value:&[253,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"inc_fe_AbsoluteX",mnemonic:"inc",syntax:"inc {address},x",mask:&[255,0,0],value:&[254,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"jam_02_Implicit",mnemonic:"jam",syntax:"jam",mask:&[255],value:&[2],flow_control:"stop",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:&[],constraints:&[],},
Encoding{id:"slo_03_DirectXIndirect",mnemonic:"slo",syntax:"slo ({address},x)",mask:&[255,0],value:&[3,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"nop_04_Direct",mnemonic:"nop",syntax:"nop {address}",mask:&[255,0],value:&[4,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"slo_07_Direct",mnemonic:"slo",syntax:"slo {address}",mask:&[255,0],value:&[7,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"anc_0b_Immediate",mnemonic:"anc",syntax:"anc #{value}",mask:&[255,0],value:&[11,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"nop_0c_Absolute",mnemonic:"nop",syntax:"nop {address}",mask:&[255,0,0],value:&[12,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"slo_0f_Absolute",mnemonic:"slo",syntax:"slo {address}",mask:&[255,0,0],value:&[15,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"jam_12_Implicit",mnemonic:"jam",syntax:"jam",mask:&[255],value:&[18],flow_control:"stop",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:&[],constraints:&[],},
Encoding{id:"slo_13_DirectIndirectY",mnemonic:"slo",syntax:"slo ({address}),y",mask:&[255,0],value:&[19,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"nop_14_DirectX",mnemonic:"nop",syntax:"nop {address},x",mask:&[255,0],value:&[20,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"slo_17_DirectX",mnemonic:"slo",syntax:"slo {address},x",mask:&[255,0],value:&[23,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"nop_1a_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[26],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:&[],constraints:&[],},
Encoding{id:"slo_1b_AbsoluteY",mnemonic:"slo",syntax:"slo {address},y",mask:&[255,0,0],value:&[27,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"nop_1c_AbsoluteX",mnemonic:"nop",syntax:"nop {address},x",mask:&[255,0,0],value:&[28,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"slo_1f_AbsoluteX",mnemonic:"slo",syntax:"slo {address},x",mask:&[255,0,0],value:&[31,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"jam_22_Implicit",mnemonic:"jam",syntax:"jam",mask:&[255],value:&[34],flow_control:"stop",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:&[],constraints:&[],},
Encoding{id:"rla_23_DirectXIndirect",mnemonic:"rla",syntax:"rla ({address},x)",mask:&[255,0],value:&[35,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"rla_27_Direct",mnemonic:"rla",syntax:"rla {address}",mask:&[255,0],value:&[39,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"anc_2b_Immediate",mnemonic:"anc",syntax:"anc #{value}",mask:&[255,0],value:&[43,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"rla_2f_Absolute",mnemonic:"rla",syntax:"rla {address}",mask:&[255,0,0],value:&[47,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"jam_32_Implicit",mnemonic:"jam",syntax:"jam",mask:&[255],value:&[50],flow_control:"stop",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:&[],constraints:&[],},
Encoding{id:"rla_33_DirectIndirectY",mnemonic:"rla",syntax:"rla ({address}),y",mask:&[255,0],value:&[51,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"nop_34_DirectX",mnemonic:"nop",syntax:"nop {address},x",mask:&[255,0],value:&[52,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"rla_37_DirectX",mnemonic:"rla",syntax:"rla {address},x",mask:&[255,0],value:&[55,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"nop_3a_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[58],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:&[],constraints:&[],},
Encoding{id:"rla_3b_AbsoluteY",mnemonic:"rla",syntax:"rla {address},y",mask:&[255,0,0],value:&[59,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"nop_3c_AbsoluteX",mnemonic:"nop",syntax:"nop {address},x",mask:&[255,0,0],value:&[60,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"rla_3f_AbsoluteX",mnemonic:"rla",syntax:"rla {address},x",mask:&[255,0,0],value:&[63,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"jam_42_Implicit",mnemonic:"jam",syntax:"jam",mask:&[255],value:&[66],flow_control:"stop",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:&[],constraints:&[],},
Encoding{id:"sre_43_DirectXIndirect",mnemonic:"sre",syntax:"sre ({address},x)",mask:&[255,0],value:&[67,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"nop_44_Direct",mnemonic:"nop",syntax:"nop {address}",mask:&[255,0],value:&[68,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"sre_47_Direct",mnemonic:"sre",syntax:"sre {address}",mask:&[255,0],value:&[71,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"alr_4b_Immediate",mnemonic:"alr",syntax:"alr #{value}",mask:&[255,0],value:&[75,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"sre_4f_Absolute",mnemonic:"sre",syntax:"sre {address}",mask:&[255,0,0],value:&[79,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"jam_52_Implicit",mnemonic:"jam",syntax:"jam",mask:&[255],value:&[82],flow_control:"stop",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:&[],constraints:&[],},
Encoding{id:"sre_53_DirectIndirectY",mnemonic:"sre",syntax:"sre ({address}),y",mask:&[255,0],value:&[83,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"nop_54_DirectX",mnemonic:"nop",syntax:"nop {address},x",mask:&[255,0],value:&[84,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"sre_57_DirectX",mnemonic:"sre",syntax:"sre {address},x",mask:&[255,0],value:&[87,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"nop_5a_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[90],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:&[],constraints:&[],},
Encoding{id:"sre_5b_AbsoluteY",mnemonic:"sre",syntax:"sre {address},y",mask:&[255,0,0],value:&[91,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"nop_5c_AbsoluteX",mnemonic:"nop",syntax:"nop {address},x",mask:&[255,0,0],value:&[92,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"sre_5f_AbsoluteX",mnemonic:"sre",syntax:"sre {address},x",mask:&[255,0,0],value:&[95,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"jam_62_Implicit",mnemonic:"jam",syntax:"jam",mask:&[255],value:&[98],flow_control:"stop",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:&[],constraints:&[],},
Encoding{id:"rra_63_DirectXIndirect",mnemonic:"rra",syntax:"rra ({address},x)",mask:&[255,0],value:&[99,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"nop_64_Direct",mnemonic:"nop",syntax:"nop {address}",mask:&[255,0],value:&[100,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"rra_67_Direct",mnemonic:"rra",syntax:"rra {address}",mask:&[255,0],value:&[103,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"arr_6b_Immediate",mnemonic:"arr",syntax:"arr #{value}",mask:&[255,0],value:&[107,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"rra_6f_Absolute",mnemonic:"rra",syntax:"rra {address}",mask:&[255,0,0],value:&[111,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"jam_72_Implicit",mnemonic:"jam",syntax:"jam",mask:&[255],value:&[114],flow_control:"stop",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:&[],constraints:&[],},
Encoding{id:"rra_73_DirectIndirectY",mnemonic:"rra",syntax:"rra ({address}),y",mask:&[255,0],value:&[115,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"nop_74_DirectX",mnemonic:"nop",syntax:"nop {address},x",mask:&[255,0],value:&[116,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"rra_77_DirectX",mnemonic:"rra",syntax:"rra {address},x",mask:&[255,0],value:&[119,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"nop_7a_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[122],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:&[],constraints:&[],},
Encoding{id:"rra_7b_AbsoluteY",mnemonic:"rra",syntax:"rra {address},y",mask:&[255,0,0],value:&[123,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"nop_7c_AbsoluteX",mnemonic:"nop",syntax:"nop {address},x",mask:&[255,0,0],value:&[124,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"rra_7f_AbsoluteX",mnemonic:"rra",syntax:"rra {address},x",mask:&[255,0,0],value:&[127,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"nop_80_Immediate",mnemonic:"nop",syntax:"nop #{value}",mask:&[255,0],value:&[128,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"nop_82_Immediate",mnemonic:"nop",syntax:"nop #{value}",mask:&[255,0],value:&[130,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"sax_83_DirectXIndirect",mnemonic:"sax",syntax:"sax ({address},x)",mask:&[255,0],value:&[131,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"sax_87_Direct",mnemonic:"sax",syntax:"sax {address}",mask:&[255,0],value:&[135,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"nop_89_Immediate",mnemonic:"nop",syntax:"nop #{value}",mask:&[255,0],value:&[137,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"xaa_8b_Immediate",mnemonic:"xaa",syntax:"xaa #{value}",mask:&[255,0],value:&[139,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"sax_8f_Absolute",mnemonic:"sax",syntax:"sax {address}",mask:&[255,0,0],value:&[143,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"jam_92_Implicit",mnemonic:"jam",syntax:"jam",mask:&[255],value:&[146],flow_control:"stop",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:&[],constraints:&[],},
Encoding{id:"ahx_93_DirectIndirectY",mnemonic:"ahx",syntax:"ahx ({address}),y",mask:&[255,0],value:&[147,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"sax_97_DirectY",mnemonic:"sax",syntax:"sax {address},y",mask:&[255,0],value:&[151,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_11,constraints:&[],},
Encoding{id:"tas_9b_AbsoluteY",mnemonic:"tas",syntax:"tas {address},y",mask:&[255,0,0],value:&[155,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"shy_9c_AbsoluteX",mnemonic:"shy",syntax:"shy {address},x",mask:&[255,0,0],value:&[156,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"shx_9e_AbsoluteY",mnemonic:"shx",syntax:"shx {address},y",mask:&[255,0,0],value:&[158,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"ahx_9f_AbsoluteY",mnemonic:"ahx",syntax:"ahx {address},y",mask:&[255,0,0],value:&[159,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"lax_a3_DirectXIndirect",mnemonic:"lax",syntax:"lax ({address},x)",mask:&[255,0],value:&[163,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"lax_a7_Direct",mnemonic:"lax",syntax:"lax {address}",mask:&[255,0],value:&[167,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"lax_ab_Immediate",mnemonic:"lax",syntax:"lax #{value}",mask:&[255,0],value:&[171,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"lax_af_Absolute",mnemonic:"lax",syntax:"lax {address}",mask:&[255,0,0],value:&[175,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"jam_b2_Implicit",mnemonic:"jam",syntax:"jam",mask:&[255],value:&[178],flow_control:"stop",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:&[],constraints:&[],},
Encoding{id:"lax_b3_DirectIndirectY",mnemonic:"lax",syntax:"lax ({address}),y",mask:&[255,0],value:&[179,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"lax_b7_DirectY",mnemonic:"lax",syntax:"lax {address},y",mask:&[255,0],value:&[183,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_11,constraints:&[],},
Encoding{id:"las_bb_AbsoluteY",mnemonic:"las",syntax:"las {address},y",mask:&[255,0,0],value:&[187,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"lax_bf_AbsoluteY",mnemonic:"lax",syntax:"lax {address},y",mask:&[255,0,0],value:&[191,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"nop_c2_Immediate",mnemonic:"nop",syntax:"nop #{value}",mask:&[255,0],value:&[194,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"dcp_c3_DirectXIndirect",mnemonic:"dcp",syntax:"dcp ({address},x)",mask:&[255,0],value:&[195,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"dcp_c7_Direct",mnemonic:"dcp",syntax:"dcp {address}",mask:&[255,0],value:&[199,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"axs_cb_Immediate",mnemonic:"axs",syntax:"axs #{value}",mask:&[255,0],value:&[203,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"dcp_cf_Absolute",mnemonic:"dcp",syntax:"dcp {address}",mask:&[255,0,0],value:&[207,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"jam_d2_Implicit",mnemonic:"jam",syntax:"jam",mask:&[255],value:&[210],flow_control:"stop",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:&[],constraints:&[],},
Encoding{id:"dcp_d3_DirectIndirectY",mnemonic:"dcp",syntax:"dcp ({address}),y",mask:&[255,0],value:&[211,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"nop_d4_DirectX",mnemonic:"nop",syntax:"nop {address},x",mask:&[255,0],value:&[212,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"dcp_d7_DirectX",mnemonic:"dcp",syntax:"dcp {address},x",mask:&[255,0],value:&[215,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"nop_da_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[218],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:&[],constraints:&[],},
Encoding{id:"dcp_db_AbsoluteY",mnemonic:"dcp",syntax:"dcp {address},y",mask:&[255,0,0],value:&[219,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"nop_dc_AbsoluteX",mnemonic:"nop",syntax:"nop {address},x",mask:&[255,0,0],value:&[220,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"dcp_df_AbsoluteX",mnemonic:"dcp",syntax:"dcp {address},x",mask:&[255,0,0],value:&[223,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"nop_e2_Immediate",mnemonic:"nop",syntax:"nop #{value}",mask:&[255,0],value:&[226,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"isc_e3_DirectXIndirect",mnemonic:"isc",syntax:"isc ({address},x)",mask:&[255,0],value:&[227,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"isc_e7_Direct",mnemonic:"isc",syntax:"isc {address}",mask:&[255,0],value:&[231,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"sbc_eb_Immediate",mnemonic:"sbc",syntax:"sbc #{value}",mask:&[255,0],value:&[235,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"isc_ef_Absolute",mnemonic:"isc",syntax:"isc {address}",mask:&[255,0,0],value:&[239,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"jam_f2_Implicit",mnemonic:"jam",syntax:"jam",mask:&[255],value:&[242],flow_control:"stop",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:&[],constraints:&[],},
Encoding{id:"isc_f3_DirectIndirectY",mnemonic:"isc",syntax:"isc ({address}),y",mask:&[255,0],value:&[243,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"nop_f4_DirectX",mnemonic:"nop",syntax:"nop {address},x",mask:&[255,0],value:&[244,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"isc_f7_DirectX",mnemonic:"isc",syntax:"isc {address},x",mask:&[255,0],value:&[247,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"nop_fa_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[250],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:&[],constraints:&[],},
Encoding{id:"isc_fb_AbsoluteY",mnemonic:"isc",syntax:"isc {address},y",mask:&[255,0,0],value:&[251,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"nop_fc_AbsoluteX",mnemonic:"nop",syntax:"nop {address},x",mask:&[255,0,0],value:&[252,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"isc_ff_AbsoluteX",mnemonic:"isc",syntax:"isc {address},x",mask:&[255,0,0],value:&[255,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"tsb_04_Direct",mnemonic:"tsb",syntax:"tsb {address}",mask:&[255,0],value:&[4,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"tsb_0c_Absolute",mnemonic:"tsb",syntax:"tsb {address}",mask:&[255,0,0],value:&[12,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"ora_12_DirectIndirect",mnemonic:"ora",syntax:"ora ({address})",mask:&[255,0],value:&[18,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_12,constraints:&[],},
Encoding{id:"trb_14_Direct",mnemonic:"trb",syntax:"trb {address}",mask:&[255,0],value:&[20,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"inc_1a_Accumulator",mnemonic:"inc",syntax:"inc a",mask:&[255],value:&[26],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:&[],constraints:&[],},
Encoding{id:"trb_1c_Absolute",mnemonic:"trb",syntax:"trb {address}",mask:&[255,0,0],value:&[28,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"and_32_DirectIndirect",mnemonic:"and",syntax:"and ({address})",mask:&[255,0],value:&[50,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_12,constraints:&[],},
Encoding{id:"bit_34_DirectX",mnemonic:"bit",syntax:"bit {address},x",mask:&[255,0],value:&[52,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"dec_3a_Accumulator",mnemonic:"dec",syntax:"dec a",mask:&[255],value:&[58],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:&[],constraints:&[],},
Encoding{id:"bit_3c_AbsoluteX",mnemonic:"bit",syntax:"bit {address},x",mask:&[255,0,0],value:&[60,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"eor_52_DirectIndirect",mnemonic:"eor",syntax:"eor ({address})",mask:&[255,0],value:&[82,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_12,constraints:&[],},
Encoding{id:"phy_5a_Implicit",mnemonic:"phy",syntax:"phy",mask:&[255],value:&[90],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:&[],constraints:&[],},
Encoding{id:"stz_64_Direct",mnemonic:"stz",syntax:"stz {address}",mask:&[255,0],value:&[100,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"adc_72_DirectIndirect",mnemonic:"adc",syntax:"adc ({address})",mask:&[255,0],value:&[114,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_12,constraints:&[],},
Encoding{id:"stz_74_DirectX",mnemonic:"stz",syntax:"stz {address},x",mask:&[255,0],value:&[116,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"ply_7a_Implicit",mnemonic:"ply",syntax:"ply",mask:&[255],value:&[122],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:&[],constraints:&[],},
Encoding{id:"jmp_7c_AbsoluteXIndirect",mnemonic:"jmp",syntax:"jmp ({address},x)",mask:&[255,0,0],value:&[124,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_13,constraints:&[],},
Encoding{id:"bra_80_Relative",mnemonic:"bra",syntax:"bra {target}",mask:&[255,0],value:&[128,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"bit_89_Immediate",mnemonic:"bit",syntax:"bit #{value}",mask:&[255,0],value:&[137,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"sta_92_DirectIndirect",mnemonic:"sta",syntax:"sta ({address})",mask:&[255,0],value:&[146,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_12,constraints:&[],},
Encoding{id:"stz_9c_Absolute",mnemonic:"stz",syntax:"stz {address}",mask:&[255,0,0],value:&[156,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"stz_9e_AbsoluteX",mnemonic:"stz",syntax:"stz {address},x",mask:&[255,0,0],value:&[158,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"lda_b2_DirectIndirect",mnemonic:"lda",syntax:"lda ({address})",mask:&[255,0],value:&[178,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_12,constraints:&[],},
Encoding{id:"cmp_d2_DirectIndirect",mnemonic:"cmp",syntax:"cmp ({address})",mask:&[255,0],value:&[210,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_12,constraints:&[],},
Encoding{id:"phx_da_Implicit",mnemonic:"phx",syntax:"phx",mask:&[255],value:&[218],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:&[],constraints:&[],},
Encoding{id:"sbc_f2_DirectIndirect",mnemonic:"sbc",syntax:"sbc ({address})",mask:&[255,0],value:&[242,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_12,constraints:&[],},
Encoding{id:"plx_fa_Implicit",mnemonic:"plx",syntax:"plx",mask:&[255],value:&[250],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:&[],constraints:&[],},
Encoding{id:"rmb0_07_Direct",mnemonic:"rmb0",syntax:"rmb0 {address}",mask:&[255,0],value:&[7,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"bbr0_0f_BitBranch",mnemonic:"bbr0",syntax:"bbr0 {address}, {target}",mask:&[255,0,0],value:&[15,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"rmb1_17_Direct",mnemonic:"rmb1",syntax:"rmb1 {address}",mask:&[255,0],value:&[23,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"bbr1_1f_BitBranch",mnemonic:"bbr1",syntax:"bbr1 {address}, {target}",mask:&[255,0,0],value:&[31,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"rmb2_27_Direct",mnemonic:"rmb2",syntax:"rmb2 {address}",mask:&[255,0],value:&[39,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"bbr2_2f_BitBranch",mnemonic:"bbr2",syntax:"bbr2 {address}, {target}",mask:&[255,0,0],value:&[47,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"rmb3_37_Direct",mnemonic:"rmb3",syntax:"rmb3 {address}",mask:&[255,0],value:&[55,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"bbr3_3f_BitBranch",mnemonic:"bbr3",syntax:"bbr3 {address}, {target}",mask:&[255,0,0],value:&[63,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"rmb4_47_Direct",mnemonic:"rmb4",syntax:"rmb4 {address}",mask:&[255,0],value:&[71,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"bbr4_4f_BitBranch",mnemonic:"bbr4",syntax:"bbr4 {address}, {target}",mask:&[255,0,0],value:&[79,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"rmb5_57_Direct",mnemonic:"rmb5",syntax:"rmb5 {address}",mask:&[255,0],value:&[87,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"bbr5_5f_BitBranch",mnemonic:"bbr5",syntax:"bbr5 {address}, {target}",mask:&[255,0,0],value:&[95,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"rmb6_67_Direct",mnemonic:"rmb6",syntax:"rmb6 {address}",mask:&[255,0],value:&[103,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"bbr6_6f_BitBranch",mnemonic:"bbr6",syntax:"bbr6 {address}, {target}",mask:&[255,0,0],value:&[111,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"rmb7_77_Direct",mnemonic:"rmb7",syntax:"rmb7 {address}",mask:&[255,0],value:&[119,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"bbr7_7f_BitBranch",mnemonic:"bbr7",syntax:"bbr7 {address}, {target}",mask:&[255,0,0],value:&[127,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"smb0_87_Direct",mnemonic:"smb0",syntax:"smb0 {address}",mask:&[255,0],value:&[135,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"bbs0_8f_BitBranch",mnemonic:"bbs0",syntax:"bbs0 {address}, {target}",mask:&[255,0,0],value:&[143,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"smb1_97_Direct",mnemonic:"smb1",syntax:"smb1 {address}",mask:&[255,0],value:&[151,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"bbs1_9f_BitBranch",mnemonic:"bbs1",syntax:"bbs1 {address}, {target}",mask:&[255,0,0],value:&[159,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"smb2_a7_Direct",mnemonic:"smb2",syntax:"smb2 {address}",mask:&[255,0],value:&[167,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"bbs2_af_BitBranch",mnemonic:"bbs2",syntax:"bbs2 {address}, {target}",mask:&[255,0,0],value:&[175,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"smb3_b7_Direct",mnemonic:"smb3",syntax:"smb3 {address}",mask:&[255,0],value:&[183,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"bbs3_bf_BitBranch",mnemonic:"bbs3",syntax:"bbs3 {address}, {target}",mask:&[255,0,0],value:&[191,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"smb4_c7_Direct",mnemonic:"smb4",syntax:"smb4 {address}",mask:&[255,0],value:&[199,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"bbs4_cf_BitBranch",mnemonic:"bbs4",syntax:"bbs4 {address}, {target}",mask:&[255,0,0],value:&[207,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"smb5_d7_Direct",mnemonic:"smb5",syntax:"smb5 {address}",mask:&[255,0],value:&[215,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"bbs5_df_BitBranch",mnemonic:"bbs5",syntax:"bbs5 {address}, {target}",mask:&[255,0,0],value:&[223,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"smb6_e7_Direct",mnemonic:"smb6",syntax:"smb6 {address}",mask:&[255,0],value:&[231,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"bbs6_ef_BitBranch",mnemonic:"bbs6",syntax:"bbs6 {address}, {target}",mask:&[255,0,0],value:&[239,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"smb7_f7_Direct",mnemonic:"smb7",syntax:"smb7 {address}",mask:&[255,0],value:&[247,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"bbs7_ff_BitBranch",mnemonic:"bbs7",syntax:"bbs7 {address}, {target}",mask:&[255,0,0],value:&[255,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"wai_cb_Implicit",mnemonic:"wai",syntax:"wai",mask:&[255],value:&[203],flow_control:"stop",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:&[],constraints:&[],},
Encoding{id:"stp_db_Implicit",mnemonic:"stp",syntax:"stp",mask:&[255],value:&[219],flow_control:"stop",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:&[],constraints:&[],},
Encoding{id:"nop_02_Padding8",mnemonic:"nop",syntax:"nop #{padding}",mask:&[255,0],value:&[2,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"nop_03_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[3],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:&[],constraints:&[],},
Encoding{id:"nop_0b_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[11],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:&[],constraints:&[],},
Encoding{id:"nop_13_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[19],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:&[],constraints:&[],},
Encoding{id:"nop_1b_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[27],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:&[],constraints:&[],},
Encoding{id:"nop_22_Padding8",mnemonic:"nop",syntax:"nop #{padding}",mask:&[255,0],value:&[34,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"nop_23_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[35],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:&[],constraints:&[],},
Encoding{id:"nop_2b_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[43],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:&[],constraints:&[],},
Encoding{id:"nop_33_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[51],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:&[],constraints:&[],},
Encoding{id:"nop_3b_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:&[],constraints:&[],},
Encoding{id:"nop_42_Padding8",mnemonic:"nop",syntax:"nop #{padding}",mask:&[255,0],value:&[66,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"nop_43_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[67],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:&[],constraints:&[],},
Encoding{id:"nop_44_Padding8",mnemonic:"nop",syntax:"nop #{padding}",mask:&[255,0],value:&[68,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"nop_4b_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[75],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:&[],constraints:&[],},
Encoding{id:"nop_53_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[83],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:&[],constraints:&[],},
Encoding{id:"nop_54_Padding8",mnemonic:"nop",syntax:"nop #{padding}",mask:&[255,0],value:&[84,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"nop_5b_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[91],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:&[],constraints:&[],},
Encoding{id:"nop_5c_Padding16",mnemonic:"nop",syntax:"nop {padding}",mask:&[255,0,0],value:&[92,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:OPERANDS_16,constraints:&[],},
Encoding{id:"nop_62_Padding8",mnemonic:"nop",syntax:"nop #{padding}",mask:&[255,0],value:&[98,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"nop_63_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[99],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:&[],constraints:&[],},
Encoding{id:"nop_6b_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[107],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:&[],constraints:&[],},
Encoding{id:"nop_73_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[115],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:&[],constraints:&[],},
Encoding{id:"nop_7b_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[123],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:&[],constraints:&[],},
Encoding{id:"nop_82_Padding8",mnemonic:"nop",syntax:"nop #{padding}",mask:&[255,0],value:&[130,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"nop_83_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[131],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:&[],constraints:&[],},
Encoding{id:"nop_8b_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[139],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:&[],constraints:&[],},
Encoding{id:"nop_93_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[147],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:&[],constraints:&[],},
Encoding{id:"nop_9b_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[155],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:&[],constraints:&[],},
Encoding{id:"nop_a3_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[163],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:&[],constraints:&[],},
Encoding{id:"nop_ab_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[171],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:&[],constraints:&[],},
Encoding{id:"nop_b3_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[179],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:&[],constraints:&[],},
Encoding{id:"nop_bb_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[187],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:&[],constraints:&[],},
Encoding{id:"nop_c2_Padding8",mnemonic:"nop",syntax:"nop #{padding}",mask:&[255,0],value:&[194,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"nop_c3_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[195],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:&[],constraints:&[],},
Encoding{id:"nop_d3_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[211],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:&[],constraints:&[],},
Encoding{id:"nop_d4_Padding8",mnemonic:"nop",syntax:"nop #{padding}",mask:&[255,0],value:&[212,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"nop_dc_Padding16",mnemonic:"nop",syntax:"nop {padding}",mask:&[255,0,0],value:&[220,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:OPERANDS_16,constraints:&[],},
Encoding{id:"nop_e2_Padding8",mnemonic:"nop",syntax:"nop #{padding}",mask:&[255,0],value:&[226,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"nop_e3_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[227],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:&[],constraints:&[],},
Encoding{id:"nop_eb_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[235],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:&[],constraints:&[],},
Encoding{id:"nop_f3_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[243],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:&[],constraints:&[],},
Encoding{id:"nop_f4_Padding8",mnemonic:"nop",syntax:"nop #{padding}",mask:&[255,0],value:&[244,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"nop_fb_Implicit",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[251],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:&[],constraints:&[],},
Encoding{id:"nop_fc_Padding16",mnemonic:"nop",syntax:"nop {padding}",mask:&[255,0,0],value:&[252,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:OPERANDS_16,constraints:&[],},
];
pub const MAX_OPERANDS: usize = 2;
static ENCODING_IDS: &[(&str,usize)] = &[
("adc_61_DirectXIndirect",55),
("adc_65_Direct",56),
("adc_69_Immediate",59),
("adc_6d_Absolute",62),
("adc_71_DirectIndirectY",65),
("adc_72_DirectIndirect",269),
("adc_75_DirectX",66),
("adc_79_AbsoluteY",69),
("adc_7d_AbsoluteX",70),
("ahx_93_DirectIndirectY",215),
("ahx_9f_AbsoluteY",220),
("alr_4b_Immediate",183),
("anc_0b_Immediate",155),
("anc_2b_Immediate",169),
("and_21_DirectXIndirect",18),
("and_25_Direct",20),
("and_29_Immediate",23),
("and_2d_Absolute",26),
("and_31_DirectIndirectY",29),
("and_32_DirectIndirect",262),
("and_35_DirectX",30),
("and_39_AbsoluteY",33),
("and_3d_AbsoluteX",34),
("arr_6b_Immediate",197),
("asl_06_Direct",3),
("asl_0a_Accumulator",6),
("asl_0e_Absolute",8),
("asl_16_DirectX",12),
("asl_1e_AbsoluteX",16),
("axs_cb_Immediate",233),
("bbr0_0f_BitBranch",284),
("bbr1_1f_BitBranch",286),
("bbr2_2f_BitBranch",288),
("bbr3_3f_BitBranch",290),
("bbr4_4f_BitBranch",292),
("bbr5_5f_BitBranch",294),
("bbr6_6f_BitBranch",296),
("bbr7_7f_BitBranch",298),
("bbs0_8f_BitBranch",300),
("bbs1_9f_BitBranch",302),
("bbs2_af_BitBranch",304),
("bbs3_bf_BitBranch",306),
("bbs4_cf_BitBranch",308),
("bbs5_df_BitBranch",310),
("bbs6_ef_BitBranch",312),
("bbs7_ff_BitBranch",314),
("bcc_90_Relative",81),
("bcs_b0_Relative",102),
("beq_f0_Relative",143),
("bit_24_Direct",19),
("bit_2c_Absolute",25),
("bit_34_DirectX",263),
("bit_3c_AbsoluteX",265),
("bit_89_Immediate",274),
("bmi_30_Relative",28),
("bne_d0_Relative",124),
("bpl_10_Relative",9),
("bra_80_Relative",273),
("brk_00_Signature",0),
("bvc_50_Relative",46),
("bvs_70_Relative",64),
("clc_18_Implicit",13),
("cld_d8_Implicit",128),
("cli_58_Implicit",50),
("clv_b8_Implicit",107),
("cmp_c1_DirectXIndirect",114),
("cmp_c5_Direct",116),
("cmp_c9_Immediate",119),
("cmp_cd_Absolute",122),
("cmp_d1_DirectIndirectY",125),
("cmp_d2_DirectIndirect",279),
("cmp_d5_DirectX",126),
("cmp_d9_AbsoluteY",129),
("cmp_dd_AbsoluteX",130),
("cpx_e0_Immediate",132),
("cpx_e4_Direct",134),
("cpx_ec_Absolute",140),
("cpy_c0_Immediate",113),
("cpy_c4_Direct",115),
("cpy_cc_Absolute",121),
("dcp_c3_DirectXIndirect",231),
("dcp_c7_Direct",232),
("dcp_cf_Absolute",234),
("dcp_d3_DirectIndirectY",236),
("dcp_d7_DirectX",238),
("dcp_db_AbsoluteY",240),
("dcp_df_AbsoluteX",242),
("dec_3a_Accumulator",264),
("dec_c6_Direct",117),
("dec_ce_Absolute",123),
("dec_d6_DirectX",127),
("dec_de_AbsoluteX",131),
("dex_ca_Implicit",120),
("dey_88_Implicit",76),
("eor_41_DirectXIndirect",37),
("eor_45_Direct",38),
("eor_49_Immediate",41),
("eor_4d_Absolute",44),
("eor_51_DirectIndirectY",47),
("eor_52_DirectIndirect",266),
("eor_55_DirectX",48),
("eor_59_AbsoluteY",51),
("eor_5d_AbsoluteX",52),
("inc_1a_Accumulator",260),
("inc_e6_Direct",136),
("inc_ee_Absolute",142),
("inc_f6_DirectX",146),
("inc_fe_AbsoluteX",150),
("inx_e8_Implicit",137),
("iny_c8_Implicit",118),
("isc_e3_DirectXIndirect",244),
("isc_e7_Direct",245),
("isc_ef_Absolute",247),
("isc_f3_DirectIndirectY",249),
("isc_f7_DirectX",251),
("isc_fb_AbsoluteY",253),
("isc_ff_AbsoluteX",255),
("jam_02_Implicit",151),
("jam_12_Implicit",158),
("jam_22_Implicit",166),
("jam_32_Implicit",171),
("jam_42_Implicit",179),
("jam_52_Implicit",185),
("jam_62_Implicit",193),
("jam_72_Implicit",199),
("jam_92_Implicit",214),
("jam_b2_Implicit",225),
("jam_d2_Implicit",235),
("jam_f2_Implicit",248),
("jmp_4c_Absolute",43),
("jmp_6c_JmpAbsoluteIndirect",61),
("jmp_7c_AbsoluteXIndirect",272),
("jsr_20_Absolute",17),
("las_bb_AbsoluteY",228),
("lax_a3_DirectXIndirect",221),
("lax_a7_Direct",222),
("lax_ab_Immediate",223),
("lax_af_Absolute",224),
("lax_b3_DirectIndirectY",226),
("lax_b7_DirectY",227),
("lax_bf_AbsoluteY",229),
("lda_a1_DirectXIndirect",91),
("lda_a5_Direct",94),
("lda_a9_Immediate",97),
("lda_ad_Absolute",100),
("lda_b1_DirectIndirectY",103),
("lda_b2_DirectIndirect",278),
("lda_b5_DirectX",105),
("lda_b9_AbsoluteY",108),
("lda_bd_AbsoluteX",111),
("ldx_a2_Immediate",92),
("ldx_a6_Direct",95),
("ldx_ae_Absolute",101),
("ldx_b6_DirectY",106),
("ldx_be_AbsoluteY",112),
("ldy_a0_Immediate",90),
("ldy_a4_Direct",93),
("ldy_ac_Absolute",99),
("ldy_b4_DirectX",104),
("ldy_bc_AbsoluteX",110),
("lsr_46_Direct",39),
("lsr_4a_Accumulator",42),
("lsr_4e_Absolute",45),
("lsr_56_DirectX",49),
("lsr_5e_AbsoluteX",53),
("nop_02_Padding8",317),
("nop_03_Implicit",318),
("nop_04_Direct",153),
("nop_0b_Implicit",319),
("nop_0c_Absolute",156),
("nop_13_Implicit",320),
("nop_14_DirectX",160),
("nop_1a_Implicit",162),
("nop_1b_Implicit",321),
("nop_1c_AbsoluteX",164),
("nop_22_Padding8",322),
("nop_23_Implicit",323),
("nop_2b_Implicit",324),
("nop_33_Implicit",325),
("nop_34_DirectX",173),
("nop_3a_Implicit",175),
("nop_3b_Implicit",326),
("nop_3c_AbsoluteX",177),
("nop_42_Padding8",327),
("nop_43_Implicit",328),
("nop_44_Direct",181),
("nop_44_Padding8",329),
("nop_4b_Implicit",330),
("nop_53_Implicit",331),
("nop_54_DirectX",187),
("nop_54_Padding8",332),
("nop_5a_Implicit",189),
("nop_5b_Implicit",333),
("nop_5c_AbsoluteX",191),
("nop_5c_Padding16",334),
("nop_62_Padding8",335),
("nop_63_Implicit",336),
("nop_64_Direct",195),
("nop_6b_Implicit",337),
("nop_73_Implicit",338),
("nop_74_DirectX",201),
("nop_7a_Implicit",203),
("nop_7b_Implicit",339),
("nop_7c_AbsoluteX",205),
("nop_80_Immediate",207),
("nop_82_Immediate",208),
("nop_82_Padding8",340),
("nop_83_Implicit",341),
("nop_89_Immediate",211),
("nop_8b_Implicit",342),
("nop_93_Implicit",343),
("nop_9b_Implicit",344),
("nop_a3_Implicit",345),
("nop_ab_Implicit",346),
("nop_b3_Implicit",347),
("nop_bb_Implicit",348),
("nop_c2_Immediate",230),
("nop_c2_Padding8",349),
("nop_c3_Implicit",350),
("nop_d3_Implicit",351),
("nop_d4_DirectX",237),
("nop_d4_Padding8",352),
("nop_da_Implicit",239),
("nop_dc_AbsoluteX",241),
("nop_dc_Padding16",353),
("nop_e2_Immediate",243),
("nop_e2_Padding8",354),
("nop_e3_Implicit",355),
("nop_ea_Implicit",139),
("nop_eb_Implicit",356),
("nop_f3_Implicit",357),
("nop_f4_DirectX",250),
("nop_f4_Padding8",358),
("nop_fa_Implicit",252),
("nop_fb_Implicit",359),
("nop_fc_AbsoluteX",254),
("nop_fc_Padding16",360),
("ora_01_DirectXIndirect",1),
("ora_05_Direct",2),
("ora_09_Immediate",5),
("ora_0d_Absolute",7),
("ora_11_DirectIndirectY",10),
("ora_12_DirectIndirect",258),
("ora_15_DirectX",11),
("ora_19_AbsoluteY",14),
("ora_1d_AbsoluteX",15),
("pha_48_Implicit",40),
("php_08_Implicit",4),
("phx_da_Implicit",280),
("phy_5a_Implicit",267),
("pla_68_Implicit",58),
("plp_28_Implicit",22),
("plx_fa_Implicit",282),
("ply_7a_Implicit",271),
("rla_23_DirectXIndirect",167),
("rla_27_Direct",168),
("rla_2f_Absolute",170),
("rla_33_DirectIndirectY",172),
("rla_37_DirectX",174),
("rla_3b_AbsoluteY",176),
("rla_3f_AbsoluteX",178),
("rmb0_07_Direct",283),
("rmb1_17_Direct",285),
("rmb2_27_Direct",287),
("rmb3_37_Direct",289),
("rmb4_47_Direct",291),
("rmb5_57_Direct",293),
("rmb6_67_Direct",295),
("rmb7_77_Direct",297),
("rol_26_Direct",21),
("rol_2a_Accumulator",24),
("rol_2e_Absolute",27),
("rol_36_DirectX",31),
("rol_3e_AbsoluteX",35),
("ror_66_Direct",57),
("ror_6a_Accumulator",60),
("ror_6e_Absolute",63),
("ror_76_DirectX",67),
("ror_7e_AbsoluteX",71),
("rra_63_DirectXIndirect",194),
("rra_67_Direct",196),
("rra_6f_Absolute",198),
("rra_73_DirectIndirectY",200),
("rra_77_DirectX",202),
("rra_7b_AbsoluteY",204),
("rra_7f_AbsoluteX",206),
("rti_40_Implicit",36),
("rts_60_Implicit",54),
("sax_83_DirectXIndirect",209),
("sax_87_Direct",210),
("sax_8f_Absolute",213),
("sax_97_DirectY",216),
("sbc_e1_DirectXIndirect",133),
("sbc_e5_Direct",135),
("sbc_e9_Immediate",138),
("sbc_eb_Immediate",246),
("sbc_ed_Absolute",141),
("sbc_f1_DirectIndirectY",144),
("sbc_f2_DirectIndirect",281),
("sbc_f5_DirectX",145),
("sbc_f9_AbsoluteY",148),
("sbc_fd_AbsoluteX",149),
("sec_38_Implicit",32),
("sed_f8_Implicit",147),
("sei_78_Implicit",68),
("shx_9e_AbsoluteY",219),
("shy_9c_AbsoluteX",218),
("slo_03_DirectXIndirect",152),
("slo_07_Direct",154),
("slo_0f_Absolute",157),
("slo_13_DirectIndirectY",159),
("slo_17_DirectX",161),
("slo_1b_AbsoluteY",163),
("slo_1f_AbsoluteX",165),
("smb0_87_Direct",299),
("smb1_97_Direct",301),
("smb2_a7_Direct",303),
("smb3_b7_Direct",305),
("smb4_c7_Direct",307),
("smb5_d7_Direct",309),
("smb6_e7_Direct",311),
("smb7_f7_Direct",313),
("sre_43_DirectXIndirect",180),
("sre_47_Direct",182),
("sre_4f_Absolute",184),
("sre_53_DirectIndirectY",186),
("sre_57_DirectX",188),
("sre_5b_AbsoluteY",190),
("sre_5f_AbsoluteX",192),
("sta_81_DirectXIndirect",72),
("sta_85_Direct",74),
("sta_8d_Absolute",79),
("sta_91_DirectIndirectY",82),
("sta_92_DirectIndirect",275),
("sta_95_DirectX",84),
("sta_99_AbsoluteY",87),
("sta_9d_AbsoluteX",89),
("stp_db_Implicit",316),
("stx_86_Direct",75),
("stx_8e_Absolute",80),
("stx_96_DirectY",85),
("sty_84_Direct",73),
("sty_8c_Absolute",78),
("sty_94_DirectX",83),
("stz_64_Direct",268),
("stz_74_DirectX",270),
("stz_9c_Absolute",276),
("stz_9e_AbsoluteX",277),
("tas_9b_AbsoluteY",217),
("tax_aa_Implicit",98),
("tay_a8_Implicit",96),
("trb_14_Direct",259),
("trb_1c_Absolute",261),
("tsb_04_Direct",256),
("tsb_0c_Absolute",257),
("tsx_ba_Implicit",109),
("txa_8a_Implicit",77),
("txs_9a_Implicit",88),
("tya_98_Implicit",86),
("wai_cb_Implicit",315),
("xaa_8b_Immediate",212),
];
pub static UNSUPPORTED: &[(&str,&str)] = &[
];
pub const DISPATCH_BYTE: usize = 0;
static ENCODING_FAULTS: &[EncodingFaultPattern] = &[
];
// (instruction bit, zero child/start, one child/count); u32::MAX marks a leaf.
static DECODE_TREE:&[(u32,u32,u32)]=&[
(6,1,64),
(2,2,33),
(4,3,18),
(7,4,11),
(5,5,8),
(0,6,7),
(4294967295,0,5),
(4294967295,5,6),
(0,9,10),
(4294967295,11,5),
(4294967295,16,6),
(3,12,15),
(0,13,14),
(4294967295,22,6),
(4294967295,28,6),
(1,16,17),
(4294967295,34,5),
(4294967295,39,6),
(5,19,26),
(0,20,23),
(3,21,22),
(4294967295,45,6),
(4294967295,51,5),
(3,24,25),
(4294967295,56,6),
(4294967295,62,6),
(0,27,30),
(3,28,29),
(4294967295,68,6),
(4294967295,74,5),
(3,31,32),
(4294967295,79,6),
(4294967295,85,6),
(3,34,49),
(4,35,42),
(5,36,39),
(0,37,38),
(4294967295,91,5),
(4294967295,96,6),
(7,40,41),
(4294967295,102,5),
(4294967295,107,5),
(5,43,46),
(0,44,45),
(4294967295,112,5),
(4294967295,117,6),
(0,47,48),
(4294967295,123,5),
(4294967295,128,6),
(7,50,57),
(0,51,54),
(4,52,53),
(4294967295,134,5),
(4294967295,139,6),
(4,55,56),
(4294967295,145,6),
(4294967295,151,6),
(0,58,61),
(1,59,60),
(4294967295,157,5),
(4294967295,162,5),
(4,62,63),
(4294967295,167,6),
(4294967295,173,6),
(5,65,96),
(2,66,81),
(7,67,74),
(0,68,71),
(3,69,70),
(4294967295,179,6),
(4294967295,185,5),
(3,72,73),
(4294967295,190,6),
(4294967295,196,6),
(0,75,78),
(3,76,77),
(4294967295,202,6),
(4294967295,208,5),
(3,79,80),
(4294967295,213,6),
(4294967295,219,6),
(3,82,89),
(0,83,86),
(4,84,85),
(4294967295,225,5),
(4294967295,230,6),
(4,87,88),
(4294967295,236,6),
(4294967295,242,6),
(7,90,93),
(0,91,92),
(4294967295,248,5),
(4294967295,253,6),
(0,94,95),
(4294967295,259,5),
(4294967295,264,6),
(2,97,112),
(7,98,105),
(0,99,102),
(3,100,101),
(4294967295,270,6),
(4294967295,276,5),
(3,103,104),
(4294967295,281,6),
(4294967295,287,6),
(0,106,109),
(3,107,108),
(4294967295,293,6),
(4294967295,299,5),
(3,110,111),
(4294967295,304,6),
(4294967295,310,6),
(3,113,120),
(0,114,117),
(4,115,116),
(4294967295,316,5),
(4294967295,321,6),
(4,118,119),
(4294967295,327,6),
(4294967295,333,6),
(7,121,124),
(0,122,123),
(4294967295,339,5),
(4294967295,344,6),
(0,125,126),
(4294967295,350,5),
(4294967295,355,6),
];
static DECODE_CANDIDATES:&[u32]=&[0,4,6,151,317,1,5,152,155,318,319,17,22,24,166,322,18,23,167,169,323,324,90,92,207,208,273,340,72,91,209,221,341,345,76,96,97,211,274,77,98,212,223,342,346,9,81,158,214,258,275,13,86,88,162,260,10,82,159,215,320,343,14,87,163,217,321,344,28,102,171,225,262,278,32,107,109,175,264,29,103,172,226,325,347,33,108,176,228,326,348,3,73,75,153,256,2,74,154,210,283,299,19,20,21,168,287,93,94,95,222,303,12,83,85,160,259,11,84,161,216,285,301,31,104,106,173,263,30,105,174,227,289,305,8,25,27,156,257,16,35,164,177,261,265,7,26,157,170,284,288,15,34,165,178,286,290,78,99,110,218,276,80,101,112,219,277,79,100,213,224,300,304,89,111,220,229,302,306,36,46,179,185,266,327,40,42,50,189,267,37,47,180,186,328,331,41,51,183,190,330,333,113,124,230,235,279,349,118,120,128,239,280,114,125,231,236,350,351,119,129,233,240,315,316,39,115,117,181,329,49,127,187,237,332,352,38,116,182,232,291,307,48,126,188,238,293,309,43,45,53,191,334,44,52,184,192,292,294,121,123,131,241,353,122,130,234,242,308,310,54,64,193,199,269,335,58,60,68,203,271,55,65,194,200,336,338,59,69,197,204,337,339,132,143,243,248,281,354,137,139,147,252,282,133,144,244,249,355,357,138,148,246,253,356,359,57,134,136,195,268,67,146,201,250,270,358,56,135,196,245,295,311,66,145,202,251,297,313,61,63,71,205,272,62,70,198,206,296,298,140,142,150,254,360,141,149,247,255,312,314,];
static DECODE_ORDER:&[u32]=&[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32,33,34,35,36,37,38,39,40,41,42,43,44,45,46,47,48,49,50,51,52,53,54,55,56,57,58,59,60,61,62,63,64,65,66,67,68,69,70,71,72,73,74,75,76,77,78,79,80,81,82,83,84,85,86,87,88,89,90,91,92,93,94,95,96,97,98,99,100,101,102,103,104,105,106,107,108,109,110,111,112,113,114,115,116,117,118,119,120,121,122,123,124,125,126,127,128,129,130,131,132,133,134,135,136,137,138,139,140,141,142,143,144,145,146,147,148,149,150,151,152,153,154,155,156,157,158,159,160,161,162,163,164,165,166,167,168,169,170,171,172,173,174,175,176,177,178,179,180,181,182,183,184,185,186,187,188,189,190,191,192,193,194,195,196,197,198,199,200,201,202,203,204,205,206,207,208,209,210,211,212,213,214,215,216,217,218,219,220,221,222,223,224,225,226,227,228,229,230,231,232,233,234,235,236,237,238,239,240,241,242,243,244,245,246,247,248,249,250,251,252,253,254,255,256,257,258,259,260,261,262,263,264,265,266,267,268,269,270,271,272,273,274,275,276,277,278,279,280,281,282,283,284,285,286,287,288,289,290,291,292,293,294,295,296,297,298,299,300,301,302,303,304,305,306,307,308,309,310,311,312,313,314,315,316,317,318,319,320,321,322,323,324,325,326,327,328,329,330,331,332,333,334,335,336,337,338,339,340,341,342,343,344,345,346,347,348,349,350,351,352,353,354,355,356,357,358,359,360,];
static ASSEMBLY_LITERALS:&[u64]=&[131328,8798307614720,67108864,8192,9223372036854775808,67108992,137438961664,2048,2248146944,67108864,8192,2199023255552,67108864,549755813888,13194140581888,536870912,1048576,18014398509481984,36028797018963968,1310720,18014398509482112,64,4398081114112,1048576,18014398509481984,2,1048576,4294967296,13194140581888,4398046511104,18014398509481984,36028797018963968,1152925902653358080,90071992547409920,8388608,4096,4398081114112,4398046511104,18014398509481984,4294967296,4398046511104,65536,8796093153280,8796093022208,17592186044416,70368744177664,144123984168878080,17592253153280,2199031644160,2251799813685248,8796126707712,8796093022208,17592186044416,36028797018963968,8796093022208,79164838248448,70368744177664,1048576,65536,8192,2251799813685248,32,70368778780672,70368744177664,1048576,65536,2,1048576,8388608,576465150349934592,9016003937697792,805306368,576460752303423488,8589934592,536870912,16384,9126805504,281474976710656,8796093022208,9007207878230016,576460752303423488,8589934592,536870912,8796093022208,8589934592,2199023255552,4611686018427387920,10995116277764,4611686018427387904,4,281474976710656,32768,131076,70368744177664,67108864,2199056809988,4,281474976710656,128,4,36028799166447616,8796101410820,2147483648,8388608,1125899906842624,562949953421312,4398054899712,131072,1024,41943044,8388608,1125899906842624,2147483648,8388608,4194304,4512395720425472,131072,32768,18014398509482000,4503599660957696,131072,32768,32768,4612820714427252736,4611686018427387904,4612811918367784960,4611686018427387904,4611686018427387904,1134696004059136,1125899906842624,17179869216,1125899944591360,1125899906842624,1125899906842624,8798240636928,131072,20266198323167232,2181169152,131072,131072,4295098368,2305851805306716416,256,274878169088,8623751168,256,16777216,256,2199023255552,8589934592,2308103605120401408,2251799813685248,2251937252638720,2308094809060933632,2251799813685248,134217728,8799314247680,2147483648,70918499991552,3254779904,2147483648,2147483648,36037610291855360,36028797018963968,36028814232387584,36028797018963968,36028797018963968,4096,2214592512,4611686018427387904,1125917086711808,4398047559680,536870912,9223653511831486464,4398047559680,131072,8192,8796093153280,8192,512,10995124666368,16777216,4398583382016,70368745226240,9007207844675584,2199023255556,2251799813685248,8388612,4398046511104,4398113619968,9223372036854775840,144119586122366976,9223372105574252544,4398054899712,9223372036854775812,18018796555993088,9223372041149743104,4398047559680,9223372036854775808,1130297953353728,9223372037391646720,4398046642176,10376293541461622784,145135534866432,9223372036921884672,67239936,1074266112,144115188075986944,562951027163136,8519680,1073807360,18014398509613056,70369817919488,1179648,1073750016,1125899906973696,8797166764032,131072,1073742848,140737488486400,1100585369600,1073741824,268435456,4295098368,131072,];
const MAX_INSTRUCTION_BYTES:usize=3;
const MAX_SYNTAX_OPERANDS:usize=2;
struct Syntax{pattern:&'static[u8],display:&'static str,parts:&'static[(u32,u32)]}
static SYNTAXES:&[Syntax]=&[
Syntax{pattern:b"brk#\xff\x00",display:"brk #{signature}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"ora(\xff\x00,x)",display:"ora ({address},x)",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"ora\xff\x00",display:"ora {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"asl\xff\x00",display:"asl {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"php",display:"php",parts:&[(0,3),]},
Syntax{pattern:b"ora#\xff\x00",display:"ora #{value}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"asla",display:"asl a",parts:&[(0,5),]},
Syntax{pattern:b"bpl\xff\x00",display:"bpl {target}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"ora(\xff\x00),y",display:"ora ({address}),y",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"ora\xff\x00,x",display:"ora {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"asl\xff\x00,x",display:"asl {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"clc",display:"clc",parts:&[(0,3),]},
Syntax{pattern:b"ora\xff\x00,y",display:"ora {address},y",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"jsr\xff\x00",display:"jsr {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"and(\xff\x00,x)",display:"and ({address},x)",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"bit\xff\x00",display:"bit {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"and\xff\x00",display:"and {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"rol\xff\x00",display:"rol {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"plp",display:"plp",parts:&[(0,3),]},
Syntax{pattern:b"and#\xff\x00",display:"and #{value}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"rola",display:"rol a",parts:&[(0,5),]},
Syntax{pattern:b"bmi\xff\x00",display:"bmi {target}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"and(\xff\x00),y",display:"and ({address}),y",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"and\xff\x00,x",display:"and {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"rol\xff\x00,x",display:"rol {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"sec",display:"sec",parts:&[(0,3),]},
Syntax{pattern:b"and\xff\x00,y",display:"and {address},y",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"rti",display:"rti",parts:&[(0,3),]},
Syntax{pattern:b"eor(\xff\x00,x)",display:"eor ({address},x)",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"eor\xff\x00",display:"eor {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"lsr\xff\x00",display:"lsr {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"pha",display:"pha",parts:&[(0,3),]},
Syntax{pattern:b"eor#\xff\x00",display:"eor #{value}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"lsra",display:"lsr a",parts:&[(0,5),]},
Syntax{pattern:b"jmp\xff\x00",display:"jmp {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"bvc\xff\x00",display:"bvc {target}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"eor(\xff\x00),y",display:"eor ({address}),y",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"eor\xff\x00,x",display:"eor {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"lsr\xff\x00,x",display:"lsr {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"cli",display:"cli",parts:&[(0,3),]},
Syntax{pattern:b"eor\xff\x00,y",display:"eor {address},y",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"rts",display:"rts",parts:&[(0,3),]},
Syntax{pattern:b"adc(\xff\x00,x)",display:"adc ({address},x)",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"adc\xff\x00",display:"adc {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"ror\xff\x00",display:"ror {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"pla",display:"pla",parts:&[(0,3),]},
Syntax{pattern:b"adc#\xff\x00",display:"adc #{value}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"rora",display:"ror a",parts:&[(0,5),]},
Syntax{pattern:b"jmp(\xff\x00)",display:"jmp ({address})",parts:&[(0,5),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"bvs\xff\x00",display:"bvs {target}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"adc(\xff\x00),y",display:"adc ({address}),y",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"adc\xff\x00,x",display:"adc {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"ror\xff\x00,x",display:"ror {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"sei",display:"sei",parts:&[(0,3),]},
Syntax{pattern:b"adc\xff\x00,y",display:"adc {address},y",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"sta(\xff\x00,x)",display:"sta ({address},x)",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"sty\xff\x00",display:"sty {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"sta\xff\x00",display:"sta {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"stx\xff\x00",display:"stx {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"dey",display:"dey",parts:&[(0,3),]},
Syntax{pattern:b"txa",display:"txa",parts:&[(0,3),]},
Syntax{pattern:b"bcc\xff\x00",display:"bcc {target}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"sta(\xff\x00),y",display:"sta ({address}),y",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"sty\xff\x00,x",display:"sty {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"sta\xff\x00,x",display:"sta {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"stx\xff\x00,y",display:"stx {address},y",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"tya",display:"tya",parts:&[(0,3),]},
Syntax{pattern:b"sta\xff\x00,y",display:"sta {address},y",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"txs",display:"txs",parts:&[(0,3),]},
Syntax{pattern:b"ldy#\xff\x00",display:"ldy #{value}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"lda(\xff\x00,x)",display:"lda ({address},x)",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"ldx#\xff\x00",display:"ldx #{value}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"ldy\xff\x00",display:"ldy {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"lda\xff\x00",display:"lda {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"ldx\xff\x00",display:"ldx {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"tay",display:"tay",parts:&[(0,3),]},
Syntax{pattern:b"lda#\xff\x00",display:"lda #{value}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"tax",display:"tax",parts:&[(0,3),]},
Syntax{pattern:b"bcs\xff\x00",display:"bcs {target}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"lda(\xff\x00),y",display:"lda ({address}),y",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"ldy\xff\x00,x",display:"ldy {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"lda\xff\x00,x",display:"lda {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"ldx\xff\x00,y",display:"ldx {address},y",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"clv",display:"clv",parts:&[(0,3),]},
Syntax{pattern:b"lda\xff\x00,y",display:"lda {address},y",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"tsx",display:"tsx",parts:&[(0,3),]},
Syntax{pattern:b"cpy#\xff\x00",display:"cpy #{value}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"cmp(\xff\x00,x)",display:"cmp ({address},x)",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"cpy\xff\x00",display:"cpy {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"cmp\xff\x00",display:"cmp {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"dec\xff\x00",display:"dec {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"iny",display:"iny",parts:&[(0,3),]},
Syntax{pattern:b"cmp#\xff\x00",display:"cmp #{value}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"dex",display:"dex",parts:&[(0,3),]},
Syntax{pattern:b"bne\xff\x00",display:"bne {target}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"cmp(\xff\x00),y",display:"cmp ({address}),y",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"cmp\xff\x00,x",display:"cmp {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"dec\xff\x00,x",display:"dec {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"cld",display:"cld",parts:&[(0,3),]},
Syntax{pattern:b"cmp\xff\x00,y",display:"cmp {address},y",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"cpx#\xff\x00",display:"cpx #{value}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"sbc(\xff\x00,x)",display:"sbc ({address},x)",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"cpx\xff\x00",display:"cpx {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"sbc\xff\x00",display:"sbc {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"inc\xff\x00",display:"inc {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"inx",display:"inx",parts:&[(0,3),]},
Syntax{pattern:b"sbc#\xff\x00",display:"sbc #{value}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"nop",display:"nop",parts:&[(0,3),]},
Syntax{pattern:b"beq\xff\x00",display:"beq {target}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"sbc(\xff\x00),y",display:"sbc ({address}),y",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"sbc\xff\x00,x",display:"sbc {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"inc\xff\x00,x",display:"inc {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"sed",display:"sed",parts:&[(0,3),]},
Syntax{pattern:b"sbc\xff\x00,y",display:"sbc {address},y",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"jam",display:"jam",parts:&[(0,3),]},
Syntax{pattern:b"slo(\xff\x00,x)",display:"slo ({address},x)",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"nop\xff\x00",display:"nop {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"slo\xff\x00",display:"slo {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"anc#\xff\x00",display:"anc #{value}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"slo(\xff\x00),y",display:"slo ({address}),y",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"nop\xff\x00,x",display:"nop {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"slo\xff\x00,x",display:"slo {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"slo\xff\x00,y",display:"slo {address},y",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"rla(\xff\x00,x)",display:"rla ({address},x)",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"rla\xff\x00",display:"rla {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"rla(\xff\x00),y",display:"rla ({address}),y",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"rla\xff\x00,x",display:"rla {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"rla\xff\x00,y",display:"rla {address},y",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"sre(\xff\x00,x)",display:"sre ({address},x)",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"sre\xff\x00",display:"sre {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"alr#\xff\x00",display:"alr #{value}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"sre(\xff\x00),y",display:"sre ({address}),y",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"sre\xff\x00,x",display:"sre {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"sre\xff\x00,y",display:"sre {address},y",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"rra(\xff\x00,x)",display:"rra ({address},x)",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"rra\xff\x00",display:"rra {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"arr#\xff\x00",display:"arr #{value}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"rra(\xff\x00),y",display:"rra ({address}),y",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"rra\xff\x00,x",display:"rra {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"rra\xff\x00,y",display:"rra {address},y",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"nop#\xff\x00",display:"nop #{value}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"sax(\xff\x00,x)",display:"sax ({address},x)",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"sax\xff\x00",display:"sax {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"xaa#\xff\x00",display:"xaa #{value}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"ahx(\xff\x00),y",display:"ahx ({address}),y",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"sax\xff\x00,y",display:"sax {address},y",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"tas\xff\x00,y",display:"tas {address},y",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"shy\xff\x00,x",display:"shy {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"shx\xff\x00,y",display:"shx {address},y",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"ahx\xff\x00,y",display:"ahx {address},y",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"lax(\xff\x00,x)",display:"lax ({address},x)",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"lax\xff\x00",display:"lax {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"lax#\xff\x00",display:"lax #{value}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"lax(\xff\x00),y",display:"lax ({address}),y",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"lax\xff\x00,y",display:"lax {address},y",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"las\xff\x00,y",display:"las {address},y",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"dcp(\xff\x00,x)",display:"dcp ({address},x)",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"dcp\xff\x00",display:"dcp {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"axs#\xff\x00",display:"axs #{value}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"dcp(\xff\x00),y",display:"dcp ({address}),y",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"dcp\xff\x00,x",display:"dcp {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"dcp\xff\x00,y",display:"dcp {address},y",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"isc(\xff\x00,x)",display:"isc ({address},x)",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"isc\xff\x00",display:"isc {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"isc(\xff\x00),y",display:"isc ({address}),y",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"isc\xff\x00,x",display:"isc {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"isc\xff\x00,y",display:"isc {address},y",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"tsb\xff\x00",display:"tsb {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"ora(\xff\x00)",display:"ora ({address})",parts:&[(0,5),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"trb\xff\x00",display:"trb {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"inca",display:"inc a",parts:&[(0,5),]},
Syntax{pattern:b"and(\xff\x00)",display:"and ({address})",parts:&[(0,5),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"bit\xff\x00,x",display:"bit {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"deca",display:"dec a",parts:&[(0,5),]},
Syntax{pattern:b"eor(\xff\x00)",display:"eor ({address})",parts:&[(0,5),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"phy",display:"phy",parts:&[(0,3),]},
Syntax{pattern:b"stz\xff\x00",display:"stz {address}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"adc(\xff\x00)",display:"adc ({address})",parts:&[(0,5),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"stz\xff\x00,x",display:"stz {address},x",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"ply",display:"ply",parts:&[(0,3),]},
Syntax{pattern:b"jmp(\xff\x00,x)",display:"jmp ({address},x)",parts:&[(0,5),(0,u32::MAX),(14,17),]},
Syntax{pattern:b"bra\xff\x00",display:"bra {target}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"bit#\xff\x00",display:"bit #{value}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"sta(\xff\x00)",display:"sta ({address})",parts:&[(0,5),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"lda(\xff\x00)",display:"lda ({address})",parts:&[(0,5),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"cmp(\xff\x00)",display:"cmp ({address})",parts:&[(0,5),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"phx",display:"phx",parts:&[(0,3),]},
Syntax{pattern:b"sbc(\xff\x00)",display:"sbc ({address})",parts:&[(0,5),(0,u32::MAX),(14,15),]},
Syntax{pattern:b"plx",display:"plx",parts:&[(0,3),]},
Syntax{pattern:b"rmb0\xff\x00",display:"rmb0 {address}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"bbr0\xff\x00,\xff\x01",display:"bbr0 {address}, {target}",parts:&[(0,5),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"rmb1\xff\x00",display:"rmb1 {address}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"bbr1\xff\x00,\xff\x01",display:"bbr1 {address}, {target}",parts:&[(0,5),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"rmb2\xff\x00",display:"rmb2 {address}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"bbr2\xff\x00,\xff\x01",display:"bbr2 {address}, {target}",parts:&[(0,5),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"rmb3\xff\x00",display:"rmb3 {address}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"bbr3\xff\x00,\xff\x01",display:"bbr3 {address}, {target}",parts:&[(0,5),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"rmb4\xff\x00",display:"rmb4 {address}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"bbr4\xff\x00,\xff\x01",display:"bbr4 {address}, {target}",parts:&[(0,5),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"rmb5\xff\x00",display:"rmb5 {address}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"bbr5\xff\x00,\xff\x01",display:"bbr5 {address}, {target}",parts:&[(0,5),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"rmb6\xff\x00",display:"rmb6 {address}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"bbr6\xff\x00,\xff\x01",display:"bbr6 {address}, {target}",parts:&[(0,5),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"rmb7\xff\x00",display:"rmb7 {address}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"bbr7\xff\x00,\xff\x01",display:"bbr7 {address}, {target}",parts:&[(0,5),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"smb0\xff\x00",display:"smb0 {address}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"bbs0\xff\x00,\xff\x01",display:"bbs0 {address}, {target}",parts:&[(0,5),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"smb1\xff\x00",display:"smb1 {address}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"bbs1\xff\x00,\xff\x01",display:"bbs1 {address}, {target}",parts:&[(0,5),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"smb2\xff\x00",display:"smb2 {address}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"bbs2\xff\x00,\xff\x01",display:"bbs2 {address}, {target}",parts:&[(0,5),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"smb3\xff\x00",display:"smb3 {address}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"bbs3\xff\x00,\xff\x01",display:"bbs3 {address}, {target}",parts:&[(0,5),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"smb4\xff\x00",display:"smb4 {address}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"bbs4\xff\x00,\xff\x01",display:"bbs4 {address}, {target}",parts:&[(0,5),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"smb5\xff\x00",display:"smb5 {address}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"bbs5\xff\x00,\xff\x01",display:"bbs5 {address}, {target}",parts:&[(0,5),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"smb6\xff\x00",display:"smb6 {address}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"bbs6\xff\x00,\xff\x01",display:"bbs6 {address}, {target}",parts:&[(0,5),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"smb7\xff\x00",display:"smb7 {address}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"bbs7\xff\x00,\xff\x01",display:"bbs7 {address}, {target}",parts:&[(0,5),(0,u32::MAX),(14,16),(1,u32::MAX),]},
Syntax{pattern:b"wai",display:"wai",parts:&[(0,3),]},
Syntax{pattern:b"stp",display:"stp",parts:&[(0,3),]},
Syntax{pattern:b"nop#\xff\x00",display:"nop #{padding}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"nop\xff\x00",display:"nop {padding}",parts:&[(0,4),(0,u32::MAX),]},
];
static SYNTAX_INDEX:&[u32]=&[0,1,2,3,4,5,6,2,3,7,8,9,10,11,12,9,10,13,14,15,16,17,18,19,20,15,16,17,21,22,23,24,25,26,23,24,27,28,29,30,31,32,33,34,29,30,35,36,37,38,39,40,37,38,41,42,43,44,45,46,47,48,43,44,49,50,51,52,53,54,51,52,55,56,57,58,59,60,56,57,58,61,62,63,64,65,66,67,68,64,69,70,71,72,73,74,75,76,77,72,73,74,78,79,80,81,82,83,84,85,80,81,82,86,87,88,89,90,91,92,93,88,89,90,94,95,96,97,98,99,96,97,100,101,102,103,104,105,106,107,102,103,104,108,109,110,111,112,113,110,111,114,115,116,117,118,116,117,114,119,120,121,107,122,120,121,114,123,124,118,124,114,125,120,126,107,127,120,126,114,128,116,129,130,129,114,131,120,132,107,133,120,132,114,134,116,135,136,135,114,137,120,138,107,139,120,138,140,140,141,142,140,143,142,114,144,145,146,147,148,149,150,151,152,151,114,153,154,155,154,140,156,157,158,157,114,159,120,160,107,161,120,160,140,162,163,106,163,114,164,120,165,107,166,120,165,167,167,168,169,170,169,171,172,173,172,174,175,176,177,178,179,180,181,182,183,176,178,184,185,186,187,188,189,190,191,192,193,194,195,196,197,198,199,200,201,202,203,204,205,206,207,208,209,210,211,212,213,214,215,216,217,218,219,220,221,222,223,107,107,107,107,223,107,107,107,107,223,107,223,107,107,223,107,224,223,107,107,107,107,223,107,107,107,107,107,107,107,107,223,107,107,223,224,223,107,107,107,223,107,224,];
static MNEMONICS: &[(&str,&[u32],&[u32])] = &[
("adc",&[55,56,59,62,65,66,69,70,269,],&[55,56,59,65,66,269,62,69,70,]),
("ahx",&[215,220,],&[]),
("alr",&[183,],&[]),
("anc",&[155,169,],&[]),
("and",&[18,20,23,26,29,30,33,34,262,],&[18,20,23,29,30,262,26,33,34,]),
("arr",&[197,],&[]),
("asl",&[3,6,8,12,16,],&[6,3,12,8,16,]),
("axs",&[233,],&[]),
("bbr0",&[284,],&[]),
("bbr1",&[286,],&[]),
("bbr2",&[288,],&[]),
("bbr3",&[290,],&[]),
("bbr4",&[292,],&[]),
("bbr5",&[294,],&[]),
("bbr6",&[296,],&[]),
("bbr7",&[298,],&[]),
("bbs0",&[300,],&[]),
("bbs1",&[302,],&[]),
("bbs2",&[304,],&[]),
("bbs3",&[306,],&[]),
("bbs4",&[308,],&[]),
("bbs5",&[310,],&[]),
("bbs6",&[312,],&[]),
("bbs7",&[314,],&[]),
("bcc",&[81,],&[]),
("bcs",&[102,],&[]),
("beq",&[143,],&[]),
("bit",&[19,25,263,265,274,],&[19,263,274,25,265,]),
("bmi",&[28,],&[]),
("bne",&[124,],&[]),
("bpl",&[9,],&[]),
("bra",&[273,],&[]),
("brk",&[0,],&[]),
("bvc",&[46,],&[]),
("bvs",&[64,],&[]),
("clc",&[13,],&[]),
("cld",&[128,],&[]),
("cli",&[50,],&[]),
("clv",&[107,],&[]),
("cmp",&[114,116,119,122,125,126,129,130,279,],&[114,116,119,125,126,279,122,129,130,]),
("cpx",&[132,134,140,],&[]),
("cpy",&[113,115,121,],&[]),
("dcp",&[231,232,234,236,238,240,242,],&[231,232,236,238,234,240,242,]),
("dec",&[117,123,127,131,264,],&[264,117,127,123,131,]),
("dex",&[120,],&[]),
("dey",&[76,],&[]),
("eor",&[37,38,41,44,47,48,51,52,266,],&[37,38,41,47,48,266,44,51,52,]),
("inc",&[136,142,146,150,260,],&[260,136,146,142,150,]),
("inx",&[137,],&[]),
("iny",&[118,],&[]),
("isc",&[244,245,247,249,251,253,255,],&[244,245,249,251,247,253,255,]),
("jam",&[151,158,166,171,179,185,193,199,214,225,235,248,],&[]),
("jmp",&[43,61,272,],&[]),
("jsr",&[17,],&[]),
("las",&[228,],&[]),
("lax",&[221,222,223,224,226,227,229,],&[221,222,223,226,227,224,229,]),
("lda",&[91,94,97,100,103,105,108,111,278,],&[91,94,97,103,105,278,100,108,111,]),
("ldx",&[92,95,101,106,112,],&[92,95,106,101,112,]),
("ldy",&[90,93,99,104,110,],&[90,93,104,99,110,]),
("lsr",&[39,42,45,49,53,],&[42,39,49,45,53,]),
("nop",&[139,153,156,160,162,164,173,175,177,181,187,189,191,195,201,203,205,207,208,211,230,237,239,241,243,250,252,254,317,318,319,320,321,322,323,324,325,326,327,328,329,330,331,332,333,334,335,336,337,338,339,340,341,342,343,344,345,346,347,348,349,350,351,352,353,354,355,356,357,358,359,360,],&[139,162,175,189,203,239,252,318,319,320,321,323,324,325,326,328,330,331,333,336,337,338,339,341,342,343,344,345,346,347,348,350,351,355,356,357,359,153,160,173,181,187,195,201,207,208,211,230,237,243,250,317,322,327,329,332,335,340,349,352,354,358,156,164,177,191,205,241,254,334,353,360,]),
("ora",&[1,2,5,7,10,11,14,15,258,],&[1,2,5,10,11,258,7,14,15,]),
("pha",&[40,],&[]),
("php",&[4,],&[]),
("phx",&[280,],&[]),
("phy",&[267,],&[]),
("pla",&[58,],&[]),
("plp",&[22,],&[]),
("plx",&[282,],&[]),
("ply",&[271,],&[]),
("rla",&[167,168,170,172,174,176,178,],&[167,168,172,174,170,176,178,]),
("rmb0",&[283,],&[]),
("rmb1",&[285,],&[]),
("rmb2",&[287,],&[]),
("rmb3",&[289,],&[]),
("rmb4",&[291,],&[]),
("rmb5",&[293,],&[]),
("rmb6",&[295,],&[]),
("rmb7",&[297,],&[]),
("rol",&[21,24,27,31,35,],&[24,21,31,27,35,]),
("ror",&[57,60,63,67,71,],&[60,57,67,63,71,]),
("rra",&[194,196,198,200,202,204,206,],&[194,196,200,202,198,204,206,]),
("rti",&[36,],&[]),
("rts",&[54,],&[]),
("sax",&[209,210,213,216,],&[209,210,216,213,]),
("sbc",&[133,135,138,141,144,145,148,149,246,281,],&[133,135,138,144,145,246,281,141,148,149,]),
("sec",&[32,],&[]),
("sed",&[147,],&[]),
("sei",&[68,],&[]),
("shx",&[219,],&[]),
("shy",&[218,],&[]),
("slo",&[152,154,157,159,161,163,165,],&[152,154,159,161,157,163,165,]),
("smb0",&[299,],&[]),
("smb1",&[301,],&[]),
("smb2",&[303,],&[]),
("smb3",&[305,],&[]),
("smb4",&[307,],&[]),
("smb5",&[309,],&[]),
("smb6",&[311,],&[]),
("smb7",&[313,],&[]),
("sre",&[180,182,184,186,188,190,192,],&[180,182,186,188,184,190,192,]),
("sta",&[72,74,79,82,84,87,89,275,],&[72,74,82,84,275,79,87,89,]),
("stp",&[316,],&[]),
("stx",&[75,80,85,],&[75,85,80,]),
("sty",&[73,78,83,],&[73,83,78,]),
("stz",&[268,270,276,277,],&[]),
("tas",&[217,],&[]),
("tax",&[98,],&[]),
("tay",&[96,],&[]),
("trb",&[259,261,],&[]),
("tsb",&[256,257,],&[]),
("tsx",&[109,],&[]),
("txa",&[77,],&[]),
("txs",&[88,],&[]),
("tya",&[86,],&[]),
("wai",&[315,],&[]),
("xaa",&[212,],&[]),
];
static DYNAMIC_MNEMONICS:&[u32]=&[];
static DYNAMIC_MNEMONICS_SHORTEST:&[u32]=&[];
pub static FEATURE_SETS: &[(&str,&[&str])] = &[
("6502",&["mos_63",]),
("6502x",&["mos_63","mos_2","undocumented",]),
("65c02",&["mos_63","mos_60","mos_56",]),
("65sc02",&["mos_63","mos_60",]),
("w65c02",&["mos_63","mos_60","mos_56","mos_48",]),
("w65c02+nops",&["mos_63","mos_60","mos_56","mos_48","mos_32","reserved-nop",]),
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
