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
Domain{min:0,max:31,step:1,exact:true},
Domain{min:16,max:31,step:1,exact:true},
Domain{min:0,max:3,step:1,exact:true},
Domain{min:0,max:63,step:1,exact:true},
Domain{min:0,max:15,step:1,exact:true},
Domain{min:0,max:255,step:1,exact:true},
Domain{min:0,max:7,step:1,exact:true},
Domain{min:-128,max:126,step:2,exact:true},
Domain{min:0,max:8388606,step:2,exact:true},
Domain{min:0,max:65535,step:1,exact:true},
Domain{min:0,max:127,step:1,exact:true},
Domain{min:-4096,max:4094,step:2,exact:true},
];
static OPERAND_NAMES:&[&[(&str,u64)]]=&[
&[],
&[("r0",0),("r1",1),("r10",10),("r11",11),("r12",12),("r13",13),("r14",14),("r15",15),("r16",16),("r17",17),("r18",18),("r19",19),("r2",2),("r20",20),("r21",21),("r22",22),("r23",23),("r24",24),("r25",25),("r26",26),("r27",27),("r28",28),("r29",29),("r3",3),("r30",30),("r31",31),("r4",4),("r5",5),("r6",6),("r7",7),("r8",8),("r9",9),],
&[("r16",16),("r17",17),("r18",18),("r19",19),("r20",20),("r21",21),("r22",22),("r23",23),("r24",24),("r25",25),("r26",26),("r27",27),("r28",28),("r29",29),("r30",30),("r31",31),],
&[("r24",0),("r25:r24",0),("r26",1),("r27:r26",1),("r28",2),("r29:r28",2),("r30",3),("r31:r30",3),("x",1),("y",2),("z",3),],
&[("r16",0),("r17",1),("r18",2),("r19",3),("r20",4),("r21",5),("r22",6),("r23",7),("r24",8),("r25",9),("r26",10),("r27",11),("r28",12),("r29",13),("r30",14),("r31",15),],
&[("r16",0),("r17",1),("r18",2),("r19",3),("r20",4),("r21",5),("r22",6),("r23",7),],
&[("r0",0),("r10",5),("r11:r10",5),("r12",6),("r13:r12",6),("r14",7),("r15:r14",7),("r16",8),("r17:r16",8),("r18",9),("r19:r18",9),("r1:r0",0),("r2",1),("r20",10),("r21:r20",10),("r22",11),("r23:r22",11),("r24",12),("r25:r24",12),("r26",13),("r27:r26",13),("r28",14),("r29:r28",14),("r30",15),("r31:r30",15),("r3:r2",1),("r4",2),("r5:r4",2),("r6",3),("r7:r6",3),("r8",4),("r9:r8",4),("x",13),("y",14),("z",15),],
];
static COMMA_NAMES:&[&[&str]]=&[
&[],
&["r0, ","r1, ","r2, ","r3, ","r4, ","r5, ","r6, ","r7, ","r8, ","r9, ","r10, ","r11, ","r12, ","r13, ","r14, ","r15, ","r16, ","r17, ","r18, ","r19, ","r20, ","r21, ","r22, ","r23, ","r24, ","r25, ","r26, ","r27, ","r28, ","r29, ","r30, ","r31, ",],
&["","","","","","","","","","","","","","","","","r16, ","r17, ","r18, ","r19, ","r20, ","r21, ","r22, ","r23, ","r24, ","r25, ","r26, ","r27, ","r28, ","r29, ","r30, ","r31, ",],
&["r24, ","r26, ","r28, ","r30, ",],
&["r16, ","r17, ","r18, ","r19, ","r20, ","r21, ","r22, ","r23, ","r24, ","r25, ","r26, ","r27, ","r28, ","r29, ","r30, ","r31, ",],
&["r16, ","r17, ","r18, ","r19, ","r20, ","r21, ","r22, ","r23, ",],
&["r0, ","r2, ","r4, ","r6, ","r8, ","r10, ","r12, ","r14, ","r16, ","r18, ","r20, ","r22, ","r24, ","r26, ","r28, ","r30, ",],
];
static REGISTER_NAMES_0:&[&str]=&["r0","r1","r2","r3","r4","r5","r6","r7","r8","r9","r10","r11","r12","r13","r14","r15","r16","r17","r18","r19","r20","r21","r22","r23","r24","r25","r26","r27","r28","r29","r30","r31",];
static REGISTER_NAMES_1:&[&str]=&["","","","","","","","","","","","","","","","","r16","r17","r18","r19","r20","r21","r22","r23","r24","r25","r26","r27","r28","r29","r30","r31",];
static REGISTER_NAMES_2:&[&str]=&["r24","r26","r28","r30",];
static REGISTER_NAMES_3:&[&str]=&["r16","r17","r18","r19","r20","r21","r22","r23","r24","r25","r26","r27","r28","r29","r30","r31",];
static REGISTER_NAMES_4:&[&str]=&["r16","r17","r18","r19","r20","r21","r22","r23",];
static REGISTER_NAMES_5:&[&str]=&["r0","r2","r4","r6","r8","r10","r12","r14","r16","r18","r20","r22","r24","r26","r28","r30",];
static FEATURES_0:&[&str]=&["HasNonTinyEncoding",];
static FEATURES_1:&[&str]=&["HasTinyEncoding",];
static FEATURES_2:&[&str]=&["HasADDSUBIW",];
static FEATURES_3:&[&str]=&["HasBREAK",];
static FEATURES_4:&[&str]=&["HasJMPCALL",];
static FEATURES_5:&[&str]=&["HasDES",];
static FEATURES_6:&[&str]=&["HasEIJMPCALL",];
static FEATURES_7:&[&str]=&["HasELPM",];
static FEATURES_8:&[&str]=&["HasELPMX","HasNonTinyEncoding",];
static FEATURES_9:&[&str]=&["HasELPMX","HasTinyEncoding",];
static FEATURES_10:&[&str]=&["SupportsMultiplication",];
static FEATURES_11:&[&str]=&["HasIJMPCALL",];
static FEATURES_12:&[&str]=&["SupportsRMW","HasNonTinyEncoding",];
static FEATURES_13:&[&str]=&["SupportsRMW","HasTinyEncoding",];
static FEATURES_14:&[&str]=&["HasSRAM","HasNonTinyEncoding",];
static FEATURES_15:&[&str]=&["HasSRAM","HasTinyEncoding",];
static FEATURES_16:&[&str]=&["HasLPM",];
static FEATURES_17:&[&str]=&["HasLPMX","HasNonTinyEncoding",];
static FEATURES_18:&[&str]=&["HasLPMX","HasTinyEncoding",];
static FEATURES_19:&[&str]=&["HasMOVW",];
static FEATURES_20:&[&str]=&["SupportsMultiplication","HasNonTinyEncoding",];
static FEATURES_21:&[&str]=&["SupportsMultiplication","HasTinyEncoding",];
static FEATURES_22:&[&str]=&["HasSPM",];
static FEATURES_23:&[&str]=&["HasSPMX",];
static OPERANDS_0:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPR8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:4,value:0,width:4},BitSlice{instruction:8,value:4,width:1},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:5,domain_index:0},Operand{name:"rr",kind:"register",class:"GPR8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:4},BitSlice{instruction:9,value:4,width:1},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:5,domain_index:0},];
static OPERANDS_1:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPR8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:4,value:0,width:4},BitSlice{instruction:8,value:4,width:1},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:5,domain_index:1},Operand{name:"rr",kind:"register",class:"GPR8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:4},BitSlice{instruction:9,value:4,width:1},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:5,domain_index:1},];
static OPERANDS_2:&[Operand]=&[Operand{name:"rd",kind:"register",class:"IWREGS",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:4,value:0,width:2},],names:REGISTER_NAMES_2,lookup:&[],aliases:&[("X",1),("Y",2),("Z",3),("r25:r24",0),("r27:r26",1),("r29:r28",2),("r31:r30",3),],name_index:3,comma_names:3,encoded_width:2,domain_index:2},Operand{name:"k",kind:"immediate",class:"imm_arith6",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:4},BitSlice{instruction:6,value:4,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:6,domain_index:3},];
static OPERANDS_3:&[Operand]=&[Operand{name:"rd",kind:"register",class:"LD8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:4,value:0,width:4},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[],name_index:4,comma_names:4,encoded_width:4,domain_index:4},Operand{name:"k",kind:"immediate",class:"imm_ldi8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:4},BitSlice{instruction:8,value:4,width:4},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:5},];
static OPERANDS_4:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPR8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:4,value:0,width:4},BitSlice{instruction:8,value:4,width:1},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:5,domain_index:0},];
static OPERANDS_5:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPR8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:4,value:0,width:4},BitSlice{instruction:8,value:4,width:1},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:5,domain_index:1},];
static OPERANDS_6:&[Operand]=&[Operand{name:"s",kind:"immediate",class:"i8imm",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:4,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:6},];
static OPERANDS_7:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPR8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:4,value:0,width:4},BitSlice{instruction:8,value:4,width:1},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:5,domain_index:0},Operand{name:"b",kind:"immediate",class:"i8imm",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:6},];
static OPERANDS_8:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPR8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:4,value:0,width:4},BitSlice{instruction:8,value:4,width:1},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:5,domain_index:1},Operand{name:"b",kind:"immediate",class:"i8imm",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:6},];
static OPERANDS_9:&[Operand]=&[Operand{name:"s",kind:"immediate",class:"i8imm",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:6},Operand{name:"k",kind:"displacement",class:"relbrtarget_7",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:2,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:2,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:3,value:0,width:5},BitSlice{instruction:8,value:5,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:7,domain_index:7},];
static OPERANDS_10:&[Operand]=&[Operand{name:"k",kind:"displacement",class:"relbrtarget_7",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:2,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:2,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:3,value:0,width:5},BitSlice{instruction:8,value:5,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:7,domain_index:7},];
static OPERANDS_11:&[Operand]=&[Operand{name:"k",kind:"address",class:"call_target",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:2,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:16,width:1},BitSlice{instruction:4,value:17,width:4},BitSlice{instruction:8,value:21,width:1},BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:22,domain_index:8},];
static OPERANDS_12:&[Operand]=&[Operand{name:"addr",kind:"immediate",class:"imm_port5",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:3,value:0,width:5},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:5,domain_index:0},Operand{name:"b",kind:"immediate",class:"i8imm",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:3,domain_index:6},];
static OPERANDS_13:&[Operand]=&[Operand{name:"rd",kind:"register",class:"LD8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:4,value:0,width:4},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[],name_index:4,comma_names:4,encoded_width:4,domain_index:4},Operand{name:"k",kind:"immediate",class:"imm_com8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:255,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:4},BitSlice{instruction:8,value:4,width:4},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:5},];
static OPERANDS_14:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPR8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:4},BitSlice{instruction:4,value:0,width:4},BitSlice{instruction:8,value:4,width:1},BitSlice{instruction:9,value:4,width:1},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:5,domain_index:0},];
static OPERANDS_15:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPR8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:4},BitSlice{instruction:4,value:0,width:4},BitSlice{instruction:8,value:4,width:1},BitSlice{instruction:9,value:4,width:1},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:5,domain_index:1},];
static OPERANDS_16:&[Operand]=&[Operand{name:"k",kind:"immediate",class:"i8imm",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:4,value:0,width:4},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:4,domain_index:4},];
static OPERANDS_17:&[Operand]=&[Operand{name:"rd",kind:"register",class:"LD8lo",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:4,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:6},Operand{name:"rr",kind:"register",class:"LD8lo",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_4,lookup:&[],aliases:&[],name_index:5,comma_names:5,encoded_width:3,domain_index:6},];
static OPERANDS_18:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPR8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:4,value:0,width:4},BitSlice{instruction:8,value:4,width:1},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:5,domain_index:0},Operand{name:"A",kind:"immediate",class:"imm_port6",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:4},BitSlice{instruction:9,value:4,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:6,domain_index:3},];
static OPERANDS_19:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPR8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:4,value:0,width:4},BitSlice{instruction:8,value:4,width:1},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:5,domain_index:1},Operand{name:"A",kind:"immediate",class:"imm_port6",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:4},BitSlice{instruction:9,value:4,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:6,domain_index:3},];
static OPERANDS_20:&[Operand]=&[Operand{name:"reg",kind:"register",class:"GPR8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:4,value:0,width:4},BitSlice{instruction:8,value:4,width:1},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:5,domain_index:0},Operand{name:"memri",kind:"immediate",class:"memri",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:3},BitSlice{instruction:10,value:3,width:2},BitSlice{instruction:13,value:5,width:1},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:6,domain_index:3},];
static OPERANDS_21:&[Operand]=&[Operand{name:"reg",kind:"register",class:"GPR8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:4,value:0,width:4},BitSlice{instruction:8,value:4,width:1},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:5,domain_index:0},];
static OPERANDS_22:&[Operand]=&[Operand{name:"reg",kind:"register",class:"GPR8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:4,value:0,width:4},BitSlice{instruction:8,value:4,width:1},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:5,domain_index:1},];
static OPERANDS_23:&[Operand]=&[Operand{name:"rd",kind:"register",class:"GPR8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:4,value:0,width:4},BitSlice{instruction:8,value:4,width:1},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:5,domain_index:0},Operand{name:"k",kind:"address",class:"imm16",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:9},];
static OPERANDS_24:&[Operand]=&[Operand{name:"rd",kind:"register",class:"LD8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:4,value:0,width:4},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[],name_index:4,comma_names:4,encoded_width:4,domain_index:4},Operand{name:"k",kind:"address",class:"imm7tiny",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:4},BitSlice{instruction:8,value:4,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:7,domain_index:10},];
static OPERANDS_25:&[Operand]=&[Operand{name:"rd",kind:"register",class:"DREGS",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:4,value:0,width:4},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[("X",13),("Y",14),("Z",15),("r11:r10",5),("r13:r12",6),("r15:r14",7),("r17:r16",8),("r19:r18",9),("r1:r0",0),("r21:r20",10),("r23:r22",11),("r25:r24",12),("r27:r26",13),("r29:r28",14),("r31:r30",15),("r3:r2",1),("r5:r4",2),("r7:r6",3),("r9:r8",4),],name_index:6,comma_names:6,encoded_width:4,domain_index:4},Operand{name:"rr",kind:"register",class:"DREGS",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:4},],names:REGISTER_NAMES_5,lookup:&[],aliases:&[("X",13),("Y",14),("Z",15),("r11:r10",5),("r13:r12",6),("r15:r14",7),("r17:r16",8),("r19:r18",9),("r1:r0",0),("r21:r20",10),("r23:r22",11),("r25:r24",12),("r27:r26",13),("r29:r28",14),("r31:r30",15),("r3:r2",1),("r5:r4",2),("r7:r6",3),("r9:r8",4),],name_index:6,comma_names:6,encoded_width:4,domain_index:4},];
static OPERANDS_26:&[Operand]=&[Operand{name:"rd",kind:"register",class:"LD8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:4,value:0,width:4},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[],name_index:4,comma_names:4,encoded_width:4,domain_index:4},Operand{name:"rr",kind:"register",class:"LD8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:4},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[],name_index:4,comma_names:4,encoded_width:4,domain_index:4},];
static OPERANDS_27:&[Operand]=&[Operand{name:"A",kind:"immediate",class:"imm_port6",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:4},BitSlice{instruction:9,value:4,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:6,domain_index:3},Operand{name:"rr",kind:"register",class:"GPR8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:4,value:0,width:4},BitSlice{instruction:8,value:4,width:1},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:5,domain_index:0},];
static OPERANDS_28:&[Operand]=&[Operand{name:"A",kind:"immediate",class:"imm_port6",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:4},BitSlice{instruction:9,value:4,width:2},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:6,domain_index:3},Operand{name:"rr",kind:"register",class:"GPR8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:4,value:0,width:4},BitSlice{instruction:8,value:4,width:1},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:2,comma_names:2,encoded_width:5,domain_index:1},];
static OPERANDS_29:&[Operand]=&[Operand{name:"k",kind:"displacement",class:"rcalltarget_13",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:2,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:2,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:8},BitSlice{instruction:8,value:8,width:4},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:12,domain_index:11},];
static OPERANDS_30:&[Operand]=&[Operand{name:"k",kind:"displacement",class:"brtarget_13",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:2,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:2,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:8},BitSlice{instruction:8,value:8,width:4},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:12,domain_index:11},];
static OPERANDS_31:&[Operand]=&[Operand{name:"memri",kind:"immediate",class:"memri",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:3},BitSlice{instruction:10,value:3,width:2},BitSlice{instruction:13,value:5,width:1},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:6,domain_index:3},Operand{name:"reg",kind:"register",class:"GPR8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:4,value:0,width:4},BitSlice{instruction:8,value:4,width:1},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:5,domain_index:0},];
static OPERANDS_32:&[Operand]=&[Operand{name:"k",kind:"address",class:"imm16",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},BitSlice{instruction:24,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:9},Operand{name:"rd",kind:"register",class:"GPR8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:4,value:0,width:4},BitSlice{instruction:8,value:4,width:1},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:5,domain_index:0},];
static OPERANDS_33:&[Operand]=&[Operand{name:"k",kind:"address",class:"imm7tiny",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:0,value:0,width:4},BitSlice{instruction:8,value:4,width:3},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:7,domain_index:10},Operand{name:"rd",kind:"register",class:"LD8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:4,value:0,width:4},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[],name_index:4,comma_names:4,encoded_width:4,domain_index:4},];
static OPERANDS_34:&[Operand]=&[Operand{name:"rd",kind:"register",class:"LD8",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"r",identity_names:true,bits:&[BitSlice{instruction:4,value:0,width:4},],names:REGISTER_NAMES_3,lookup:&[],aliases:&[],name_index:4,comma_names:4,encoded_width:4,domain_index:4},];
pub const ARCHITECTURE: &str = "avr";
pub static ENCODINGS: &[Encoding] = &[
Encoding{id:"ADCRdRr",mnemonic:"adc",syntax:"adc {rd}, {rr}",mask:&[0,252],value:&[0,28],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"ADCRdRr_Tiny",mnemonic:"adc",syntax:"adc {rd}, {rr}",mask:&[0,252],value:&[0,28],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"ADDRdRr",mnemonic:"add",syntax:"add {rd}, {rr}",mask:&[0,252],value:&[0,12],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"ADDRdRr_Tiny",mnemonic:"add",syntax:"add {rd}, {rr}",mask:&[0,252],value:&[0,12],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"ADIWRdK",mnemonic:"adiw",syntax:"adiw {rd}, {k}",mask:&[0,255],value:&[0,150],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"ANDIRdK",mnemonic:"andi",syntax:"andi {rd}, {k}",mask:&[0,240],value:&[0,112],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"ANDRdRr",mnemonic:"and",syntax:"and {rd}, {rr}",mask:&[0,252],value:&[0,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"ANDRdRr_Tiny",mnemonic:"and",syntax:"and {rd}, {rr}",mask:&[0,252],value:&[0,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"ASRRd",mnemonic:"asr",syntax:"asr {rd}",mask:&[15,254],value:&[5,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"ASRRd_Tiny",mnemonic:"asr",syntax:"asr {rd}",mask:&[15,254],value:&[5,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"BCLRs",mnemonic:"bclr",syntax:"bclr {s}",mask:&[143,255],value:&[136,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_6,constraints:&[],},
Encoding{id:"BLD",mnemonic:"bld",syntax:"bld {rd}, {b}",mask:&[8,254],value:&[0,248],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"BLD_Tiny",mnemonic:"bld",syntax:"bld {rd}, {b}",mask:&[8,254],value:&[0,248],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"BRBCsk",mnemonic:"brbc",syntax:"brbc {s}, {k}",mask:&[0,252],value:&[0,244],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_9,constraints:&[],},
Encoding{id:"BRBSsk",mnemonic:"brbs",syntax:"brbs {s}, {k}",mask:&[0,252],value:&[0,240],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_9,constraints:&[],},
Encoding{id:"BREAK",mnemonic:"break",syntax:"break",mask:&[255,255],value:&[152,149],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_3,operands:&[],constraints:&[],},
Encoding{id:"BREQk",mnemonic:"breq",syntax:"breq {k}",mask:&[7,252],value:&[1,240],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_10,constraints:&[],},
Encoding{id:"BRGEk",mnemonic:"brge",syntax:"brge {k}",mask:&[7,252],value:&[4,244],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_10,constraints:&[],},
Encoding{id:"BRLOk",mnemonic:"brlo",syntax:"brlo {k}",mask:&[7,252],value:&[0,240],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_10,constraints:&[],},
Encoding{id:"BRLTk",mnemonic:"brlt",syntax:"brlt {k}",mask:&[7,252],value:&[4,240],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_10,constraints:&[],},
Encoding{id:"BRMIk",mnemonic:"brmi",syntax:"brmi {k}",mask:&[7,252],value:&[2,240],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_10,constraints:&[],},
Encoding{id:"BRNEk",mnemonic:"brne",syntax:"brne {k}",mask:&[7,252],value:&[1,244],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_10,constraints:&[],},
Encoding{id:"BRPLk",mnemonic:"brpl",syntax:"brpl {k}",mask:&[7,252],value:&[2,244],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_10,constraints:&[],},
Encoding{id:"BRSHk",mnemonic:"brsh",syntax:"brsh {k}",mask:&[7,252],value:&[0,244],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_10,constraints:&[],},
Encoding{id:"BSETs",mnemonic:"bset",syntax:"bset {s}",mask:&[143,255],value:&[8,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_6,constraints:&[],},
Encoding{id:"BST",mnemonic:"bst",syntax:"bst {rd}, {b}",mask:&[8,254],value:&[0,250],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"BST_Tiny",mnemonic:"bst",syntax:"bst {rd}, {b}",mask:&[8,254],value:&[0,250],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"CALLk",mnemonic:"call",syntax:"call {k}",mask:&[14,254,0,0],value:&[14,148,0,0],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_11,constraints:&[],},
Encoding{id:"CBIAb",mnemonic:"cbi",syntax:"cbi {addr}, {b}",mask:&[0,255],value:&[0,152],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_12,constraints:&[],},
Encoding{id:"CBR",mnemonic:"cbr",syntax:"cbr {rd}, {k}",mask:&[0,240],value:&[0,112],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_13,constraints:&[],},
Encoding{id:"CLR",mnemonic:"clr",syntax:"clr {rd}",mask:&[0,252],value:&[0,36],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"CLR_Tiny",mnemonic:"clr",syntax:"clr {rd}",mask:&[0,252],value:&[0,36],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"COMRd",mnemonic:"com",syntax:"com {rd}",mask:&[15,254],value:&[0,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"COMRd_Tiny",mnemonic:"com",syntax:"com {rd}",mask:&[15,254],value:&[0,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"CPCRdRr",mnemonic:"cpc",syntax:"cpc {rd}, {rr}",mask:&[0,252],value:&[0,4],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"CPCRdRr_Tiny",mnemonic:"cpc",syntax:"cpc {rd}, {rr}",mask:&[0,252],value:&[0,4],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"CPIRdK",mnemonic:"cpi",syntax:"cpi {rd}, {k}",mask:&[0,240],value:&[0,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"CPRdRr",mnemonic:"cp",syntax:"cp {rd}, {rr}",mask:&[0,252],value:&[0,20],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"CPRdRr_Tiny",mnemonic:"cp",syntax:"cp {rd}, {rr}",mask:&[0,252],value:&[0,20],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"CPSE",mnemonic:"cpse",syntax:"cpse {rd}, {rr}",mask:&[0,252],value:&[0,16],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"CPSE_Tiny",mnemonic:"cpse",syntax:"cpse {rd}, {rr}",mask:&[0,252],value:&[0,16],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"DECRd",mnemonic:"dec",syntax:"dec {rd}",mask:&[15,254],value:&[10,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"DECRd_Tiny",mnemonic:"dec",syntax:"dec {rd}",mask:&[15,254],value:&[10,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"DESK",mnemonic:"des",syntax:"des {k}",mask:&[15,255],value:&[11,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_5,operands:OPERANDS_16,constraints:&[],},
Encoding{id:"EICALL",mnemonic:"eicall",syntax:"eicall",mask:&[255,255],value:&[25,149],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_6,operands:&[],constraints:&[],},
Encoding{id:"EIJMP",mnemonic:"eijmp",syntax:"eijmp",mask:&[255,255],value:&[25,148],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_6,operands:&[],constraints:&[],},
Encoding{id:"ELPM",mnemonic:"elpm",syntax:"elpm",mask:&[255,255],value:&[216,149],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_7,operands:&[],constraints:&[],},
Encoding{id:"ELPMRdZ",mnemonic:"elpm",syntax:"elpm {rd}, Z",mask:&[15,254],value:&[6,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_8,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"ELPMRdZ_Tiny",mnemonic:"elpm",syntax:"elpm {rd}, Z",mask:&[15,254],value:&[6,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_9,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"ELPMRdZPi",mnemonic:"elpm",syntax:"elpm {rd}, Z+",mask:&[15,254],value:&[7,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_8,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"ELPMRdZPi_Tiny",mnemonic:"elpm",syntax:"elpm {rd}, Z+",mask:&[15,254],value:&[7,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_9,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"EORRdRr",mnemonic:"eor",syntax:"eor {rd}, {rr}",mask:&[0,252],value:&[0,36],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"EORRdRr_Tiny",mnemonic:"eor",syntax:"eor {rd}, {rr}",mask:&[0,252],value:&[0,36],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"FMUL",mnemonic:"fmul",syntax:"fmul {rd}, {rr}",mask:&[136,255],value:&[8,3],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_10,operands:OPERANDS_17,constraints:&[],},
Encoding{id:"FMULS",mnemonic:"fmuls",syntax:"fmuls {rd}, {rr}",mask:&[136,255],value:&[128,3],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_10,operands:OPERANDS_17,constraints:&[],},
Encoding{id:"FMULSU",mnemonic:"fmulsu",syntax:"fmulsu {rd}, {rr}",mask:&[136,255],value:&[136,3],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_10,operands:OPERANDS_17,constraints:&[],},
Encoding{id:"ICALL",mnemonic:"icall",syntax:"icall",mask:&[255,255],value:&[9,149],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_11,operands:&[],constraints:&[],},
Encoding{id:"IJMP",mnemonic:"ijmp",syntax:"ijmp",mask:&[255,255],value:&[9,148],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_11,operands:&[],constraints:&[],},
Encoding{id:"INCRd",mnemonic:"inc",syntax:"inc {rd}",mask:&[15,254],value:&[3,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"INCRd_Tiny",mnemonic:"inc",syntax:"inc {rd}",mask:&[15,254],value:&[3,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"INRdA",mnemonic:"in",syntax:"in {rd}, {A}",mask:&[0,248],value:&[0,176],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_18,constraints:&[],},
Encoding{id:"INRdA_Tiny",mnemonic:"in",syntax:"in {rd}, {A}",mask:&[0,248],value:&[0,176],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_19,constraints:&[],},
Encoding{id:"JMPk",mnemonic:"jmp",syntax:"jmp {k}",mask:&[14,254,0,0],value:&[12,148,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_4,operands:OPERANDS_11,constraints:&[],},
Encoding{id:"LACZRd",mnemonic:"lac",syntax:"lac Z, {rd}",mask:&[15,254],value:&[6,146],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_12,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"LACZRd_Tiny",mnemonic:"lac",syntax:"lac Z, {rd}",mask:&[15,254],value:&[6,146],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_13,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"LASZRd",mnemonic:"las",syntax:"las Z, {rd}",mask:&[15,254],value:&[5,146],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_12,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"LASZRd_Tiny",mnemonic:"las",syntax:"las Z, {rd}",mask:&[15,254],value:&[5,146],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_13,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"LATZRd",mnemonic:"lat",syntax:"lat Z, {rd}",mask:&[15,254],value:&[7,146],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_12,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"LATZRd_Tiny",mnemonic:"lat",syntax:"lat Z, {rd}",mask:&[15,254],value:&[7,146],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_13,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"LDDRdPtrQ_Y",mnemonic:"ldd",syntax:"ldd {reg}, Y+{memri}",mask:&[8,210],value:&[8,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_20,constraints:&[],},
Encoding{id:"LDDRdPtrQ_Z",mnemonic:"ldd",syntax:"ldd {reg}, Z+{memri}",mask:&[8,210],value:&[0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_20,constraints:&[],},
Encoding{id:"LDIRdK",mnemonic:"ldi",syntax:"ldi {rd}, {k}",mask:&[0,240],value:&[0,224],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"LDRdPtrPd_X",mnemonic:"ld",syntax:"ld {reg}, -X",mask:&[15,254],value:&[14,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_21,constraints:&[],},
Encoding{id:"LDRdPtrPd_X_Tiny",mnemonic:"ld",syntax:"ld {reg}, -X",mask:&[15,254],value:&[14,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_15,operands:OPERANDS_22,constraints:&[],},
Encoding{id:"LDRdPtrPd_Y",mnemonic:"ld",syntax:"ld {reg}, -Y",mask:&[15,254],value:&[10,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_21,constraints:&[],},
Encoding{id:"LDRdPtrPd_Y_Tiny",mnemonic:"ld",syntax:"ld {reg}, -Y",mask:&[15,254],value:&[10,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_15,operands:OPERANDS_22,constraints:&[],},
Encoding{id:"LDRdPtrPd_Z",mnemonic:"ld",syntax:"ld {reg}, -Z",mask:&[15,254],value:&[2,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_21,constraints:&[],},
Encoding{id:"LDRdPtrPd_Z_Tiny",mnemonic:"ld",syntax:"ld {reg}, -Z",mask:&[15,254],value:&[2,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_15,operands:OPERANDS_22,constraints:&[],},
Encoding{id:"LDRdPtrPi_X",mnemonic:"ld",syntax:"ld {reg}, X+",mask:&[15,254],value:&[13,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_21,constraints:&[],},
Encoding{id:"LDRdPtrPi_X_Tiny",mnemonic:"ld",syntax:"ld {reg}, X+",mask:&[15,254],value:&[13,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_15,operands:OPERANDS_22,constraints:&[],},
Encoding{id:"LDRdPtrPi_Y",mnemonic:"ld",syntax:"ld {reg}, Y+",mask:&[15,254],value:&[9,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_21,constraints:&[],},
Encoding{id:"LDRdPtrPi_Y_Tiny",mnemonic:"ld",syntax:"ld {reg}, Y+",mask:&[15,254],value:&[9,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_15,operands:OPERANDS_22,constraints:&[],},
Encoding{id:"LDRdPtrPi_Z",mnemonic:"ld",syntax:"ld {reg}, Z+",mask:&[15,254],value:&[1,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_21,constraints:&[],},
Encoding{id:"LDRdPtrPi_Z_Tiny",mnemonic:"ld",syntax:"ld {reg}, Z+",mask:&[15,254],value:&[1,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_15,operands:OPERANDS_22,constraints:&[],},
Encoding{id:"LDRdPtr_X",mnemonic:"ld",syntax:"ld {reg}, X",mask:&[15,254],value:&[12,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_21,constraints:&[],},
Encoding{id:"LDRdPtr_X_Tiny",mnemonic:"ld",syntax:"ld {reg}, X",mask:&[15,254],value:&[12,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_15,operands:OPERANDS_22,constraints:&[],},
Encoding{id:"LDRdPtr_Y",mnemonic:"ld",syntax:"ld {reg}, Y",mask:&[15,254],value:&[8,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_21,constraints:&[],},
Encoding{id:"LDRdPtr_Y_Tiny",mnemonic:"ld",syntax:"ld {reg}, Y",mask:&[15,254],value:&[8,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_15,operands:OPERANDS_22,constraints:&[],},
Encoding{id:"LDRdPtr_Z",mnemonic:"ld",syntax:"ld {reg}, Z",mask:&[15,254],value:&[0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_21,constraints:&[],},
Encoding{id:"LDRdPtr_Z_Tiny",mnemonic:"ld",syntax:"ld {reg}, Z",mask:&[15,254],value:&[0,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_15,operands:OPERANDS_22,constraints:&[],},
Encoding{id:"LDSRdK",mnemonic:"lds",syntax:"lds {rd}, {k}",mask:&[15,254,0,0],value:&[0,144,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_23,constraints:&[],},
Encoding{id:"LDSRdKTiny",mnemonic:"lds",syntax:"lds {rd}, {k}",mask:&[0,248],value:&[0,160],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_15,operands:OPERANDS_24,constraints:&[],},
Encoding{id:"LPM",mnemonic:"lpm",syntax:"lpm",mask:&[255,255],value:&[200,149],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_16,operands:&[],constraints:&[],},
Encoding{id:"LPMRdZ",mnemonic:"lpm",syntax:"lpm {rd}, Z",mask:&[15,254],value:&[4,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_17,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"LPMRdZ_Tiny",mnemonic:"lpm",syntax:"lpm {rd}, Z",mask:&[15,254],value:&[4,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_18,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"LPMRdZPi",mnemonic:"lpm",syntax:"lpm {rd}, Z+",mask:&[15,254],value:&[5,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_17,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"LPMRdZPi_Tiny",mnemonic:"lpm",syntax:"lpm {rd}, Z+",mask:&[15,254],value:&[5,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_18,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"LSL",mnemonic:"lsl",syntax:"lsl {rd}",mask:&[0,252],value:&[0,12],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"LSL_Tiny",mnemonic:"lsl",syntax:"lsl {rd}",mask:&[0,252],value:&[0,12],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"LSRRd",mnemonic:"lsr",syntax:"lsr {rd}",mask:&[15,254],value:&[6,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"LSRRd_Tiny",mnemonic:"lsr",syntax:"lsr {rd}",mask:&[15,254],value:&[6,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"MOVRdRr",mnemonic:"mov",syntax:"mov {rd}, {rr}",mask:&[0,252],value:&[0,44],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"MOVRdRr_Tiny",mnemonic:"mov",syntax:"mov {rd}, {rr}",mask:&[0,252],value:&[0,44],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"MOVWRdRr",mnemonic:"movw",syntax:"movw {rd}, {rr}",mask:&[0,255],value:&[0,1],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_19,operands:OPERANDS_25,constraints:&[],},
Encoding{id:"MULRdRr",mnemonic:"mul",syntax:"mul {rd}, {rr}",mask:&[0,252],value:&[0,156],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_20,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"MULRdRr_Tiny",mnemonic:"mul",syntax:"mul {rd}, {rr}",mask:&[0,252],value:&[0,156],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_21,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"MULSRdRr",mnemonic:"muls",syntax:"muls {rd}, {rr}",mask:&[0,255],value:&[0,2],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_10,operands:OPERANDS_26,constraints:&[],},
Encoding{id:"MULSURdRr",mnemonic:"mulsu",syntax:"mulsu {rd}, {rr}",mask:&[136,255],value:&[0,3],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_10,operands:OPERANDS_17,constraints:&[],},
Encoding{id:"NEGRd",mnemonic:"neg",syntax:"neg {rd}",mask:&[15,254],value:&[1,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"NEGRd_Tiny",mnemonic:"neg",syntax:"neg {rd}",mask:&[15,254],value:&[1,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"NOP",mnemonic:"nop",syntax:"nop",mask:&[255,255],value:&[0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"ORIRdK",mnemonic:"ori",syntax:"ori {rd}, {k}",mask:&[0,240],value:&[0,96],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"ORRdRr",mnemonic:"or",syntax:"or {rd}, {rr}",mask:&[0,252],value:&[0,40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"ORRdRr_Tiny",mnemonic:"or",syntax:"or {rd}, {rr}",mask:&[0,252],value:&[0,40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"OUTARr",mnemonic:"out",syntax:"out {A}, {rr}",mask:&[0,248],value:&[0,184],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_27,constraints:&[],},
Encoding{id:"OUTARr_Tiny",mnemonic:"out",syntax:"out {A}, {rr}",mask:&[0,248],value:&[0,184],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_28,constraints:&[],},
Encoding{id:"POPRd",mnemonic:"pop",syntax:"pop {rd}",mask:&[15,254],value:&[15,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"POPRd_Tiny",mnemonic:"pop",syntax:"pop {rd}",mask:&[15,254],value:&[15,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_15,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"PUSHRr",mnemonic:"push",syntax:"push {rd}",mask:&[15,254],value:&[15,146],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"PUSHRr_Tiny",mnemonic:"push",syntax:"push {rd}",mask:&[15,254],value:&[15,146],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_15,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"RCALLk",mnemonic:"rcall",syntax:"rcall {k}",mask:&[0,240],value:&[0,208],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_29,constraints:&[],},
Encoding{id:"RET",mnemonic:"ret",syntax:"ret",mask:&[255,255],value:&[8,149],flow_control:"return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"RETI",mnemonic:"reti",syntax:"reti",mask:&[255,255],value:&[24,149],flow_control:"return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"RJMPk",mnemonic:"rjmp",syntax:"rjmp {k}",mask:&[0,240],value:&[0,192],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_30,constraints:&[],},
Encoding{id:"ROL",mnemonic:"rol",syntax:"rol {rd}",mask:&[0,252],value:&[0,28],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"ROL_Tiny",mnemonic:"rol",syntax:"rol {rd}",mask:&[0,252],value:&[0,28],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"RORRd",mnemonic:"ror",syntax:"ror {rd}",mask:&[15,254],value:&[7,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"RORRd_Tiny",mnemonic:"ror",syntax:"ror {rd}",mask:&[15,254],value:&[7,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"SBCIRdK",mnemonic:"sbci",syntax:"sbci {rd}, {k}",mask:&[0,240],value:&[0,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"SBCRdRr",mnemonic:"sbc",syntax:"sbc {rd}, {rr}",mask:&[0,252],value:&[0,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"SBCRdRr_Tiny",mnemonic:"sbc",syntax:"sbc {rd}, {rr}",mask:&[0,252],value:&[0,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"SBIAb",mnemonic:"sbi",syntax:"sbi {addr}, {b}",mask:&[0,255],value:&[0,154],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_12,constraints:&[],},
Encoding{id:"SBICAb",mnemonic:"sbic",syntax:"sbic {addr}, {b}",mask:&[0,255],value:&[0,153],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_12,constraints:&[],},
Encoding{id:"SBISAb",mnemonic:"sbis",syntax:"sbis {addr}, {b}",mask:&[0,255],value:&[0,155],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_12,constraints:&[],},
Encoding{id:"SBIWRdK",mnemonic:"sbiw",syntax:"sbiw {rd}, {k}",mask:&[0,255],value:&[0,151],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_2,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"SBRCRrB",mnemonic:"sbrc",syntax:"sbrc {rd}, {b}",mask:&[8,254],value:&[0,252],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"SBRCRrB_Tiny",mnemonic:"sbrc",syntax:"sbrc {rd}, {b}",mask:&[8,254],value:&[0,252],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"SBRSRrB",mnemonic:"sbrs",syntax:"sbrs {rd}, {b}",mask:&[8,254],value:&[0,254],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"SBRSRrB_Tiny",mnemonic:"sbrs",syntax:"sbrs {rd}, {b}",mask:&[8,254],value:&[0,254],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"SLEEP",mnemonic:"sleep",syntax:"sleep",mask:&[255,255],value:&[136,149],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"SPM",mnemonic:"spm",syntax:"spm",mask:&[255,255],value:&[232,149],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_22,operands:&[],constraints:&[],},
Encoding{id:"SPMZPi",mnemonic:"spm",syntax:"spm Z+",mask:&[255,255],value:&[248,149],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_23,operands:&[],constraints:&[],},
Encoding{id:"STDPtrQRr_Y",mnemonic:"std",syntax:"std Y+{memri}, {reg}",mask:&[8,210],value:&[8,130],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_31,constraints:&[],},
Encoding{id:"STDPtrQRr_Z",mnemonic:"std",syntax:"std Z+{memri}, {reg}",mask:&[8,210],value:&[0,130],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_31,constraints:&[],},
Encoding{id:"STPtrPdRr_X",mnemonic:"st",syntax:"st -X, {reg}",mask:&[15,254],value:&[14,146],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_21,constraints:&[],},
Encoding{id:"STPtrPdRr_X_Tiny",mnemonic:"st",syntax:"st -X, {reg}",mask:&[15,254],value:&[14,146],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_15,operands:OPERANDS_22,constraints:&[],},
Encoding{id:"STPtrPdRr_Y",mnemonic:"st",syntax:"st -Y, {reg}",mask:&[15,254],value:&[10,146],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_21,constraints:&[],},
Encoding{id:"STPtrPdRr_Y_Tiny",mnemonic:"st",syntax:"st -Y, {reg}",mask:&[15,254],value:&[10,146],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_15,operands:OPERANDS_22,constraints:&[],},
Encoding{id:"STPtrPdRr_Z",mnemonic:"st",syntax:"st -Z, {reg}",mask:&[15,254],value:&[2,146],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_21,constraints:&[],},
Encoding{id:"STPtrPdRr_Z_Tiny",mnemonic:"st",syntax:"st -Z, {reg}",mask:&[15,254],value:&[2,146],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_15,operands:OPERANDS_22,constraints:&[],},
Encoding{id:"STPtrPiRr_X",mnemonic:"st",syntax:"st X+, {reg}",mask:&[15,254],value:&[13,146],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_21,constraints:&[],},
Encoding{id:"STPtrPiRr_X_Tiny",mnemonic:"st",syntax:"st X+, {reg}",mask:&[15,254],value:&[13,146],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_15,operands:OPERANDS_22,constraints:&[],},
Encoding{id:"STPtrPiRr_Y",mnemonic:"st",syntax:"st Y+, {reg}",mask:&[15,254],value:&[9,146],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_21,constraints:&[],},
Encoding{id:"STPtrPiRr_Y_Tiny",mnemonic:"st",syntax:"st Y+, {reg}",mask:&[15,254],value:&[9,146],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_15,operands:OPERANDS_22,constraints:&[],},
Encoding{id:"STPtrPiRr_Z",mnemonic:"st",syntax:"st Z+, {reg}",mask:&[15,254],value:&[1,146],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_21,constraints:&[],},
Encoding{id:"STPtrPiRr_Z_Tiny",mnemonic:"st",syntax:"st Z+, {reg}",mask:&[15,254],value:&[1,146],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_15,operands:OPERANDS_22,constraints:&[],},
Encoding{id:"STPtrRr_X",mnemonic:"st",syntax:"st X, {reg}",mask:&[15,254],value:&[12,146],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_21,constraints:&[],},
Encoding{id:"STPtrRr_X_Tiny",mnemonic:"st",syntax:"st X, {reg}",mask:&[15,254],value:&[12,146],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_15,operands:OPERANDS_22,constraints:&[],},
Encoding{id:"STPtrRr_Y",mnemonic:"st",syntax:"st Y, {reg}",mask:&[15,254],value:&[8,130],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_21,constraints:&[],},
Encoding{id:"STPtrRr_Y_Tiny",mnemonic:"st",syntax:"st Y, {reg}",mask:&[15,254],value:&[8,130],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_15,operands:OPERANDS_22,constraints:&[],},
Encoding{id:"STPtrRr_Z",mnemonic:"st",syntax:"st Z, {reg}",mask:&[15,254],value:&[0,130],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_21,constraints:&[],},
Encoding{id:"STPtrRr_Z_Tiny",mnemonic:"st",syntax:"st Z, {reg}",mask:&[15,254],value:&[0,130],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_15,operands:OPERANDS_22,constraints:&[],},
Encoding{id:"STSKRr",mnemonic:"sts",syntax:"sts {k}, {rd}",mask:&[15,254,0,0],value:&[0,146,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_14,operands:OPERANDS_32,constraints:&[],},
Encoding{id:"STSKRrTiny",mnemonic:"sts",syntax:"sts {k}, {rd}",mask:&[0,248],value:&[0,168],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_15,operands:OPERANDS_33,constraints:&[],},
Encoding{id:"SUBIRdK",mnemonic:"subi",syntax:"subi {rd}, {k}",mask:&[0,240],value:&[0,80],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"SUBRdRr",mnemonic:"sub",syntax:"sub {rd}, {rr}",mask:&[0,252],value:&[0,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"SUBRdRr_Tiny",mnemonic:"sub",syntax:"sub {rd}, {rr}",mask:&[0,252],value:&[0,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"SWAPRd",mnemonic:"swap",syntax:"swap {rd}",mask:&[15,254],value:&[2,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"SWAPRd_Tiny",mnemonic:"swap",syntax:"swap {rd}",mask:&[15,254],value:&[2,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"WDR",mnemonic:"wdr",syntax:"wdr",mask:&[255,255],value:&[168,149],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"XCHZRd",mnemonic:"xch",syntax:"xch Z, {rd}",mask:&[15,254],value:&[4,146],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_12,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"XCHZRd_Tiny",mnemonic:"xch",syntax:"xch Z, {rd}",mask:&[15,254],value:&[4,146],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_13,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"anonymous_14844",mnemonic:"tst",syntax:"tst {rd}",mask:&[0,252],value:&[0,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"anonymous_14844_Tiny",mnemonic:"tst",syntax:"tst {rd}",mask:&[0,252],value:&[0,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_1,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"anonymous_14845",mnemonic:"sbr",syntax:"sbr {rd}, {k}",mask:&[0,240],value:&[0,96],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_3,constraints:&[],},
Encoding{id:"anonymous_14846",mnemonic:"brcs",syntax:"brcs {k}",mask:&[7,252],value:&[0,240],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_10,constraints:&[],},
Encoding{id:"anonymous_14847",mnemonic:"brcc",syntax:"brcc {k}",mask:&[7,252],value:&[0,244],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_10,constraints:&[],},
Encoding{id:"anonymous_14848",mnemonic:"brhs",syntax:"brhs {k}",mask:&[7,252],value:&[5,240],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_10,constraints:&[],},
Encoding{id:"anonymous_14849",mnemonic:"brhc",syntax:"brhc {k}",mask:&[7,252],value:&[5,244],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_10,constraints:&[],},
Encoding{id:"anonymous_14850",mnemonic:"brts",syntax:"brts {k}",mask:&[7,252],value:&[6,240],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_10,constraints:&[],},
Encoding{id:"anonymous_14851",mnemonic:"brtc",syntax:"brtc {k}",mask:&[7,252],value:&[6,244],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_10,constraints:&[],},
Encoding{id:"anonymous_14852",mnemonic:"brvs",syntax:"brvs {k}",mask:&[7,252],value:&[3,240],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_10,constraints:&[],},
Encoding{id:"anonymous_14853",mnemonic:"brvc",syntax:"brvc {k}",mask:&[7,252],value:&[3,244],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_10,constraints:&[],},
Encoding{id:"anonymous_14854",mnemonic:"brie",syntax:"brie {k}",mask:&[7,252],value:&[7,240],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_10,constraints:&[],},
Encoding{id:"anonymous_14855",mnemonic:"brid",syntax:"brid {k}",mask:&[7,252],value:&[7,244],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_10,constraints:&[],},
Encoding{id:"anonymous_14856",mnemonic:"ser",syntax:"ser {rd}",mask:&[15,255],value:&[15,239],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:OPERANDS_34,constraints:&[],},
Encoding{id:"anonymous_14857",mnemonic:"sec",syntax:"sec",mask:&[255,255],value:&[8,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"anonymous_14858",mnemonic:"clc",syntax:"clc",mask:&[255,255],value:&[136,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"anonymous_14859",mnemonic:"sez",syntax:"sez",mask:&[255,255],value:&[24,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"anonymous_14860",mnemonic:"clz",syntax:"clz",mask:&[255,255],value:&[152,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"anonymous_14861",mnemonic:"sen",syntax:"sen",mask:&[255,255],value:&[40,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"anonymous_14862",mnemonic:"cln",syntax:"cln",mask:&[255,255],value:&[168,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"anonymous_14863",mnemonic:"sev",syntax:"sev",mask:&[255,255],value:&[56,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"anonymous_14864",mnemonic:"clv",syntax:"clv",mask:&[255,255],value:&[184,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"anonymous_14865",mnemonic:"ses",syntax:"ses",mask:&[255,255],value:&[72,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"anonymous_14866",mnemonic:"cls",syntax:"cls",mask:&[255,255],value:&[200,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"anonymous_14867",mnemonic:"seh",syntax:"seh",mask:&[255,255],value:&[88,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"anonymous_14868",mnemonic:"clh",syntax:"clh",mask:&[255,255],value:&[216,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"anonymous_14869",mnemonic:"set",syntax:"set",mask:&[255,255],value:&[104,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"anonymous_14870",mnemonic:"clt",syntax:"clt",mask:&[255,255],value:&[232,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"anonymous_14871",mnemonic:"sei",syntax:"sei",mask:&[255,255],value:&[120,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
Encoding{id:"anonymous_14872",mnemonic:"cli",syntax:"cli",mask:&[255,255],value:&[248,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:&[],operands:&[],constraints:&[],},
];
pub const MAX_OPERANDS: usize = 2;
static ENCODING_IDS: &[(&str,usize)] = &[
("ADCRdRr",0),
("ADCRdRr_Tiny",1),
("ADDRdRr",2),
("ADDRdRr_Tiny",3),
("ADIWRdK",4),
("ANDIRdK",5),
("ANDRdRr",6),
("ANDRdRr_Tiny",7),
("ASRRd",8),
("ASRRd_Tiny",9),
("BCLRs",10),
("BLD",11),
("BLD_Tiny",12),
("BRBCsk",13),
("BRBSsk",14),
("BREAK",15),
("BREQk",16),
("BRGEk",17),
("BRLOk",18),
("BRLTk",19),
("BRMIk",20),
("BRNEk",21),
("BRPLk",22),
("BRSHk",23),
("BSETs",24),
("BST",25),
("BST_Tiny",26),
("CALLk",27),
("CBIAb",28),
("CBR",29),
("CLR",30),
("CLR_Tiny",31),
("COMRd",32),
("COMRd_Tiny",33),
("CPCRdRr",34),
("CPCRdRr_Tiny",35),
("CPIRdK",36),
("CPRdRr",37),
("CPRdRr_Tiny",38),
("CPSE",39),
("CPSE_Tiny",40),
("DECRd",41),
("DECRd_Tiny",42),
("DESK",43),
("EICALL",44),
("EIJMP",45),
("ELPM",46),
("ELPMRdZ",47),
("ELPMRdZPi",49),
("ELPMRdZPi_Tiny",50),
("ELPMRdZ_Tiny",48),
("EORRdRr",51),
("EORRdRr_Tiny",52),
("FMUL",53),
("FMULS",54),
("FMULSU",55),
("ICALL",56),
("IJMP",57),
("INCRd",58),
("INCRd_Tiny",59),
("INRdA",60),
("INRdA_Tiny",61),
("JMPk",62),
("LACZRd",63),
("LACZRd_Tiny",64),
("LASZRd",65),
("LASZRd_Tiny",66),
("LATZRd",67),
("LATZRd_Tiny",68),
("LDDRdPtrQ_Y",69),
("LDDRdPtrQ_Z",70),
("LDIRdK",71),
("LDRdPtrPd_X",72),
("LDRdPtrPd_X_Tiny",73),
("LDRdPtrPd_Y",74),
("LDRdPtrPd_Y_Tiny",75),
("LDRdPtrPd_Z",76),
("LDRdPtrPd_Z_Tiny",77),
("LDRdPtrPi_X",78),
("LDRdPtrPi_X_Tiny",79),
("LDRdPtrPi_Y",80),
("LDRdPtrPi_Y_Tiny",81),
("LDRdPtrPi_Z",82),
("LDRdPtrPi_Z_Tiny",83),
("LDRdPtr_X",84),
("LDRdPtr_X_Tiny",85),
("LDRdPtr_Y",86),
("LDRdPtr_Y_Tiny",87),
("LDRdPtr_Z",88),
("LDRdPtr_Z_Tiny",89),
("LDSRdK",90),
("LDSRdKTiny",91),
("LPM",92),
("LPMRdZ",93),
("LPMRdZPi",95),
("LPMRdZPi_Tiny",96),
("LPMRdZ_Tiny",94),
("LSL",97),
("LSL_Tiny",98),
("LSRRd",99),
("LSRRd_Tiny",100),
("MOVRdRr",101),
("MOVRdRr_Tiny",102),
("MOVWRdRr",103),
("MULRdRr",104),
("MULRdRr_Tiny",105),
("MULSRdRr",106),
("MULSURdRr",107),
("NEGRd",108),
("NEGRd_Tiny",109),
("NOP",110),
("ORIRdK",111),
("ORRdRr",112),
("ORRdRr_Tiny",113),
("OUTARr",114),
("OUTARr_Tiny",115),
("POPRd",116),
("POPRd_Tiny",117),
("PUSHRr",118),
("PUSHRr_Tiny",119),
("RCALLk",120),
("RET",121),
("RETI",122),
("RJMPk",123),
("ROL",124),
("ROL_Tiny",125),
("RORRd",126),
("RORRd_Tiny",127),
("SBCIRdK",128),
("SBCRdRr",129),
("SBCRdRr_Tiny",130),
("SBIAb",131),
("SBICAb",132),
("SBISAb",133),
("SBIWRdK",134),
("SBRCRrB",135),
("SBRCRrB_Tiny",136),
("SBRSRrB",137),
("SBRSRrB_Tiny",138),
("SLEEP",139),
("SPM",140),
("SPMZPi",141),
("STDPtrQRr_Y",142),
("STDPtrQRr_Z",143),
("STPtrPdRr_X",144),
("STPtrPdRr_X_Tiny",145),
("STPtrPdRr_Y",146),
("STPtrPdRr_Y_Tiny",147),
("STPtrPdRr_Z",148),
("STPtrPdRr_Z_Tiny",149),
("STPtrPiRr_X",150),
("STPtrPiRr_X_Tiny",151),
("STPtrPiRr_Y",152),
("STPtrPiRr_Y_Tiny",153),
("STPtrPiRr_Z",154),
("STPtrPiRr_Z_Tiny",155),
("STPtrRr_X",156),
("STPtrRr_X_Tiny",157),
("STPtrRr_Y",158),
("STPtrRr_Y_Tiny",159),
("STPtrRr_Z",160),
("STPtrRr_Z_Tiny",161),
("STSKRr",162),
("STSKRrTiny",163),
("SUBIRdK",164),
("SUBRdRr",165),
("SUBRdRr_Tiny",166),
("SWAPRd",167),
("SWAPRd_Tiny",168),
("WDR",169),
("XCHZRd",170),
("XCHZRd_Tiny",171),
("anonymous_14844",172),
("anonymous_14844_Tiny",173),
("anonymous_14845",174),
("anonymous_14846",175),
("anonymous_14847",176),
("anonymous_14848",177),
("anonymous_14849",178),
("anonymous_14850",179),
("anonymous_14851",180),
("anonymous_14852",181),
("anonymous_14853",182),
("anonymous_14854",183),
("anonymous_14855",184),
("anonymous_14856",185),
("anonymous_14857",186),
("anonymous_14858",187),
("anonymous_14859",188),
("anonymous_14860",189),
("anonymous_14861",190),
("anonymous_14862",191),
("anonymous_14863",192),
("anonymous_14864",193),
("anonymous_14865",194),
("anonymous_14866",195),
("anonymous_14867",196),
("anonymous_14868",197),
("anonymous_14869",198),
("anonymous_14870",199),
("anonymous_14871",200),
("anonymous_14872",201),
];
pub static UNSUPPORTED: &[(&str,&str)] = &[
];
pub const DISPATCH_BYTE: usize = 1;
static ENCODING_FAULTS: &[EncodingFaultPattern] = &[
];
// (instruction bit, zero child/start, one child/count); u32::MAX marks a leaf.
static DECODE_TREE:&[(u32,u32,u32)]=&[
(10,1,80),
(9,2,43),
(13,3,31),
(3,4,18),
(15,5,8),
(12,6,7),
(4294967295,0,5),
(4294967295,5,5),
(2,9,12),
(12,10,11),
(4294967295,10,4),
(4294967295,14,8),
(0,13,16),
(12,14,15),
(4294967295,22,2),
(4294967295,24,7),
(12,14,17),
(4294967295,31,7),
(15,19,21),
(12,20,7),
(4294967295,38,4),
(0,22,27),
(12,23,24),
(4294967295,42,4),
(11,25,26),
(4294967295,46,7),
(4294967295,53,3),
(12,28,29),
(4294967295,56,2),
(11,30,26),
(4294967295,58,7),
(14,32,35),
(15,33,34),
(4294967295,65,7),
(4294967295,72,8),
(0,36,41),
(12,37,38),
(4294967295,80,2),
(11,39,40),
(4294967295,82,7),
(4294967295,89,3),
(12,37,42),
(4294967295,92,8),
(13,44,71),
(3,45,58),
(15,46,48),
(12,47,7),
(4294967295,100,6),
(2,49,52),
(12,50,51),
(4294967295,106,4),
(4294967295,110,8),
(0,53,56),
(12,54,55),
(4294967295,118,2),
(4294967295,120,7),
(12,54,57),
(4294967295,127,7),
(15,59,61),
(12,60,7),
(4294967295,134,6),
(0,62,67),
(12,63,64),
(4294967295,140,4),
(11,65,66),
(4294967295,144,7),
(4294967295,151,3),
(12,68,69),
(4294967295,154,2),
(11,70,66),
(4294967295,156,7),
(14,72,74),
(15,33,73),
(4294967295,163,8),
(0,75,78),
(12,37,76),
(11,39,77),
(4294967295,171,3),
(12,37,79),
(4294967295,174,8),
(13,81,143),
(3,82,101),
(15,83,86),
(12,84,85),
(4294967295,182,7),
(4294967295,189,7),
(0,87,94),
(12,88,89),
(4294967295,196,3),
(11,90,93),
(9,91,92),
(4294967295,199,7),
(4294967295,206,3),
(4294967295,209,3),
(1,95,98),
(12,88,96),
(11,97,93),
(4294967295,212,7),
(12,88,99),
(11,100,93),
(4294967295,219,7),
(7,102,124),
(15,83,103),
(4,104,116),
(1,105,113),
(12,106,107),
(4294967295,226,3),
(8,108,112),
(11,109,93),
(5,110,111),
(4294967295,229,7),
(4294967295,236,6),
(4294967295,242,7),
(12,106,114),
(11,115,93),
(4294967295,249,7),
(1,117,113),
(12,106,118),
(8,119,123),
(11,120,93),
(5,121,122),
(4294967295,256,7),
(4294967295,263,6),
(4294967295,269,7),
(15,83,125),
(8,126,136),
(1,127,134),
(4,128,131),
(12,106,129),
(11,130,93),
(4294967295,276,8),
(12,106,132),
(11,133,93),
(4294967295,284,8),
(12,106,135),
(4294967295,292,8),
(12,106,137),
(1,138,142),
(4,139,141),
(11,140,93),
(4294967295,300,7),
(4294967295,307,8),
(4294967295,315,7),
(14,144,149),
(15,145,146),
(4294967295,322,7),
(12,147,148),
(4294967295,329,6),
(4294967295,335,4),
(11,150,154),
(0,151,153),
(12,37,152),
(4294967295,339,7),
(4294967295,346,8),
(4294967295,354,7),
];
static DECODE_CANDIDATES:&[u32]=&[110,103,129,130,128,39,40,165,166,164,88,89,70,123,76,77,82,83,90,28,132,120,70,123,47,48,93,94,28,132,120,49,50,95,96,28,132,120,103,129,130,128,86,87,69,123,72,73,74,75,84,85,120,28,132,120,69,123,78,79,80,81,116,117,120,6,7,112,113,172,173,36,60,61,69,70,91,114,115,163,71,111,18,19,20,175,179,14,5,11,12,5,16,177,181,183,11,12,14,5,54,107,106,129,130,128,160,161,143,123,148,149,154,155,162,131,133,120,143,123,63,64,170,171,131,133,120,65,66,67,68,131,133,120,53,55,106,129,130,128,158,159,142,123,144,145,146,147,156,157,120,131,133,120,142,123,118,119,150,151,152,153,120,60,61,91,114,115,142,143,163,25,26,5,16,177,181,183,25,26,14,5,2,3,34,35,97,98,128,0,1,37,38,124,125,164,70,143,123,32,33,99,100,167,168,120,4,134,120,104,105,120,8,9,108,109,4,134,120,58,59,126,127,4,134,120,69,142,123,57,186,194,24,62,4,120,190,198,24,62,4,120,56,121,62,134,104,105,120,43,41,42,27,4,134,120,45,188,196,24,62,4,120,192,200,24,62,4,120,44,122,62,134,104,105,120,187,191,195,199,10,62,4,120,189,193,197,201,10,62,4,120,43,41,42,27,4,104,105,120,92,139,140,169,62,134,120,15,46,141,62,134,104,105,120,41,42,27,134,104,105,120,30,31,51,52,101,102,36,69,70,91,142,143,163,60,61,114,115,17,22,23,176,180,13,5,21,178,182,184,13,5,71,111,135,136,137,138,5,71,111,];
static DECODE_ORDER:&[u32]=&[15,44,45,46,56,57,92,110,121,122,139,140,141,169,186,187,188,189,190,191,192,193,194,195,196,197,198,199,200,201,10,24,43,8,9,32,33,41,42,47,48,49,50,58,59,63,64,65,66,67,68,72,73,74,75,76,77,78,79,80,81,82,83,84,85,86,87,88,89,90,93,94,95,96,99,100,108,109,116,117,118,119,126,127,144,145,146,147,148,149,150,151,152,153,154,155,156,157,158,159,160,161,162,167,168,170,171,27,53,54,55,62,107,16,17,18,19,20,21,22,23,175,176,177,178,179,180,181,182,183,184,4,11,12,25,26,28,103,106,131,132,133,134,135,136,137,138,0,1,2,3,6,7,13,14,30,31,34,35,37,38,39,40,51,52,97,98,101,102,104,105,112,113,124,125,129,130,165,166,172,173,60,61,69,70,91,114,115,142,143,163,5,36,71,111,120,123,128,164,];
static ASSEMBLY_LITERALS:&[u64]=&[];
const MAX_INSTRUCTION_BYTES:usize=4;
const MAX_SYNTAX_OPERANDS:usize=2;
struct Syntax{pattern:&'static[u8],display:&'static str,parts:&'static[(u32,u32)]}
static SYNTAXES:&[Syntax]=&[
Syntax{pattern:b"adc\xff\x00,\xff\x01",display:"adc {rd}, {rr}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"add\xff\x00,\xff\x01",display:"add {rd}, {rr}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"adiw\xff\x00,\xff\x01",display:"adiw {rd}, {k}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"andi\xff\x00,\xff\x01",display:"andi {rd}, {k}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"and\xff\x00,\xff\x01",display:"and {rd}, {rr}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"asr\xff\x00",display:"asr {rd}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"bclr\xff\x00",display:"bclr {s}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"bld\xff\x00,\xff\x01",display:"bld {rd}, {b}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"brbc\xff\x00,\xff\x01",display:"brbc {s}, {k}",parts:&[(0,5),(0,u32::MAX),(8,10),(1,u32::MAX),]},
Syntax{pattern:b"brbs\xff\x00,\xff\x01",display:"brbs {s}, {k}",parts:&[(0,5),(0,u32::MAX),(8,10),(1,u32::MAX),]},
Syntax{pattern:b"break",display:"break",parts:&[(0,5),]},
Syntax{pattern:b"breq\xff\x00",display:"breq {k}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"brge\xff\x00",display:"brge {k}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"brlo\xff\x00",display:"brlo {k}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"brlt\xff\x00",display:"brlt {k}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"brmi\xff\x00",display:"brmi {k}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"brne\xff\x00",display:"brne {k}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"brpl\xff\x00",display:"brpl {k}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"brsh\xff\x00",display:"brsh {k}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"bset\xff\x00",display:"bset {s}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"bst\xff\x00,\xff\x01",display:"bst {rd}, {b}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"call\xff\x00",display:"call {k}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"cbi\xff\x00,\xff\x01",display:"cbi {addr}, {b}",parts:&[(0,4),(0,u32::MAX),(10,12),(1,u32::MAX),]},
Syntax{pattern:b"cbr\xff\x00,\xff\x01",display:"cbr {rd}, {k}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"clr\xff\x00",display:"clr {rd}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"com\xff\x00",display:"com {rd}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"cpc\xff\x00,\xff\x01",display:"cpc {rd}, {rr}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"cpi\xff\x00,\xff\x01",display:"cpi {rd}, {k}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"cp\xff\x00,\xff\x01",display:"cp {rd}, {rr}",parts:&[(0,3),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"cpse\xff\x00,\xff\x01",display:"cpse {rd}, {rr}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"dec\xff\x00",display:"dec {rd}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"des\xff\x00",display:"des {k}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"eicall",display:"eicall",parts:&[(0,6),]},
Syntax{pattern:b"eijmp",display:"eijmp",parts:&[(0,5),]},
Syntax{pattern:b"elpm",display:"elpm",parts:&[(0,4),]},
Syntax{pattern:b"elpm\xff\x00,z",display:"elpm {rd}, Z",parts:&[(0,5),(0,u32::MAX),(9,12),]},
Syntax{pattern:b"elpm\xff\x00,z+",display:"elpm {rd}, Z+",parts:&[(0,5),(0,u32::MAX),(9,13),]},
Syntax{pattern:b"eor\xff\x00,\xff\x01",display:"eor {rd}, {rr}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"fmul\xff\x00,\xff\x01",display:"fmul {rd}, {rr}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"fmuls\xff\x00,\xff\x01",display:"fmuls {rd}, {rr}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"fmulsu\xff\x00,\xff\x01",display:"fmulsu {rd}, {rr}",parts:&[(0,7),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"icall",display:"icall",parts:&[(0,5),]},
Syntax{pattern:b"ijmp",display:"ijmp",parts:&[(0,4),]},
Syntax{pattern:b"inc\xff\x00",display:"inc {rd}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"in\xff\x00,\xff\x01",display:"in {rd}, {A}",parts:&[(0,3),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"jmp\xff\x00",display:"jmp {k}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"lacz,\xff\x00",display:"lac Z, {rd}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"lasz,\xff\x00",display:"las Z, {rd}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"latz,\xff\x00",display:"lat Z, {rd}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"ldd\xff\x00,y+\xff\x01",display:"ldd {reg}, Y+{memri}",parts:&[(0,4),(0,u32::MAX),(9,13),(1,u32::MAX),]},
Syntax{pattern:b"ldd\xff\x00,z+\xff\x01",display:"ldd {reg}, Z+{memri}",parts:&[(0,4),(0,u32::MAX),(9,13),(1,u32::MAX),]},
Syntax{pattern:b"ldi\xff\x00,\xff\x01",display:"ldi {rd}, {k}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"ld\xff\x00,-x",display:"ld {reg}, -X",parts:&[(0,3),(0,u32::MAX),(8,12),]},
Syntax{pattern:b"ld\xff\x00,-y",display:"ld {reg}, -Y",parts:&[(0,3),(0,u32::MAX),(8,12),]},
Syntax{pattern:b"ld\xff\x00,-z",display:"ld {reg}, -Z",parts:&[(0,3),(0,u32::MAX),(8,12),]},
Syntax{pattern:b"ld\xff\x00,x+",display:"ld {reg}, X+",parts:&[(0,3),(0,u32::MAX),(8,12),]},
Syntax{pattern:b"ld\xff\x00,y+",display:"ld {reg}, Y+",parts:&[(0,3),(0,u32::MAX),(8,12),]},
Syntax{pattern:b"ld\xff\x00,z+",display:"ld {reg}, Z+",parts:&[(0,3),(0,u32::MAX),(8,12),]},
Syntax{pattern:b"ld\xff\x00,x",display:"ld {reg}, X",parts:&[(0,3),(0,u32::MAX),(8,11),]},
Syntax{pattern:b"ld\xff\x00,y",display:"ld {reg}, Y",parts:&[(0,3),(0,u32::MAX),(8,11),]},
Syntax{pattern:b"ld\xff\x00,z",display:"ld {reg}, Z",parts:&[(0,3),(0,u32::MAX),(8,11),]},
Syntax{pattern:b"lds\xff\x00,\xff\x01",display:"lds {rd}, {k}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"lpm",display:"lpm",parts:&[(0,3),]},
Syntax{pattern:b"lpm\xff\x00,z",display:"lpm {rd}, Z",parts:&[(0,4),(0,u32::MAX),(8,11),]},
Syntax{pattern:b"lpm\xff\x00,z+",display:"lpm {rd}, Z+",parts:&[(0,4),(0,u32::MAX),(8,12),]},
Syntax{pattern:b"lsl\xff\x00",display:"lsl {rd}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"lsr\xff\x00",display:"lsr {rd}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"mov\xff\x00,\xff\x01",display:"mov {rd}, {rr}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"movw\xff\x00,\xff\x01",display:"movw {rd}, {rr}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"mul\xff\x00,\xff\x01",display:"mul {rd}, {rr}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"muls\xff\x00,\xff\x01",display:"muls {rd}, {rr}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"mulsu\xff\x00,\xff\x01",display:"mulsu {rd}, {rr}",parts:&[(0,6),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"neg\xff\x00",display:"neg {rd}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"nop",display:"nop",parts:&[(0,3),]},
Syntax{pattern:b"ori\xff\x00,\xff\x01",display:"ori {rd}, {k}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"or\xff\x00,\xff\x01",display:"or {rd}, {rr}",parts:&[(0,3),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"out\xff\x00,\xff\x01",display:"out {A}, {rr}",parts:&[(0,4),(0,u32::MAX),(7,9),(1,u32::MAX),]},
Syntax{pattern:b"pop\xff\x00",display:"pop {rd}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"push\xff\x00",display:"push {rd}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"rcall\xff\x00",display:"rcall {k}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"ret",display:"ret",parts:&[(0,3),]},
Syntax{pattern:b"reti",display:"reti",parts:&[(0,4),]},
Syntax{pattern:b"rjmp\xff\x00",display:"rjmp {k}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"rol\xff\x00",display:"rol {rd}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"ror\xff\x00",display:"ror {rd}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"sbci\xff\x00,\xff\x01",display:"sbci {rd}, {k}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"sbc\xff\x00,\xff\x01",display:"sbc {rd}, {rr}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"sbi\xff\x00,\xff\x01",display:"sbi {addr}, {b}",parts:&[(0,4),(0,u32::MAX),(10,12),(1,u32::MAX),]},
Syntax{pattern:b"sbic\xff\x00,\xff\x01",display:"sbic {addr}, {b}",parts:&[(0,5),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"sbis\xff\x00,\xff\x01",display:"sbis {addr}, {b}",parts:&[(0,5),(0,u32::MAX),(11,13),(1,u32::MAX),]},
Syntax{pattern:b"sbiw\xff\x00,\xff\x01",display:"sbiw {rd}, {k}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"sbrc\xff\x00,\xff\x01",display:"sbrc {rd}, {b}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"sbrs\xff\x00,\xff\x01",display:"sbrs {rd}, {b}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"sleep",display:"sleep",parts:&[(0,5),]},
Syntax{pattern:b"spm",display:"spm",parts:&[(0,3),]},
Syntax{pattern:b"spmz+",display:"spm Z+",parts:&[(0,6),]},
Syntax{pattern:b"stdy+\xff\x00,\xff\x01",display:"std Y+{memri}, {reg}",parts:&[(0,6),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"stdz+\xff\x00,\xff\x01",display:"std Z+{memri}, {reg}",parts:&[(0,6),(0,u32::MAX),(13,15),(1,u32::MAX),]},
Syntax{pattern:b"st-x,\xff\x00",display:"st -X, {reg}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"st-y,\xff\x00",display:"st -Y, {reg}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"st-z,\xff\x00",display:"st -Z, {reg}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"stx+,\xff\x00",display:"st X+, {reg}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"sty+,\xff\x00",display:"st Y+, {reg}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"stz+,\xff\x00",display:"st Z+, {reg}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"stx,\xff\x00",display:"st X, {reg}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"sty,\xff\x00",display:"st Y, {reg}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"stz,\xff\x00",display:"st Z, {reg}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"sts\xff\x00,\xff\x01",display:"sts {k}, {rd}",parts:&[(0,4),(0,u32::MAX),(7,9),(1,u32::MAX),]},
Syntax{pattern:b"subi\xff\x00,\xff\x01",display:"subi {rd}, {k}",parts:&[(0,5),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"sub\xff\x00,\xff\x01",display:"sub {rd}, {rr}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"swap\xff\x00",display:"swap {rd}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"wdr",display:"wdr",parts:&[(0,3),]},
Syntax{pattern:b"xchz,\xff\x00",display:"xch Z, {rd}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"tst\xff\x00",display:"tst {rd}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"sbr\xff\x00,\xff\x01",display:"sbr {rd}, {k}",parts:&[(0,4),(0,u32::MAX-1),(1,u32::MAX),]},
Syntax{pattern:b"brcs\xff\x00",display:"brcs {k}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"brcc\xff\x00",display:"brcc {k}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"brhs\xff\x00",display:"brhs {k}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"brhc\xff\x00",display:"brhc {k}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"brts\xff\x00",display:"brts {k}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"brtc\xff\x00",display:"brtc {k}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"brvs\xff\x00",display:"brvs {k}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"brvc\xff\x00",display:"brvc {k}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"brie\xff\x00",display:"brie {k}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"brid\xff\x00",display:"brid {k}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"ser\xff\x00",display:"ser {rd}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"sec",display:"sec",parts:&[(0,3),]},
Syntax{pattern:b"clc",display:"clc",parts:&[(0,3),]},
Syntax{pattern:b"sez",display:"sez",parts:&[(0,3),]},
Syntax{pattern:b"clz",display:"clz",parts:&[(0,3),]},
Syntax{pattern:b"sen",display:"sen",parts:&[(0,3),]},
Syntax{pattern:b"cln",display:"cln",parts:&[(0,3),]},
Syntax{pattern:b"sev",display:"sev",parts:&[(0,3),]},
Syntax{pattern:b"clv",display:"clv",parts:&[(0,3),]},
Syntax{pattern:b"ses",display:"ses",parts:&[(0,3),]},
Syntax{pattern:b"cls",display:"cls",parts:&[(0,3),]},
Syntax{pattern:b"seh",display:"seh",parts:&[(0,3),]},
Syntax{pattern:b"clh",display:"clh",parts:&[(0,3),]},
Syntax{pattern:b"set",display:"set",parts:&[(0,3),]},
Syntax{pattern:b"clt",display:"clt",parts:&[(0,3),]},
Syntax{pattern:b"sei",display:"sei",parts:&[(0,3),]},
Syntax{pattern:b"cli",display:"cli",parts:&[(0,3),]},
];
static SYNTAX_INDEX:&[u32]=&[0,0,1,1,2,3,4,4,5,5,6,7,7,8,9,10,11,12,13,14,15,16,17,18,19,20,20,21,22,23,24,24,25,25,26,26,27,28,28,29,29,30,30,31,32,33,34,35,35,36,36,37,37,38,39,40,41,42,43,43,44,44,45,46,46,47,47,48,48,49,50,51,52,52,53,53,54,54,55,55,56,56,57,57,58,58,59,59,60,60,61,61,62,63,63,64,64,65,65,66,66,67,67,68,69,69,70,71,72,72,73,74,75,75,76,76,77,77,78,78,79,80,81,82,83,83,84,84,85,86,86,87,88,89,90,91,91,92,92,93,94,95,96,97,98,98,99,99,100,100,101,101,102,102,103,103,104,104,105,105,106,106,107,107,108,109,109,110,110,111,112,112,113,113,114,115,116,117,118,119,120,121,122,123,124,125,126,127,128,129,130,131,132,133,134,135,136,137,138,139,140,141,];
static MNEMONICS: &[(&str,&[u32],&[u32])] = &[
("adc",&[0,1,],&[]),
("add",&[2,3,],&[]),
("adiw",&[4,],&[]),
("and",&[6,7,],&[]),
("andi",&[5,],&[]),
("asr",&[8,9,],&[]),
("bclr",&[10,],&[]),
("bld",&[11,12,],&[]),
("brbc",&[13,],&[]),
("brbs",&[14,],&[]),
("brcc",&[176,],&[]),
("brcs",&[175,],&[]),
("break",&[15,],&[]),
("breq",&[16,],&[]),
("brge",&[17,],&[]),
("brhc",&[178,],&[]),
("brhs",&[177,],&[]),
("brid",&[184,],&[]),
("brie",&[183,],&[]),
("brlo",&[18,],&[]),
("brlt",&[19,],&[]),
("brmi",&[20,],&[]),
("brne",&[21,],&[]),
("brpl",&[22,],&[]),
("brsh",&[23,],&[]),
("brtc",&[180,],&[]),
("brts",&[179,],&[]),
("brvc",&[182,],&[]),
("brvs",&[181,],&[]),
("bset",&[24,],&[]),
("bst",&[25,26,],&[]),
("call",&[27,],&[]),
("cbi",&[28,],&[]),
("cbr",&[29,],&[]),
("clc",&[187,],&[]),
("clh",&[197,],&[]),
("cli",&[201,],&[]),
("cln",&[191,],&[]),
("clr",&[30,31,],&[]),
("cls",&[195,],&[]),
("clt",&[199,],&[]),
("clv",&[193,],&[]),
("clz",&[189,],&[]),
("com",&[32,33,],&[]),
("cp",&[37,38,],&[]),
("cpc",&[34,35,],&[]),
("cpi",&[36,],&[]),
("cpse",&[39,40,],&[]),
("dec",&[41,42,],&[]),
("des",&[43,],&[]),
("eicall",&[44,],&[]),
("eijmp",&[45,],&[]),
("elpm",&[46,47,48,49,50,],&[]),
("eor",&[51,52,],&[]),
("fmul",&[53,],&[]),
("fmuls",&[54,],&[]),
("fmulsu",&[55,],&[]),
("icall",&[56,],&[]),
("ijmp",&[57,],&[]),
("in",&[60,61,],&[]),
("inc",&[58,59,],&[]),
("jmp",&[62,],&[]),
("lac",&[63,64,],&[]),
("las",&[65,66,],&[]),
("lat",&[67,68,],&[]),
("ld",&[72,73,74,75,76,77,78,79,80,81,82,83,84,85,86,87,88,89,],&[]),
("ldd",&[69,70,],&[]),
("ldi",&[71,],&[]),
("lds",&[90,91,],&[91,90,]),
("lpm",&[92,93,94,95,96,],&[]),
("lsl",&[97,98,],&[]),
("lsr",&[99,100,],&[]),
("mov",&[101,102,],&[]),
("movw",&[103,],&[]),
("mul",&[104,105,],&[]),
("muls",&[106,],&[]),
("mulsu",&[107,],&[]),
("neg",&[108,109,],&[]),
("nop",&[110,],&[]),
("or",&[112,113,],&[]),
("ori",&[111,],&[]),
("out",&[114,115,],&[]),
("pop",&[116,117,],&[]),
("push",&[118,119,],&[]),
("rcall",&[120,],&[]),
("ret",&[121,],&[]),
("reti",&[122,],&[]),
("rjmp",&[123,],&[]),
("rol",&[124,125,],&[]),
("ror",&[126,127,],&[]),
("sbc",&[129,130,],&[]),
("sbci",&[128,],&[]),
("sbi",&[131,],&[]),
("sbic",&[132,],&[]),
("sbis",&[133,],&[]),
("sbiw",&[134,],&[]),
("sbr",&[174,],&[]),
("sbrc",&[135,136,],&[]),
("sbrs",&[137,138,],&[]),
("sec",&[186,],&[]),
("seh",&[196,],&[]),
("sei",&[200,],&[]),
("sen",&[190,],&[]),
("ser",&[185,],&[]),
("ses",&[194,],&[]),
("set",&[198,],&[]),
("sev",&[192,],&[]),
("sez",&[188,],&[]),
("sleep",&[139,],&[]),
("spm",&[140,141,],&[]),
("st",&[144,145,146,147,148,149,150,151,152,153,154,155,156,157,158,159,160,161,],&[]),
("std",&[142,143,],&[]),
("sts",&[162,163,],&[163,162,]),
("sub",&[165,166,],&[]),
("subi",&[164,],&[]),
("swap",&[167,168,],&[]),
("tst",&[172,173,],&[]),
("wdr",&[169,],&[]),
("xch",&[170,171,],&[]),
];
static DYNAMIC_MNEMONICS:&[u32]=&[];
static DYNAMIC_MNEMONICS_SHORTEST:&[u32]=&[];
pub static FEATURE_SETS: &[(&str,&[&str])] = &[
("at43usb320",&["HasADDSUBIW","HasELPM","HasIJMPCALL","HasJMPCALL","HasLPM","HasNonTinyEncoding","HasSRAM",]),
("at43usb355",&["HasADDSUBIW","HasIJMPCALL","HasJMPCALL","HasLPM","HasNonTinyEncoding","HasSRAM",]),
("at76c711",&["HasADDSUBIW","HasIJMPCALL","HasJMPCALL","HasLPM","HasNonTinyEncoding","HasSRAM",]),
("at86rf401",&["HasADDSUBIW","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM",]),
("at90c8534",&["HasADDSUBIW","HasIJMPCALL","HasLPM","HasNonTinyEncoding","HasSRAM",]),
("at90can128",&["HasADDSUBIW","HasBREAK","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("at90can32",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("at90can64",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("at90pwm1",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("at90pwm161",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("at90pwm2",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("at90pwm216",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("at90pwm2b",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("at90pwm3",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("at90pwm316",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("at90pwm3b",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("at90pwm81",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("at90s1200",&["HasNonTinyEncoding",]),
("at90s2313",&["HasADDSUBIW","HasIJMPCALL","HasLPM","HasNonTinyEncoding","HasSRAM",]),
("at90s2323",&["HasADDSUBIW","HasIJMPCALL","HasLPM","HasNonTinyEncoding","HasSRAM",]),
("at90s2333",&["HasADDSUBIW","HasIJMPCALL","HasLPM","HasNonTinyEncoding","HasSRAM",]),
("at90s2343",&["HasADDSUBIW","HasIJMPCALL","HasLPM","HasNonTinyEncoding","HasSRAM",]),
("at90s4414",&["HasADDSUBIW","HasIJMPCALL","HasLPM","HasNonTinyEncoding","HasSRAM",]),
("at90s4433",&["HasADDSUBIW","HasIJMPCALL","HasLPM","HasNonTinyEncoding","HasSRAM",]),
("at90s4434",&["HasADDSUBIW","HasIJMPCALL","HasLPM","HasNonTinyEncoding","HasSRAM",]),
("at90s8515",&["HasADDSUBIW","HasIJMPCALL","HasLPM","HasNonTinyEncoding","HasSRAM",]),
("at90s8535",&["HasADDSUBIW","HasIJMPCALL","HasLPM","HasNonTinyEncoding","HasSRAM",]),
("at90scr100",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("at90usb1286",&["HasADDSUBIW","HasBREAK","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("at90usb1287",&["HasADDSUBIW","HasBREAK","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("at90usb162",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("at90usb646",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("at90usb647",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("at90usb82",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("at94k",&["HasADDSUBIW","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("ata5272",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("ata5505",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("ata5702m322",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("ata5782",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("ata5790",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("ata5790n",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("ata5791",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("ata5795",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("ata5831",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("ata6285",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("ata6286",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("ata6289",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("ata6612c",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("ata6613c",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("ata6614q",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("ata6616c",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("ata6617c",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("ata664251",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("ata8210",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("ata8510",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega103",&["HasADDSUBIW","HasELPM","HasIJMPCALL","HasJMPCALL","HasLPM","HasNonTinyEncoding","HasSRAM",]),
("atmega128",&["HasADDSUBIW","HasBREAK","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega1280",&["HasADDSUBIW","HasBREAK","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega1281",&["HasADDSUBIW","HasBREAK","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega1284",&["HasADDSUBIW","HasBREAK","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega1284p",&["HasADDSUBIW","HasBREAK","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega1284rfr2",&["HasADDSUBIW","HasBREAK","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega128a",&["HasADDSUBIW","HasBREAK","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega128rfa1",&["HasADDSUBIW","HasBREAK","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega128rfr2",&["HasADDSUBIW","HasBREAK","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega16",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega1608",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("atmega1609",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("atmega161",&["HasADDSUBIW","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega162",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega163",&["HasADDSUBIW","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega164a",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega164p",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega164pa",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega165",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega165a",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega165p",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega165pa",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega168",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega168a",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega168p",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega168pa",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega168pb",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega169",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega169a",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega169p",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega169pa",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega16a",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega16hva",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega16hva2",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega16hvb",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega16hvbrevb",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega16m1",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega16u2",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("atmega16u4",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega2560",&["HasADDSUBIW","HasBREAK","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega2561",&["HasADDSUBIW","HasBREAK","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega2564rfr2",&["HasADDSUBIW","HasBREAK","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega256rfr2",&["HasADDSUBIW","HasBREAK","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega32",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega3208",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("atmega3209",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("atmega323",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega324a",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega324p",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega324pa",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega324pb",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega325",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega3250",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega3250a",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega3250p",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega3250pa",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega325a",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega325p",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega325pa",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega328",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega328p",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega328pb",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega329",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega3290",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega3290a",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega3290p",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega3290pa",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega329a",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega329p",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega329pa",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega32a",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega32c1",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega32hvb",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega32hvbrevb",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega32m1",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega32u2",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("atmega32u4",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega32u6",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega406",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega48",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega4808",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("atmega4809",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("atmega48a",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega48p",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega48pa",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega48pb",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega64",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega640",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega644",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega644a",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega644p",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega644pa",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega644rfr2",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega645",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega6450",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega6450a",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega6450p",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega645a",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega645p",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega649",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega6490",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega6490a",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega6490p",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega649a",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega649p",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega64a",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega64c1",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega64hve",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega64hve2",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega64m1",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega64rfr2",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega8",&["HasADDSUBIW","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega808",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("atmega809",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("atmega8515",&["HasADDSUBIW","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega8535",&["HasADDSUBIW","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega88",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega88a",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega88p",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega88pa",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega88pb",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega8a",&["HasADDSUBIW","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega8hva",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("atmega8u2",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("attiny10",&["HasBREAK","HasSRAM","HasTinyEncoding",]),
("attiny102",&["HasBREAK","HasSRAM","HasTinyEncoding",]),
("attiny104",&["HasBREAK","HasSRAM","HasTinyEncoding",]),
("attiny11",&["HasLPM","HasNonTinyEncoding",]),
("attiny12",&["HasLPM","HasNonTinyEncoding",]),
("attiny13",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("attiny13a",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("attiny15",&["HasLPM","HasNonTinyEncoding",]),
("attiny1604",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("attiny1606",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("attiny1607",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("attiny1614",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("attiny1616",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("attiny1617",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("attiny1624",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("attiny1626",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("attiny1627",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("attiny1634",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("attiny167",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("attiny20",&["HasBREAK","HasSRAM","HasTinyEncoding",]),
("attiny202",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("attiny204",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("attiny212",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("attiny214",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("attiny22",&["HasADDSUBIW","HasIJMPCALL","HasLPM","HasNonTinyEncoding","HasSRAM",]),
("attiny2313",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("attiny2313a",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("attiny24",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("attiny24a",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("attiny25",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("attiny26",&["HasADDSUBIW","HasIJMPCALL","HasLPM","HasLPMX","HasNonTinyEncoding","HasSRAM",]),
("attiny261",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("attiny261a",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("attiny28",&["HasLPM","HasNonTinyEncoding",]),
("attiny3216",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("attiny3217",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("attiny3224",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("attiny3226",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("attiny3227",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("attiny4",&["HasBREAK","HasSRAM","HasTinyEncoding",]),
("attiny40",&["HasBREAK","HasSRAM","HasTinyEncoding",]),
("attiny402",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("attiny404",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("attiny406",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("attiny412",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("attiny414",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("attiny416",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("attiny417",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("attiny4313",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("attiny43u",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("attiny44",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("attiny441",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("attiny44a",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("attiny45",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("attiny461",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("attiny461a",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("attiny48",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("attiny5",&["HasBREAK","HasSRAM","HasTinyEncoding",]),
("attiny804",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("attiny806",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("attiny807",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("attiny814",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("attiny816",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("attiny817",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("attiny828",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("attiny84",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("attiny841",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("attiny84a",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("attiny85",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("attiny861",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("attiny861a",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("attiny87",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("attiny88",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("attiny9",&["HasBREAK","HasSRAM","HasTinyEncoding",]),
("atxmega128a1",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("atxmega128a1u",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication","SupportsRMW",]),
("atxmega128a3",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("atxmega128a3u",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication","SupportsRMW",]),
("atxmega128a4u",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication","SupportsRMW",]),
("atxmega128b1",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication","SupportsRMW",]),
("atxmega128b3",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication","SupportsRMW",]),
("atxmega128c3",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication","SupportsRMW",]),
("atxmega128d3",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("atxmega128d4",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("atxmega16a4",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("atxmega16a4u",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication","SupportsRMW",]),
("atxmega16c4",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication","SupportsRMW",]),
("atxmega16d4",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("atxmega16e5",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication","SupportsRMW",]),
("atxmega192a3",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("atxmega192a3u",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication","SupportsRMW",]),
("atxmega192c3",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication","SupportsRMW",]),
("atxmega192d3",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("atxmega256a3",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("atxmega256a3b",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("atxmega256a3bu",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication","SupportsRMW",]),
("atxmega256a3u",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication","SupportsRMW",]),
("atxmega256c3",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication","SupportsRMW",]),
("atxmega256d3",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("atxmega32a4",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("atxmega32a4u",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication","SupportsRMW",]),
("atxmega32c3",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication","SupportsRMW",]),
("atxmega32c4",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication","SupportsRMW",]),
("atxmega32d3",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("atxmega32d4",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("atxmega32e5",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication","SupportsRMW",]),
("atxmega384c3",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication","SupportsRMW",]),
("atxmega384d3",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("atxmega64a1",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("atxmega64a1u",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication","SupportsRMW",]),
("atxmega64a3",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("atxmega64a3u",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication","SupportsRMW",]),
("atxmega64a4u",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication","SupportsRMW",]),
("atxmega64b1",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication","SupportsRMW",]),
("atxmega64b3",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication","SupportsRMW",]),
("atxmega64c3",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication","SupportsRMW",]),
("atxmega64d3",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("atxmega64d4",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("atxmega8e5",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication","SupportsRMW",]),
("avr1",&["HasLPM","HasNonTinyEncoding",]),
("avr128da28",&["HasADDSUBIW","HasBREAK","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("avr128da32",&["HasADDSUBIW","HasBREAK","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("avr128da48",&["HasADDSUBIW","HasBREAK","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("avr128da64",&["HasADDSUBIW","HasBREAK","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("avr128db28",&["HasADDSUBIW","HasBREAK","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("avr128db32",&["HasADDSUBIW","HasBREAK","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("avr128db48",&["HasADDSUBIW","HasBREAK","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("avr128db64",&["HasADDSUBIW","HasBREAK","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("avr16dd20",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("avr16dd28",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("avr16dd32",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("avr16du14",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("avr16du20",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("avr16du28",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("avr16du32",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("avr16ea28",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("avr16ea32",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("avr16ea48",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("avr16eb14",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("avr16eb20",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("avr16eb28",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("avr16eb32",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("avr2",&["HasADDSUBIW","HasIJMPCALL","HasLPM","HasNonTinyEncoding","HasSRAM",]),
("avr25",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("avr3",&["HasADDSUBIW","HasIJMPCALL","HasJMPCALL","HasLPM","HasNonTinyEncoding","HasSRAM",]),
("avr31",&["HasADDSUBIW","HasELPM","HasIJMPCALL","HasJMPCALL","HasLPM","HasNonTinyEncoding","HasSRAM",]),
("avr32da28",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("avr32da32",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("avr32da48",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("avr32db28",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("avr32db32",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("avr32db48",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("avr32dd14",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("avr32dd20",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("avr32dd28",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("avr32dd32",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("avr32du14",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("avr32du20",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("avr32du28",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("avr32du32",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("avr32ea28",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("avr32ea32",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("avr32ea48",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("avr32sd20",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("avr32sd28",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("avr32sd32",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("avr35",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM",]),
("avr4",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("avr5",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("avr51",&["HasADDSUBIW","HasBREAK","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("avr6",&["HasADDSUBIW","HasBREAK","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
("avr64da28",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("avr64da32",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("avr64da48",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("avr64da64",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("avr64db28",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("avr64db32",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("avr64db48",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("avr64db64",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("avr64dd14",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("avr64dd20",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("avr64dd28",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("avr64dd32",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("avr64du28",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("avr64du32",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("avr64ea28",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("avr64ea32",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("avr64ea48",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("avr64sd28",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("avr64sd32",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("avr64sd48",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("avrtiny",&["HasBREAK","HasSRAM","HasTinyEncoding",]),
("avrxmega1",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("avrxmega2",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("avrxmega3",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSRAM","SupportsMultiplication",]),
("avrxmega4",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("avrxmega5",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("avrxmega6",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("avrxmega7",&["HasADDSUBIW","HasBREAK","HasDES","HasEIJMPCALL","HasELPM","HasELPMX","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSPMX","HasSRAM","SupportsMultiplication",]),
("m3000",&["HasADDSUBIW","HasBREAK","HasIJMPCALL","HasJMPCALL","HasLPM","HasLPMX","HasMOVW","HasNonTinyEncoding","HasSPM","HasSRAM","SupportsMultiplication",]),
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
