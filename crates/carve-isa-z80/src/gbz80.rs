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
Domain{min:0,max:255,step:1,exact:true},
Domain{min:-128,max:127,step:1,exact:true},
];
static OPERAND_NAMES:&[&[(&str,u64)]]=&[
&[],
];
static COMMA_NAMES:&[&[&str]]=&[
&[],
];
static FEATURES_0:&[&str]=&["gbz80",];
static OPERANDS_0:&[Operand]=&[Operand{name:"imm16",kind:"immediate",class:"n16",signed:false,input_signed_bits:16,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},BitSlice{instruction:16,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:0},];
static OPERANDS_1:&[Operand]=&[Operand{name:"imm8",kind:"immediate",class:"n8",signed:false,input_signed_bits:8,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:1},];
static OPERANDS_2:&[Operand]=&[Operand{name:"imm16",kind:"address",class:"a16",signed:false,input_signed_bits:16,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},BitSlice{instruction:16,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:0},];
static OPERANDS_3:&[Operand]=&[Operand{name:"target",kind:"address",class:"e8",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:2,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:16,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:2},];
static OPERANDS_4:&[Operand]=&[Operand{name:"target",kind:"address",class:"a16",signed:false,input_signed_bits:16,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},BitSlice{instruction:16,value:8,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:16,domain_index:0},];
static OPERANDS_5:&[Operand]=&[Operand{name:"imm8",kind:"immediate",class:"a8",signed:false,input_signed_bits:8,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:1},];
static OPERANDS_6:&[Operand]=&[Operand{name:"disp",kind:"displacement",class:"e8",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:2},];
pub const ARCHITECTURE: &str = "gbz80";
pub static ENCODINGS: &[Encoding] = &[
Encoding{id:"00",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"01",mnemonic:"ld",syntax:"ld bc,{imm16}",mask:&[255,0,0],value:&[1,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"02",mnemonic:"ld",syntax:"ld (bc),a",mask:&[255],value:&[2],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"03",mnemonic:"inc",syntax:"inc bc",mask:&[255],value:&[3],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"04",mnemonic:"inc",syntax:"inc b",mask:&[255],value:&[4],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"05",mnemonic:"dec",syntax:"dec b",mask:&[255],value:&[5],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"06",mnemonic:"ld",syntax:"ld b,{imm8}",mask:&[255,0],value:&[6,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"07",mnemonic:"rlca",syntax:"rlca",mask:&[255],value:&[7],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"08",mnemonic:"ld",syntax:"ld ({imm16}),sp",mask:&[255,0,0],value:&[8,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"09",mnemonic:"add",syntax:"add hl,bc",mask:&[255],value:&[9],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"0a",mnemonic:"ld",syntax:"ld a,(bc)",mask:&[255],value:&[10],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"0b",mnemonic:"dec",syntax:"dec bc",mask:&[255],value:&[11],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"0c",mnemonic:"inc",syntax:"inc c",mask:&[255],value:&[12],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"0d",mnemonic:"dec",syntax:"dec c",mask:&[255],value:&[13],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"0e",mnemonic:"ld",syntax:"ld c,{imm8}",mask:&[255,0],value:&[14,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"0f",mnemonic:"rrca",syntax:"rrca",mask:&[255],value:&[15],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"1000",mnemonic:"stop",syntax:"stop",mask:&[255,255],value:&[16,0],flow_control:"halt",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"10",mnemonic:"stop",syntax:"stop {imm8}",mask:&[255,0],value:&[16,0],flow_control:"halt",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"11",mnemonic:"ld",syntax:"ld de,{imm16}",mask:&[255,0,0],value:&[17,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"12",mnemonic:"ld",syntax:"ld (de),a",mask:&[255],value:&[18],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"13",mnemonic:"inc",syntax:"inc de",mask:&[255],value:&[19],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"14",mnemonic:"inc",syntax:"inc d",mask:&[255],value:&[20],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"15",mnemonic:"dec",syntax:"dec d",mask:&[255],value:&[21],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"16",mnemonic:"ld",syntax:"ld d,{imm8}",mask:&[255,0],value:&[22,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"17",mnemonic:"rla",syntax:"rla",mask:&[255],value:&[23],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"18",mnemonic:"jr",syntax:"jr {target}",mask:&[255,0],value:&[24,0],flow_control:"branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"19",mnemonic:"add",syntax:"add hl,de",mask:&[255],value:&[25],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"1a",mnemonic:"ld",syntax:"ld a,(de)",mask:&[255],value:&[26],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"1b",mnemonic:"dec",syntax:"dec de",mask:&[255],value:&[27],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"1c",mnemonic:"inc",syntax:"inc e",mask:&[255],value:&[28],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"1d",mnemonic:"dec",syntax:"dec e",mask:&[255],value:&[29],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"1e",mnemonic:"ld",syntax:"ld e,{imm8}",mask:&[255,0],value:&[30,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"1f",mnemonic:"rra",syntax:"rra",mask:&[255],value:&[31],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"20",mnemonic:"jr",syntax:"jr nz,{target}",mask:&[255,0],value:&[32,0],flow_control:"conditional_branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"21",mnemonic:"ld",syntax:"ld hl,{imm16}",mask:&[255,0,0],value:&[33,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"22",mnemonic:"ld",syntax:"ld (hl+),a",mask:&[255],value:&[34],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"23",mnemonic:"inc",syntax:"inc hl",mask:&[255],value:&[35],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"24",mnemonic:"inc",syntax:"inc h",mask:&[255],value:&[36],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"25",mnemonic:"dec",syntax:"dec h",mask:&[255],value:&[37],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"26",mnemonic:"ld",syntax:"ld h,{imm8}",mask:&[255,0],value:&[38,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"27",mnemonic:"daa",syntax:"daa",mask:&[255],value:&[39],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"28",mnemonic:"jr",syntax:"jr z,{target}",mask:&[255,0],value:&[40,0],flow_control:"conditional_branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"29",mnemonic:"add",syntax:"add hl,hl",mask:&[255],value:&[41],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"2a",mnemonic:"ld",syntax:"ld a,(hl+)",mask:&[255],value:&[42],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"2b",mnemonic:"dec",syntax:"dec hl",mask:&[255],value:&[43],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"2c",mnemonic:"inc",syntax:"inc l",mask:&[255],value:&[44],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"2d",mnemonic:"dec",syntax:"dec l",mask:&[255],value:&[45],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"2e",mnemonic:"ld",syntax:"ld l,{imm8}",mask:&[255,0],value:&[46,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"2f",mnemonic:"cpl",syntax:"cpl",mask:&[255],value:&[47],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"30",mnemonic:"jr",syntax:"jr nc,{target}",mask:&[255,0],value:&[48,0],flow_control:"conditional_branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"31",mnemonic:"ld",syntax:"ld sp,{imm16}",mask:&[255,0,0],value:&[49,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"32",mnemonic:"ld",syntax:"ld (hl-),a",mask:&[255],value:&[50],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"33",mnemonic:"inc",syntax:"inc sp",mask:&[255],value:&[51],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"34",mnemonic:"inc",syntax:"inc (hl)",mask:&[255],value:&[52],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"35",mnemonic:"dec",syntax:"dec (hl)",mask:&[255],value:&[53],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"36",mnemonic:"ld",syntax:"ld (hl),{imm8}",mask:&[255,0],value:&[54,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"37",mnemonic:"scf",syntax:"scf",mask:&[255],value:&[55],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"38",mnemonic:"jr",syntax:"jr c,{target}",mask:&[255,0],value:&[56,0],flow_control:"conditional_branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"39",mnemonic:"add",syntax:"add hl,sp",mask:&[255],value:&[57],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"3a",mnemonic:"ld",syntax:"ld a,(hl-)",mask:&[255],value:&[58],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"3b",mnemonic:"dec",syntax:"dec sp",mask:&[255],value:&[59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"3c",mnemonic:"inc",syntax:"inc a",mask:&[255],value:&[60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"3d",mnemonic:"dec",syntax:"dec a",mask:&[255],value:&[61],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"3e",mnemonic:"ld",syntax:"ld a,{imm8}",mask:&[255,0],value:&[62,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"3f",mnemonic:"ccf",syntax:"ccf",mask:&[255],value:&[63],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"40",mnemonic:"ld",syntax:"ld b,b",mask:&[255],value:&[64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"41",mnemonic:"ld",syntax:"ld b,c",mask:&[255],value:&[65],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"42",mnemonic:"ld",syntax:"ld b,d",mask:&[255],value:&[66],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"43",mnemonic:"ld",syntax:"ld b,e",mask:&[255],value:&[67],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"44",mnemonic:"ld",syntax:"ld b,h",mask:&[255],value:&[68],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"45",mnemonic:"ld",syntax:"ld b,l",mask:&[255],value:&[69],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"46",mnemonic:"ld",syntax:"ld b,(hl)",mask:&[255],value:&[70],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"47",mnemonic:"ld",syntax:"ld b,a",mask:&[255],value:&[71],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"48",mnemonic:"ld",syntax:"ld c,b",mask:&[255],value:&[72],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"49",mnemonic:"ld",syntax:"ld c,c",mask:&[255],value:&[73],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"4a",mnemonic:"ld",syntax:"ld c,d",mask:&[255],value:&[74],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"4b",mnemonic:"ld",syntax:"ld c,e",mask:&[255],value:&[75],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"4c",mnemonic:"ld",syntax:"ld c,h",mask:&[255],value:&[76],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"4d",mnemonic:"ld",syntax:"ld c,l",mask:&[255],value:&[77],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"4e",mnemonic:"ld",syntax:"ld c,(hl)",mask:&[255],value:&[78],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"4f",mnemonic:"ld",syntax:"ld c,a",mask:&[255],value:&[79],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"50",mnemonic:"ld",syntax:"ld d,b",mask:&[255],value:&[80],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"51",mnemonic:"ld",syntax:"ld d,c",mask:&[255],value:&[81],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"52",mnemonic:"ld",syntax:"ld d,d",mask:&[255],value:&[82],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"53",mnemonic:"ld",syntax:"ld d,e",mask:&[255],value:&[83],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"54",mnemonic:"ld",syntax:"ld d,h",mask:&[255],value:&[84],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"55",mnemonic:"ld",syntax:"ld d,l",mask:&[255],value:&[85],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"56",mnemonic:"ld",syntax:"ld d,(hl)",mask:&[255],value:&[86],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"57",mnemonic:"ld",syntax:"ld d,a",mask:&[255],value:&[87],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"58",mnemonic:"ld",syntax:"ld e,b",mask:&[255],value:&[88],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"59",mnemonic:"ld",syntax:"ld e,c",mask:&[255],value:&[89],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"5a",mnemonic:"ld",syntax:"ld e,d",mask:&[255],value:&[90],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"5b",mnemonic:"ld",syntax:"ld e,e",mask:&[255],value:&[91],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"5c",mnemonic:"ld",syntax:"ld e,h",mask:&[255],value:&[92],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"5d",mnemonic:"ld",syntax:"ld e,l",mask:&[255],value:&[93],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"5e",mnemonic:"ld",syntax:"ld e,(hl)",mask:&[255],value:&[94],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"5f",mnemonic:"ld",syntax:"ld e,a",mask:&[255],value:&[95],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"60",mnemonic:"ld",syntax:"ld h,b",mask:&[255],value:&[96],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"61",mnemonic:"ld",syntax:"ld h,c",mask:&[255],value:&[97],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"62",mnemonic:"ld",syntax:"ld h,d",mask:&[255],value:&[98],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"63",mnemonic:"ld",syntax:"ld h,e",mask:&[255],value:&[99],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"64",mnemonic:"ld",syntax:"ld h,h",mask:&[255],value:&[100],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"65",mnemonic:"ld",syntax:"ld h,l",mask:&[255],value:&[101],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"66",mnemonic:"ld",syntax:"ld h,(hl)",mask:&[255],value:&[102],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"67",mnemonic:"ld",syntax:"ld h,a",mask:&[255],value:&[103],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"68",mnemonic:"ld",syntax:"ld l,b",mask:&[255],value:&[104],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"69",mnemonic:"ld",syntax:"ld l,c",mask:&[255],value:&[105],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"6a",mnemonic:"ld",syntax:"ld l,d",mask:&[255],value:&[106],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"6b",mnemonic:"ld",syntax:"ld l,e",mask:&[255],value:&[107],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"6c",mnemonic:"ld",syntax:"ld l,h",mask:&[255],value:&[108],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"6d",mnemonic:"ld",syntax:"ld l,l",mask:&[255],value:&[109],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"6e",mnemonic:"ld",syntax:"ld l,(hl)",mask:&[255],value:&[110],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"6f",mnemonic:"ld",syntax:"ld l,a",mask:&[255],value:&[111],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"70",mnemonic:"ld",syntax:"ld (hl),b",mask:&[255],value:&[112],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"71",mnemonic:"ld",syntax:"ld (hl),c",mask:&[255],value:&[113],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"72",mnemonic:"ld",syntax:"ld (hl),d",mask:&[255],value:&[114],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"73",mnemonic:"ld",syntax:"ld (hl),e",mask:&[255],value:&[115],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"74",mnemonic:"ld",syntax:"ld (hl),h",mask:&[255],value:&[116],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"75",mnemonic:"ld",syntax:"ld (hl),l",mask:&[255],value:&[117],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"76",mnemonic:"halt",syntax:"halt",mask:&[255],value:&[118],flow_control:"halt",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"77",mnemonic:"ld",syntax:"ld (hl),a",mask:&[255],value:&[119],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"78",mnemonic:"ld",syntax:"ld a,b",mask:&[255],value:&[120],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"79",mnemonic:"ld",syntax:"ld a,c",mask:&[255],value:&[121],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"7a",mnemonic:"ld",syntax:"ld a,d",mask:&[255],value:&[122],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"7b",mnemonic:"ld",syntax:"ld a,e",mask:&[255],value:&[123],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"7c",mnemonic:"ld",syntax:"ld a,h",mask:&[255],value:&[124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"7d",mnemonic:"ld",syntax:"ld a,l",mask:&[255],value:&[125],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"7e",mnemonic:"ld",syntax:"ld a,(hl)",mask:&[255],value:&[126],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"7f",mnemonic:"ld",syntax:"ld a,a",mask:&[255],value:&[127],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"80",mnemonic:"add",syntax:"add a,b",mask:&[255],value:&[128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"81",mnemonic:"add",syntax:"add a,c",mask:&[255],value:&[129],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"82",mnemonic:"add",syntax:"add a,d",mask:&[255],value:&[130],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"83",mnemonic:"add",syntax:"add a,e",mask:&[255],value:&[131],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"84",mnemonic:"add",syntax:"add a,h",mask:&[255],value:&[132],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"85",mnemonic:"add",syntax:"add a,l",mask:&[255],value:&[133],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"86",mnemonic:"add",syntax:"add a,(hl)",mask:&[255],value:&[134],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"87",mnemonic:"add",syntax:"add a,a",mask:&[255],value:&[135],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"88",mnemonic:"adc",syntax:"adc a,b",mask:&[255],value:&[136],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"89",mnemonic:"adc",syntax:"adc a,c",mask:&[255],value:&[137],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"8a",mnemonic:"adc",syntax:"adc a,d",mask:&[255],value:&[138],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"8b",mnemonic:"adc",syntax:"adc a,e",mask:&[255],value:&[139],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"8c",mnemonic:"adc",syntax:"adc a,h",mask:&[255],value:&[140],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"8d",mnemonic:"adc",syntax:"adc a,l",mask:&[255],value:&[141],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"8e",mnemonic:"adc",syntax:"adc a,(hl)",mask:&[255],value:&[142],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"8f",mnemonic:"adc",syntax:"adc a,a",mask:&[255],value:&[143],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"90",mnemonic:"sub",syntax:"sub a,b",mask:&[255],value:&[144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"91",mnemonic:"sub",syntax:"sub a,c",mask:&[255],value:&[145],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"92",mnemonic:"sub",syntax:"sub a,d",mask:&[255],value:&[146],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"93",mnemonic:"sub",syntax:"sub a,e",mask:&[255],value:&[147],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"94",mnemonic:"sub",syntax:"sub a,h",mask:&[255],value:&[148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"95",mnemonic:"sub",syntax:"sub a,l",mask:&[255],value:&[149],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"96",mnemonic:"sub",syntax:"sub a,(hl)",mask:&[255],value:&[150],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"97",mnemonic:"sub",syntax:"sub a,a",mask:&[255],value:&[151],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"98",mnemonic:"sbc",syntax:"sbc a,b",mask:&[255],value:&[152],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"99",mnemonic:"sbc",syntax:"sbc a,c",mask:&[255],value:&[153],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"9a",mnemonic:"sbc",syntax:"sbc a,d",mask:&[255],value:&[154],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"9b",mnemonic:"sbc",syntax:"sbc a,e",mask:&[255],value:&[155],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"9c",mnemonic:"sbc",syntax:"sbc a,h",mask:&[255],value:&[156],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"9d",mnemonic:"sbc",syntax:"sbc a,l",mask:&[255],value:&[157],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"9e",mnemonic:"sbc",syntax:"sbc a,(hl)",mask:&[255],value:&[158],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"9f",mnemonic:"sbc",syntax:"sbc a,a",mask:&[255],value:&[159],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"a0",mnemonic:"and",syntax:"and a,b",mask:&[255],value:&[160],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"a1",mnemonic:"and",syntax:"and a,c",mask:&[255],value:&[161],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"a2",mnemonic:"and",syntax:"and a,d",mask:&[255],value:&[162],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"a3",mnemonic:"and",syntax:"and a,e",mask:&[255],value:&[163],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"a4",mnemonic:"and",syntax:"and a,h",mask:&[255],value:&[164],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"a5",mnemonic:"and",syntax:"and a,l",mask:&[255],value:&[165],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"a6",mnemonic:"and",syntax:"and a,(hl)",mask:&[255],value:&[166],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"a7",mnemonic:"and",syntax:"and a,a",mask:&[255],value:&[167],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"a8",mnemonic:"xor",syntax:"xor a,b",mask:&[255],value:&[168],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"a9",mnemonic:"xor",syntax:"xor a,c",mask:&[255],value:&[169],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"aa",mnemonic:"xor",syntax:"xor a,d",mask:&[255],value:&[170],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ab",mnemonic:"xor",syntax:"xor a,e",mask:&[255],value:&[171],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ac",mnemonic:"xor",syntax:"xor a,h",mask:&[255],value:&[172],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ad",mnemonic:"xor",syntax:"xor a,l",mask:&[255],value:&[173],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ae",mnemonic:"xor",syntax:"xor a,(hl)",mask:&[255],value:&[174],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"af",mnemonic:"xor",syntax:"xor a,a",mask:&[255],value:&[175],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"b0",mnemonic:"or",syntax:"or a,b",mask:&[255],value:&[176],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"b1",mnemonic:"or",syntax:"or a,c",mask:&[255],value:&[177],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"b2",mnemonic:"or",syntax:"or a,d",mask:&[255],value:&[178],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"b3",mnemonic:"or",syntax:"or a,e",mask:&[255],value:&[179],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"b4",mnemonic:"or",syntax:"or a,h",mask:&[255],value:&[180],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"b5",mnemonic:"or",syntax:"or a,l",mask:&[255],value:&[181],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"b6",mnemonic:"or",syntax:"or a,(hl)",mask:&[255],value:&[182],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"b7",mnemonic:"or",syntax:"or a,a",mask:&[255],value:&[183],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"b8",mnemonic:"cp",syntax:"cp a,b",mask:&[255],value:&[184],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"b9",mnemonic:"cp",syntax:"cp a,c",mask:&[255],value:&[185],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ba",mnemonic:"cp",syntax:"cp a,d",mask:&[255],value:&[186],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"bb",mnemonic:"cp",syntax:"cp a,e",mask:&[255],value:&[187],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"bc",mnemonic:"cp",syntax:"cp a,h",mask:&[255],value:&[188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"bd",mnemonic:"cp",syntax:"cp a,l",mask:&[255],value:&[189],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"be",mnemonic:"cp",syntax:"cp a,(hl)",mask:&[255],value:&[190],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"bf",mnemonic:"cp",syntax:"cp a,a",mask:&[255],value:&[191],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"c0",mnemonic:"ret",syntax:"ret nz",mask:&[255],value:&[192],flow_control:"conditional_return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"c1",mnemonic:"pop",syntax:"pop bc",mask:&[255],value:&[193],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"c2",mnemonic:"jp",syntax:"jp nz,{target}",mask:&[255,0,0],value:&[194,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"c3",mnemonic:"jp",syntax:"jp {target}",mask:&[255,0,0],value:&[195,0,0],flow_control:"branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"c4",mnemonic:"call",syntax:"call nz,{target}",mask:&[255,0,0],value:&[196,0,0],flow_control:"conditional_call",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"c5",mnemonic:"push",syntax:"push bc",mask:&[255],value:&[197],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"c6",mnemonic:"add",syntax:"add a,{imm8}",mask:&[255,0],value:&[198,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"c7",mnemonic:"rst",syntax:"rst 0x0",mask:&[255],value:&[199],flow_control:"call",fixed_target:Some(0),target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"c8",mnemonic:"ret",syntax:"ret z",mask:&[255],value:&[200],flow_control:"conditional_return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"c9",mnemonic:"ret",syntax:"ret",mask:&[255],value:&[201],flow_control:"return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ca",mnemonic:"jp",syntax:"jp z,{target}",mask:&[255,0,0],value:&[202,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"cc",mnemonic:"call",syntax:"call z,{target}",mask:&[255,0,0],value:&[204,0,0],flow_control:"conditional_call",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"cd",mnemonic:"call",syntax:"call {target}",mask:&[255,0,0],value:&[205,0,0],flow_control:"call",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"ce",mnemonic:"adc",syntax:"adc a,{imm8}",mask:&[255,0],value:&[206,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"cf",mnemonic:"rst",syntax:"rst 0x8",mask:&[255],value:&[207],flow_control:"call",fixed_target:Some(8),target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"d0",mnemonic:"ret",syntax:"ret nc",mask:&[255],value:&[208],flow_control:"conditional_return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"d1",mnemonic:"pop",syntax:"pop de",mask:&[255],value:&[209],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"d2",mnemonic:"jp",syntax:"jp nc,{target}",mask:&[255,0,0],value:&[210,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"d4",mnemonic:"call",syntax:"call nc,{target}",mask:&[255,0,0],value:&[212,0,0],flow_control:"conditional_call",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"d5",mnemonic:"push",syntax:"push de",mask:&[255],value:&[213],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"d6",mnemonic:"sub",syntax:"sub a,{imm8}",mask:&[255,0],value:&[214,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"d7",mnemonic:"rst",syntax:"rst 0x10",mask:&[255],value:&[215],flow_control:"call",fixed_target:Some(16),target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"d8",mnemonic:"ret",syntax:"ret c",mask:&[255],value:&[216],flow_control:"conditional_return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"d9",mnemonic:"reti",syntax:"reti",mask:&[255],value:&[217],flow_control:"return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"da",mnemonic:"jp",syntax:"jp c,{target}",mask:&[255,0,0],value:&[218,0,0],flow_control:"conditional_branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"dc",mnemonic:"call",syntax:"call c,{target}",mask:&[255,0,0],value:&[220,0,0],flow_control:"conditional_call",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"de",mnemonic:"sbc",syntax:"sbc a,{imm8}",mask:&[255,0],value:&[222,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"df",mnemonic:"rst",syntax:"rst 0x18",mask:&[255],value:&[223],flow_control:"call",fixed_target:Some(24),target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"e0",mnemonic:"ldh",syntax:"ldh ({imm8}),a",mask:&[255,0],value:&[224,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"e1",mnemonic:"pop",syntax:"pop hl",mask:&[255],value:&[225],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"e2",mnemonic:"ldh",syntax:"ldh (c),a",mask:&[255],value:&[226],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"e5",mnemonic:"push",syntax:"push hl",mask:&[255],value:&[229],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"e6",mnemonic:"and",syntax:"and a,{imm8}",mask:&[255,0],value:&[230,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"e7",mnemonic:"rst",syntax:"rst 0x20",mask:&[255],value:&[231],flow_control:"call",fixed_target:Some(32),target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"e8",mnemonic:"add",syntax:"add sp,{disp}",mask:&[255,0],value:&[232,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"e9",mnemonic:"jp",syntax:"jp hl",mask:&[255],value:&[233],flow_control:"branch",fixed_target:None,target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ea",mnemonic:"ld",syntax:"ld ({imm16}),a",mask:&[255,0,0],value:&[234,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"ee",mnemonic:"xor",syntax:"xor a,{imm8}",mask:&[255,0],value:&[238,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"ef",mnemonic:"rst",syntax:"rst 0x28",mask:&[255],value:&[239],flow_control:"call",fixed_target:Some(40),target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"f0",mnemonic:"ldh",syntax:"ldh a,({imm8})",mask:&[255,0],value:&[240,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"f1",mnemonic:"pop",syntax:"pop af",mask:&[255],value:&[241],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"f2",mnemonic:"ldh",syntax:"ldh a,(c)",mask:&[255],value:&[242],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"f3",mnemonic:"di",syntax:"di",mask:&[255],value:&[243],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"f5",mnemonic:"push",syntax:"push af",mask:&[255],value:&[245],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"f6",mnemonic:"or",syntax:"or a,{imm8}",mask:&[255,0],value:&[246,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"f7",mnemonic:"rst",syntax:"rst 0x30",mask:&[255],value:&[247],flow_control:"call",fixed_target:Some(48),target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"f8",mnemonic:"ld",syntax:"ld hl,sp+{disp}",mask:&[255,0],value:&[248,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"f9",mnemonic:"ld",syntax:"ld sp,hl",mask:&[255],value:&[249],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"fa",mnemonic:"ld",syntax:"ld a,({imm16})",mask:&[255,0,0],value:&[250,0,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"fb",mnemonic:"ei",syntax:"ei",mask:&[255],value:&[251],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"fe",mnemonic:"cp",syntax:"cp a,{imm8}",mask:&[255,0],value:&[254,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"ff",mnemonic:"rst",syntax:"rst 0x38",mask:&[255],value:&[255],flow_control:"call",fixed_target:Some(56),target_mask:65535,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb00",mnemonic:"rlc",syntax:"rlc b",mask:&[255,255],value:&[203,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb01",mnemonic:"rlc",syntax:"rlc c",mask:&[255,255],value:&[203,1],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb02",mnemonic:"rlc",syntax:"rlc d",mask:&[255,255],value:&[203,2],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb03",mnemonic:"rlc",syntax:"rlc e",mask:&[255,255],value:&[203,3],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb04",mnemonic:"rlc",syntax:"rlc h",mask:&[255,255],value:&[203,4],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb05",mnemonic:"rlc",syntax:"rlc l",mask:&[255,255],value:&[203,5],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb06",mnemonic:"rlc",syntax:"rlc (hl)",mask:&[255,255],value:&[203,6],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb07",mnemonic:"rlc",syntax:"rlc a",mask:&[255,255],value:&[203,7],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb08",mnemonic:"rrc",syntax:"rrc b",mask:&[255,255],value:&[203,8],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb09",mnemonic:"rrc",syntax:"rrc c",mask:&[255,255],value:&[203,9],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb0a",mnemonic:"rrc",syntax:"rrc d",mask:&[255,255],value:&[203,10],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb0b",mnemonic:"rrc",syntax:"rrc e",mask:&[255,255],value:&[203,11],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb0c",mnemonic:"rrc",syntax:"rrc h",mask:&[255,255],value:&[203,12],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb0d",mnemonic:"rrc",syntax:"rrc l",mask:&[255,255],value:&[203,13],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb0e",mnemonic:"rrc",syntax:"rrc (hl)",mask:&[255,255],value:&[203,14],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb0f",mnemonic:"rrc",syntax:"rrc a",mask:&[255,255],value:&[203,15],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb10",mnemonic:"rl",syntax:"rl b",mask:&[255,255],value:&[203,16],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb11",mnemonic:"rl",syntax:"rl c",mask:&[255,255],value:&[203,17],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb12",mnemonic:"rl",syntax:"rl d",mask:&[255,255],value:&[203,18],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb13",mnemonic:"rl",syntax:"rl e",mask:&[255,255],value:&[203,19],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb14",mnemonic:"rl",syntax:"rl h",mask:&[255,255],value:&[203,20],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb15",mnemonic:"rl",syntax:"rl l",mask:&[255,255],value:&[203,21],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb16",mnemonic:"rl",syntax:"rl (hl)",mask:&[255,255],value:&[203,22],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb17",mnemonic:"rl",syntax:"rl a",mask:&[255,255],value:&[203,23],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb18",mnemonic:"rr",syntax:"rr b",mask:&[255,255],value:&[203,24],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb19",mnemonic:"rr",syntax:"rr c",mask:&[255,255],value:&[203,25],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb1a",mnemonic:"rr",syntax:"rr d",mask:&[255,255],value:&[203,26],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb1b",mnemonic:"rr",syntax:"rr e",mask:&[255,255],value:&[203,27],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb1c",mnemonic:"rr",syntax:"rr h",mask:&[255,255],value:&[203,28],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb1d",mnemonic:"rr",syntax:"rr l",mask:&[255,255],value:&[203,29],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb1e",mnemonic:"rr",syntax:"rr (hl)",mask:&[255,255],value:&[203,30],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb1f",mnemonic:"rr",syntax:"rr a",mask:&[255,255],value:&[203,31],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb20",mnemonic:"sla",syntax:"sla b",mask:&[255,255],value:&[203,32],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb21",mnemonic:"sla",syntax:"sla c",mask:&[255,255],value:&[203,33],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb22",mnemonic:"sla",syntax:"sla d",mask:&[255,255],value:&[203,34],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb23",mnemonic:"sla",syntax:"sla e",mask:&[255,255],value:&[203,35],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb24",mnemonic:"sla",syntax:"sla h",mask:&[255,255],value:&[203,36],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb25",mnemonic:"sla",syntax:"sla l",mask:&[255,255],value:&[203,37],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb26",mnemonic:"sla",syntax:"sla (hl)",mask:&[255,255],value:&[203,38],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb27",mnemonic:"sla",syntax:"sla a",mask:&[255,255],value:&[203,39],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb28",mnemonic:"sra",syntax:"sra b",mask:&[255,255],value:&[203,40],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb29",mnemonic:"sra",syntax:"sra c",mask:&[255,255],value:&[203,41],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb2a",mnemonic:"sra",syntax:"sra d",mask:&[255,255],value:&[203,42],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb2b",mnemonic:"sra",syntax:"sra e",mask:&[255,255],value:&[203,43],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb2c",mnemonic:"sra",syntax:"sra h",mask:&[255,255],value:&[203,44],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb2d",mnemonic:"sra",syntax:"sra l",mask:&[255,255],value:&[203,45],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb2e",mnemonic:"sra",syntax:"sra (hl)",mask:&[255,255],value:&[203,46],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb2f",mnemonic:"sra",syntax:"sra a",mask:&[255,255],value:&[203,47],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb30",mnemonic:"swap",syntax:"swap b",mask:&[255,255],value:&[203,48],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb31",mnemonic:"swap",syntax:"swap c",mask:&[255,255],value:&[203,49],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb32",mnemonic:"swap",syntax:"swap d",mask:&[255,255],value:&[203,50],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb33",mnemonic:"swap",syntax:"swap e",mask:&[255,255],value:&[203,51],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb34",mnemonic:"swap",syntax:"swap h",mask:&[255,255],value:&[203,52],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb35",mnemonic:"swap",syntax:"swap l",mask:&[255,255],value:&[203,53],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb36",mnemonic:"swap",syntax:"swap (hl)",mask:&[255,255],value:&[203,54],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb37",mnemonic:"swap",syntax:"swap a",mask:&[255,255],value:&[203,55],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb38",mnemonic:"srl",syntax:"srl b",mask:&[255,255],value:&[203,56],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb39",mnemonic:"srl",syntax:"srl c",mask:&[255,255],value:&[203,57],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb3a",mnemonic:"srl",syntax:"srl d",mask:&[255,255],value:&[203,58],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb3b",mnemonic:"srl",syntax:"srl e",mask:&[255,255],value:&[203,59],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb3c",mnemonic:"srl",syntax:"srl h",mask:&[255,255],value:&[203,60],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb3d",mnemonic:"srl",syntax:"srl l",mask:&[255,255],value:&[203,61],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb3e",mnemonic:"srl",syntax:"srl (hl)",mask:&[255,255],value:&[203,62],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb3f",mnemonic:"srl",syntax:"srl a",mask:&[255,255],value:&[203,63],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb40",mnemonic:"bit",syntax:"bit 0,b",mask:&[255,255],value:&[203,64],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb41",mnemonic:"bit",syntax:"bit 0,c",mask:&[255,255],value:&[203,65],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb42",mnemonic:"bit",syntax:"bit 0,d",mask:&[255,255],value:&[203,66],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb43",mnemonic:"bit",syntax:"bit 0,e",mask:&[255,255],value:&[203,67],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb44",mnemonic:"bit",syntax:"bit 0,h",mask:&[255,255],value:&[203,68],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb45",mnemonic:"bit",syntax:"bit 0,l",mask:&[255,255],value:&[203,69],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb46",mnemonic:"bit",syntax:"bit 0,(hl)",mask:&[255,255],value:&[203,70],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb47",mnemonic:"bit",syntax:"bit 0,a",mask:&[255,255],value:&[203,71],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb48",mnemonic:"bit",syntax:"bit 1,b",mask:&[255,255],value:&[203,72],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb49",mnemonic:"bit",syntax:"bit 1,c",mask:&[255,255],value:&[203,73],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb4a",mnemonic:"bit",syntax:"bit 1,d",mask:&[255,255],value:&[203,74],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb4b",mnemonic:"bit",syntax:"bit 1,e",mask:&[255,255],value:&[203,75],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb4c",mnemonic:"bit",syntax:"bit 1,h",mask:&[255,255],value:&[203,76],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb4d",mnemonic:"bit",syntax:"bit 1,l",mask:&[255,255],value:&[203,77],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb4e",mnemonic:"bit",syntax:"bit 1,(hl)",mask:&[255,255],value:&[203,78],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb4f",mnemonic:"bit",syntax:"bit 1,a",mask:&[255,255],value:&[203,79],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb50",mnemonic:"bit",syntax:"bit 2,b",mask:&[255,255],value:&[203,80],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb51",mnemonic:"bit",syntax:"bit 2,c",mask:&[255,255],value:&[203,81],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb52",mnemonic:"bit",syntax:"bit 2,d",mask:&[255,255],value:&[203,82],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb53",mnemonic:"bit",syntax:"bit 2,e",mask:&[255,255],value:&[203,83],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb54",mnemonic:"bit",syntax:"bit 2,h",mask:&[255,255],value:&[203,84],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb55",mnemonic:"bit",syntax:"bit 2,l",mask:&[255,255],value:&[203,85],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb56",mnemonic:"bit",syntax:"bit 2,(hl)",mask:&[255,255],value:&[203,86],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb57",mnemonic:"bit",syntax:"bit 2,a",mask:&[255,255],value:&[203,87],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb58",mnemonic:"bit",syntax:"bit 3,b",mask:&[255,255],value:&[203,88],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb59",mnemonic:"bit",syntax:"bit 3,c",mask:&[255,255],value:&[203,89],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb5a",mnemonic:"bit",syntax:"bit 3,d",mask:&[255,255],value:&[203,90],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb5b",mnemonic:"bit",syntax:"bit 3,e",mask:&[255,255],value:&[203,91],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb5c",mnemonic:"bit",syntax:"bit 3,h",mask:&[255,255],value:&[203,92],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb5d",mnemonic:"bit",syntax:"bit 3,l",mask:&[255,255],value:&[203,93],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb5e",mnemonic:"bit",syntax:"bit 3,(hl)",mask:&[255,255],value:&[203,94],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb5f",mnemonic:"bit",syntax:"bit 3,a",mask:&[255,255],value:&[203,95],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb60",mnemonic:"bit",syntax:"bit 4,b",mask:&[255,255],value:&[203,96],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb61",mnemonic:"bit",syntax:"bit 4,c",mask:&[255,255],value:&[203,97],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb62",mnemonic:"bit",syntax:"bit 4,d",mask:&[255,255],value:&[203,98],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb63",mnemonic:"bit",syntax:"bit 4,e",mask:&[255,255],value:&[203,99],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb64",mnemonic:"bit",syntax:"bit 4,h",mask:&[255,255],value:&[203,100],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb65",mnemonic:"bit",syntax:"bit 4,l",mask:&[255,255],value:&[203,101],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb66",mnemonic:"bit",syntax:"bit 4,(hl)",mask:&[255,255],value:&[203,102],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb67",mnemonic:"bit",syntax:"bit 4,a",mask:&[255,255],value:&[203,103],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb68",mnemonic:"bit",syntax:"bit 5,b",mask:&[255,255],value:&[203,104],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb69",mnemonic:"bit",syntax:"bit 5,c",mask:&[255,255],value:&[203,105],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb6a",mnemonic:"bit",syntax:"bit 5,d",mask:&[255,255],value:&[203,106],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb6b",mnemonic:"bit",syntax:"bit 5,e",mask:&[255,255],value:&[203,107],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb6c",mnemonic:"bit",syntax:"bit 5,h",mask:&[255,255],value:&[203,108],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb6d",mnemonic:"bit",syntax:"bit 5,l",mask:&[255,255],value:&[203,109],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb6e",mnemonic:"bit",syntax:"bit 5,(hl)",mask:&[255,255],value:&[203,110],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb6f",mnemonic:"bit",syntax:"bit 5,a",mask:&[255,255],value:&[203,111],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb70",mnemonic:"bit",syntax:"bit 6,b",mask:&[255,255],value:&[203,112],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb71",mnemonic:"bit",syntax:"bit 6,c",mask:&[255,255],value:&[203,113],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb72",mnemonic:"bit",syntax:"bit 6,d",mask:&[255,255],value:&[203,114],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb73",mnemonic:"bit",syntax:"bit 6,e",mask:&[255,255],value:&[203,115],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb74",mnemonic:"bit",syntax:"bit 6,h",mask:&[255,255],value:&[203,116],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb75",mnemonic:"bit",syntax:"bit 6,l",mask:&[255,255],value:&[203,117],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb76",mnemonic:"bit",syntax:"bit 6,(hl)",mask:&[255,255],value:&[203,118],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb77",mnemonic:"bit",syntax:"bit 6,a",mask:&[255,255],value:&[203,119],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb78",mnemonic:"bit",syntax:"bit 7,b",mask:&[255,255],value:&[203,120],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb79",mnemonic:"bit",syntax:"bit 7,c",mask:&[255,255],value:&[203,121],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb7a",mnemonic:"bit",syntax:"bit 7,d",mask:&[255,255],value:&[203,122],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb7b",mnemonic:"bit",syntax:"bit 7,e",mask:&[255,255],value:&[203,123],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb7c",mnemonic:"bit",syntax:"bit 7,h",mask:&[255,255],value:&[203,124],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb7d",mnemonic:"bit",syntax:"bit 7,l",mask:&[255,255],value:&[203,125],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb7e",mnemonic:"bit",syntax:"bit 7,(hl)",mask:&[255,255],value:&[203,126],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb7f",mnemonic:"bit",syntax:"bit 7,a",mask:&[255,255],value:&[203,127],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb80",mnemonic:"res",syntax:"res 0,b",mask:&[255,255],value:&[203,128],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb81",mnemonic:"res",syntax:"res 0,c",mask:&[255,255],value:&[203,129],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb82",mnemonic:"res",syntax:"res 0,d",mask:&[255,255],value:&[203,130],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb83",mnemonic:"res",syntax:"res 0,e",mask:&[255,255],value:&[203,131],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb84",mnemonic:"res",syntax:"res 0,h",mask:&[255,255],value:&[203,132],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb85",mnemonic:"res",syntax:"res 0,l",mask:&[255,255],value:&[203,133],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb86",mnemonic:"res",syntax:"res 0,(hl)",mask:&[255,255],value:&[203,134],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb87",mnemonic:"res",syntax:"res 0,a",mask:&[255,255],value:&[203,135],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb88",mnemonic:"res",syntax:"res 1,b",mask:&[255,255],value:&[203,136],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb89",mnemonic:"res",syntax:"res 1,c",mask:&[255,255],value:&[203,137],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb8a",mnemonic:"res",syntax:"res 1,d",mask:&[255,255],value:&[203,138],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb8b",mnemonic:"res",syntax:"res 1,e",mask:&[255,255],value:&[203,139],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb8c",mnemonic:"res",syntax:"res 1,h",mask:&[255,255],value:&[203,140],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb8d",mnemonic:"res",syntax:"res 1,l",mask:&[255,255],value:&[203,141],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb8e",mnemonic:"res",syntax:"res 1,(hl)",mask:&[255,255],value:&[203,142],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb8f",mnemonic:"res",syntax:"res 1,a",mask:&[255,255],value:&[203,143],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb90",mnemonic:"res",syntax:"res 2,b",mask:&[255,255],value:&[203,144],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb91",mnemonic:"res",syntax:"res 2,c",mask:&[255,255],value:&[203,145],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb92",mnemonic:"res",syntax:"res 2,d",mask:&[255,255],value:&[203,146],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb93",mnemonic:"res",syntax:"res 2,e",mask:&[255,255],value:&[203,147],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb94",mnemonic:"res",syntax:"res 2,h",mask:&[255,255],value:&[203,148],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb95",mnemonic:"res",syntax:"res 2,l",mask:&[255,255],value:&[203,149],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb96",mnemonic:"res",syntax:"res 2,(hl)",mask:&[255,255],value:&[203,150],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb97",mnemonic:"res",syntax:"res 2,a",mask:&[255,255],value:&[203,151],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb98",mnemonic:"res",syntax:"res 3,b",mask:&[255,255],value:&[203,152],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb99",mnemonic:"res",syntax:"res 3,c",mask:&[255,255],value:&[203,153],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb9a",mnemonic:"res",syntax:"res 3,d",mask:&[255,255],value:&[203,154],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb9b",mnemonic:"res",syntax:"res 3,e",mask:&[255,255],value:&[203,155],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb9c",mnemonic:"res",syntax:"res 3,h",mask:&[255,255],value:&[203,156],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb9d",mnemonic:"res",syntax:"res 3,l",mask:&[255,255],value:&[203,157],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb9e",mnemonic:"res",syntax:"res 3,(hl)",mask:&[255,255],value:&[203,158],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cb9f",mnemonic:"res",syntax:"res 3,a",mask:&[255,255],value:&[203,159],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cba0",mnemonic:"res",syntax:"res 4,b",mask:&[255,255],value:&[203,160],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cba1",mnemonic:"res",syntax:"res 4,c",mask:&[255,255],value:&[203,161],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cba2",mnemonic:"res",syntax:"res 4,d",mask:&[255,255],value:&[203,162],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cba3",mnemonic:"res",syntax:"res 4,e",mask:&[255,255],value:&[203,163],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cba4",mnemonic:"res",syntax:"res 4,h",mask:&[255,255],value:&[203,164],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cba5",mnemonic:"res",syntax:"res 4,l",mask:&[255,255],value:&[203,165],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cba6",mnemonic:"res",syntax:"res 4,(hl)",mask:&[255,255],value:&[203,166],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cba7",mnemonic:"res",syntax:"res 4,a",mask:&[255,255],value:&[203,167],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cba8",mnemonic:"res",syntax:"res 5,b",mask:&[255,255],value:&[203,168],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cba9",mnemonic:"res",syntax:"res 5,c",mask:&[255,255],value:&[203,169],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbaa",mnemonic:"res",syntax:"res 5,d",mask:&[255,255],value:&[203,170],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbab",mnemonic:"res",syntax:"res 5,e",mask:&[255,255],value:&[203,171],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbac",mnemonic:"res",syntax:"res 5,h",mask:&[255,255],value:&[203,172],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbad",mnemonic:"res",syntax:"res 5,l",mask:&[255,255],value:&[203,173],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbae",mnemonic:"res",syntax:"res 5,(hl)",mask:&[255,255],value:&[203,174],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbaf",mnemonic:"res",syntax:"res 5,a",mask:&[255,255],value:&[203,175],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbb0",mnemonic:"res",syntax:"res 6,b",mask:&[255,255],value:&[203,176],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbb1",mnemonic:"res",syntax:"res 6,c",mask:&[255,255],value:&[203,177],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbb2",mnemonic:"res",syntax:"res 6,d",mask:&[255,255],value:&[203,178],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbb3",mnemonic:"res",syntax:"res 6,e",mask:&[255,255],value:&[203,179],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbb4",mnemonic:"res",syntax:"res 6,h",mask:&[255,255],value:&[203,180],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbb5",mnemonic:"res",syntax:"res 6,l",mask:&[255,255],value:&[203,181],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbb6",mnemonic:"res",syntax:"res 6,(hl)",mask:&[255,255],value:&[203,182],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbb7",mnemonic:"res",syntax:"res 6,a",mask:&[255,255],value:&[203,183],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbb8",mnemonic:"res",syntax:"res 7,b",mask:&[255,255],value:&[203,184],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbb9",mnemonic:"res",syntax:"res 7,c",mask:&[255,255],value:&[203,185],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbba",mnemonic:"res",syntax:"res 7,d",mask:&[255,255],value:&[203,186],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbbb",mnemonic:"res",syntax:"res 7,e",mask:&[255,255],value:&[203,187],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbbc",mnemonic:"res",syntax:"res 7,h",mask:&[255,255],value:&[203,188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbbd",mnemonic:"res",syntax:"res 7,l",mask:&[255,255],value:&[203,189],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbbe",mnemonic:"res",syntax:"res 7,(hl)",mask:&[255,255],value:&[203,190],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbbf",mnemonic:"res",syntax:"res 7,a",mask:&[255,255],value:&[203,191],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbc0",mnemonic:"set",syntax:"set 0,b",mask:&[255,255],value:&[203,192],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbc1",mnemonic:"set",syntax:"set 0,c",mask:&[255,255],value:&[203,193],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbc2",mnemonic:"set",syntax:"set 0,d",mask:&[255,255],value:&[203,194],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbc3",mnemonic:"set",syntax:"set 0,e",mask:&[255,255],value:&[203,195],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbc4",mnemonic:"set",syntax:"set 0,h",mask:&[255,255],value:&[203,196],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbc5",mnemonic:"set",syntax:"set 0,l",mask:&[255,255],value:&[203,197],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbc6",mnemonic:"set",syntax:"set 0,(hl)",mask:&[255,255],value:&[203,198],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbc7",mnemonic:"set",syntax:"set 0,a",mask:&[255,255],value:&[203,199],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbc8",mnemonic:"set",syntax:"set 1,b",mask:&[255,255],value:&[203,200],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbc9",mnemonic:"set",syntax:"set 1,c",mask:&[255,255],value:&[203,201],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbca",mnemonic:"set",syntax:"set 1,d",mask:&[255,255],value:&[203,202],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbcb",mnemonic:"set",syntax:"set 1,e",mask:&[255,255],value:&[203,203],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbcc",mnemonic:"set",syntax:"set 1,h",mask:&[255,255],value:&[203,204],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbcd",mnemonic:"set",syntax:"set 1,l",mask:&[255,255],value:&[203,205],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbce",mnemonic:"set",syntax:"set 1,(hl)",mask:&[255,255],value:&[203,206],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbcf",mnemonic:"set",syntax:"set 1,a",mask:&[255,255],value:&[203,207],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbd0",mnemonic:"set",syntax:"set 2,b",mask:&[255,255],value:&[203,208],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbd1",mnemonic:"set",syntax:"set 2,c",mask:&[255,255],value:&[203,209],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbd2",mnemonic:"set",syntax:"set 2,d",mask:&[255,255],value:&[203,210],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbd3",mnemonic:"set",syntax:"set 2,e",mask:&[255,255],value:&[203,211],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbd4",mnemonic:"set",syntax:"set 2,h",mask:&[255,255],value:&[203,212],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbd5",mnemonic:"set",syntax:"set 2,l",mask:&[255,255],value:&[203,213],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbd6",mnemonic:"set",syntax:"set 2,(hl)",mask:&[255,255],value:&[203,214],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbd7",mnemonic:"set",syntax:"set 2,a",mask:&[255,255],value:&[203,215],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbd8",mnemonic:"set",syntax:"set 3,b",mask:&[255,255],value:&[203,216],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbd9",mnemonic:"set",syntax:"set 3,c",mask:&[255,255],value:&[203,217],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbda",mnemonic:"set",syntax:"set 3,d",mask:&[255,255],value:&[203,218],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbdb",mnemonic:"set",syntax:"set 3,e",mask:&[255,255],value:&[203,219],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbdc",mnemonic:"set",syntax:"set 3,h",mask:&[255,255],value:&[203,220],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbdd",mnemonic:"set",syntax:"set 3,l",mask:&[255,255],value:&[203,221],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbde",mnemonic:"set",syntax:"set 3,(hl)",mask:&[255,255],value:&[203,222],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbdf",mnemonic:"set",syntax:"set 3,a",mask:&[255,255],value:&[203,223],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbe0",mnemonic:"set",syntax:"set 4,b",mask:&[255,255],value:&[203,224],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbe1",mnemonic:"set",syntax:"set 4,c",mask:&[255,255],value:&[203,225],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbe2",mnemonic:"set",syntax:"set 4,d",mask:&[255,255],value:&[203,226],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbe3",mnemonic:"set",syntax:"set 4,e",mask:&[255,255],value:&[203,227],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbe4",mnemonic:"set",syntax:"set 4,h",mask:&[255,255],value:&[203,228],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbe5",mnemonic:"set",syntax:"set 4,l",mask:&[255,255],value:&[203,229],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbe6",mnemonic:"set",syntax:"set 4,(hl)",mask:&[255,255],value:&[203,230],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbe7",mnemonic:"set",syntax:"set 4,a",mask:&[255,255],value:&[203,231],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbe8",mnemonic:"set",syntax:"set 5,b",mask:&[255,255],value:&[203,232],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbe9",mnemonic:"set",syntax:"set 5,c",mask:&[255,255],value:&[203,233],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbea",mnemonic:"set",syntax:"set 5,d",mask:&[255,255],value:&[203,234],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbeb",mnemonic:"set",syntax:"set 5,e",mask:&[255,255],value:&[203,235],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbec",mnemonic:"set",syntax:"set 5,h",mask:&[255,255],value:&[203,236],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbed",mnemonic:"set",syntax:"set 5,l",mask:&[255,255],value:&[203,237],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbee",mnemonic:"set",syntax:"set 5,(hl)",mask:&[255,255],value:&[203,238],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbef",mnemonic:"set",syntax:"set 5,a",mask:&[255,255],value:&[203,239],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbf0",mnemonic:"set",syntax:"set 6,b",mask:&[255,255],value:&[203,240],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbf1",mnemonic:"set",syntax:"set 6,c",mask:&[255,255],value:&[203,241],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbf2",mnemonic:"set",syntax:"set 6,d",mask:&[255,255],value:&[203,242],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbf3",mnemonic:"set",syntax:"set 6,e",mask:&[255,255],value:&[203,243],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbf4",mnemonic:"set",syntax:"set 6,h",mask:&[255,255],value:&[203,244],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbf5",mnemonic:"set",syntax:"set 6,l",mask:&[255,255],value:&[203,245],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbf6",mnemonic:"set",syntax:"set 6,(hl)",mask:&[255,255],value:&[203,246],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbf7",mnemonic:"set",syntax:"set 6,a",mask:&[255,255],value:&[203,247],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbf8",mnemonic:"set",syntax:"set 7,b",mask:&[255,255],value:&[203,248],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbf9",mnemonic:"set",syntax:"set 7,c",mask:&[255,255],value:&[203,249],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbfa",mnemonic:"set",syntax:"set 7,d",mask:&[255,255],value:&[203,250],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbfb",mnemonic:"set",syntax:"set 7,e",mask:&[255,255],value:&[203,251],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbfc",mnemonic:"set",syntax:"set 7,h",mask:&[255,255],value:&[203,252],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbfd",mnemonic:"set",syntax:"set 7,l",mask:&[255,255],value:&[203,253],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbfe",mnemonic:"set",syntax:"set 7,(hl)",mask:&[255,255],value:&[203,254],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"cbff",mnemonic:"set",syntax:"set 7,a",mask:&[255,255],value:&[203,255],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:a0",mnemonic:"and",syntax:"and b",mask:&[255],value:&[160],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:a1",mnemonic:"and",syntax:"and c",mask:&[255],value:&[161],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:a2",mnemonic:"and",syntax:"and d",mask:&[255],value:&[162],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:a3",mnemonic:"and",syntax:"and e",mask:&[255],value:&[163],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:a4",mnemonic:"and",syntax:"and h",mask:&[255],value:&[164],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:a5",mnemonic:"and",syntax:"and l",mask:&[255],value:&[165],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:a6",mnemonic:"and",syntax:"and (hl)",mask:&[255],value:&[166],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:a7",mnemonic:"and",syntax:"and a",mask:&[255],value:&[167],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:a8",mnemonic:"xor",syntax:"xor b",mask:&[255],value:&[168],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:a9",mnemonic:"xor",syntax:"xor c",mask:&[255],value:&[169],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:aa",mnemonic:"xor",syntax:"xor d",mask:&[255],value:&[170],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:ab",mnemonic:"xor",syntax:"xor e",mask:&[255],value:&[171],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:ac",mnemonic:"xor",syntax:"xor h",mask:&[255],value:&[172],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:ad",mnemonic:"xor",syntax:"xor l",mask:&[255],value:&[173],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:ae",mnemonic:"xor",syntax:"xor (hl)",mask:&[255],value:&[174],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:af",mnemonic:"xor",syntax:"xor a",mask:&[255],value:&[175],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:b0",mnemonic:"or",syntax:"or b",mask:&[255],value:&[176],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:b1",mnemonic:"or",syntax:"or c",mask:&[255],value:&[177],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:b2",mnemonic:"or",syntax:"or d",mask:&[255],value:&[178],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:b3",mnemonic:"or",syntax:"or e",mask:&[255],value:&[179],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:b4",mnemonic:"or",syntax:"or h",mask:&[255],value:&[180],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:b5",mnemonic:"or",syntax:"or l",mask:&[255],value:&[181],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:b6",mnemonic:"or",syntax:"or (hl)",mask:&[255],value:&[182],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:b7",mnemonic:"or",syntax:"or a",mask:&[255],value:&[183],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:b8",mnemonic:"cp",syntax:"cp b",mask:&[255],value:&[184],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:b9",mnemonic:"cp",syntax:"cp c",mask:&[255],value:&[185],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:ba",mnemonic:"cp",syntax:"cp d",mask:&[255],value:&[186],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:bb",mnemonic:"cp",syntax:"cp e",mask:&[255],value:&[187],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:bc",mnemonic:"cp",syntax:"cp h",mask:&[255],value:&[188],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:bd",mnemonic:"cp",syntax:"cp l",mask:&[255],value:&[189],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:be",mnemonic:"cp",syntax:"cp (hl)",mask:&[255],value:&[190],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:bf",mnemonic:"cp",syntax:"cp a",mask:&[255],value:&[191],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:c7",mnemonic:"rst",syntax:"rst 0x00",mask:&[255],value:&[199],flow_control:"call",fixed_target:Some(0),target_mask:65535,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:cf",mnemonic:"rst",syntax:"rst 0x08",mask:&[255],value:&[207],flow_control:"call",fixed_target:Some(8),target_mask:65535,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:e6",mnemonic:"and",syntax:"and {imm8}",mask:&[255,0],value:&[230,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"alias:e9",mnemonic:"jp",syntax:"jp (hl)",mask:&[255],value:&[233],flow_control:"branch",fixed_target:None,target_mask:65535,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"alias:ee",mnemonic:"xor",syntax:"xor {imm8}",mask:&[255,0],value:&[238,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"alias:f6",mnemonic:"or",syntax:"or {imm8}",mask:&[255,0],value:&[246,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"alias:f8",mnemonic:"ldhl",syntax:"ldhl sp,{disp}",mask:&[255,0],value:&[248,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"alias:fe",mnemonic:"cp",syntax:"cp {imm8}",mask:&[255,0],value:&[254,0],flow_control:"next",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
];
pub const MAX_OPERANDS: usize = 1;
static ENCODING_IDS: &[(&str,usize)] = &[
("00",0),
("01",1),
("02",2),
("03",3),
("04",4),
("05",5),
("06",6),
("07",7),
("08",8),
("09",9),
("0a",10),
("0b",11),
("0c",12),
("0d",13),
("0e",14),
("0f",15),
("10",17),
("1000",16),
("11",18),
("12",19),
("13",20),
("14",21),
("15",22),
("16",23),
("17",24),
("18",25),
("19",26),
("1a",27),
("1b",28),
("1c",29),
("1d",30),
("1e",31),
("1f",32),
("20",33),
("21",34),
("22",35),
("23",36),
("24",37),
("25",38),
("26",39),
("27",40),
("28",41),
("29",42),
("2a",43),
("2b",44),
("2c",45),
("2d",46),
("2e",47),
("2f",48),
("30",49),
("31",50),
("32",51),
("33",52),
("34",53),
("35",54),
("36",55),
("37",56),
("38",57),
("39",58),
("3a",59),
("3b",60),
("3c",61),
("3d",62),
("3e",63),
("3f",64),
("40",65),
("41",66),
("42",67),
("43",68),
("44",69),
("45",70),
("46",71),
("47",72),
("48",73),
("49",74),
("4a",75),
("4b",76),
("4c",77),
("4d",78),
("4e",79),
("4f",80),
("50",81),
("51",82),
("52",83),
("53",84),
("54",85),
("55",86),
("56",87),
("57",88),
("58",89),
("59",90),
("5a",91),
("5b",92),
("5c",93),
("5d",94),
("5e",95),
("5f",96),
("60",97),
("61",98),
("62",99),
("63",100),
("64",101),
("65",102),
("66",103),
("67",104),
("68",105),
("69",106),
("6a",107),
("6b",108),
("6c",109),
("6d",110),
("6e",111),
("6f",112),
("70",113),
("71",114),
("72",115),
("73",116),
("74",117),
("75",118),
("76",119),
("77",120),
("78",121),
("79",122),
("7a",123),
("7b",124),
("7c",125),
("7d",126),
("7e",127),
("7f",128),
("80",129),
("81",130),
("82",131),
("83",132),
("84",133),
("85",134),
("86",135),
("87",136),
("88",137),
("89",138),
("8a",139),
("8b",140),
("8c",141),
("8d",142),
("8e",143),
("8f",144),
("90",145),
("91",146),
("92",147),
("93",148),
("94",149),
("95",150),
("96",151),
("97",152),
("98",153),
("99",154),
("9a",155),
("9b",156),
("9c",157),
("9d",158),
("9e",159),
("9f",160),
("a0",161),
("a1",162),
("a2",163),
("a3",164),
("a4",165),
("a5",166),
("a6",167),
("a7",168),
("a8",169),
("a9",170),
("aa",171),
("ab",172),
("ac",173),
("ad",174),
("ae",175),
("af",176),
("alias:a0",501),
("alias:a1",502),
("alias:a2",503),
("alias:a3",504),
("alias:a4",505),
("alias:a5",506),
("alias:a6",507),
("alias:a7",508),
("alias:a8",509),
("alias:a9",510),
("alias:aa",511),
("alias:ab",512),
("alias:ac",513),
("alias:ad",514),
("alias:ae",515),
("alias:af",516),
("alias:b0",517),
("alias:b1",518),
("alias:b2",519),
("alias:b3",520),
("alias:b4",521),
("alias:b5",522),
("alias:b6",523),
("alias:b7",524),
("alias:b8",525),
("alias:b9",526),
("alias:ba",527),
("alias:bb",528),
("alias:bc",529),
("alias:bd",530),
("alias:be",531),
("alias:bf",532),
("alias:c7",533),
("alias:cf",534),
("alias:e6",535),
("alias:e9",536),
("alias:ee",537),
("alias:f6",538),
("alias:f8",539),
("alias:fe",540),
("b0",177),
("b1",178),
("b2",179),
("b3",180),
("b4",181),
("b5",182),
("b6",183),
("b7",184),
("b8",185),
("b9",186),
("ba",187),
("bb",188),
("bc",189),
("bd",190),
("be",191),
("bf",192),
("c0",193),
("c1",194),
("c2",195),
("c3",196),
("c4",197),
("c5",198),
("c6",199),
("c7",200),
("c8",201),
("c9",202),
("ca",203),
("cb00",245),
("cb01",246),
("cb02",247),
("cb03",248),
("cb04",249),
("cb05",250),
("cb06",251),
("cb07",252),
("cb08",253),
("cb09",254),
("cb0a",255),
("cb0b",256),
("cb0c",257),
("cb0d",258),
("cb0e",259),
("cb0f",260),
("cb10",261),
("cb11",262),
("cb12",263),
("cb13",264),
("cb14",265),
("cb15",266),
("cb16",267),
("cb17",268),
("cb18",269),
("cb19",270),
("cb1a",271),
("cb1b",272),
("cb1c",273),
("cb1d",274),
("cb1e",275),
("cb1f",276),
("cb20",277),
("cb21",278),
("cb22",279),
("cb23",280),
("cb24",281),
("cb25",282),
("cb26",283),
("cb27",284),
("cb28",285),
("cb29",286),
("cb2a",287),
("cb2b",288),
("cb2c",289),
("cb2d",290),
("cb2e",291),
("cb2f",292),
("cb30",293),
("cb31",294),
("cb32",295),
("cb33",296),
("cb34",297),
("cb35",298),
("cb36",299),
("cb37",300),
("cb38",301),
("cb39",302),
("cb3a",303),
("cb3b",304),
("cb3c",305),
("cb3d",306),
("cb3e",307),
("cb3f",308),
("cb40",309),
("cb41",310),
("cb42",311),
("cb43",312),
("cb44",313),
("cb45",314),
("cb46",315),
("cb47",316),
("cb48",317),
("cb49",318),
("cb4a",319),
("cb4b",320),
("cb4c",321),
("cb4d",322),
("cb4e",323),
("cb4f",324),
("cb50",325),
("cb51",326),
("cb52",327),
("cb53",328),
("cb54",329),
("cb55",330),
("cb56",331),
("cb57",332),
("cb58",333),
("cb59",334),
("cb5a",335),
("cb5b",336),
("cb5c",337),
("cb5d",338),
("cb5e",339),
("cb5f",340),
("cb60",341),
("cb61",342),
("cb62",343),
("cb63",344),
("cb64",345),
("cb65",346),
("cb66",347),
("cb67",348),
("cb68",349),
("cb69",350),
("cb6a",351),
("cb6b",352),
("cb6c",353),
("cb6d",354),
("cb6e",355),
("cb6f",356),
("cb70",357),
("cb71",358),
("cb72",359),
("cb73",360),
("cb74",361),
("cb75",362),
("cb76",363),
("cb77",364),
("cb78",365),
("cb79",366),
("cb7a",367),
("cb7b",368),
("cb7c",369),
("cb7d",370),
("cb7e",371),
("cb7f",372),
("cb80",373),
("cb81",374),
("cb82",375),
("cb83",376),
("cb84",377),
("cb85",378),
("cb86",379),
("cb87",380),
("cb88",381),
("cb89",382),
("cb8a",383),
("cb8b",384),
("cb8c",385),
("cb8d",386),
("cb8e",387),
("cb8f",388),
("cb90",389),
("cb91",390),
("cb92",391),
("cb93",392),
("cb94",393),
("cb95",394),
("cb96",395),
("cb97",396),
("cb98",397),
("cb99",398),
("cb9a",399),
("cb9b",400),
("cb9c",401),
("cb9d",402),
("cb9e",403),
("cb9f",404),
("cba0",405),
("cba1",406),
("cba2",407),
("cba3",408),
("cba4",409),
("cba5",410),
("cba6",411),
("cba7",412),
("cba8",413),
("cba9",414),
("cbaa",415),
("cbab",416),
("cbac",417),
("cbad",418),
("cbae",419),
("cbaf",420),
("cbb0",421),
("cbb1",422),
("cbb2",423),
("cbb3",424),
("cbb4",425),
("cbb5",426),
("cbb6",427),
("cbb7",428),
("cbb8",429),
("cbb9",430),
("cbba",431),
("cbbb",432),
("cbbc",433),
("cbbd",434),
("cbbe",435),
("cbbf",436),
("cbc0",437),
("cbc1",438),
("cbc2",439),
("cbc3",440),
("cbc4",441),
("cbc5",442),
("cbc6",443),
("cbc7",444),
("cbc8",445),
("cbc9",446),
("cbca",447),
("cbcb",448),
("cbcc",449),
("cbcd",450),
("cbce",451),
("cbcf",452),
("cbd0",453),
("cbd1",454),
("cbd2",455),
("cbd3",456),
("cbd4",457),
("cbd5",458),
("cbd6",459),
("cbd7",460),
("cbd8",461),
("cbd9",462),
("cbda",463),
("cbdb",464),
("cbdc",465),
("cbdd",466),
("cbde",467),
("cbdf",468),
("cbe0",469),
("cbe1",470),
("cbe2",471),
("cbe3",472),
("cbe4",473),
("cbe5",474),
("cbe6",475),
("cbe7",476),
("cbe8",477),
("cbe9",478),
("cbea",479),
("cbeb",480),
("cbec",481),
("cbed",482),
("cbee",483),
("cbef",484),
("cbf0",485),
("cbf1",486),
("cbf2",487),
("cbf3",488),
("cbf4",489),
("cbf5",490),
("cbf6",491),
("cbf7",492),
("cbf8",493),
("cbf9",494),
("cbfa",495),
("cbfb",496),
("cbfc",497),
("cbfd",498),
("cbfe",499),
("cbff",500),
("cc",204),
("cd",205),
("ce",206),
("cf",207),
("d0",208),
("d1",209),
("d2",210),
("d4",211),
("d5",212),
("d6",213),
("d7",214),
("d8",215),
("d9",216),
("da",217),
("dc",218),
("de",219),
("df",220),
("e0",221),
("e1",222),
("e2",223),
("e5",224),
("e6",225),
("e7",226),
("e8",227),
("e9",228),
("ea",229),
("ee",230),
("ef",231),
("f0",232),
("f1",233),
("f2",234),
("f3",235),
("f5",236),
("f6",237),
("f7",238),
("f8",239),
("f9",240),
("fa",241),
("fb",242),
("fe",243),
("ff",244),
];
pub static UNSUPPORTED: &[(&str,&str)] = &[
];
pub const DISPATCH_BYTE: usize = 0;
static ENCODING_FAULTS: &[EncodingFaultPattern] = &[
];
// (instruction bit, zero child/start, one child/count); u32::MAX marks a leaf.
static DECODE_TREE:&[(u32,u32,u32)]=&[
(6,1,34),
(0,2,19),
(1,3,12),
(2,4,9),
(3,5,8),
(4,6,7),
(4294967295,0,4),
(4294967295,4,5),
(4294967295,9,8),
(3,10,11),
(4294967295,17,8),
(4294967295,25,8),
(2,13,16),
(3,14,15),
(4294967295,33,8),
(4294967295,41,8),
(3,17,18),
(4294967295,49,8),
(4294967295,57,8),
(1,20,27),
(2,21,24),
(3,22,23),
(4294967295,65,8),
(4294967295,73,8),
(3,25,26),
(4294967295,81,8),
(4294967295,89,8),
(2,28,31),
(3,29,30),
(4294967295,97,8),
(4294967295,105,8),
(3,32,33),
(4294967295,113,8),
(4294967295,121,8),
(7,35,50),
(0,36,43),
(1,37,40),
(2,38,39),
(4294967295,129,8),
(4294967295,137,8),
(2,41,42),
(4294967295,145,8),
(4294967295,153,8),
(1,44,47),
(2,45,46),
(4294967295,161,8),
(4294967295,169,8),
(2,48,49),
(4294967295,177,8),
(4294967295,185,8),
(0,51,58),
(3,52,55),
(4,53,54),
(4294967295,193,7),
(4294967295,200,7),
(4,56,57),
(4294967295,207,7),
(4294967295,214,7),
(3,59,62),
(4,60,61),
(4294967295,221,7),
(4294967295,228,7),
(1,63,64),
(4294967295,235,5),
(2,65,130),
(4,66,129),
(8,67,98),
(9,68,83),
(10,69,76),
(11,70,73),
(12,71,72),
(4294967295,240,8),
(4294967295,248,8),
(12,74,75),
(4294967295,256,8),
(4294967295,264,8),
(11,77,80),
(12,78,79),
(4294967295,272,8),
(4294967295,280,8),
(12,81,82),
(4294967295,288,8),
(4294967295,296,8),
(10,84,91),
(11,85,88),
(12,86,87),
(4294967295,304,8),
(4294967295,312,8),
(12,89,90),
(4294967295,320,8),
(4294967295,328,8),
(11,92,95),
(12,93,94),
(4294967295,336,8),
(4294967295,344,8),
(12,96,97),
(4294967295,352,8),
(4294967295,360,8),
(9,99,114),
(10,100,107),
(11,101,104),
(12,102,103),
(4294967295,368,8),
(4294967295,376,8),
(12,105,106),
(4294967295,384,8),
(4294967295,392,8),
(11,108,111),
(12,109,110),
(4294967295,400,8),
(4294967295,408,8),
(12,112,113),
(4294967295,416,8),
(4294967295,424,8),
(10,115,122),
(11,116,119),
(12,117,118),
(4294967295,432,8),
(4294967295,440,8),
(12,120,121),
(4294967295,448,8),
(4294967295,456,8),
(11,123,126),
(12,124,125),
(4294967295,464,8),
(4294967295,472,8),
(12,127,128),
(4294967295,480,8),
(4294967295,488,8),
(4294967295,496,1),
(4294967295,497,4),
];
static DECODE_CANDIDATES:&[u32]=&[0,33,129,161,16,17,49,145,177,8,25,41,57,137,153,169,185,4,21,37,53,133,149,165,181,12,29,45,61,141,157,173,189,2,19,35,51,131,147,163,179,10,27,43,59,139,155,171,187,6,23,39,55,135,151,167,183,14,31,47,63,143,159,175,191,1,18,34,50,130,146,162,178,9,26,42,58,138,154,170,186,5,22,38,54,134,150,166,182,13,30,46,62,142,158,174,190,3,20,36,52,132,148,164,180,11,28,44,60,140,156,172,188,7,24,40,56,136,152,168,184,15,32,48,64,144,160,176,192,65,73,81,89,97,105,113,121,69,77,85,93,101,109,117,125,67,75,83,91,99,107,115,123,71,79,87,95,103,111,119,127,66,74,82,90,98,106,114,122,70,78,86,94,102,110,118,126,68,76,84,92,100,108,116,124,72,80,88,96,104,112,120,128,193,195,197,199,221,223,225,208,210,211,213,232,234,237,201,203,204,206,227,229,230,215,217,218,219,239,241,243,194,196,198,200,222,224,226,209,212,214,233,235,236,238,202,205,216,228,240,245,277,309,341,373,405,437,469,261,293,325,357,389,421,453,485,253,285,317,349,381,413,445,477,269,301,333,365,397,429,461,493,249,281,313,345,377,409,441,473,265,297,329,361,393,425,457,489,257,289,321,353,385,417,449,481,273,305,337,369,401,433,465,497,247,279,311,343,375,407,439,471,263,295,327,359,391,423,455,487,255,287,319,351,383,415,447,479,271,303,335,367,399,431,463,495,251,283,315,347,379,411,443,475,267,299,331,363,395,427,459,491,259,291,323,355,387,419,451,483,275,307,339,371,403,435,467,499,246,278,310,342,374,406,438,470,262,294,326,358,390,422,454,486,254,286,318,350,382,414,446,478,270,302,334,366,398,430,462,494,250,282,314,346,378,410,442,474,266,298,330,362,394,426,458,490,258,290,322,354,386,418,450,482,274,306,338,370,402,434,466,498,248,280,312,344,376,408,440,472,264,296,328,360,392,424,456,488,256,288,320,352,384,416,448,480,272,304,336,368,400,432,464,496,252,284,316,348,380,412,444,476,268,300,332,364,396,428,460,492,260,292,324,356,388,420,452,484,276,308,340,372,404,436,468,500,242,207,220,231,244,];
static DECODE_ORDER:&[u32]=&[16,245,246,247,248,249,250,251,252,253,254,255,256,257,258,259,260,261,262,263,264,265,266,267,268,269,270,271,272,273,274,275,276,277,278,279,280,281,282,283,284,285,286,287,288,289,290,291,292,293,294,295,296,297,298,299,300,301,302,303,304,305,306,307,308,309,310,311,312,313,314,315,316,317,318,319,320,321,322,323,324,325,326,327,328,329,330,331,332,333,334,335,336,337,338,339,340,341,342,343,344,345,346,347,348,349,350,351,352,353,354,355,356,357,358,359,360,361,362,363,364,365,366,367,368,369,370,371,372,373,374,375,376,377,378,379,380,381,382,383,384,385,386,387,388,389,390,391,392,393,394,395,396,397,398,399,400,401,402,403,404,405,406,407,408,409,410,411,412,413,414,415,416,417,418,419,420,421,422,423,424,425,426,427,428,429,430,431,432,433,434,435,436,437,438,439,440,441,442,443,444,445,446,447,448,449,450,451,452,453,454,455,456,457,458,459,460,461,462,463,464,465,466,467,468,469,470,471,472,473,474,475,476,477,478,479,480,481,482,483,484,485,486,487,488,489,490,491,492,493,494,495,496,497,498,499,500,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32,33,34,35,36,37,38,39,40,41,42,43,44,45,46,47,48,49,50,51,52,53,54,55,56,57,58,59,60,61,62,63,64,65,66,67,68,69,70,71,72,73,74,75,76,77,78,79,80,81,82,83,84,85,86,87,88,89,90,91,92,93,94,95,96,97,98,99,100,101,102,103,104,105,106,107,108,109,110,111,112,113,114,115,116,117,118,119,120,121,122,123,124,125,126,127,128,129,130,131,132,133,134,135,136,137,138,139,140,141,142,143,144,145,146,147,148,149,150,151,152,153,154,155,156,157,158,159,160,161,162,163,164,165,166,167,168,169,170,171,172,173,174,175,176,177,178,179,180,181,182,183,184,185,186,187,188,189,190,191,192,193,194,195,196,197,198,199,200,201,202,203,204,205,206,207,208,209,210,211,212,213,214,215,216,217,218,219,220,221,222,223,224,225,226,227,228,229,230,231,232,233,234,235,236,237,238,239,240,241,242,243,244,];
static ASSEMBLY_LITERALS:&[u64]=&[131072,576460752303423553,13835058059711348746,1125900980584450,1125899906842626,281475513581568,2305843009213693953,288230376152236032,17318281216,324268246289089024,140752789176322,281476587323392,1125902054326272,576742227280134144,1073743872,16386,13835058055282163712,13835058055282163712,2305843286239084544,4611686018595178497,4648840715353194496,4612811918334230528,281475043819520,2305843009230471168,4611686018427387904,0,328771843768975872,140748259330048,36310272062783488,1125900175278080,72339069014638592,275012124672,131072,4297326592,18023469480411136,4899916703967740032,37154696925806600,37154696925806592,281474977234944,18014398509547520,576460752303423488,2251799813693440,288309815866819088,141057463943296,281474977234952,1688849860263936,281474976718848,281474976710784,1125899906842624,4299161600,2305843009213759520,14123289256201814032,1125899911036992,1126175053448192,72339343892808704,288230685523575808,1,4503599627501568,1441160951733682688,9223513059958980624,281492160774144,1125917086711808,9223653511831486464,140746078289920,256,2305851805306716161,2305843009213694977,2305844108725321729,2305843009213694081,2305843026393563137,2305843009482129409,2305843284092126337,2305843009213702145,1074268160,562951027165184,1073809408,70369817921536,1073744896,1073743880,141013440531456,9007200328484864,2882303761533894656,2305843009264025600,2341871806249435136,2305843009234665472,2306405959183892480,2305851805323493376,2305843284113097728,2305843009498906624,292191993856,275012124674,277159608320,2305843284225818624,275045679104,275012386816,4611686293440037888,275012124688,18014398543101952,54043195528511488,18014398513741824,22517998136918016,18014398509580288,18014398509548032,22518273015350272,306244774661259264,36310271995674752,281474978807936,4785074604081280,281474976972928,351843720888448,282024732524672,281749855405184,281475010265216,288230686060446720,864691437826999296,288230685590684672,360288279561503744,288230685524100096,288230685523584000,1101659111424,4899916703950963712,140746078289936,140763258159104,140746078289922,140748225773568,288371122230001664,4644345705660416,141023104205824,141020956196864,140874927309328,140892107178496,140874927309314,140877074792960,288371251079021056,4644474554679808,141151953225216,141149805216256,8796101410960,8813281280128,8796101410946,8798248894592,288239172253122688,4512395728781440,9073127326848,9070979317888,4402341478417,4419521347585,4402341478403,4404488962049,288234778493190145,4508001968848897,4679367394305,4677219385345,8389008,17188258176,8388994,2155872640,288230376160100736,4503599635759488,277034304896,274886295936,422212466114576,422229645983744,422212466114562,422214613598208,288652588617826304,4925812093485056,422489492030464,422487344021504,100663312,17280532480,100663298,2248146944,288230376252375040,4503599728033792,277126579200,274978570240,100663312,17280532480,100663298,2248146944,288230376252375040,4503599728033792,277126579200,274978570240,68719477264,85899346432,68719477250,70866960896,288230444871188992,4503668346847744,345745393152,343597384192,18014408173158400,13421772800,2097176,0,17747075399680,4466766024704,140874927309312,10737418498,35433480192,1073741824,563018672898048,17609365914176,17609365913600,8796101410944,8590196994,18014537022177280,144115192437932032,4194448,19808661798912,2305847407260238336,4402341478401,2305843292681535746,550829555712,1073741824,9007336693694464,17609365921920,8388992,2305843017837183234,4629700416941064192,4295491648,13853076851842351105,4398046544392,422212466114560,4503608485740802,2305843009213760256,16448,4611686018561605632,100663296,558614184194,18014400925409280,4611756391466532864,306249175123632128,0,1200666697564160,100663296,288230384741646598,1172070873998295040,2305843009213763632,140748225773568,0,68719477248,297237583996387586,289356276058554368,288230376151777280,288371113640067072,288230376151719936,288231475663339520,288230393331580928,288230651029890048,288230376152236032,2147500032,4611686018427404288,268451840,288230376151728128,4210688,49152,576461027181609984,16386,268435456,288230376151711744,33554432,36028797018963968,262144,4096,54043470406353920,4611686018427387904,140737488355328,16384,17592186044416,1024,274877906944,2147483648,309237648384,131072,137443147776,4503737066323968,137439477760,563087392374784,137438961664,137438953536,1126312223704072,72057731476881408,72057594037927944,72057611217797120,72057594037927937,72057596185411584,360287970189639680,76561193665298432,72057871063319560,72057731476881408,4613937818241073152,4613937818241204224,4614219293217783808,4613937818241089536,4613942216287584256,4613937852600811520,4613938093120046080,4613937818243170304,268435584,288230376151711872,33554560,36028797018964096,262272,4224,54043470406354048,4611686018427388032,19140298953195521,18014399046418433,18155136534708225,18014399046361089,18015498557980673,18014416226222081,18014673924793345,18014399046877185,571490304,72057594575863808,542130176,9007199792676864,538001408,537936896,9007474671109120,576460752841359360,2251800618991618,2251802766475264,4613937819046379520,2251800618991616,38280597637955584,2814750572412928,2252075497423872,2251817798860800,5498095140864,4398583513216,4536022466560,4398583513104,4400730996736,4398617067520,4673461945360,4398583514112,72198332063219712,72268700807331840,72198332063162368,72207128156176384,72198332063154304,72198332063154177,72207403034608640,73324231969996800,72057594574815264,541081632,4503600164257824,537411616,70369281064992,1100048515104,275415319584,570441760,17594870923264,4611703611150827520,17592991875072,288247968875151360,17592727633920,17592723472384,576478619904771072,17592723439618,9126807680,146565761024,9126807560,26306676736,2305843018340501504,36028806145771520,301185108992,1108638435328,1125899940398081,33620993,140737521910785,33563649,1099545183233,17213424641,274911994881,34079745,1374423089153,72058968427462657,1374393729025,9008573644275713,1374389600257,1374389535745,9008573644801025,576462126692958209,4503599627370627,4503601774854273,4616189618054758529,4503599895806081,40532396646334593,5066549580791937,4503874774238337,4503616807239809,1236950581253,137438953605,137438953477,137438953493,139586437125,137472507909,412317385749,137438954501,65545,70368744243209,73737,8796093087753,65673,65545,9070971520009,1125899906908169,72057612291538945,18257805313,4503617880981505,18254135297,70386997788673,1117765238785,293132043265,18287165441,17594333528065,4611703610613432321,17592454479873,288247968337756161,17592190238721,17592186077185,576478619367900161,17592186044419,288230378299195521,288230515738148865,288230378299195401,288230395479064577,2594073387512889345,324259175318159361,288230670357496833,288231477810823169,1125899923619905,16842817,140737505132609,16785473,1099528405057,17196646465,274895217729,17301569,18014398543052864,90071992547426368,18014398513692736,27021597764239424,18014398509563968,18014398509499456,27021872642671680,594475150812921920,269484098,2416967744,4611686018696872000,269484096,36028797288448064,562950222905408,275147916352,17449353280,2257297371824192,2256197860196544,2256335299149888,2256197860196432,2256200007680064,2256197893750848,2256472738628688,2256197860197440,72057594038124608,72127962782236736,72057594038067264,72066390131081280,72057594038059200,72057594038059073,72066665009513536,73183493944901696,72339069014638688,281474980905056,4785074604081248,281474977235040,351843720888416,282574488338528,281749855143008,281475010265184,2148024384,4611686018427928640,268976192,288230376152252480,4735040,573504,576461027181872192,540738,35192962023616,35330400976960,35192962023496,35210141892672,2305878202175717440,36063989980987456,35485020324928,36292473651264,1081344,35184373137408,1052672,4398047559680,1048608,9223372036855824384,288235049077179392,281474977759232,144115188142964736,75497472,9007199321849856,68157440,140737555464192,2199090364416,309305803776,67108864,144115188075855872,8388608,9007199254740992,1048576,140737488355328,2199023255552,309238694912,67108864,4,8589934592,9223372036854775808,536870912,144115188075855872,1125899906842624,275952698368,68719476736,10754195714,10737420546,1048576,1126174785799168,67108864,0,306253570758475776,0,];
const MAX_INSTRUCTION_BYTES:usize=3;
const MAX_SYNTAX_OPERANDS:usize=1;
struct Syntax{pattern:&'static[u8],display:&'static str,parts:&'static[(u32,u32)]}
static SYNTAXES:&[Syntax]=&[
Syntax{pattern:b"nop",display:"nop",parts:&[(0,3),]},
Syntax{pattern:b"ldbc,\xff\x00",display:"ld bc,{imm16}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"ld(bc),a",display:"ld (bc),a",parts:&[(0,9),]},
Syntax{pattern:b"incbc",display:"inc bc",parts:&[(0,6),]},
Syntax{pattern:b"incb",display:"inc b",parts:&[(0,5),]},
Syntax{pattern:b"decb",display:"dec b",parts:&[(0,5),]},
Syntax{pattern:b"ldb,\xff\x00",display:"ld b,{imm8}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"rlca",display:"rlca",parts:&[(0,4),]},
Syntax{pattern:b"ld(\xff\x00),sp",display:"ld ({imm16}),sp",parts:&[(0,4),(0,u32::MAX),(11,15),]},
Syntax{pattern:b"addhl,bc",display:"add hl,bc",parts:&[(0,9),]},
Syntax{pattern:b"lda,(bc)",display:"ld a,(bc)",parts:&[(0,9),]},
Syntax{pattern:b"decbc",display:"dec bc",parts:&[(0,6),]},
Syntax{pattern:b"incc",display:"inc c",parts:&[(0,5),]},
Syntax{pattern:b"decc",display:"dec c",parts:&[(0,5),]},
Syntax{pattern:b"ldc,\xff\x00",display:"ld c,{imm8}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"rrca",display:"rrca",parts:&[(0,4),]},
Syntax{pattern:b"stop",display:"stop",parts:&[(0,4),]},
Syntax{pattern:b"stop\xff\x00",display:"stop {imm8}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"ldde,\xff\x00",display:"ld de,{imm16}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"ld(de),a",display:"ld (de),a",parts:&[(0,9),]},
Syntax{pattern:b"incde",display:"inc de",parts:&[(0,6),]},
Syntax{pattern:b"incd",display:"inc d",parts:&[(0,5),]},
Syntax{pattern:b"decd",display:"dec d",parts:&[(0,5),]},
Syntax{pattern:b"ldd,\xff\x00",display:"ld d,{imm8}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"rla",display:"rla",parts:&[(0,3),]},
Syntax{pattern:b"jr\xff\x00",display:"jr {target}",parts:&[(0,3),(0,u32::MAX),]},
Syntax{pattern:b"addhl,de",display:"add hl,de",parts:&[(0,9),]},
Syntax{pattern:b"lda,(de)",display:"ld a,(de)",parts:&[(0,9),]},
Syntax{pattern:b"decde",display:"dec de",parts:&[(0,6),]},
Syntax{pattern:b"ince",display:"inc e",parts:&[(0,5),]},
Syntax{pattern:b"dece",display:"dec e",parts:&[(0,5),]},
Syntax{pattern:b"lde,\xff\x00",display:"ld e,{imm8}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"rra",display:"rra",parts:&[(0,3),]},
Syntax{pattern:b"jrnz,\xff\x00",display:"jr nz,{target}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"ldhl,\xff\x00",display:"ld hl,{imm16}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"ld(hl+),a",display:"ld (hl+),a",parts:&[(0,10),]},
Syntax{pattern:b"inchl",display:"inc hl",parts:&[(0,6),]},
Syntax{pattern:b"inch",display:"inc h",parts:&[(0,5),]},
Syntax{pattern:b"dech",display:"dec h",parts:&[(0,5),]},
Syntax{pattern:b"ldh,\xff\x00",display:"ld h,{imm8}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"daa",display:"daa",parts:&[(0,3),]},
Syntax{pattern:b"jrz,\xff\x00",display:"jr z,{target}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"addhl,hl",display:"add hl,hl",parts:&[(0,9),]},
Syntax{pattern:b"lda,(hl+)",display:"ld a,(hl+)",parts:&[(0,10),]},
Syntax{pattern:b"dechl",display:"dec hl",parts:&[(0,6),]},
Syntax{pattern:b"incl",display:"inc l",parts:&[(0,5),]},
Syntax{pattern:b"decl",display:"dec l",parts:&[(0,5),]},
Syntax{pattern:b"ldl,\xff\x00",display:"ld l,{imm8}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"cpl",display:"cpl",parts:&[(0,3),]},
Syntax{pattern:b"jrnc,\xff\x00",display:"jr nc,{target}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"ldsp,\xff\x00",display:"ld sp,{imm16}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"ld(hl-),a",display:"ld (hl-),a",parts:&[(0,10),]},
Syntax{pattern:b"incsp",display:"inc sp",parts:&[(0,6),]},
Syntax{pattern:b"inc(hl)",display:"inc (hl)",parts:&[(0,8),]},
Syntax{pattern:b"dec(hl)",display:"dec (hl)",parts:&[(0,8),]},
Syntax{pattern:b"ld(hl),\xff\x00",display:"ld (hl),{imm8}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"scf",display:"scf",parts:&[(0,3),]},
Syntax{pattern:b"jrc,\xff\x00",display:"jr c,{target}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"addhl,sp",display:"add hl,sp",parts:&[(0,9),]},
Syntax{pattern:b"lda,(hl-)",display:"ld a,(hl-)",parts:&[(0,10),]},
Syntax{pattern:b"decsp",display:"dec sp",parts:&[(0,6),]},
Syntax{pattern:b"inca",display:"inc a",parts:&[(0,5),]},
Syntax{pattern:b"deca",display:"dec a",parts:&[(0,5),]},
Syntax{pattern:b"lda,\xff\x00",display:"ld a,{imm8}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"ccf",display:"ccf",parts:&[(0,3),]},
Syntax{pattern:b"ldb,b",display:"ld b,b",parts:&[(0,6),]},
Syntax{pattern:b"ldb,c",display:"ld b,c",parts:&[(0,6),]},
Syntax{pattern:b"ldb,d",display:"ld b,d",parts:&[(0,6),]},
Syntax{pattern:b"ldb,e",display:"ld b,e",parts:&[(0,6),]},
Syntax{pattern:b"ldb,h",display:"ld b,h",parts:&[(0,6),]},
Syntax{pattern:b"ldb,l",display:"ld b,l",parts:&[(0,6),]},
Syntax{pattern:b"ldb,(hl)",display:"ld b,(hl)",parts:&[(0,9),]},
Syntax{pattern:b"ldb,a",display:"ld b,a",parts:&[(0,6),]},
Syntax{pattern:b"ldc,b",display:"ld c,b",parts:&[(0,6),]},
Syntax{pattern:b"ldc,c",display:"ld c,c",parts:&[(0,6),]},
Syntax{pattern:b"ldc,d",display:"ld c,d",parts:&[(0,6),]},
Syntax{pattern:b"ldc,e",display:"ld c,e",parts:&[(0,6),]},
Syntax{pattern:b"ldc,h",display:"ld c,h",parts:&[(0,6),]},
Syntax{pattern:b"ldc,l",display:"ld c,l",parts:&[(0,6),]},
Syntax{pattern:b"ldc,(hl)",display:"ld c,(hl)",parts:&[(0,9),]},
Syntax{pattern:b"ldc,a",display:"ld c,a",parts:&[(0,6),]},
Syntax{pattern:b"ldd,b",display:"ld d,b",parts:&[(0,6),]},
Syntax{pattern:b"ldd,c",display:"ld d,c",parts:&[(0,6),]},
Syntax{pattern:b"ldd,d",display:"ld d,d",parts:&[(0,6),]},
Syntax{pattern:b"ldd,e",display:"ld d,e",parts:&[(0,6),]},
Syntax{pattern:b"ldd,h",display:"ld d,h",parts:&[(0,6),]},
Syntax{pattern:b"ldd,l",display:"ld d,l",parts:&[(0,6),]},
Syntax{pattern:b"ldd,(hl)",display:"ld d,(hl)",parts:&[(0,9),]},
Syntax{pattern:b"ldd,a",display:"ld d,a",parts:&[(0,6),]},
Syntax{pattern:b"lde,b",display:"ld e,b",parts:&[(0,6),]},
Syntax{pattern:b"lde,c",display:"ld e,c",parts:&[(0,6),]},
Syntax{pattern:b"lde,d",display:"ld e,d",parts:&[(0,6),]},
Syntax{pattern:b"lde,e",display:"ld e,e",parts:&[(0,6),]},
Syntax{pattern:b"lde,h",display:"ld e,h",parts:&[(0,6),]},
Syntax{pattern:b"lde,l",display:"ld e,l",parts:&[(0,6),]},
Syntax{pattern:b"lde,(hl)",display:"ld e,(hl)",parts:&[(0,9),]},
Syntax{pattern:b"lde,a",display:"ld e,a",parts:&[(0,6),]},
Syntax{pattern:b"ldh,b",display:"ld h,b",parts:&[(0,6),]},
Syntax{pattern:b"ldh,c",display:"ld h,c",parts:&[(0,6),]},
Syntax{pattern:b"ldh,d",display:"ld h,d",parts:&[(0,6),]},
Syntax{pattern:b"ldh,e",display:"ld h,e",parts:&[(0,6),]},
Syntax{pattern:b"ldh,h",display:"ld h,h",parts:&[(0,6),]},
Syntax{pattern:b"ldh,l",display:"ld h,l",parts:&[(0,6),]},
Syntax{pattern:b"ldh,(hl)",display:"ld h,(hl)",parts:&[(0,9),]},
Syntax{pattern:b"ldh,a",display:"ld h,a",parts:&[(0,6),]},
Syntax{pattern:b"ldl,b",display:"ld l,b",parts:&[(0,6),]},
Syntax{pattern:b"ldl,c",display:"ld l,c",parts:&[(0,6),]},
Syntax{pattern:b"ldl,d",display:"ld l,d",parts:&[(0,6),]},
Syntax{pattern:b"ldl,e",display:"ld l,e",parts:&[(0,6),]},
Syntax{pattern:b"ldl,h",display:"ld l,h",parts:&[(0,6),]},
Syntax{pattern:b"ldl,l",display:"ld l,l",parts:&[(0,6),]},
Syntax{pattern:b"ldl,(hl)",display:"ld l,(hl)",parts:&[(0,9),]},
Syntax{pattern:b"ldl,a",display:"ld l,a",parts:&[(0,6),]},
Syntax{pattern:b"ld(hl),b",display:"ld (hl),b",parts:&[(0,9),]},
Syntax{pattern:b"ld(hl),c",display:"ld (hl),c",parts:&[(0,9),]},
Syntax{pattern:b"ld(hl),d",display:"ld (hl),d",parts:&[(0,9),]},
Syntax{pattern:b"ld(hl),e",display:"ld (hl),e",parts:&[(0,9),]},
Syntax{pattern:b"ld(hl),h",display:"ld (hl),h",parts:&[(0,9),]},
Syntax{pattern:b"ld(hl),l",display:"ld (hl),l",parts:&[(0,9),]},
Syntax{pattern:b"halt",display:"halt",parts:&[(0,4),]},
Syntax{pattern:b"ld(hl),a",display:"ld (hl),a",parts:&[(0,9),]},
Syntax{pattern:b"lda,b",display:"ld a,b",parts:&[(0,6),]},
Syntax{pattern:b"lda,c",display:"ld a,c",parts:&[(0,6),]},
Syntax{pattern:b"lda,d",display:"ld a,d",parts:&[(0,6),]},
Syntax{pattern:b"lda,e",display:"ld a,e",parts:&[(0,6),]},
Syntax{pattern:b"lda,h",display:"ld a,h",parts:&[(0,6),]},
Syntax{pattern:b"lda,l",display:"ld a,l",parts:&[(0,6),]},
Syntax{pattern:b"lda,(hl)",display:"ld a,(hl)",parts:&[(0,9),]},
Syntax{pattern:b"lda,a",display:"ld a,a",parts:&[(0,6),]},
Syntax{pattern:b"adda,b",display:"add a,b",parts:&[(0,7),]},
Syntax{pattern:b"adda,c",display:"add a,c",parts:&[(0,7),]},
Syntax{pattern:b"adda,d",display:"add a,d",parts:&[(0,7),]},
Syntax{pattern:b"adda,e",display:"add a,e",parts:&[(0,7),]},
Syntax{pattern:b"adda,h",display:"add a,h",parts:&[(0,7),]},
Syntax{pattern:b"adda,l",display:"add a,l",parts:&[(0,7),]},
Syntax{pattern:b"adda,(hl)",display:"add a,(hl)",parts:&[(0,10),]},
Syntax{pattern:b"adda,a",display:"add a,a",parts:&[(0,7),]},
Syntax{pattern:b"adca,b",display:"adc a,b",parts:&[(0,7),]},
Syntax{pattern:b"adca,c",display:"adc a,c",parts:&[(0,7),]},
Syntax{pattern:b"adca,d",display:"adc a,d",parts:&[(0,7),]},
Syntax{pattern:b"adca,e",display:"adc a,e",parts:&[(0,7),]},
Syntax{pattern:b"adca,h",display:"adc a,h",parts:&[(0,7),]},
Syntax{pattern:b"adca,l",display:"adc a,l",parts:&[(0,7),]},
Syntax{pattern:b"adca,(hl)",display:"adc a,(hl)",parts:&[(0,10),]},
Syntax{pattern:b"adca,a",display:"adc a,a",parts:&[(0,7),]},
Syntax{pattern:b"suba,b",display:"sub a,b",parts:&[(0,7),]},
Syntax{pattern:b"suba,c",display:"sub a,c",parts:&[(0,7),]},
Syntax{pattern:b"suba,d",display:"sub a,d",parts:&[(0,7),]},
Syntax{pattern:b"suba,e",display:"sub a,e",parts:&[(0,7),]},
Syntax{pattern:b"suba,h",display:"sub a,h",parts:&[(0,7),]},
Syntax{pattern:b"suba,l",display:"sub a,l",parts:&[(0,7),]},
Syntax{pattern:b"suba,(hl)",display:"sub a,(hl)",parts:&[(0,10),]},
Syntax{pattern:b"suba,a",display:"sub a,a",parts:&[(0,7),]},
Syntax{pattern:b"sbca,b",display:"sbc a,b",parts:&[(0,7),]},
Syntax{pattern:b"sbca,c",display:"sbc a,c",parts:&[(0,7),]},
Syntax{pattern:b"sbca,d",display:"sbc a,d",parts:&[(0,7),]},
Syntax{pattern:b"sbca,e",display:"sbc a,e",parts:&[(0,7),]},
Syntax{pattern:b"sbca,h",display:"sbc a,h",parts:&[(0,7),]},
Syntax{pattern:b"sbca,l",display:"sbc a,l",parts:&[(0,7),]},
Syntax{pattern:b"sbca,(hl)",display:"sbc a,(hl)",parts:&[(0,10),]},
Syntax{pattern:b"sbca,a",display:"sbc a,a",parts:&[(0,7),]},
Syntax{pattern:b"anda,b",display:"and a,b",parts:&[(0,7),]},
Syntax{pattern:b"anda,c",display:"and a,c",parts:&[(0,7),]},
Syntax{pattern:b"anda,d",display:"and a,d",parts:&[(0,7),]},
Syntax{pattern:b"anda,e",display:"and a,e",parts:&[(0,7),]},
Syntax{pattern:b"anda,h",display:"and a,h",parts:&[(0,7),]},
Syntax{pattern:b"anda,l",display:"and a,l",parts:&[(0,7),]},
Syntax{pattern:b"anda,(hl)",display:"and a,(hl)",parts:&[(0,10),]},
Syntax{pattern:b"anda,a",display:"and a,a",parts:&[(0,7),]},
Syntax{pattern:b"xora,b",display:"xor a,b",parts:&[(0,7),]},
Syntax{pattern:b"xora,c",display:"xor a,c",parts:&[(0,7),]},
Syntax{pattern:b"xora,d",display:"xor a,d",parts:&[(0,7),]},
Syntax{pattern:b"xora,e",display:"xor a,e",parts:&[(0,7),]},
Syntax{pattern:b"xora,h",display:"xor a,h",parts:&[(0,7),]},
Syntax{pattern:b"xora,l",display:"xor a,l",parts:&[(0,7),]},
Syntax{pattern:b"xora,(hl)",display:"xor a,(hl)",parts:&[(0,10),]},
Syntax{pattern:b"xora,a",display:"xor a,a",parts:&[(0,7),]},
Syntax{pattern:b"ora,b",display:"or a,b",parts:&[(0,6),]},
Syntax{pattern:b"ora,c",display:"or a,c",parts:&[(0,6),]},
Syntax{pattern:b"ora,d",display:"or a,d",parts:&[(0,6),]},
Syntax{pattern:b"ora,e",display:"or a,e",parts:&[(0,6),]},
Syntax{pattern:b"ora,h",display:"or a,h",parts:&[(0,6),]},
Syntax{pattern:b"ora,l",display:"or a,l",parts:&[(0,6),]},
Syntax{pattern:b"ora,(hl)",display:"or a,(hl)",parts:&[(0,9),]},
Syntax{pattern:b"ora,a",display:"or a,a",parts:&[(0,6),]},
Syntax{pattern:b"cpa,b",display:"cp a,b",parts:&[(0,6),]},
Syntax{pattern:b"cpa,c",display:"cp a,c",parts:&[(0,6),]},
Syntax{pattern:b"cpa,d",display:"cp a,d",parts:&[(0,6),]},
Syntax{pattern:b"cpa,e",display:"cp a,e",parts:&[(0,6),]},
Syntax{pattern:b"cpa,h",display:"cp a,h",parts:&[(0,6),]},
Syntax{pattern:b"cpa,l",display:"cp a,l",parts:&[(0,6),]},
Syntax{pattern:b"cpa,(hl)",display:"cp a,(hl)",parts:&[(0,9),]},
Syntax{pattern:b"cpa,a",display:"cp a,a",parts:&[(0,6),]},
Syntax{pattern:b"retnz",display:"ret nz",parts:&[(0,6),]},
Syntax{pattern:b"popbc",display:"pop bc",parts:&[(0,6),]},
Syntax{pattern:b"jpnz,\xff\x00",display:"jp nz,{target}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"jp\xff\x00",display:"jp {target}",parts:&[(0,3),(0,u32::MAX),]},
Syntax{pattern:b"callnz,\xff\x00",display:"call nz,{target}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"pushbc",display:"push bc",parts:&[(0,7),]},
Syntax{pattern:b"adda,\xff\x00",display:"add a,{imm8}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"rst0x0",display:"rst 0x0",parts:&[(0,7),]},
Syntax{pattern:b"retz",display:"ret z",parts:&[(0,5),]},
Syntax{pattern:b"ret",display:"ret",parts:&[(0,3),]},
Syntax{pattern:b"jpz,\xff\x00",display:"jp z,{target}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"callz,\xff\x00",display:"call z,{target}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"call\xff\x00",display:"call {target}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"adca,\xff\x00",display:"adc a,{imm8}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"rst0x8",display:"rst 0x8",parts:&[(0,7),]},
Syntax{pattern:b"retnc",display:"ret nc",parts:&[(0,6),]},
Syntax{pattern:b"popde",display:"pop de",parts:&[(0,6),]},
Syntax{pattern:b"jpnc,\xff\x00",display:"jp nc,{target}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"callnc,\xff\x00",display:"call nc,{target}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"pushde",display:"push de",parts:&[(0,7),]},
Syntax{pattern:b"suba,\xff\x00",display:"sub a,{imm8}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"rst0x10",display:"rst 0x10",parts:&[(0,8),]},
Syntax{pattern:b"retc",display:"ret c",parts:&[(0,5),]},
Syntax{pattern:b"reti",display:"reti",parts:&[(0,4),]},
Syntax{pattern:b"jpc,\xff\x00",display:"jp c,{target}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"callc,\xff\x00",display:"call c,{target}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"sbca,\xff\x00",display:"sbc a,{imm8}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"rst0x18",display:"rst 0x18",parts:&[(0,8),]},
Syntax{pattern:b"ldh(\xff\x00),a",display:"ldh ({imm8}),a",parts:&[(0,5),(0,u32::MAX),(11,14),]},
Syntax{pattern:b"pophl",display:"pop hl",parts:&[(0,6),]},
Syntax{pattern:b"ldh(c),a",display:"ldh (c),a",parts:&[(0,9),]},
Syntax{pattern:b"pushhl",display:"push hl",parts:&[(0,7),]},
Syntax{pattern:b"anda,\xff\x00",display:"and a,{imm8}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"rst0x20",display:"rst 0x20",parts:&[(0,8),]},
Syntax{pattern:b"addsp,\xff\x00",display:"add sp,{disp}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"jphl",display:"jp hl",parts:&[(0,5),]},
Syntax{pattern:b"ld(\xff\x00),a",display:"ld ({imm16}),a",parts:&[(0,4),(0,u32::MAX),(11,14),]},
Syntax{pattern:b"xora,\xff\x00",display:"xor a,{imm8}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"rst0x28",display:"rst 0x28",parts:&[(0,8),]},
Syntax{pattern:b"ldha,(\xff\x00)",display:"ldh a,({imm8})",parts:&[(0,7),(0,u32::MAX),(13,14),]},
Syntax{pattern:b"popaf",display:"pop af",parts:&[(0,6),]},
Syntax{pattern:b"ldha,(c)",display:"ldh a,(c)",parts:&[(0,9),]},
Syntax{pattern:b"di",display:"di",parts:&[(0,2),]},
Syntax{pattern:b"pushaf",display:"push af",parts:&[(0,7),]},
Syntax{pattern:b"ora,\xff\x00",display:"or a,{imm8}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"rst0x30",display:"rst 0x30",parts:&[(0,8),]},
Syntax{pattern:b"ldhl,sp+\xff\x00",display:"ld hl,sp+{disp}",parts:&[(0,9),(0,u32::MAX),]},
Syntax{pattern:b"ldsp,hl",display:"ld sp,hl",parts:&[(0,8),]},
Syntax{pattern:b"lda,(\xff\x00)",display:"ld a,({imm16})",parts:&[(0,6),(0,u32::MAX),(13,14),]},
Syntax{pattern:b"ei",display:"ei",parts:&[(0,2),]},
Syntax{pattern:b"cpa,\xff\x00",display:"cp a,{imm8}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"rst0x38",display:"rst 0x38",parts:&[(0,8),]},
Syntax{pattern:b"rlcb",display:"rlc b",parts:&[(0,5),]},
Syntax{pattern:b"rlcc",display:"rlc c",parts:&[(0,5),]},
Syntax{pattern:b"rlcd",display:"rlc d",parts:&[(0,5),]},
Syntax{pattern:b"rlce",display:"rlc e",parts:&[(0,5),]},
Syntax{pattern:b"rlch",display:"rlc h",parts:&[(0,5),]},
Syntax{pattern:b"rlcl",display:"rlc l",parts:&[(0,5),]},
Syntax{pattern:b"rlc(hl)",display:"rlc (hl)",parts:&[(0,8),]},
Syntax{pattern:b"rlca",display:"rlc a",parts:&[(0,5),]},
Syntax{pattern:b"rrcb",display:"rrc b",parts:&[(0,5),]},
Syntax{pattern:b"rrcc",display:"rrc c",parts:&[(0,5),]},
Syntax{pattern:b"rrcd",display:"rrc d",parts:&[(0,5),]},
Syntax{pattern:b"rrce",display:"rrc e",parts:&[(0,5),]},
Syntax{pattern:b"rrch",display:"rrc h",parts:&[(0,5),]},
Syntax{pattern:b"rrcl",display:"rrc l",parts:&[(0,5),]},
Syntax{pattern:b"rrc(hl)",display:"rrc (hl)",parts:&[(0,8),]},
Syntax{pattern:b"rrca",display:"rrc a",parts:&[(0,5),]},
Syntax{pattern:b"rlb",display:"rl b",parts:&[(0,4),]},
Syntax{pattern:b"rlc",display:"rl c",parts:&[(0,4),]},
Syntax{pattern:b"rld",display:"rl d",parts:&[(0,4),]},
Syntax{pattern:b"rle",display:"rl e",parts:&[(0,4),]},
Syntax{pattern:b"rlh",display:"rl h",parts:&[(0,4),]},
Syntax{pattern:b"rll",display:"rl l",parts:&[(0,4),]},
Syntax{pattern:b"rl(hl)",display:"rl (hl)",parts:&[(0,7),]},
Syntax{pattern:b"rla",display:"rl a",parts:&[(0,4),]},
Syntax{pattern:b"rrb",display:"rr b",parts:&[(0,4),]},
Syntax{pattern:b"rrc",display:"rr c",parts:&[(0,4),]},
Syntax{pattern:b"rrd",display:"rr d",parts:&[(0,4),]},
Syntax{pattern:b"rre",display:"rr e",parts:&[(0,4),]},
Syntax{pattern:b"rrh",display:"rr h",parts:&[(0,4),]},
Syntax{pattern:b"rrl",display:"rr l",parts:&[(0,4),]},
Syntax{pattern:b"rr(hl)",display:"rr (hl)",parts:&[(0,7),]},
Syntax{pattern:b"rra",display:"rr a",parts:&[(0,4),]},
Syntax{pattern:b"slab",display:"sla b",parts:&[(0,5),]},
Syntax{pattern:b"slac",display:"sla c",parts:&[(0,5),]},
Syntax{pattern:b"slad",display:"sla d",parts:&[(0,5),]},
Syntax{pattern:b"slae",display:"sla e",parts:&[(0,5),]},
Syntax{pattern:b"slah",display:"sla h",parts:&[(0,5),]},
Syntax{pattern:b"slal",display:"sla l",parts:&[(0,5),]},
Syntax{pattern:b"sla(hl)",display:"sla (hl)",parts:&[(0,8),]},
Syntax{pattern:b"slaa",display:"sla a",parts:&[(0,5),]},
Syntax{pattern:b"srab",display:"sra b",parts:&[(0,5),]},
Syntax{pattern:b"srac",display:"sra c",parts:&[(0,5),]},
Syntax{pattern:b"srad",display:"sra d",parts:&[(0,5),]},
Syntax{pattern:b"srae",display:"sra e",parts:&[(0,5),]},
Syntax{pattern:b"srah",display:"sra h",parts:&[(0,5),]},
Syntax{pattern:b"sral",display:"sra l",parts:&[(0,5),]},
Syntax{pattern:b"sra(hl)",display:"sra (hl)",parts:&[(0,8),]},
Syntax{pattern:b"sraa",display:"sra a",parts:&[(0,5),]},
Syntax{pattern:b"swapb",display:"swap b",parts:&[(0,6),]},
Syntax{pattern:b"swapc",display:"swap c",parts:&[(0,6),]},
Syntax{pattern:b"swapd",display:"swap d",parts:&[(0,6),]},
Syntax{pattern:b"swape",display:"swap e",parts:&[(0,6),]},
Syntax{pattern:b"swaph",display:"swap h",parts:&[(0,6),]},
Syntax{pattern:b"swapl",display:"swap l",parts:&[(0,6),]},
Syntax{pattern:b"swap(hl)",display:"swap (hl)",parts:&[(0,9),]},
Syntax{pattern:b"swapa",display:"swap a",parts:&[(0,6),]},
Syntax{pattern:b"srlb",display:"srl b",parts:&[(0,5),]},
Syntax{pattern:b"srlc",display:"srl c",parts:&[(0,5),]},
Syntax{pattern:b"srld",display:"srl d",parts:&[(0,5),]},
Syntax{pattern:b"srle",display:"srl e",parts:&[(0,5),]},
Syntax{pattern:b"srlh",display:"srl h",parts:&[(0,5),]},
Syntax{pattern:b"srll",display:"srl l",parts:&[(0,5),]},
Syntax{pattern:b"srl(hl)",display:"srl (hl)",parts:&[(0,8),]},
Syntax{pattern:b"srla",display:"srl a",parts:&[(0,5),]},
Syntax{pattern:b"bit0,b",display:"bit 0,b",parts:&[(0,7),]},
Syntax{pattern:b"bit0,c",display:"bit 0,c",parts:&[(0,7),]},
Syntax{pattern:b"bit0,d",display:"bit 0,d",parts:&[(0,7),]},
Syntax{pattern:b"bit0,e",display:"bit 0,e",parts:&[(0,7),]},
Syntax{pattern:b"bit0,h",display:"bit 0,h",parts:&[(0,7),]},
Syntax{pattern:b"bit0,l",display:"bit 0,l",parts:&[(0,7),]},
Syntax{pattern:b"bit0,(hl)",display:"bit 0,(hl)",parts:&[(0,10),]},
Syntax{pattern:b"bit0,a",display:"bit 0,a",parts:&[(0,7),]},
Syntax{pattern:b"bit1,b",display:"bit 1,b",parts:&[(0,7),]},
Syntax{pattern:b"bit1,c",display:"bit 1,c",parts:&[(0,7),]},
Syntax{pattern:b"bit1,d",display:"bit 1,d",parts:&[(0,7),]},
Syntax{pattern:b"bit1,e",display:"bit 1,e",parts:&[(0,7),]},
Syntax{pattern:b"bit1,h",display:"bit 1,h",parts:&[(0,7),]},
Syntax{pattern:b"bit1,l",display:"bit 1,l",parts:&[(0,7),]},
Syntax{pattern:b"bit1,(hl)",display:"bit 1,(hl)",parts:&[(0,10),]},
Syntax{pattern:b"bit1,a",display:"bit 1,a",parts:&[(0,7),]},
Syntax{pattern:b"bit2,b",display:"bit 2,b",parts:&[(0,7),]},
Syntax{pattern:b"bit2,c",display:"bit 2,c",parts:&[(0,7),]},
Syntax{pattern:b"bit2,d",display:"bit 2,d",parts:&[(0,7),]},
Syntax{pattern:b"bit2,e",display:"bit 2,e",parts:&[(0,7),]},
Syntax{pattern:b"bit2,h",display:"bit 2,h",parts:&[(0,7),]},
Syntax{pattern:b"bit2,l",display:"bit 2,l",parts:&[(0,7),]},
Syntax{pattern:b"bit2,(hl)",display:"bit 2,(hl)",parts:&[(0,10),]},
Syntax{pattern:b"bit2,a",display:"bit 2,a",parts:&[(0,7),]},
Syntax{pattern:b"bit3,b",display:"bit 3,b",parts:&[(0,7),]},
Syntax{pattern:b"bit3,c",display:"bit 3,c",parts:&[(0,7),]},
Syntax{pattern:b"bit3,d",display:"bit 3,d",parts:&[(0,7),]},
Syntax{pattern:b"bit3,e",display:"bit 3,e",parts:&[(0,7),]},
Syntax{pattern:b"bit3,h",display:"bit 3,h",parts:&[(0,7),]},
Syntax{pattern:b"bit3,l",display:"bit 3,l",parts:&[(0,7),]},
Syntax{pattern:b"bit3,(hl)",display:"bit 3,(hl)",parts:&[(0,10),]},
Syntax{pattern:b"bit3,a",display:"bit 3,a",parts:&[(0,7),]},
Syntax{pattern:b"bit4,b",display:"bit 4,b",parts:&[(0,7),]},
Syntax{pattern:b"bit4,c",display:"bit 4,c",parts:&[(0,7),]},
Syntax{pattern:b"bit4,d",display:"bit 4,d",parts:&[(0,7),]},
Syntax{pattern:b"bit4,e",display:"bit 4,e",parts:&[(0,7),]},
Syntax{pattern:b"bit4,h",display:"bit 4,h",parts:&[(0,7),]},
Syntax{pattern:b"bit4,l",display:"bit 4,l",parts:&[(0,7),]},
Syntax{pattern:b"bit4,(hl)",display:"bit 4,(hl)",parts:&[(0,10),]},
Syntax{pattern:b"bit4,a",display:"bit 4,a",parts:&[(0,7),]},
Syntax{pattern:b"bit5,b",display:"bit 5,b",parts:&[(0,7),]},
Syntax{pattern:b"bit5,c",display:"bit 5,c",parts:&[(0,7),]},
Syntax{pattern:b"bit5,d",display:"bit 5,d",parts:&[(0,7),]},
Syntax{pattern:b"bit5,e",display:"bit 5,e",parts:&[(0,7),]},
Syntax{pattern:b"bit5,h",display:"bit 5,h",parts:&[(0,7),]},
Syntax{pattern:b"bit5,l",display:"bit 5,l",parts:&[(0,7),]},
Syntax{pattern:b"bit5,(hl)",display:"bit 5,(hl)",parts:&[(0,10),]},
Syntax{pattern:b"bit5,a",display:"bit 5,a",parts:&[(0,7),]},
Syntax{pattern:b"bit6,b",display:"bit 6,b",parts:&[(0,7),]},
Syntax{pattern:b"bit6,c",display:"bit 6,c",parts:&[(0,7),]},
Syntax{pattern:b"bit6,d",display:"bit 6,d",parts:&[(0,7),]},
Syntax{pattern:b"bit6,e",display:"bit 6,e",parts:&[(0,7),]},
Syntax{pattern:b"bit6,h",display:"bit 6,h",parts:&[(0,7),]},
Syntax{pattern:b"bit6,l",display:"bit 6,l",parts:&[(0,7),]},
Syntax{pattern:b"bit6,(hl)",display:"bit 6,(hl)",parts:&[(0,10),]},
Syntax{pattern:b"bit6,a",display:"bit 6,a",parts:&[(0,7),]},
Syntax{pattern:b"bit7,b",display:"bit 7,b",parts:&[(0,7),]},
Syntax{pattern:b"bit7,c",display:"bit 7,c",parts:&[(0,7),]},
Syntax{pattern:b"bit7,d",display:"bit 7,d",parts:&[(0,7),]},
Syntax{pattern:b"bit7,e",display:"bit 7,e",parts:&[(0,7),]},
Syntax{pattern:b"bit7,h",display:"bit 7,h",parts:&[(0,7),]},
Syntax{pattern:b"bit7,l",display:"bit 7,l",parts:&[(0,7),]},
Syntax{pattern:b"bit7,(hl)",display:"bit 7,(hl)",parts:&[(0,10),]},
Syntax{pattern:b"bit7,a",display:"bit 7,a",parts:&[(0,7),]},
Syntax{pattern:b"res0,b",display:"res 0,b",parts:&[(0,7),]},
Syntax{pattern:b"res0,c",display:"res 0,c",parts:&[(0,7),]},
Syntax{pattern:b"res0,d",display:"res 0,d",parts:&[(0,7),]},
Syntax{pattern:b"res0,e",display:"res 0,e",parts:&[(0,7),]},
Syntax{pattern:b"res0,h",display:"res 0,h",parts:&[(0,7),]},
Syntax{pattern:b"res0,l",display:"res 0,l",parts:&[(0,7),]},
Syntax{pattern:b"res0,(hl)",display:"res 0,(hl)",parts:&[(0,10),]},
Syntax{pattern:b"res0,a",display:"res 0,a",parts:&[(0,7),]},
Syntax{pattern:b"res1,b",display:"res 1,b",parts:&[(0,7),]},
Syntax{pattern:b"res1,c",display:"res 1,c",parts:&[(0,7),]},
Syntax{pattern:b"res1,d",display:"res 1,d",parts:&[(0,7),]},
Syntax{pattern:b"res1,e",display:"res 1,e",parts:&[(0,7),]},
Syntax{pattern:b"res1,h",display:"res 1,h",parts:&[(0,7),]},
Syntax{pattern:b"res1,l",display:"res 1,l",parts:&[(0,7),]},
Syntax{pattern:b"res1,(hl)",display:"res 1,(hl)",parts:&[(0,10),]},
Syntax{pattern:b"res1,a",display:"res 1,a",parts:&[(0,7),]},
Syntax{pattern:b"res2,b",display:"res 2,b",parts:&[(0,7),]},
Syntax{pattern:b"res2,c",display:"res 2,c",parts:&[(0,7),]},
Syntax{pattern:b"res2,d",display:"res 2,d",parts:&[(0,7),]},
Syntax{pattern:b"res2,e",display:"res 2,e",parts:&[(0,7),]},
Syntax{pattern:b"res2,h",display:"res 2,h",parts:&[(0,7),]},
Syntax{pattern:b"res2,l",display:"res 2,l",parts:&[(0,7),]},
Syntax{pattern:b"res2,(hl)",display:"res 2,(hl)",parts:&[(0,10),]},
Syntax{pattern:b"res2,a",display:"res 2,a",parts:&[(0,7),]},
Syntax{pattern:b"res3,b",display:"res 3,b",parts:&[(0,7),]},
Syntax{pattern:b"res3,c",display:"res 3,c",parts:&[(0,7),]},
Syntax{pattern:b"res3,d",display:"res 3,d",parts:&[(0,7),]},
Syntax{pattern:b"res3,e",display:"res 3,e",parts:&[(0,7),]},
Syntax{pattern:b"res3,h",display:"res 3,h",parts:&[(0,7),]},
Syntax{pattern:b"res3,l",display:"res 3,l",parts:&[(0,7),]},
Syntax{pattern:b"res3,(hl)",display:"res 3,(hl)",parts:&[(0,10),]},
Syntax{pattern:b"res3,a",display:"res 3,a",parts:&[(0,7),]},
Syntax{pattern:b"res4,b",display:"res 4,b",parts:&[(0,7),]},
Syntax{pattern:b"res4,c",display:"res 4,c",parts:&[(0,7),]},
Syntax{pattern:b"res4,d",display:"res 4,d",parts:&[(0,7),]},
Syntax{pattern:b"res4,e",display:"res 4,e",parts:&[(0,7),]},
Syntax{pattern:b"res4,h",display:"res 4,h",parts:&[(0,7),]},
Syntax{pattern:b"res4,l",display:"res 4,l",parts:&[(0,7),]},
Syntax{pattern:b"res4,(hl)",display:"res 4,(hl)",parts:&[(0,10),]},
Syntax{pattern:b"res4,a",display:"res 4,a",parts:&[(0,7),]},
Syntax{pattern:b"res5,b",display:"res 5,b",parts:&[(0,7),]},
Syntax{pattern:b"res5,c",display:"res 5,c",parts:&[(0,7),]},
Syntax{pattern:b"res5,d",display:"res 5,d",parts:&[(0,7),]},
Syntax{pattern:b"res5,e",display:"res 5,e",parts:&[(0,7),]},
Syntax{pattern:b"res5,h",display:"res 5,h",parts:&[(0,7),]},
Syntax{pattern:b"res5,l",display:"res 5,l",parts:&[(0,7),]},
Syntax{pattern:b"res5,(hl)",display:"res 5,(hl)",parts:&[(0,10),]},
Syntax{pattern:b"res5,a",display:"res 5,a",parts:&[(0,7),]},
Syntax{pattern:b"res6,b",display:"res 6,b",parts:&[(0,7),]},
Syntax{pattern:b"res6,c",display:"res 6,c",parts:&[(0,7),]},
Syntax{pattern:b"res6,d",display:"res 6,d",parts:&[(0,7),]},
Syntax{pattern:b"res6,e",display:"res 6,e",parts:&[(0,7),]},
Syntax{pattern:b"res6,h",display:"res 6,h",parts:&[(0,7),]},
Syntax{pattern:b"res6,l",display:"res 6,l",parts:&[(0,7),]},
Syntax{pattern:b"res6,(hl)",display:"res 6,(hl)",parts:&[(0,10),]},
Syntax{pattern:b"res6,a",display:"res 6,a",parts:&[(0,7),]},
Syntax{pattern:b"res7,b",display:"res 7,b",parts:&[(0,7),]},
Syntax{pattern:b"res7,c",display:"res 7,c",parts:&[(0,7),]},
Syntax{pattern:b"res7,d",display:"res 7,d",parts:&[(0,7),]},
Syntax{pattern:b"res7,e",display:"res 7,e",parts:&[(0,7),]},
Syntax{pattern:b"res7,h",display:"res 7,h",parts:&[(0,7),]},
Syntax{pattern:b"res7,l",display:"res 7,l",parts:&[(0,7),]},
Syntax{pattern:b"res7,(hl)",display:"res 7,(hl)",parts:&[(0,10),]},
Syntax{pattern:b"res7,a",display:"res 7,a",parts:&[(0,7),]},
Syntax{pattern:b"set0,b",display:"set 0,b",parts:&[(0,7),]},
Syntax{pattern:b"set0,c",display:"set 0,c",parts:&[(0,7),]},
Syntax{pattern:b"set0,d",display:"set 0,d",parts:&[(0,7),]},
Syntax{pattern:b"set0,e",display:"set 0,e",parts:&[(0,7),]},
Syntax{pattern:b"set0,h",display:"set 0,h",parts:&[(0,7),]},
Syntax{pattern:b"set0,l",display:"set 0,l",parts:&[(0,7),]},
Syntax{pattern:b"set0,(hl)",display:"set 0,(hl)",parts:&[(0,10),]},
Syntax{pattern:b"set0,a",display:"set 0,a",parts:&[(0,7),]},
Syntax{pattern:b"set1,b",display:"set 1,b",parts:&[(0,7),]},
Syntax{pattern:b"set1,c",display:"set 1,c",parts:&[(0,7),]},
Syntax{pattern:b"set1,d",display:"set 1,d",parts:&[(0,7),]},
Syntax{pattern:b"set1,e",display:"set 1,e",parts:&[(0,7),]},
Syntax{pattern:b"set1,h",display:"set 1,h",parts:&[(0,7),]},
Syntax{pattern:b"set1,l",display:"set 1,l",parts:&[(0,7),]},
Syntax{pattern:b"set1,(hl)",display:"set 1,(hl)",parts:&[(0,10),]},
Syntax{pattern:b"set1,a",display:"set 1,a",parts:&[(0,7),]},
Syntax{pattern:b"set2,b",display:"set 2,b",parts:&[(0,7),]},
Syntax{pattern:b"set2,c",display:"set 2,c",parts:&[(0,7),]},
Syntax{pattern:b"set2,d",display:"set 2,d",parts:&[(0,7),]},
Syntax{pattern:b"set2,e",display:"set 2,e",parts:&[(0,7),]},
Syntax{pattern:b"set2,h",display:"set 2,h",parts:&[(0,7),]},
Syntax{pattern:b"set2,l",display:"set 2,l",parts:&[(0,7),]},
Syntax{pattern:b"set2,(hl)",display:"set 2,(hl)",parts:&[(0,10),]},
Syntax{pattern:b"set2,a",display:"set 2,a",parts:&[(0,7),]},
Syntax{pattern:b"set3,b",display:"set 3,b",parts:&[(0,7),]},
Syntax{pattern:b"set3,c",display:"set 3,c",parts:&[(0,7),]},
Syntax{pattern:b"set3,d",display:"set 3,d",parts:&[(0,7),]},
Syntax{pattern:b"set3,e",display:"set 3,e",parts:&[(0,7),]},
Syntax{pattern:b"set3,h",display:"set 3,h",parts:&[(0,7),]},
Syntax{pattern:b"set3,l",display:"set 3,l",parts:&[(0,7),]},
Syntax{pattern:b"set3,(hl)",display:"set 3,(hl)",parts:&[(0,10),]},
Syntax{pattern:b"set3,a",display:"set 3,a",parts:&[(0,7),]},
Syntax{pattern:b"set4,b",display:"set 4,b",parts:&[(0,7),]},
Syntax{pattern:b"set4,c",display:"set 4,c",parts:&[(0,7),]},
Syntax{pattern:b"set4,d",display:"set 4,d",parts:&[(0,7),]},
Syntax{pattern:b"set4,e",display:"set 4,e",parts:&[(0,7),]},
Syntax{pattern:b"set4,h",display:"set 4,h",parts:&[(0,7),]},
Syntax{pattern:b"set4,l",display:"set 4,l",parts:&[(0,7),]},
Syntax{pattern:b"set4,(hl)",display:"set 4,(hl)",parts:&[(0,10),]},
Syntax{pattern:b"set4,a",display:"set 4,a",parts:&[(0,7),]},
Syntax{pattern:b"set5,b",display:"set 5,b",parts:&[(0,7),]},
Syntax{pattern:b"set5,c",display:"set 5,c",parts:&[(0,7),]},
Syntax{pattern:b"set5,d",display:"set 5,d",parts:&[(0,7),]},
Syntax{pattern:b"set5,e",display:"set 5,e",parts:&[(0,7),]},
Syntax{pattern:b"set5,h",display:"set 5,h",parts:&[(0,7),]},
Syntax{pattern:b"set5,l",display:"set 5,l",parts:&[(0,7),]},
Syntax{pattern:b"set5,(hl)",display:"set 5,(hl)",parts:&[(0,10),]},
Syntax{pattern:b"set5,a",display:"set 5,a",parts:&[(0,7),]},
Syntax{pattern:b"set6,b",display:"set 6,b",parts:&[(0,7),]},
Syntax{pattern:b"set6,c",display:"set 6,c",parts:&[(0,7),]},
Syntax{pattern:b"set6,d",display:"set 6,d",parts:&[(0,7),]},
Syntax{pattern:b"set6,e",display:"set 6,e",parts:&[(0,7),]},
Syntax{pattern:b"set6,h",display:"set 6,h",parts:&[(0,7),]},
Syntax{pattern:b"set6,l",display:"set 6,l",parts:&[(0,7),]},
Syntax{pattern:b"set6,(hl)",display:"set 6,(hl)",parts:&[(0,10),]},
Syntax{pattern:b"set6,a",display:"set 6,a",parts:&[(0,7),]},
Syntax{pattern:b"set7,b",display:"set 7,b",parts:&[(0,7),]},
Syntax{pattern:b"set7,c",display:"set 7,c",parts:&[(0,7),]},
Syntax{pattern:b"set7,d",display:"set 7,d",parts:&[(0,7),]},
Syntax{pattern:b"set7,e",display:"set 7,e",parts:&[(0,7),]},
Syntax{pattern:b"set7,h",display:"set 7,h",parts:&[(0,7),]},
Syntax{pattern:b"set7,l",display:"set 7,l",parts:&[(0,7),]},
Syntax{pattern:b"set7,(hl)",display:"set 7,(hl)",parts:&[(0,10),]},
Syntax{pattern:b"set7,a",display:"set 7,a",parts:&[(0,7),]},
Syntax{pattern:b"andb",display:"and b",parts:&[(0,5),]},
Syntax{pattern:b"andc",display:"and c",parts:&[(0,5),]},
Syntax{pattern:b"andd",display:"and d",parts:&[(0,5),]},
Syntax{pattern:b"ande",display:"and e",parts:&[(0,5),]},
Syntax{pattern:b"andh",display:"and h",parts:&[(0,5),]},
Syntax{pattern:b"andl",display:"and l",parts:&[(0,5),]},
Syntax{pattern:b"and(hl)",display:"and (hl)",parts:&[(0,8),]},
Syntax{pattern:b"anda",display:"and a",parts:&[(0,5),]},
Syntax{pattern:b"xorb",display:"xor b",parts:&[(0,5),]},
Syntax{pattern:b"xorc",display:"xor c",parts:&[(0,5),]},
Syntax{pattern:b"xord",display:"xor d",parts:&[(0,5),]},
Syntax{pattern:b"xore",display:"xor e",parts:&[(0,5),]},
Syntax{pattern:b"xorh",display:"xor h",parts:&[(0,5),]},
Syntax{pattern:b"xorl",display:"xor l",parts:&[(0,5),]},
Syntax{pattern:b"xor(hl)",display:"xor (hl)",parts:&[(0,8),]},
Syntax{pattern:b"xora",display:"xor a",parts:&[(0,5),]},
Syntax{pattern:b"orb",display:"or b",parts:&[(0,4),]},
Syntax{pattern:b"orc",display:"or c",parts:&[(0,4),]},
Syntax{pattern:b"ord",display:"or d",parts:&[(0,4),]},
Syntax{pattern:b"ore",display:"or e",parts:&[(0,4),]},
Syntax{pattern:b"orh",display:"or h",parts:&[(0,4),]},
Syntax{pattern:b"orl",display:"or l",parts:&[(0,4),]},
Syntax{pattern:b"or(hl)",display:"or (hl)",parts:&[(0,7),]},
Syntax{pattern:b"ora",display:"or a",parts:&[(0,4),]},
Syntax{pattern:b"cpb",display:"cp b",parts:&[(0,4),]},
Syntax{pattern:b"cpc",display:"cp c",parts:&[(0,4),]},
Syntax{pattern:b"cpd",display:"cp d",parts:&[(0,4),]},
Syntax{pattern:b"cpe",display:"cp e",parts:&[(0,4),]},
Syntax{pattern:b"cph",display:"cp h",parts:&[(0,4),]},
Syntax{pattern:b"cpl",display:"cp l",parts:&[(0,4),]},
Syntax{pattern:b"cp(hl)",display:"cp (hl)",parts:&[(0,7),]},
Syntax{pattern:b"cpa",display:"cp a",parts:&[(0,4),]},
Syntax{pattern:b"rst0x00",display:"rst 0x00",parts:&[(0,8),]},
Syntax{pattern:b"rst0x08",display:"rst 0x08",parts:&[(0,8),]},
Syntax{pattern:b"and\xff\x00",display:"and {imm8}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"jp(hl)",display:"jp (hl)",parts:&[(0,7),]},
Syntax{pattern:b"xor\xff\x00",display:"xor {imm8}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"or\xff\x00",display:"or {imm8}",parts:&[(0,3),(0,u32::MAX),]},
Syntax{pattern:b"ldhlsp,\xff\x00",display:"ldhl sp,{disp}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"cp\xff\x00",display:"cp {imm8}",parts:&[(0,3),(0,u32::MAX),]},
];
static SYNTAX_INDEX:&[u32]=&[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32,33,34,35,36,37,38,39,40,41,42,43,44,45,46,47,48,49,50,51,52,53,54,55,56,57,58,59,60,61,62,63,64,65,66,67,68,69,70,71,72,73,74,75,76,77,78,79,80,81,82,83,84,85,86,87,88,89,90,91,92,93,94,95,96,97,98,99,100,101,102,103,104,105,106,107,108,109,110,111,112,113,114,115,116,117,118,119,120,121,122,123,124,125,126,127,128,129,130,131,132,133,134,135,136,137,138,139,140,141,142,143,144,145,146,147,148,149,150,151,152,153,154,155,156,157,158,159,160,161,162,163,164,165,166,167,168,169,170,171,172,173,174,175,176,177,178,179,180,181,182,183,184,185,186,187,188,189,190,191,192,193,194,195,196,197,198,199,200,201,202,203,204,205,206,207,208,209,210,211,212,213,214,215,216,217,218,219,220,221,222,223,224,225,226,227,228,229,230,231,232,233,234,235,236,237,238,239,240,241,242,243,244,245,246,247,248,249,250,251,252,253,254,255,256,257,258,259,260,261,262,263,264,265,266,267,268,269,270,271,272,273,274,275,276,277,278,279,280,281,282,283,284,285,286,287,288,289,290,291,292,293,294,295,296,297,298,299,300,301,302,303,304,305,306,307,308,309,310,311,312,313,314,315,316,317,318,319,320,321,322,323,324,325,326,327,328,329,330,331,332,333,334,335,336,337,338,339,340,341,342,343,344,345,346,347,348,349,350,351,352,353,354,355,356,357,358,359,360,361,362,363,364,365,366,367,368,369,370,371,372,373,374,375,376,377,378,379,380,381,382,383,384,385,386,387,388,389,390,391,392,393,394,395,396,397,398,399,400,401,402,403,404,405,406,407,408,409,410,411,412,413,414,415,416,417,418,419,420,421,422,423,424,425,426,427,428,429,430,431,432,433,434,435,436,437,438,439,440,441,442,443,444,445,446,447,448,449,450,451,452,453,454,455,456,457,458,459,460,461,462,463,464,465,466,467,468,469,470,471,472,473,474,475,476,477,478,479,480,481,482,483,484,485,486,487,488,489,490,491,492,493,494,495,496,497,498,499,500,501,502,503,504,505,506,507,508,509,510,511,512,513,514,515,516,517,518,519,520,521,522,523,524,525,526,527,528,529,530,531,532,533,534,535,536,537,538,539,540,];
static MNEMONICS: &[(&str,&[u32],&[u32])] = &[
("adc",&[137,138,139,140,141,142,143,144,206,],&[]),
("add",&[9,26,42,58,129,130,131,132,133,134,135,136,199,227,],&[]),
("and",&[161,162,163,164,165,166,167,168,225,501,502,503,504,505,506,507,508,535,],&[161,162,163,164,165,166,167,168,501,502,503,504,505,506,507,508,225,535,]),
("bit",&[309,310,311,312,313,314,315,316,317,318,319,320,321,322,323,324,325,326,327,328,329,330,331,332,333,334,335,336,337,338,339,340,341,342,343,344,345,346,347,348,349,350,351,352,353,354,355,356,357,358,359,360,361,362,363,364,365,366,367,368,369,370,371,372,],&[]),
("call",&[197,204,205,211,218,],&[]),
("ccf",&[64,],&[]),
("cp",&[185,186,187,188,189,190,191,192,243,525,526,527,528,529,530,531,532,540,],&[185,186,187,188,189,190,191,192,525,526,527,528,529,530,531,532,243,540,]),
("cpl",&[48,],&[]),
("daa",&[40,],&[]),
("dec",&[5,11,13,22,28,30,38,44,46,54,60,62,],&[]),
("di",&[235,],&[]),
("ei",&[242,],&[]),
("halt",&[119,],&[]),
("inc",&[3,4,12,20,21,29,36,37,45,52,53,61,],&[]),
("jp",&[195,196,203,210,217,228,536,],&[228,536,195,196,203,210,217,]),
("jr",&[25,33,41,49,57,],&[]),
("ld",&[1,2,6,8,10,14,18,19,23,27,31,34,35,39,43,47,50,51,55,59,63,65,66,67,68,69,70,71,72,73,74,75,76,77,78,79,80,81,82,83,84,85,86,87,88,89,90,91,92,93,94,95,96,97,98,99,100,101,102,103,104,105,106,107,108,109,110,111,112,113,114,115,116,117,118,120,121,122,123,124,125,126,127,128,229,239,240,241,],&[2,10,19,27,35,43,51,59,65,66,67,68,69,70,71,72,73,74,75,76,77,78,79,80,81,82,83,84,85,86,87,88,89,90,91,92,93,94,95,96,97,98,99,100,101,102,103,104,105,106,107,108,109,110,111,112,113,114,115,116,117,118,120,121,122,123,124,125,126,127,128,240,6,14,23,31,39,47,55,63,239,1,8,18,34,50,229,241,]),
("ldh",&[221,223,232,234,],&[223,234,221,232,]),
("ldhl",&[539,],&[]),
("nop",&[0,],&[]),
("or",&[177,178,179,180,181,182,183,184,237,517,518,519,520,521,522,523,524,538,],&[177,178,179,180,181,182,183,184,517,518,519,520,521,522,523,524,237,538,]),
("pop",&[194,209,222,233,],&[]),
("push",&[198,212,224,236,],&[]),
("res",&[373,374,375,376,377,378,379,380,381,382,383,384,385,386,387,388,389,390,391,392,393,394,395,396,397,398,399,400,401,402,403,404,405,406,407,408,409,410,411,412,413,414,415,416,417,418,419,420,421,422,423,424,425,426,427,428,429,430,431,432,433,434,435,436,],&[]),
("ret",&[193,201,202,208,215,],&[]),
("reti",&[216,],&[]),
("rl",&[261,262,263,264,265,266,267,268,],&[]),
("rla",&[24,],&[]),
("rlc",&[245,246,247,248,249,250,251,252,],&[]),
("rlca",&[7,],&[]),
("rr",&[269,270,271,272,273,274,275,276,],&[]),
("rra",&[32,],&[]),
("rrc",&[253,254,255,256,257,258,259,260,],&[]),
("rrca",&[15,],&[]),
("rst",&[200,207,214,220,226,231,238,244,533,534,],&[]),
("sbc",&[153,154,155,156,157,158,159,160,219,],&[]),
("scf",&[56,],&[]),
("set",&[437,438,439,440,441,442,443,444,445,446,447,448,449,450,451,452,453,454,455,456,457,458,459,460,461,462,463,464,465,466,467,468,469,470,471,472,473,474,475,476,477,478,479,480,481,482,483,484,485,486,487,488,489,490,491,492,493,494,495,496,497,498,499,500,],&[]),
("sla",&[277,278,279,280,281,282,283,284,],&[]),
("sra",&[285,286,287,288,289,290,291,292,],&[]),
("srl",&[301,302,303,304,305,306,307,308,],&[]),
("stop",&[16,17,],&[]),
("sub",&[145,146,147,148,149,150,151,152,213,],&[]),
("swap",&[293,294,295,296,297,298,299,300,],&[]),
("xor",&[169,170,171,172,173,174,175,176,230,509,510,511,512,513,514,515,516,537,],&[169,170,171,172,173,174,175,176,509,510,511,512,513,514,515,516,230,537,]),
];
static DYNAMIC_MNEMONICS:&[u32]=&[];
static DYNAMIC_MNEMONICS_SHORTEST:&[u32]=&[];
pub static FEATURE_SETS: &[(&str,&[&str])] = &[
("default",&["gbz80",]),
("gbz80",&["gbz80",]),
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
