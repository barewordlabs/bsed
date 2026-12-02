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
Domain{min:0,max:524287,step:1,exact:true},
Domain{min:0,max:7,step:1,exact:true},
Domain{min:0,max:255,step:1,exact:true},
Domain{min:0,max:1,step:1,exact:true},
Domain{min:-128,max:127,step:1,exact:true},
Domain{min:0,max:16777215,step:1,exact:true},
];
static OPERAND_NAMES:&[&[(&str,u64)]]=&[
&[],
&[("r0",0),("r1",1),("r2",2),("r3",3),("r4",4),("r5",5),("r6",6),("r7",7),],
&[("a",224),("acc",224),("b",240),("bank0_r0",0),("bank0_r1",1),("bank0_r2",2),("bank0_r3",3),("bank0_r4",4),("bank0_r5",5),("bank0_r6",6),("bank0_r7",7),("bank1_r0",8),("bank1_r1",9),("bank1_r2",10),("bank1_r3",11),("bank1_r4",12),("bank1_r5",13),("bank1_r6",14),("bank1_r7",15),("bank2_r0",16),("bank2_r1",17),("bank2_r2",18),("bank2_r3",19),("bank2_r4",20),("bank2_r5",21),("bank2_r6",22),("bank2_r7",23),("bank3_r0",24),("bank3_r1",25),("bank3_r2",26),("bank3_r3",27),("bank3_r4",28),("bank3_r5",29),("bank3_r6",30),("bank3_r7",31),("ccap0h",250),("ccap0l",234),("ccap1h",251),("ccap1l",235),("ccap2h",252),("ccap2l",236),("ccap3h",253),("ccap3l",237),("ccap4h",254),("ccap4l",238),("ccapm0",218),("ccapm1",219),("ccapm2",220),("ccapm3",221),("ccapm4",222),("ccon",216),("ch",249),("cl",233),("cmod",217),("dph",131),("dpl",130),("dpx",147),("dpxl",132),("epcon",225),("epconfig",199),("epindex",241),("faddr",143),("fie",162),("fie1",163),("fiflg",192),("fiflg1",193),("haddr",151),("hie",161),("hiflg",232),("hpcon",207),("hpindex",212),("hpsc",213),("hpstat",215),("hstat",174),("ie",168),("ien1",177),("ip",184),("iph0",183),("iph1",179),("ipl1",178),("p0",128),("p1",144),("p2",160),("p3",176),("pcon",135),("pcon1",223),("psw",208),("psw1",209),("rcap2h",203),("rcap2l",202),("rxcnth",231),("rxcntl",230),("rxcon",228),("rxdat",227),("rxflg",229),("rxstat",226),("saddr",169),("saden",185),("sbuf",153),("scon",152),("sofl",210),("sp",129),("sph",190),("t2con",200),("t2mod",201),("tcon",136),("th0",140),("th1",141),("th2",205),("tl0",138),("tl1",139),("tl2",204),("tmod",137),("txcnth",247),("txcntl",246),("txcon",244),("txdat",243),("txflg",245),("txstat",242),("wcon",167),("wdtrst",166),],
&[("r0",0),("r1",1),],
&[("0x20.0",0),("0x20.1",1),("0x20.2",2),("0x20.3",3),("0x20.4",4),("0x20.5",5),("0x20.6",6),("0x20.7",7),("0x21.0",8),("0x21.1",9),("0x21.2",10),("0x21.3",11),("0x21.4",12),("0x21.5",13),("0x21.6",14),("0x21.7",15),("0x22.0",16),("0x22.1",17),("0x22.2",18),("0x22.3",19),("0x22.4",20),("0x22.5",21),("0x22.6",22),("0x22.7",23),("0x23.0",24),("0x23.1",25),("0x23.2",26),("0x23.3",27),("0x23.4",28),("0x23.5",29),("0x23.6",30),("0x23.7",31),("0x24.0",32),("0x24.1",33),("0x24.2",34),("0x24.3",35),("0x24.4",36),("0x24.5",37),("0x24.6",38),("0x24.7",39),("0x25.0",40),("0x25.1",41),("0x25.2",42),("0x25.3",43),("0x25.4",44),("0x25.5",45),("0x25.6",46),("0x25.7",47),("0x26.0",48),("0x26.1",49),("0x26.2",50),("0x26.3",51),("0x26.4",52),("0x26.5",53),("0x26.6",54),("0x26.7",55),("0x27.0",56),("0x27.1",57),("0x27.2",58),("0x27.3",59),("0x27.4",60),("0x27.5",61),("0x27.6",62),("0x27.7",63),("0x28.0",64),("0x28.1",65),("0x28.2",66),("0x28.3",67),("0x28.4",68),("0x28.5",69),("0x28.6",70),("0x28.7",71),("0x29.0",72),("0x29.1",73),("0x29.2",74),("0x29.3",75),("0x29.4",76),("0x29.5",77),("0x29.6",78),("0x29.7",79),("0x2a.0",80),("0x2a.1",81),("0x2a.2",82),("0x2a.3",83),("0x2a.4",84),("0x2a.5",85),("0x2a.6",86),("0x2a.7",87),("0x2b.0",88),("0x2b.1",89),("0x2b.2",90),("0x2b.3",91),("0x2b.4",92),("0x2b.5",93),("0x2b.6",94),("0x2b.7",95),("0x2c.0",96),("0x2c.1",97),("0x2c.2",98),("0x2c.3",99),("0x2c.4",100),("0x2c.5",101),("0x2c.6",102),("0x2c.7",103),("0x2d.0",104),("0x2d.1",105),("0x2d.2",106),("0x2d.3",107),("0x2d.4",108),("0x2d.5",109),("0x2d.6",110),("0x2d.7",111),("0x2e.0",112),("0x2e.1",113),("0x2e.2",114),("0x2e.3",115),("0x2e.4",116),("0x2e.5",117),("0x2e.6",118),("0x2e.7",119),("0x2f.0",120),("0x2f.1",121),("0x2f.2",122),("0x2f.3",123),("0x2f.4",124),("0x2f.5",125),("0x2f.6",126),("0x2f.7",127),("0x80.0",128),("0x80.1",129),("0x80.2",130),("0x80.3",131),("0x80.4",132),("0x80.5",133),("0x80.6",134),("0x80.7",135),("0x88.0",136),("0x88.1",137),("0x88.2",138),("0x88.3",139),("0x88.4",140),("0x88.5",141),("0x88.6",142),("0x88.7",143),("0x90.0",144),("0x90.1",145),("0x90.2",146),("0x90.3",147),("0x90.4",148),("0x90.5",149),("0x90.6",150),("0x90.7",151),("0x98.0",152),("0x98.1",153),("0x98.2",154),("0x98.3",155),("0x98.4",156),("0x98.5",157),("0x98.6",158),("0x98.7",159),("0xa0.0",160),("0xa0.1",161),("0xa0.2",162),("0xa0.3",163),("0xa0.4",164),("0xa0.5",165),("0xa0.6",166),("0xa0.7",167),("0xa8.0",168),("0xa8.1",169),("0xa8.2",170),("0xa8.3",171),("0xa8.4",172),("0xa8.5",173),("0xa8.6",174),("0xa8.7",175),("0xb0.0",176),("0xb0.1",177),("0xb0.2",178),("0xb0.3",179),("0xb0.4",180),("0xb0.5",181),("0xb0.6",182),("0xb0.7",183),("0xb8.0",184),("0xb8.1",185),("0xb8.2",186),("0xb8.3",187),("0xb8.4",188),("0xb8.5",189),("0xb8.6",190),("0xb8.7",191),("0xc0.0",192),("0xc0.1",193),("0xc0.2",194),("0xc0.3",195),("0xc0.4",196),("0xc0.5",197),("0xc0.6",198),("0xc0.7",199),("0xc8.0",200),("0xc8.1",201),("0xc8.2",202),("0xc8.3",203),("0xc8.4",204),("0xc8.5",205),("0xc8.6",206),("0xc8.7",207),("0xd0.0",208),("0xd0.1",209),("0xd0.2",210),("0xd0.3",211),("0xd0.4",212),("0xd0.5",213),("0xd0.6",214),("0xd0.7",215),("0xd8.0",216),("0xd8.1",217),("0xd8.2",218),("0xd8.3",219),("0xd8.4",220),("0xd8.5",221),("0xd8.6",222),("0xd8.7",223),("0xe0.0",224),("0xe0.1",225),("0xe0.2",226),("0xe0.3",227),("0xe0.4",228),("0xe0.5",229),("0xe0.6",230),("0xe0.7",231),("0xe8.0",232),("0xe8.1",233),("0xe8.2",234),("0xe8.3",235),("0xe8.4",236),("0xe8.5",237),("0xe8.6",238),("0xe8.7",239),("0xf0.0",240),("0xf0.1",241),("0xf0.2",242),("0xf0.3",243),("0xf0.4",244),("0xf0.5",245),("0xf0.6",246),("0xf0.7",247),("0xf8.0",248),("0xf8.1",249),("0xf8.2",250),("0xf8.3",251),("0xf8.4",252),("0xf8.5",253),("0xf8.6",254),("0xf8.7",255),("20.0",0),("20.1",1),("20.2",2),("20.3",3),("20.4",4),("20.5",5),("20.6",6),("20.7",7),("21.0",8),("21.1",9),("21.2",10),("21.3",11),("21.4",12),("21.5",13),("21.6",14),("21.7",15),("22.0",16),("22.1",17),("22.2",18),("22.3",19),("22.4",20),("22.5",21),("22.6",22),("22.7",23),("23.0",24),("23.1",25),("23.2",26),("23.3",27),("23.4",28),("23.5",29),("23.6",30),("23.7",31),("24.0",32),("24.1",33),("24.2",34),("24.3",35),("24.4",36),("24.5",37),("24.6",38),("24.7",39),("25.0",40),("25.1",41),("25.2",42),("25.3",43),("25.4",44),("25.5",45),("25.6",46),("25.7",47),("26.0",48),("26.1",49),("26.2",50),("26.3",51),("26.4",52),("26.5",53),("26.6",54),("26.7",55),("27.0",56),("27.1",57),("27.2",58),("27.3",59),("27.4",60),("27.5",61),("27.6",62),("27.7",63),("28.0",64),("28.1",65),("28.2",66),("28.3",67),("28.4",68),("28.5",69),("28.6",70),("28.7",71),("29.0",72),("29.1",73),("29.2",74),("29.3",75),("29.4",76),("29.5",77),("29.6",78),("29.7",79),("2a.0",80),("2a.1",81),("2a.2",82),("2a.3",83),("2a.4",84),("2a.5",85),("2a.6",86),("2a.7",87),("2b.0",88),("2b.1",89),("2b.2",90),("2b.3",91),("2b.4",92),("2b.5",93),("2b.6",94),("2b.7",95),("2c.0",96),("2c.1",97),("2c.2",98),("2c.3",99),("2c.4",100),("2c.5",101),("2c.6",102),("2c.7",103),("2d.0",104),("2d.1",105),("2d.2",106),("2d.3",107),("2d.4",108),("2d.5",109),("2d.6",110),("2d.7",111),("2e.0",112),("2e.1",113),("2e.2",114),("2e.3",115),("2e.4",116),("2e.5",117),("2e.6",118),("2e.7",119),("2f.0",120),("2f.1",121),("2f.2",122),("2f.3",123),("2f.4",124),("2f.5",125),("2f.6",126),("2f.7",127),("a.0",224),("a.1",225),("a.2",226),("a.3",227),("a.4",228),("a.5",229),("a.6",230),("a.7",231),("ac",214),("acc.0",224),("acc.1",225),("acc.2",226),("acc.3",227),("acc.4",228),("acc.5",229),("acc.6",230),("acc.7",231),("b.0",240),("b.1",241),("b.2",242),("b.3",243),("b.4",244),("b.5",245),("b.6",246),("b.7",247),("c",215),("ccf.0",216),("ccf.1",217),("ccf.2",218),("ccf.3",219),("ccf.4",220),("ccon.0",216),("ccon.1",217),("ccon.2",218),("ccon.3",219),("ccon.4",220),("ccon.5",221),("ccon.6",222),("ccon.7",223),("cf",223),("cprl2",200),("cr",222),("ct2",201),("ea",175),("ec",174),("es",172),("et0",169),("et1",171),("et2",173),("ex0",168),("ex1",170),("exen2",203),("exf2",206),("f0",213),("f8.0",248),("f8.1",249),("f8.2",250),("f8.3",251),("f8.4",252),("f8.5",253),("f8.6",254),("f8.7",255),("fiflg.0",192),("fiflg.1",193),("fiflg.2",194),("fiflg.3",195),("fiflg.4",196),("fiflg.5",197),("fiflg.6",198),("fiflg.7",199),("hiflg.0",232),("hiflg.1",233),("hiflg.2",234),("hiflg.3",235),("hiflg.4",236),("hiflg.5",237),("hiflg.6",238),("hiflg.7",239),("ie.0",168),("ie.1",169),("ie.2",170),("ie.3",171),("ie.4",172),("ie.5",173),("ie.6",174),("ie.7",175),("ie0",137),("ie1",139),("int0",178),("int1",179),("ip.0",184),("ip.1",185),("ip.2",186),("ip.3",187),("ip.4",188),("ip.5",189),("ip.6",190),("ip.7",191),("it0",136),("it1",138),("ov",210),("p",208),("p0.0",128),("p0.1",129),("p0.2",130),("p0.3",131),("p0.4",132),("p0.5",133),("p0.6",134),("p0.7",135),("p1.0",144),("p1.1",145),("p1.2",146),("p1.3",147),("p1.4",148),("p1.5",149),("p1.6",150),("p1.7",151),("p2.0",160),("p2.1",161),("p2.2",162),("p2.3",163),("p2.4",164),("p2.5",165),("p2.6",166),("p2.7",167),("p3.0",176),("p3.1",177),("p3.2",178),("p3.3",179),("p3.4",180),("p3.5",181),("p3.6",182),("p3.7",183),("pc",190),("ps",188),("psw.0",208),("psw.1",209),("psw.2",210),("psw.3",211),("psw.4",212),("psw.5",213),("psw.6",214),("psw.7",215),("pt0",185),("pt1",187),("pt2",189),("px0",184),("px1",186),("rb8",154),("rclk",205),("rd",183),("ren",156),("ri",152),("rs0",211),("rs1",212),("rxd",176),("scon.0",152),("scon.1",153),("scon.2",154),("scon.3",155),("scon.4",156),("scon.5",157),("scon.6",158),("scon.7",159),("sm0",159),("sm1",158),("sm2",157),("t0",180),("t1",181),("t2con.0",200),("t2con.1",201),("t2con.2",202),("t2con.3",203),("t2con.4",204),("t2con.5",205),("t2con.6",206),("t2con.7",207),("tb8",155),("tclk",204),("tcon.0",136),("tcon.1",137),("tcon.2",138),("tcon.3",139),("tcon.4",140),("tcon.5",141),("tcon.6",142),("tcon.7",143),("tf0",141),("tf1",143),("tf2",207),("ti",153),("tr0",140),("tr1",142),("tr2",202),("txd",177),("ud",209),("wr",182),],
];
static COMMA_NAMES:&[&[&str]]=&[
&[],
&["R0, ","R1, ","R2, ","R3, ","R4, ","R5, ","R6, ","R7, ",],
&["R0, ","R1, ",],
];
static REGISTER_NAMES_0:&[&str]=&["R0","R1","R2","R3","R4","R5","R6","R7",];
static REGISTER_NAMES_1:&[&str]=&["R0","R1",];
static FEATURES_0:&[&str]=&["mcs80390",];
static OPERANDS_0:&[Operand]=&[Operand{name:"addr19",kind:"address",class:"Addr19",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:3,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:19,pc_wrap_bits:24,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:5,value:16,width:3},BitSlice{instruction:8,value:8,width:8},BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:19,domain_index:0},];
static OPERANDS_1:&[Operand]=&[Operand{name:"rn",kind:"register",class:"rn",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:3,domain_index:1},];
static OPERANDS_2:&[Operand]=&[Operand{name:"direct",kind:"address",class:"Direct",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[("A",224),("ACC",224),("B",240),("BANK0_R0",0),("BANK0_R1",1),("BANK0_R2",2),("BANK0_R3",3),("BANK0_R4",4),("BANK0_R5",5),("BANK0_R6",6),("BANK0_R7",7),("BANK1_R0",8),("BANK1_R1",9),("BANK1_R2",10),("BANK1_R3",11),("BANK1_R4",12),("BANK1_R5",13),("BANK1_R6",14),("BANK1_R7",15),("BANK2_R0",16),("BANK2_R1",17),("BANK2_R2",18),("BANK2_R3",19),("BANK2_R4",20),("BANK2_R5",21),("BANK2_R6",22),("BANK2_R7",23),("BANK3_R0",24),("BANK3_R1",25),("BANK3_R2",26),("BANK3_R3",27),("BANK3_R4",28),("BANK3_R5",29),("BANK3_R6",30),("BANK3_R7",31),("CCAP0H",250),("CCAP0L",234),("CCAP1H",251),("CCAP1L",235),("CCAP2H",252),("CCAP2L",236),("CCAP3H",253),("CCAP3L",237),("CCAP4H",254),("CCAP4L",238),("CCAPM0",218),("CCAPM1",219),("CCAPM2",220),("CCAPM3",221),("CCAPM4",222),("CCON",216),("CH",249),("CL",233),("CMOD",217),("DPH",131),("DPL",130),("DPX",147),("DPXL",132),("EPCON",225),("EPCONFIG",199),("EPINDEX",241),("FADDR",143),("FIE",162),("FIE1",163),("FIFLG",192),("FIFLG1",193),("HADDR",151),("HIE",161),("HIFLG",232),("HPCON",207),("HPINDEX",212),("HPSC",213),("HPSTAT",215),("HSTAT",174),("IE",168),("IEN1",177),("IP",184),("IPH0",183),("IPH1",179),("IPL1",178),("P0",128),("P1",144),("P2",160),("P3",176),("PCON",135),("PCON1",223),("PSW",208),("PSW1",209),("RCAP2H",203),("RCAP2L",202),("RXCNTH",231),("RXCNTL",230),("RXCON",228),("RXDAT",227),("RXFLG",229),("RXSTAT",226),("SADDR",169),("SADEN",185),("SBUF",153),("SCON",152),("SOFL",210),("SP",129),("SPH",190),("T2CON",200),("T2MOD",201),("TCON",136),("TH0",140),("TH1",141),("TH2",205),("TL0",138),("TL1",139),("TL2",204),("TMOD",137),("TXCNTH",247),("TXCNTL",246),("TXCON",244),("TXDAT",243),("TXFLG",245),("TXSTAT",242),("WCON",167),("WDTRST",166),],name_index:2,comma_names:0,encoded_width:8,domain_index:2},];
static OPERANDS_3:&[Operand]=&[Operand{name:"ri",kind:"register",class:"Ri",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:1},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:3,comma_names:2,encoded_width:1,domain_index:3},];
static OPERANDS_4:&[Operand]=&[Operand{name:"data",kind:"immediate",class:"Data",signed:false,input_signed_bits:8,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:2},];
static OPERANDS_5:&[Operand]=&[Operand{name:"direct",kind:"address",class:"Direct",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[("A",224),("ACC",224),("B",240),("BANK0_R0",0),("BANK0_R1",1),("BANK0_R2",2),("BANK0_R3",3),("BANK0_R4",4),("BANK0_R5",5),("BANK0_R6",6),("BANK0_R7",7),("BANK1_R0",8),("BANK1_R1",9),("BANK1_R2",10),("BANK1_R3",11),("BANK1_R4",12),("BANK1_R5",13),("BANK1_R6",14),("BANK1_R7",15),("BANK2_R0",16),("BANK2_R1",17),("BANK2_R2",18),("BANK2_R3",19),("BANK2_R4",20),("BANK2_R5",21),("BANK2_R6",22),("BANK2_R7",23),("BANK3_R0",24),("BANK3_R1",25),("BANK3_R2",26),("BANK3_R3",27),("BANK3_R4",28),("BANK3_R5",29),("BANK3_R6",30),("BANK3_R7",31),("CCAP0H",250),("CCAP0L",234),("CCAP1H",251),("CCAP1L",235),("CCAP2H",252),("CCAP2L",236),("CCAP3H",253),("CCAP3L",237),("CCAP4H",254),("CCAP4L",238),("CCAPM0",218),("CCAPM1",219),("CCAPM2",220),("CCAPM3",221),("CCAPM4",222),("CCON",216),("CH",249),("CL",233),("CMOD",217),("DPH",131),("DPL",130),("DPX",147),("DPXL",132),("EPCON",225),("EPCONFIG",199),("EPINDEX",241),("FADDR",143),("FIE",162),("FIE1",163),("FIFLG",192),("FIFLG1",193),("HADDR",151),("HIE",161),("HIFLG",232),("HPCON",207),("HPINDEX",212),("HPSC",213),("HPSTAT",215),("HSTAT",174),("IE",168),("IEN1",177),("IP",184),("IPH0",183),("IPH1",179),("IPL1",178),("P0",128),("P1",144),("P2",160),("P3",176),("PCON",135),("PCON1",223),("PSW",208),("PSW1",209),("RCAP2H",203),("RCAP2L",202),("RXCNTH",231),("RXCNTL",230),("RXCON",228),("RXDAT",227),("RXFLG",229),("RXSTAT",226),("SADDR",169),("SADEN",185),("SBUF",153),("SCON",152),("SOFL",210),("SP",129),("SPH",190),("T2CON",200),("T2MOD",201),("TCON",136),("TH0",140),("TH1",141),("TH2",205),("TL0",138),("TL1",139),("TL2",204),("TMOD",137),("TXCNTH",247),("TXCNTL",246),("TXCON",244),("TXDAT",243),("TXFLG",245),("TXSTAT",242),("WCON",167),("WDTRST",166),],name_index:2,comma_names:0,encoded_width:8,domain_index:2},Operand{name:"data",kind:"immediate",class:"Data",signed:false,input_signed_bits:8,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:2},];
static OPERANDS_6:&[Operand]=&[Operand{name:"bitaddr",kind:"address",class:"BitAddr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[("0x20.0",0),("0x20.1",1),("0x20.2",2),("0x20.3",3),("0x20.4",4),("0x20.5",5),("0x20.6",6),("0x20.7",7),("0x21.0",8),("0x21.1",9),("0x21.2",10),("0x21.3",11),("0x21.4",12),("0x21.5",13),("0x21.6",14),("0x21.7",15),("0x22.0",16),("0x22.1",17),("0x22.2",18),("0x22.3",19),("0x22.4",20),("0x22.5",21),("0x22.6",22),("0x22.7",23),("0x23.0",24),("0x23.1",25),("0x23.2",26),("0x23.3",27),("0x23.4",28),("0x23.5",29),("0x23.6",30),("0x23.7",31),("0x24.0",32),("0x24.1",33),("0x24.2",34),("0x24.3",35),("0x24.4",36),("0x24.5",37),("0x24.6",38),("0x24.7",39),("0x25.0",40),("0x25.1",41),("0x25.2",42),("0x25.3",43),("0x25.4",44),("0x25.5",45),("0x25.6",46),("0x25.7",47),("0x26.0",48),("0x26.1",49),("0x26.2",50),("0x26.3",51),("0x26.4",52),("0x26.5",53),("0x26.6",54),("0x26.7",55),("0x27.0",56),("0x27.1",57),("0x27.2",58),("0x27.3",59),("0x27.4",60),("0x27.5",61),("0x27.6",62),("0x27.7",63),("0x28.0",64),("0x28.1",65),("0x28.2",66),("0x28.3",67),("0x28.4",68),("0x28.5",69),("0x28.6",70),("0x28.7",71),("0x29.0",72),("0x29.1",73),("0x29.2",74),("0x29.3",75),("0x29.4",76),("0x29.5",77),("0x29.6",78),("0x29.7",79),("0x2a.0",80),("0x2a.1",81),("0x2a.2",82),("0x2a.3",83),("0x2a.4",84),("0x2a.5",85),("0x2a.6",86),("0x2a.7",87),("0x2b.0",88),("0x2b.1",89),("0x2b.2",90),("0x2b.3",91),("0x2b.4",92),("0x2b.5",93),("0x2b.6",94),("0x2b.7",95),("0x2c.0",96),("0x2c.1",97),("0x2c.2",98),("0x2c.3",99),("0x2c.4",100),("0x2c.5",101),("0x2c.6",102),("0x2c.7",103),("0x2d.0",104),("0x2d.1",105),("0x2d.2",106),("0x2d.3",107),("0x2d.4",108),("0x2d.5",109),("0x2d.6",110),("0x2d.7",111),("0x2e.0",112),("0x2e.1",113),("0x2e.2",114),("0x2e.3",115),("0x2e.4",116),("0x2e.5",117),("0x2e.6",118),("0x2e.7",119),("0x2f.0",120),("0x2f.1",121),("0x2f.2",122),("0x2f.3",123),("0x2f.4",124),("0x2f.5",125),("0x2f.6",126),("0x2f.7",127),("0x80.0",128),("0x80.1",129),("0x80.2",130),("0x80.3",131),("0x80.4",132),("0x80.5",133),("0x80.6",134),("0x80.7",135),("0x88.0",136),("0x88.1",137),("0x88.2",138),("0x88.3",139),("0x88.4",140),("0x88.5",141),("0x88.6",142),("0x88.7",143),("0x90.0",144),("0x90.1",145),("0x90.2",146),("0x90.3",147),("0x90.4",148),("0x90.5",149),("0x90.6",150),("0x90.7",151),("0x98.0",152),("0x98.1",153),("0x98.2",154),("0x98.3",155),("0x98.4",156),("0x98.5",157),("0x98.6",158),("0x98.7",159),("0xa0.0",160),("0xa0.1",161),("0xa0.2",162),("0xa0.3",163),("0xa0.4",164),("0xa0.5",165),("0xa0.6",166),("0xa0.7",167),("0xa8.0",168),("0xa8.1",169),("0xa8.2",170),("0xa8.3",171),("0xa8.4",172),("0xa8.5",173),("0xa8.6",174),("0xa8.7",175),("0xb0.0",176),("0xb0.1",177),("0xb0.2",178),("0xb0.3",179),("0xb0.4",180),("0xb0.5",181),("0xb0.6",182),("0xb0.7",183),("0xb8.0",184),("0xb8.1",185),("0xb8.2",186),("0xb8.3",187),("0xb8.4",188),("0xb8.5",189),("0xb8.6",190),("0xb8.7",191),("0xc0.0",192),("0xc0.1",193),("0xc0.2",194),("0xc0.3",195),("0xc0.4",196),("0xc0.5",197),("0xc0.6",198),("0xc0.7",199),("0xc8.0",200),("0xc8.1",201),("0xc8.2",202),("0xc8.3",203),("0xc8.4",204),("0xc8.5",205),("0xc8.6",206),("0xc8.7",207),("0xd0.0",208),("0xd0.1",209),("0xd0.2",210),("0xd0.3",211),("0xd0.4",212),("0xd0.5",213),("0xd0.6",214),("0xd0.7",215),("0xd8.0",216),("0xd8.1",217),("0xd8.2",218),("0xd8.3",219),("0xd8.4",220),("0xd8.5",221),("0xd8.6",222),("0xd8.7",223),("0xe0.0",224),("0xe0.1",225),("0xe0.2",226),("0xe0.3",227),("0xe0.4",228),("0xe0.5",229),("0xe0.6",230),("0xe0.7",231),("0xe8.0",232),("0xe8.1",233),("0xe8.2",234),("0xe8.3",235),("0xe8.4",236),("0xe8.5",237),("0xe8.6",238),("0xe8.7",239),("0xf0.0",240),("0xf0.1",241),("0xf0.2",242),("0xf0.3",243),("0xf0.4",244),("0xf0.5",245),("0xf0.6",246),("0xf0.7",247),("0xf8.0",248),("0xf8.1",249),("0xf8.2",250),("0xf8.3",251),("0xf8.4",252),("0xf8.5",253),("0xf8.6",254),("0xf8.7",255),("20.0",0),("20.1",1),("20.2",2),("20.3",3),("20.4",4),("20.5",5),("20.6",6),("20.7",7),("21.0",8),("21.1",9),("21.2",10),("21.3",11),("21.4",12),("21.5",13),("21.6",14),("21.7",15),("22.0",16),("22.1",17),("22.2",18),("22.3",19),("22.4",20),("22.5",21),("22.6",22),("22.7",23),("23.0",24),("23.1",25),("23.2",26),("23.3",27),("23.4",28),("23.5",29),("23.6",30),("23.7",31),("24.0",32),("24.1",33),("24.2",34),("24.3",35),("24.4",36),("24.5",37),("24.6",38),("24.7",39),("25.0",40),("25.1",41),("25.2",42),("25.3",43),("25.4",44),("25.5",45),("25.6",46),("25.7",47),("26.0",48),("26.1",49),("26.2",50),("26.3",51),("26.4",52),("26.5",53),("26.6",54),("26.7",55),("27.0",56),("27.1",57),("27.2",58),("27.3",59),("27.4",60),("27.5",61),("27.6",62),("27.7",63),("28.0",64),("28.1",65),("28.2",66),("28.3",67),("28.4",68),("28.5",69),("28.6",70),("28.7",71),("29.0",72),("29.1",73),("29.2",74),("29.3",75),("29.4",76),("29.5",77),("29.6",78),("29.7",79),("2a.0",80),("2a.1",81),("2a.2",82),("2a.3",83),("2a.4",84),("2a.5",85),("2a.6",86),("2a.7",87),("2b.0",88),("2b.1",89),("2b.2",90),("2b.3",91),("2b.4",92),("2b.5",93),("2b.6",94),("2b.7",95),("2c.0",96),("2c.1",97),("2c.2",98),("2c.3",99),("2c.4",100),("2c.5",101),("2c.6",102),("2c.7",103),("2d.0",104),("2d.1",105),("2d.2",106),("2d.3",107),("2d.4",108),("2d.5",109),("2d.6",110),("2d.7",111),("2e.0",112),("2e.1",113),("2e.2",114),("2e.3",115),("2e.4",116),("2e.5",117),("2e.6",118),("2e.7",119),("2f.0",120),("2f.1",121),("2f.2",122),("2f.3",123),("2f.4",124),("2f.5",125),("2f.6",126),("2f.7",127),("A.0",224),("A.1",225),("A.2",226),("A.3",227),("A.4",228),("A.5",229),("A.6",230),("A.7",231),("AC",214),("ACC.0",224),("ACC.1",225),("ACC.2",226),("ACC.3",227),("ACC.4",228),("ACC.5",229),("ACC.6",230),("ACC.7",231),("B.0",240),("B.1",241),("B.2",242),("B.3",243),("B.4",244),("B.5",245),("B.6",246),("B.7",247),("C",215),("CCF.0",216),("CCF.1",217),("CCF.2",218),("CCF.3",219),("CCF.4",220),("CCON.0",216),("CCON.1",217),("CCON.2",218),("CCON.3",219),("CCON.4",220),("CCON.5",221),("CCON.6",222),("CCON.7",223),("CF",223),("CPRL2",200),("CR",222),("CT2",201),("EA",175),("EC",174),("ES",172),("ET0",169),("ET1",171),("ET2",173),("EX0",168),("EX1",170),("EXEN2",203),("EXF2",206),("F0",213),("F8.0",248),("F8.1",249),("F8.2",250),("F8.3",251),("F8.4",252),("F8.5",253),("F8.6",254),("F8.7",255),("FIFLG.0",192),("FIFLG.1",193),("FIFLG.2",194),("FIFLG.3",195),("FIFLG.4",196),("FIFLG.5",197),("FIFLG.6",198),("FIFLG.7",199),("HIFLG.0",232),("HIFLG.1",233),("HIFLG.2",234),("HIFLG.3",235),("HIFLG.4",236),("HIFLG.5",237),("HIFLG.6",238),("HIFLG.7",239),("IE.0",168),("IE.1",169),("IE.2",170),("IE.3",171),("IE.4",172),("IE.5",173),("IE.6",174),("IE.7",175),("IE0",137),("IE1",139),("INT0",178),("INT1",179),("IP.0",184),("IP.1",185),("IP.2",186),("IP.3",187),("IP.4",188),("IP.5",189),("IP.6",190),("IP.7",191),("IT0",136),("IT1",138),("OV",210),("P",208),("P0.0",128),("P0.1",129),("P0.2",130),("P0.3",131),("P0.4",132),("P0.5",133),("P0.6",134),("P0.7",135),("P1.0",144),("P1.1",145),("P1.2",146),("P1.3",147),("P1.4",148),("P1.5",149),("P1.6",150),("P1.7",151),("P2.0",160),("P2.1",161),("P2.2",162),("P2.3",163),("P2.4",164),("P2.5",165),("P2.6",166),("P2.7",167),("P3.0",176),("P3.1",177),("P3.2",178),("P3.3",179),("P3.4",180),("P3.5",181),("P3.6",182),("P3.7",183),("PC",190),("PS",188),("PSW.0",208),("PSW.1",209),("PSW.2",210),("PSW.3",211),("PSW.4",212),("PSW.5",213),("PSW.6",214),("PSW.7",215),("PT0",185),("PT1",187),("PT2",189),("PX0",184),("PX1",186),("RB8",154),("RCLK",205),("RD",183),("REN",156),("RI",152),("RS0",211),("RS1",212),("RXD",176),("SCON.0",152),("SCON.1",153),("SCON.2",154),("SCON.3",155),("SCON.4",156),("SCON.5",157),("SCON.6",158),("SCON.7",159),("SM0",159),("SM1",158),("SM2",157),("T0",180),("T1",181),("T2CON.0",200),("T2CON.1",201),("T2CON.2",202),("T2CON.3",203),("T2CON.4",204),("T2CON.5",205),("T2CON.6",206),("T2CON.7",207),("TB8",155),("TCLK",204),("TCON.0",136),("TCON.1",137),("TCON.2",138),("TCON.3",139),("TCON.4",140),("TCON.5",141),("TCON.6",142),("TCON.7",143),("TF0",141),("TF1",143),("TF2",207),("TI",153),("TR0",140),("TR1",142),("TR2",202),("TXD",177),("UD",209),("WR",182),],name_index:4,comma_names:0,encoded_width:8,domain_index:2},];
static OPERANDS_7:&[Operand]=&[Operand{name:"bitaddr2",kind:"address",class:"BitAddr2",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[("0x20.0",0),("0x20.1",1),("0x20.2",2),("0x20.3",3),("0x20.4",4),("0x20.5",5),("0x20.6",6),("0x20.7",7),("0x21.0",8),("0x21.1",9),("0x21.2",10),("0x21.3",11),("0x21.4",12),("0x21.5",13),("0x21.6",14),("0x21.7",15),("0x22.0",16),("0x22.1",17),("0x22.2",18),("0x22.3",19),("0x22.4",20),("0x22.5",21),("0x22.6",22),("0x22.7",23),("0x23.0",24),("0x23.1",25),("0x23.2",26),("0x23.3",27),("0x23.4",28),("0x23.5",29),("0x23.6",30),("0x23.7",31),("0x24.0",32),("0x24.1",33),("0x24.2",34),("0x24.3",35),("0x24.4",36),("0x24.5",37),("0x24.6",38),("0x24.7",39),("0x25.0",40),("0x25.1",41),("0x25.2",42),("0x25.3",43),("0x25.4",44),("0x25.5",45),("0x25.6",46),("0x25.7",47),("0x26.0",48),("0x26.1",49),("0x26.2",50),("0x26.3",51),("0x26.4",52),("0x26.5",53),("0x26.6",54),("0x26.7",55),("0x27.0",56),("0x27.1",57),("0x27.2",58),("0x27.3",59),("0x27.4",60),("0x27.5",61),("0x27.6",62),("0x27.7",63),("0x28.0",64),("0x28.1",65),("0x28.2",66),("0x28.3",67),("0x28.4",68),("0x28.5",69),("0x28.6",70),("0x28.7",71),("0x29.0",72),("0x29.1",73),("0x29.2",74),("0x29.3",75),("0x29.4",76),("0x29.5",77),("0x29.6",78),("0x29.7",79),("0x2a.0",80),("0x2a.1",81),("0x2a.2",82),("0x2a.3",83),("0x2a.4",84),("0x2a.5",85),("0x2a.6",86),("0x2a.7",87),("0x2b.0",88),("0x2b.1",89),("0x2b.2",90),("0x2b.3",91),("0x2b.4",92),("0x2b.5",93),("0x2b.6",94),("0x2b.7",95),("0x2c.0",96),("0x2c.1",97),("0x2c.2",98),("0x2c.3",99),("0x2c.4",100),("0x2c.5",101),("0x2c.6",102),("0x2c.7",103),("0x2d.0",104),("0x2d.1",105),("0x2d.2",106),("0x2d.3",107),("0x2d.4",108),("0x2d.5",109),("0x2d.6",110),("0x2d.7",111),("0x2e.0",112),("0x2e.1",113),("0x2e.2",114),("0x2e.3",115),("0x2e.4",116),("0x2e.5",117),("0x2e.6",118),("0x2e.7",119),("0x2f.0",120),("0x2f.1",121),("0x2f.2",122),("0x2f.3",123),("0x2f.4",124),("0x2f.5",125),("0x2f.6",126),("0x2f.7",127),("0x80.0",128),("0x80.1",129),("0x80.2",130),("0x80.3",131),("0x80.4",132),("0x80.5",133),("0x80.6",134),("0x80.7",135),("0x88.0",136),("0x88.1",137),("0x88.2",138),("0x88.3",139),("0x88.4",140),("0x88.5",141),("0x88.6",142),("0x88.7",143),("0x90.0",144),("0x90.1",145),("0x90.2",146),("0x90.3",147),("0x90.4",148),("0x90.5",149),("0x90.6",150),("0x90.7",151),("0x98.0",152),("0x98.1",153),("0x98.2",154),("0x98.3",155),("0x98.4",156),("0x98.5",157),("0x98.6",158),("0x98.7",159),("0xa0.0",160),("0xa0.1",161),("0xa0.2",162),("0xa0.3",163),("0xa0.4",164),("0xa0.5",165),("0xa0.6",166),("0xa0.7",167),("0xa8.0",168),("0xa8.1",169),("0xa8.2",170),("0xa8.3",171),("0xa8.4",172),("0xa8.5",173),("0xa8.6",174),("0xa8.7",175),("0xb0.0",176),("0xb0.1",177),("0xb0.2",178),("0xb0.3",179),("0xb0.4",180),("0xb0.5",181),("0xb0.6",182),("0xb0.7",183),("0xb8.0",184),("0xb8.1",185),("0xb8.2",186),("0xb8.3",187),("0xb8.4",188),("0xb8.5",189),("0xb8.6",190),("0xb8.7",191),("0xc0.0",192),("0xc0.1",193),("0xc0.2",194),("0xc0.3",195),("0xc0.4",196),("0xc0.5",197),("0xc0.6",198),("0xc0.7",199),("0xc8.0",200),("0xc8.1",201),("0xc8.2",202),("0xc8.3",203),("0xc8.4",204),("0xc8.5",205),("0xc8.6",206),("0xc8.7",207),("0xd0.0",208),("0xd0.1",209),("0xd0.2",210),("0xd0.3",211),("0xd0.4",212),("0xd0.5",213),("0xd0.6",214),("0xd0.7",215),("0xd8.0",216),("0xd8.1",217),("0xd8.2",218),("0xd8.3",219),("0xd8.4",220),("0xd8.5",221),("0xd8.6",222),("0xd8.7",223),("0xe0.0",224),("0xe0.1",225),("0xe0.2",226),("0xe0.3",227),("0xe0.4",228),("0xe0.5",229),("0xe0.6",230),("0xe0.7",231),("0xe8.0",232),("0xe8.1",233),("0xe8.2",234),("0xe8.3",235),("0xe8.4",236),("0xe8.5",237),("0xe8.6",238),("0xe8.7",239),("0xf0.0",240),("0xf0.1",241),("0xf0.2",242),("0xf0.3",243),("0xf0.4",244),("0xf0.5",245),("0xf0.6",246),("0xf0.7",247),("0xf8.0",248),("0xf8.1",249),("0xf8.2",250),("0xf8.3",251),("0xf8.4",252),("0xf8.5",253),("0xf8.6",254),("0xf8.7",255),("20.0",0),("20.1",1),("20.2",2),("20.3",3),("20.4",4),("20.5",5),("20.6",6),("20.7",7),("21.0",8),("21.1",9),("21.2",10),("21.3",11),("21.4",12),("21.5",13),("21.6",14),("21.7",15),("22.0",16),("22.1",17),("22.2",18),("22.3",19),("22.4",20),("22.5",21),("22.6",22),("22.7",23),("23.0",24),("23.1",25),("23.2",26),("23.3",27),("23.4",28),("23.5",29),("23.6",30),("23.7",31),("24.0",32),("24.1",33),("24.2",34),("24.3",35),("24.4",36),("24.5",37),("24.6",38),("24.7",39),("25.0",40),("25.1",41),("25.2",42),("25.3",43),("25.4",44),("25.5",45),("25.6",46),("25.7",47),("26.0",48),("26.1",49),("26.2",50),("26.3",51),("26.4",52),("26.5",53),("26.6",54),("26.7",55),("27.0",56),("27.1",57),("27.2",58),("27.3",59),("27.4",60),("27.5",61),("27.6",62),("27.7",63),("28.0",64),("28.1",65),("28.2",66),("28.3",67),("28.4",68),("28.5",69),("28.6",70),("28.7",71),("29.0",72),("29.1",73),("29.2",74),("29.3",75),("29.4",76),("29.5",77),("29.6",78),("29.7",79),("2a.0",80),("2a.1",81),("2a.2",82),("2a.3",83),("2a.4",84),("2a.5",85),("2a.6",86),("2a.7",87),("2b.0",88),("2b.1",89),("2b.2",90),("2b.3",91),("2b.4",92),("2b.5",93),("2b.6",94),("2b.7",95),("2c.0",96),("2c.1",97),("2c.2",98),("2c.3",99),("2c.4",100),("2c.5",101),("2c.6",102),("2c.7",103),("2d.0",104),("2d.1",105),("2d.2",106),("2d.3",107),("2d.4",108),("2d.5",109),("2d.6",110),("2d.7",111),("2e.0",112),("2e.1",113),("2e.2",114),("2e.3",115),("2e.4",116),("2e.5",117),("2e.6",118),("2e.7",119),("2f.0",120),("2f.1",121),("2f.2",122),("2f.3",123),("2f.4",124),("2f.5",125),("2f.6",126),("2f.7",127),("A.0",224),("A.1",225),("A.2",226),("A.3",227),("A.4",228),("A.5",229),("A.6",230),("A.7",231),("AC",214),("ACC.0",224),("ACC.1",225),("ACC.2",226),("ACC.3",227),("ACC.4",228),("ACC.5",229),("ACC.6",230),("ACC.7",231),("B.0",240),("B.1",241),("B.2",242),("B.3",243),("B.4",244),("B.5",245),("B.6",246),("B.7",247),("C",215),("CCF.0",216),("CCF.1",217),("CCF.2",218),("CCF.3",219),("CCF.4",220),("CCON.0",216),("CCON.1",217),("CCON.2",218),("CCON.3",219),("CCON.4",220),("CCON.5",221),("CCON.6",222),("CCON.7",223),("CF",223),("CPRL2",200),("CR",222),("CT2",201),("EA",175),("EC",174),("ES",172),("ET0",169),("ET1",171),("ET2",173),("EX0",168),("EX1",170),("EXEN2",203),("EXF2",206),("F0",213),("F8.0",248),("F8.1",249),("F8.2",250),("F8.3",251),("F8.4",252),("F8.5",253),("F8.6",254),("F8.7",255),("FIFLG.0",192),("FIFLG.1",193),("FIFLG.2",194),("FIFLG.3",195),("FIFLG.4",196),("FIFLG.5",197),("FIFLG.6",198),("FIFLG.7",199),("HIFLG.0",232),("HIFLG.1",233),("HIFLG.2",234),("HIFLG.3",235),("HIFLG.4",236),("HIFLG.5",237),("HIFLG.6",238),("HIFLG.7",239),("IE.0",168),("IE.1",169),("IE.2",170),("IE.3",171),("IE.4",172),("IE.5",173),("IE.6",174),("IE.7",175),("IE0",137),("IE1",139),("INT0",178),("INT1",179),("IP.0",184),("IP.1",185),("IP.2",186),("IP.3",187),("IP.4",188),("IP.5",189),("IP.6",190),("IP.7",191),("IT0",136),("IT1",138),("OV",210),("P",208),("P0.0",128),("P0.1",129),("P0.2",130),("P0.3",131),("P0.4",132),("P0.5",133),("P0.6",134),("P0.7",135),("P1.0",144),("P1.1",145),("P1.2",146),("P1.3",147),("P1.4",148),("P1.5",149),("P1.6",150),("P1.7",151),("P2.0",160),("P2.1",161),("P2.2",162),("P2.3",163),("P2.4",164),("P2.5",165),("P2.6",166),("P2.7",167),("P3.0",176),("P3.1",177),("P3.2",178),("P3.3",179),("P3.4",180),("P3.5",181),("P3.6",182),("P3.7",183),("PC",190),("PS",188),("PSW.0",208),("PSW.1",209),("PSW.2",210),("PSW.3",211),("PSW.4",212),("PSW.5",213),("PSW.6",214),("PSW.7",215),("PT0",185),("PT1",187),("PT2",189),("PX0",184),("PX1",186),("RB8",154),("RCLK",205),("RD",183),("REN",156),("RI",152),("RS0",211),("RS1",212),("RXD",176),("SCON.0",152),("SCON.1",153),("SCON.2",154),("SCON.3",155),("SCON.4",156),("SCON.5",157),("SCON.6",158),("SCON.7",159),("SM0",159),("SM1",158),("SM2",157),("T0",180),("T1",181),("T2CON.0",200),("T2CON.1",201),("T2CON.2",202),("T2CON.3",203),("T2CON.4",204),("T2CON.5",205),("T2CON.6",206),("T2CON.7",207),("TB8",155),("TCLK",204),("TCON.0",136),("TCON.1",137),("TCON.2",138),("TCON.3",139),("TCON.4",140),("TCON.5",141),("TCON.6",142),("TCON.7",143),("TF0",141),("TF1",143),("TF2",207),("TI",153),("TR0",140),("TR1",142),("TR2",202),("TXD",177),("UD",209),("WR",182),],name_index:4,comma_names:0,encoded_width:8,domain_index:2},];
static OPERANDS_8:&[Operand]=&[Operand{name:"direct",kind:"address",class:"Direct",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[("A",224),("ACC",224),("B",240),("BANK0_R0",0),("BANK0_R1",1),("BANK0_R2",2),("BANK0_R3",3),("BANK0_R4",4),("BANK0_R5",5),("BANK0_R6",6),("BANK0_R7",7),("BANK1_R0",8),("BANK1_R1",9),("BANK1_R2",10),("BANK1_R3",11),("BANK1_R4",12),("BANK1_R5",13),("BANK1_R6",14),("BANK1_R7",15),("BANK2_R0",16),("BANK2_R1",17),("BANK2_R2",18),("BANK2_R3",19),("BANK2_R4",20),("BANK2_R5",21),("BANK2_R6",22),("BANK2_R7",23),("BANK3_R0",24),("BANK3_R1",25),("BANK3_R2",26),("BANK3_R3",27),("BANK3_R4",28),("BANK3_R5",29),("BANK3_R6",30),("BANK3_R7",31),("CCAP0H",250),("CCAP0L",234),("CCAP1H",251),("CCAP1L",235),("CCAP2H",252),("CCAP2L",236),("CCAP3H",253),("CCAP3L",237),("CCAP4H",254),("CCAP4L",238),("CCAPM0",218),("CCAPM1",219),("CCAPM2",220),("CCAPM3",221),("CCAPM4",222),("CCON",216),("CH",249),("CL",233),("CMOD",217),("DPH",131),("DPL",130),("DPX",147),("DPXL",132),("EPCON",225),("EPCONFIG",199),("EPINDEX",241),("FADDR",143),("FIE",162),("FIE1",163),("FIFLG",192),("FIFLG1",193),("HADDR",151),("HIE",161),("HIFLG",232),("HPCON",207),("HPINDEX",212),("HPSC",213),("HPSTAT",215),("HSTAT",174),("IE",168),("IEN1",177),("IP",184),("IPH0",183),("IPH1",179),("IPL1",178),("P0",128),("P1",144),("P2",160),("P3",176),("PCON",135),("PCON1",223),("PSW",208),("PSW1",209),("RCAP2H",203),("RCAP2L",202),("RXCNTH",231),("RXCNTL",230),("RXCON",228),("RXDAT",227),("RXFLG",229),("RXSTAT",226),("SADDR",169),("SADEN",185),("SBUF",153),("SCON",152),("SOFL",210),("SP",129),("SPH",190),("T2CON",200),("T2MOD",201),("TCON",136),("TH0",140),("TH1",141),("TH2",205),("TL0",138),("TL1",139),("TL2",204),("TMOD",137),("TXCNTH",247),("TXCNTL",246),("TXCON",244),("TXDAT",243),("TXFLG",245),("TXSTAT",242),("WCON",167),("WDTRST",166),],name_index:2,comma_names:0,encoded_width:8,domain_index:2},Operand{name:"rel8",kind:"displacement",class:"Rel8",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:3,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:24,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},];
static OPERANDS_9:&[Operand]=&[Operand{name:"data",kind:"immediate",class:"Data",signed:false,input_signed_bits:8,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:2},Operand{name:"rel8",kind:"displacement",class:"Rel8",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:3,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:24,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},];
static OPERANDS_10:&[Operand]=&[Operand{name:"rn",kind:"register",class:"rn",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:3,domain_index:1},Operand{name:"data",kind:"immediate",class:"Data",signed:false,input_signed_bits:8,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:2},Operand{name:"rel8",kind:"displacement",class:"Rel8",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:3,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:24,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},];
static OPERANDS_11:&[Operand]=&[Operand{name:"ri",kind:"register",class:"Ri",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:1},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:3,comma_names:2,encoded_width:1,domain_index:3},Operand{name:"data",kind:"immediate",class:"Data",signed:false,input_signed_bits:8,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:2},Operand{name:"rel8",kind:"displacement",class:"Rel8",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:3,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:24,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},];
static OPERANDS_12:&[Operand]=&[Operand{name:"rn",kind:"register",class:"rn",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:3,domain_index:1},Operand{name:"rel8",kind:"displacement",class:"Rel8",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:2,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:24,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},];
static OPERANDS_13:&[Operand]=&[Operand{name:"bitaddr",kind:"address",class:"BitAddr",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[("0x20.0",0),("0x20.1",1),("0x20.2",2),("0x20.3",3),("0x20.4",4),("0x20.5",5),("0x20.6",6),("0x20.7",7),("0x21.0",8),("0x21.1",9),("0x21.2",10),("0x21.3",11),("0x21.4",12),("0x21.5",13),("0x21.6",14),("0x21.7",15),("0x22.0",16),("0x22.1",17),("0x22.2",18),("0x22.3",19),("0x22.4",20),("0x22.5",21),("0x22.6",22),("0x22.7",23),("0x23.0",24),("0x23.1",25),("0x23.2",26),("0x23.3",27),("0x23.4",28),("0x23.5",29),("0x23.6",30),("0x23.7",31),("0x24.0",32),("0x24.1",33),("0x24.2",34),("0x24.3",35),("0x24.4",36),("0x24.5",37),("0x24.6",38),("0x24.7",39),("0x25.0",40),("0x25.1",41),("0x25.2",42),("0x25.3",43),("0x25.4",44),("0x25.5",45),("0x25.6",46),("0x25.7",47),("0x26.0",48),("0x26.1",49),("0x26.2",50),("0x26.3",51),("0x26.4",52),("0x26.5",53),("0x26.6",54),("0x26.7",55),("0x27.0",56),("0x27.1",57),("0x27.2",58),("0x27.3",59),("0x27.4",60),("0x27.5",61),("0x27.6",62),("0x27.7",63),("0x28.0",64),("0x28.1",65),("0x28.2",66),("0x28.3",67),("0x28.4",68),("0x28.5",69),("0x28.6",70),("0x28.7",71),("0x29.0",72),("0x29.1",73),("0x29.2",74),("0x29.3",75),("0x29.4",76),("0x29.5",77),("0x29.6",78),("0x29.7",79),("0x2a.0",80),("0x2a.1",81),("0x2a.2",82),("0x2a.3",83),("0x2a.4",84),("0x2a.5",85),("0x2a.6",86),("0x2a.7",87),("0x2b.0",88),("0x2b.1",89),("0x2b.2",90),("0x2b.3",91),("0x2b.4",92),("0x2b.5",93),("0x2b.6",94),("0x2b.7",95),("0x2c.0",96),("0x2c.1",97),("0x2c.2",98),("0x2c.3",99),("0x2c.4",100),("0x2c.5",101),("0x2c.6",102),("0x2c.7",103),("0x2d.0",104),("0x2d.1",105),("0x2d.2",106),("0x2d.3",107),("0x2d.4",108),("0x2d.5",109),("0x2d.6",110),("0x2d.7",111),("0x2e.0",112),("0x2e.1",113),("0x2e.2",114),("0x2e.3",115),("0x2e.4",116),("0x2e.5",117),("0x2e.6",118),("0x2e.7",119),("0x2f.0",120),("0x2f.1",121),("0x2f.2",122),("0x2f.3",123),("0x2f.4",124),("0x2f.5",125),("0x2f.6",126),("0x2f.7",127),("0x80.0",128),("0x80.1",129),("0x80.2",130),("0x80.3",131),("0x80.4",132),("0x80.5",133),("0x80.6",134),("0x80.7",135),("0x88.0",136),("0x88.1",137),("0x88.2",138),("0x88.3",139),("0x88.4",140),("0x88.5",141),("0x88.6",142),("0x88.7",143),("0x90.0",144),("0x90.1",145),("0x90.2",146),("0x90.3",147),("0x90.4",148),("0x90.5",149),("0x90.6",150),("0x90.7",151),("0x98.0",152),("0x98.1",153),("0x98.2",154),("0x98.3",155),("0x98.4",156),("0x98.5",157),("0x98.6",158),("0x98.7",159),("0xa0.0",160),("0xa0.1",161),("0xa0.2",162),("0xa0.3",163),("0xa0.4",164),("0xa0.5",165),("0xa0.6",166),("0xa0.7",167),("0xa8.0",168),("0xa8.1",169),("0xa8.2",170),("0xa8.3",171),("0xa8.4",172),("0xa8.5",173),("0xa8.6",174),("0xa8.7",175),("0xb0.0",176),("0xb0.1",177),("0xb0.2",178),("0xb0.3",179),("0xb0.4",180),("0xb0.5",181),("0xb0.6",182),("0xb0.7",183),("0xb8.0",184),("0xb8.1",185),("0xb8.2",186),("0xb8.3",187),("0xb8.4",188),("0xb8.5",189),("0xb8.6",190),("0xb8.7",191),("0xc0.0",192),("0xc0.1",193),("0xc0.2",194),("0xc0.3",195),("0xc0.4",196),("0xc0.5",197),("0xc0.6",198),("0xc0.7",199),("0xc8.0",200),("0xc8.1",201),("0xc8.2",202),("0xc8.3",203),("0xc8.4",204),("0xc8.5",205),("0xc8.6",206),("0xc8.7",207),("0xd0.0",208),("0xd0.1",209),("0xd0.2",210),("0xd0.3",211),("0xd0.4",212),("0xd0.5",213),("0xd0.6",214),("0xd0.7",215),("0xd8.0",216),("0xd8.1",217),("0xd8.2",218),("0xd8.3",219),("0xd8.4",220),("0xd8.5",221),("0xd8.6",222),("0xd8.7",223),("0xe0.0",224),("0xe0.1",225),("0xe0.2",226),("0xe0.3",227),("0xe0.4",228),("0xe0.5",229),("0xe0.6",230),("0xe0.7",231),("0xe8.0",232),("0xe8.1",233),("0xe8.2",234),("0xe8.3",235),("0xe8.4",236),("0xe8.5",237),("0xe8.6",238),("0xe8.7",239),("0xf0.0",240),("0xf0.1",241),("0xf0.2",242),("0xf0.3",243),("0xf0.4",244),("0xf0.5",245),("0xf0.6",246),("0xf0.7",247),("0xf8.0",248),("0xf8.1",249),("0xf8.2",250),("0xf8.3",251),("0xf8.4",252),("0xf8.5",253),("0xf8.6",254),("0xf8.7",255),("20.0",0),("20.1",1),("20.2",2),("20.3",3),("20.4",4),("20.5",5),("20.6",6),("20.7",7),("21.0",8),("21.1",9),("21.2",10),("21.3",11),("21.4",12),("21.5",13),("21.6",14),("21.7",15),("22.0",16),("22.1",17),("22.2",18),("22.3",19),("22.4",20),("22.5",21),("22.6",22),("22.7",23),("23.0",24),("23.1",25),("23.2",26),("23.3",27),("23.4",28),("23.5",29),("23.6",30),("23.7",31),("24.0",32),("24.1",33),("24.2",34),("24.3",35),("24.4",36),("24.5",37),("24.6",38),("24.7",39),("25.0",40),("25.1",41),("25.2",42),("25.3",43),("25.4",44),("25.5",45),("25.6",46),("25.7",47),("26.0",48),("26.1",49),("26.2",50),("26.3",51),("26.4",52),("26.5",53),("26.6",54),("26.7",55),("27.0",56),("27.1",57),("27.2",58),("27.3",59),("27.4",60),("27.5",61),("27.6",62),("27.7",63),("28.0",64),("28.1",65),("28.2",66),("28.3",67),("28.4",68),("28.5",69),("28.6",70),("28.7",71),("29.0",72),("29.1",73),("29.2",74),("29.3",75),("29.4",76),("29.5",77),("29.6",78),("29.7",79),("2a.0",80),("2a.1",81),("2a.2",82),("2a.3",83),("2a.4",84),("2a.5",85),("2a.6",86),("2a.7",87),("2b.0",88),("2b.1",89),("2b.2",90),("2b.3",91),("2b.4",92),("2b.5",93),("2b.6",94),("2b.7",95),("2c.0",96),("2c.1",97),("2c.2",98),("2c.3",99),("2c.4",100),("2c.5",101),("2c.6",102),("2c.7",103),("2d.0",104),("2d.1",105),("2d.2",106),("2d.3",107),("2d.4",108),("2d.5",109),("2d.6",110),("2d.7",111),("2e.0",112),("2e.1",113),("2e.2",114),("2e.3",115),("2e.4",116),("2e.5",117),("2e.6",118),("2e.7",119),("2f.0",120),("2f.1",121),("2f.2",122),("2f.3",123),("2f.4",124),("2f.5",125),("2f.6",126),("2f.7",127),("A.0",224),("A.1",225),("A.2",226),("A.3",227),("A.4",228),("A.5",229),("A.6",230),("A.7",231),("AC",214),("ACC.0",224),("ACC.1",225),("ACC.2",226),("ACC.3",227),("ACC.4",228),("ACC.5",229),("ACC.6",230),("ACC.7",231),("B.0",240),("B.1",241),("B.2",242),("B.3",243),("B.4",244),("B.5",245),("B.6",246),("B.7",247),("C",215),("CCF.0",216),("CCF.1",217),("CCF.2",218),("CCF.3",219),("CCF.4",220),("CCON.0",216),("CCON.1",217),("CCON.2",218),("CCON.3",219),("CCON.4",220),("CCON.5",221),("CCON.6",222),("CCON.7",223),("CF",223),("CPRL2",200),("CR",222),("CT2",201),("EA",175),("EC",174),("ES",172),("ET0",169),("ET1",171),("ET2",173),("EX0",168),("EX1",170),("EXEN2",203),("EXF2",206),("F0",213),("F8.0",248),("F8.1",249),("F8.2",250),("F8.3",251),("F8.4",252),("F8.5",253),("F8.6",254),("F8.7",255),("FIFLG.0",192),("FIFLG.1",193),("FIFLG.2",194),("FIFLG.3",195),("FIFLG.4",196),("FIFLG.5",197),("FIFLG.6",198),("FIFLG.7",199),("HIFLG.0",232),("HIFLG.1",233),("HIFLG.2",234),("HIFLG.3",235),("HIFLG.4",236),("HIFLG.5",237),("HIFLG.6",238),("HIFLG.7",239),("IE.0",168),("IE.1",169),("IE.2",170),("IE.3",171),("IE.4",172),("IE.5",173),("IE.6",174),("IE.7",175),("IE0",137),("IE1",139),("INT0",178),("INT1",179),("IP.0",184),("IP.1",185),("IP.2",186),("IP.3",187),("IP.4",188),("IP.5",189),("IP.6",190),("IP.7",191),("IT0",136),("IT1",138),("OV",210),("P",208),("P0.0",128),("P0.1",129),("P0.2",130),("P0.3",131),("P0.4",132),("P0.5",133),("P0.6",134),("P0.7",135),("P1.0",144),("P1.1",145),("P1.2",146),("P1.3",147),("P1.4",148),("P1.5",149),("P1.6",150),("P1.7",151),("P2.0",160),("P2.1",161),("P2.2",162),("P2.3",163),("P2.4",164),("P2.5",165),("P2.6",166),("P2.7",167),("P3.0",176),("P3.1",177),("P3.2",178),("P3.3",179),("P3.4",180),("P3.5",181),("P3.6",182),("P3.7",183),("PC",190),("PS",188),("PSW.0",208),("PSW.1",209),("PSW.2",210),("PSW.3",211),("PSW.4",212),("PSW.5",213),("PSW.6",214),("PSW.7",215),("PT0",185),("PT1",187),("PT2",189),("PX0",184),("PX1",186),("RB8",154),("RCLK",205),("RD",183),("REN",156),("RI",152),("RS0",211),("RS1",212),("RXD",176),("SCON.0",152),("SCON.1",153),("SCON.2",154),("SCON.3",155),("SCON.4",156),("SCON.5",157),("SCON.6",158),("SCON.7",159),("SM0",159),("SM1",158),("SM2",157),("T0",180),("T1",181),("T2CON.0",200),("T2CON.1",201),("T2CON.2",202),("T2CON.3",203),("T2CON.4",204),("T2CON.5",205),("T2CON.6",206),("T2CON.7",207),("TB8",155),("TCLK",204),("TCON.0",136),("TCON.1",137),("TCON.2",138),("TCON.3",139),("TCON.4",140),("TCON.5",141),("TCON.6",142),("TCON.7",143),("TF0",141),("TF1",143),("TF2",207),("TI",153),("TR0",140),("TR1",142),("TR2",202),("TXD",177),("UD",209),("WR",182),],name_index:4,comma_names:0,encoded_width:8,domain_index:2},Operand{name:"rel8",kind:"displacement",class:"Rel8",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:3,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:24,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},];
static OPERANDS_14:&[Operand]=&[Operand{name:"rel8",kind:"displacement",class:"Rel8",signed:true,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:true,pc_bias:2,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:24,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:4},];
static OPERANDS_15:&[Operand]=&[Operand{name:"addr24",kind:"address",class:"Addr24",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:16,width:8},BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:24,domain_index:5},];
static OPERANDS_16:&[Operand]=&[Operand{name:"rn",kind:"register",class:"rn",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:3,domain_index:1},Operand{name:"direct",kind:"address",class:"Direct",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[("A",224),("ACC",224),("B",240),("BANK0_R0",0),("BANK0_R1",1),("BANK0_R2",2),("BANK0_R3",3),("BANK0_R4",4),("BANK0_R5",5),("BANK0_R6",6),("BANK0_R7",7),("BANK1_R0",8),("BANK1_R1",9),("BANK1_R2",10),("BANK1_R3",11),("BANK1_R4",12),("BANK1_R5",13),("BANK1_R6",14),("BANK1_R7",15),("BANK2_R0",16),("BANK2_R1",17),("BANK2_R2",18),("BANK2_R3",19),("BANK2_R4",20),("BANK2_R5",21),("BANK2_R6",22),("BANK2_R7",23),("BANK3_R0",24),("BANK3_R1",25),("BANK3_R2",26),("BANK3_R3",27),("BANK3_R4",28),("BANK3_R5",29),("BANK3_R6",30),("BANK3_R7",31),("CCAP0H",250),("CCAP0L",234),("CCAP1H",251),("CCAP1L",235),("CCAP2H",252),("CCAP2L",236),("CCAP3H",253),("CCAP3L",237),("CCAP4H",254),("CCAP4L",238),("CCAPM0",218),("CCAPM1",219),("CCAPM2",220),("CCAPM3",221),("CCAPM4",222),("CCON",216),("CH",249),("CL",233),("CMOD",217),("DPH",131),("DPL",130),("DPX",147),("DPXL",132),("EPCON",225),("EPCONFIG",199),("EPINDEX",241),("FADDR",143),("FIE",162),("FIE1",163),("FIFLG",192),("FIFLG1",193),("HADDR",151),("HIE",161),("HIFLG",232),("HPCON",207),("HPINDEX",212),("HPSC",213),("HPSTAT",215),("HSTAT",174),("IE",168),("IEN1",177),("IP",184),("IPH0",183),("IPH1",179),("IPL1",178),("P0",128),("P1",144),("P2",160),("P3",176),("PCON",135),("PCON1",223),("PSW",208),("PSW1",209),("RCAP2H",203),("RCAP2L",202),("RXCNTH",231),("RXCNTL",230),("RXCON",228),("RXDAT",227),("RXFLG",229),("RXSTAT",226),("SADDR",169),("SADEN",185),("SBUF",153),("SCON",152),("SOFL",210),("SP",129),("SPH",190),("T2CON",200),("T2MOD",201),("TCON",136),("TH0",140),("TH1",141),("TH2",205),("TL0",138),("TL1",139),("TL2",204),("TMOD",137),("TXCNTH",247),("TXCNTL",246),("TXCON",244),("TXDAT",243),("TXFLG",245),("TXSTAT",242),("WCON",167),("WDTRST",166),],name_index:2,comma_names:0,encoded_width:8,domain_index:2},];
static OPERANDS_17:&[Operand]=&[Operand{name:"rn",kind:"register",class:"rn",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:3,domain_index:1},Operand{name:"data",kind:"immediate",class:"Data",signed:false,input_signed_bits:8,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:2},];
static OPERANDS_18:&[Operand]=&[Operand{name:"direct",kind:"address",class:"Direct",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[("A",224),("ACC",224),("B",240),("BANK0_R0",0),("BANK0_R1",1),("BANK0_R2",2),("BANK0_R3",3),("BANK0_R4",4),("BANK0_R5",5),("BANK0_R6",6),("BANK0_R7",7),("BANK1_R0",8),("BANK1_R1",9),("BANK1_R2",10),("BANK1_R3",11),("BANK1_R4",12),("BANK1_R5",13),("BANK1_R6",14),("BANK1_R7",15),("BANK2_R0",16),("BANK2_R1",17),("BANK2_R2",18),("BANK2_R3",19),("BANK2_R4",20),("BANK2_R5",21),("BANK2_R6",22),("BANK2_R7",23),("BANK3_R0",24),("BANK3_R1",25),("BANK3_R2",26),("BANK3_R3",27),("BANK3_R4",28),("BANK3_R5",29),("BANK3_R6",30),("BANK3_R7",31),("CCAP0H",250),("CCAP0L",234),("CCAP1H",251),("CCAP1L",235),("CCAP2H",252),("CCAP2L",236),("CCAP3H",253),("CCAP3L",237),("CCAP4H",254),("CCAP4L",238),("CCAPM0",218),("CCAPM1",219),("CCAPM2",220),("CCAPM3",221),("CCAPM4",222),("CCON",216),("CH",249),("CL",233),("CMOD",217),("DPH",131),("DPL",130),("DPX",147),("DPXL",132),("EPCON",225),("EPCONFIG",199),("EPINDEX",241),("FADDR",143),("FIE",162),("FIE1",163),("FIFLG",192),("FIFLG1",193),("HADDR",151),("HIE",161),("HIFLG",232),("HPCON",207),("HPINDEX",212),("HPSC",213),("HPSTAT",215),("HSTAT",174),("IE",168),("IEN1",177),("IP",184),("IPH0",183),("IPH1",179),("IPL1",178),("P0",128),("P1",144),("P2",160),("P3",176),("PCON",135),("PCON1",223),("PSW",208),("PSW1",209),("RCAP2H",203),("RCAP2L",202),("RXCNTH",231),("RXCNTL",230),("RXCON",228),("RXDAT",227),("RXFLG",229),("RXSTAT",226),("SADDR",169),("SADEN",185),("SBUF",153),("SCON",152),("SOFL",210),("SP",129),("SPH",190),("T2CON",200),("T2MOD",201),("TCON",136),("TH0",140),("TH1",141),("TH2",205),("TL0",138),("TL1",139),("TL2",204),("TMOD",137),("TXCNTH",247),("TXCNTL",246),("TXCON",244),("TXDAT",243),("TXFLG",245),("TXSTAT",242),("WCON",167),("WDTRST",166),],name_index:2,comma_names:0,encoded_width:8,domain_index:2},Operand{name:"rn",kind:"register",class:"rn",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:3},],names:REGISTER_NAMES_0,lookup:&[],aliases:&[],name_index:1,comma_names:1,encoded_width:3,domain_index:1},];
static OPERANDS_19:&[Operand]=&[Operand{name:"direct2",kind:"address",class:"Direct2",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:16,value:0,width:8},],names:&[],lookup:&[],aliases:&[("A",224),("ACC",224),("B",240),("BANK0_R0",0),("BANK0_R1",1),("BANK0_R2",2),("BANK0_R3",3),("BANK0_R4",4),("BANK0_R5",5),("BANK0_R6",6),("BANK0_R7",7),("BANK1_R0",8),("BANK1_R1",9),("BANK1_R2",10),("BANK1_R3",11),("BANK1_R4",12),("BANK1_R5",13),("BANK1_R6",14),("BANK1_R7",15),("BANK2_R0",16),("BANK2_R1",17),("BANK2_R2",18),("BANK2_R3",19),("BANK2_R4",20),("BANK2_R5",21),("BANK2_R6",22),("BANK2_R7",23),("BANK3_R0",24),("BANK3_R1",25),("BANK3_R2",26),("BANK3_R3",27),("BANK3_R4",28),("BANK3_R5",29),("BANK3_R6",30),("BANK3_R7",31),("CCAP0H",250),("CCAP0L",234),("CCAP1H",251),("CCAP1L",235),("CCAP2H",252),("CCAP2L",236),("CCAP3H",253),("CCAP3L",237),("CCAP4H",254),("CCAP4L",238),("CCAPM0",218),("CCAPM1",219),("CCAPM2",220),("CCAPM3",221),("CCAPM4",222),("CCON",216),("CH",249),("CL",233),("CMOD",217),("DPH",131),("DPL",130),("DPX",147),("DPXL",132),("EPCON",225),("EPCONFIG",199),("EPINDEX",241),("FADDR",143),("FIE",162),("FIE1",163),("FIFLG",192),("FIFLG1",193),("HADDR",151),("HIE",161),("HIFLG",232),("HPCON",207),("HPINDEX",212),("HPSC",213),("HPSTAT",215),("HSTAT",174),("IE",168),("IEN1",177),("IP",184),("IPH0",183),("IPH1",179),("IPL1",178),("P0",128),("P1",144),("P2",160),("P3",176),("PCON",135),("PCON1",223),("PSW",208),("PSW1",209),("RCAP2H",203),("RCAP2L",202),("RXCNTH",231),("RXCNTL",230),("RXCON",228),("RXDAT",227),("RXFLG",229),("RXSTAT",226),("SADDR",169),("SADEN",185),("SBUF",153),("SCON",152),("SOFL",210),("SP",129),("SPH",190),("T2CON",200),("T2MOD",201),("TCON",136),("TH0",140),("TH1",141),("TH2",205),("TL0",138),("TL1",139),("TL2",204),("TMOD",137),("TXCNTH",247),("TXCNTL",246),("TXCON",244),("TXDAT",243),("TXFLG",245),("TXSTAT",242),("WCON",167),("WDTRST",166),],name_index:2,comma_names:0,encoded_width:8,domain_index:2},Operand{name:"direct",kind:"address",class:"Direct",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[("A",224),("ACC",224),("B",240),("BANK0_R0",0),("BANK0_R1",1),("BANK0_R2",2),("BANK0_R3",3),("BANK0_R4",4),("BANK0_R5",5),("BANK0_R6",6),("BANK0_R7",7),("BANK1_R0",8),("BANK1_R1",9),("BANK1_R2",10),("BANK1_R3",11),("BANK1_R4",12),("BANK1_R5",13),("BANK1_R6",14),("BANK1_R7",15),("BANK2_R0",16),("BANK2_R1",17),("BANK2_R2",18),("BANK2_R3",19),("BANK2_R4",20),("BANK2_R5",21),("BANK2_R6",22),("BANK2_R7",23),("BANK3_R0",24),("BANK3_R1",25),("BANK3_R2",26),("BANK3_R3",27),("BANK3_R4",28),("BANK3_R5",29),("BANK3_R6",30),("BANK3_R7",31),("CCAP0H",250),("CCAP0L",234),("CCAP1H",251),("CCAP1L",235),("CCAP2H",252),("CCAP2L",236),("CCAP3H",253),("CCAP3L",237),("CCAP4H",254),("CCAP4L",238),("CCAPM0",218),("CCAPM1",219),("CCAPM2",220),("CCAPM3",221),("CCAPM4",222),("CCON",216),("CH",249),("CL",233),("CMOD",217),("DPH",131),("DPL",130),("DPX",147),("DPXL",132),("EPCON",225),("EPCONFIG",199),("EPINDEX",241),("FADDR",143),("FIE",162),("FIE1",163),("FIFLG",192),("FIFLG1",193),("HADDR",151),("HIE",161),("HIFLG",232),("HPCON",207),("HPINDEX",212),("HPSC",213),("HPSTAT",215),("HSTAT",174),("IE",168),("IEN1",177),("IP",184),("IPH0",183),("IPH1",179),("IPL1",178),("P0",128),("P1",144),("P2",160),("P3",176),("PCON",135),("PCON1",223),("PSW",208),("PSW1",209),("RCAP2H",203),("RCAP2L",202),("RXCNTH",231),("RXCNTL",230),("RXCON",228),("RXDAT",227),("RXFLG",229),("RXSTAT",226),("SADDR",169),("SADEN",185),("SBUF",153),("SCON",152),("SOFL",210),("SP",129),("SPH",190),("T2CON",200),("T2MOD",201),("TCON",136),("TH0",140),("TH1",141),("TH2",205),("TL0",138),("TL1",139),("TL2",204),("TMOD",137),("TXCNTH",247),("TXCNTL",246),("TXCON",244),("TXDAT",243),("TXFLG",245),("TXSTAT",242),("WCON",167),("WDTRST",166),],name_index:2,comma_names:0,encoded_width:8,domain_index:2},];
static OPERANDS_20:&[Operand]=&[Operand{name:"direct",kind:"address",class:"Direct",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[("A",224),("ACC",224),("B",240),("BANK0_R0",0),("BANK0_R1",1),("BANK0_R2",2),("BANK0_R3",3),("BANK0_R4",4),("BANK0_R5",5),("BANK0_R6",6),("BANK0_R7",7),("BANK1_R0",8),("BANK1_R1",9),("BANK1_R2",10),("BANK1_R3",11),("BANK1_R4",12),("BANK1_R5",13),("BANK1_R6",14),("BANK1_R7",15),("BANK2_R0",16),("BANK2_R1",17),("BANK2_R2",18),("BANK2_R3",19),("BANK2_R4",20),("BANK2_R5",21),("BANK2_R6",22),("BANK2_R7",23),("BANK3_R0",24),("BANK3_R1",25),("BANK3_R2",26),("BANK3_R3",27),("BANK3_R4",28),("BANK3_R5",29),("BANK3_R6",30),("BANK3_R7",31),("CCAP0H",250),("CCAP0L",234),("CCAP1H",251),("CCAP1L",235),("CCAP2H",252),("CCAP2L",236),("CCAP3H",253),("CCAP3L",237),("CCAP4H",254),("CCAP4L",238),("CCAPM0",218),("CCAPM1",219),("CCAPM2",220),("CCAPM3",221),("CCAPM4",222),("CCON",216),("CH",249),("CL",233),("CMOD",217),("DPH",131),("DPL",130),("DPX",147),("DPXL",132),("EPCON",225),("EPCONFIG",199),("EPINDEX",241),("FADDR",143),("FIE",162),("FIE1",163),("FIFLG",192),("FIFLG1",193),("HADDR",151),("HIE",161),("HIFLG",232),("HPCON",207),("HPINDEX",212),("HPSC",213),("HPSTAT",215),("HSTAT",174),("IE",168),("IEN1",177),("IP",184),("IPH0",183),("IPH1",179),("IPL1",178),("P0",128),("P1",144),("P2",160),("P3",176),("PCON",135),("PCON1",223),("PSW",208),("PSW1",209),("RCAP2H",203),("RCAP2L",202),("RXCNTH",231),("RXCNTL",230),("RXCON",228),("RXDAT",227),("RXFLG",229),("RXSTAT",226),("SADDR",169),("SADEN",185),("SBUF",153),("SCON",152),("SOFL",210),("SP",129),("SPH",190),("T2CON",200),("T2MOD",201),("TCON",136),("TH0",140),("TH1",141),("TH2",205),("TL0",138),("TL1",139),("TL2",204),("TMOD",137),("TXCNTH",247),("TXCNTL",246),("TXCON",244),("TXDAT",243),("TXFLG",245),("TXSTAT",242),("WCON",167),("WDTRST",166),],name_index:2,comma_names:0,encoded_width:8,domain_index:2},Operand{name:"ri",kind:"register",class:"Ri",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:1},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:3,comma_names:2,encoded_width:1,domain_index:3},];
static OPERANDS_21:&[Operand]=&[Operand{name:"ri",kind:"register",class:"Ri",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:1},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:3,comma_names:2,encoded_width:1,domain_index:3},Operand{name:"direct",kind:"address",class:"Direct",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[("A",224),("ACC",224),("B",240),("BANK0_R0",0),("BANK0_R1",1),("BANK0_R2",2),("BANK0_R3",3),("BANK0_R4",4),("BANK0_R5",5),("BANK0_R6",6),("BANK0_R7",7),("BANK1_R0",8),("BANK1_R1",9),("BANK1_R2",10),("BANK1_R3",11),("BANK1_R4",12),("BANK1_R5",13),("BANK1_R6",14),("BANK1_R7",15),("BANK2_R0",16),("BANK2_R1",17),("BANK2_R2",18),("BANK2_R3",19),("BANK2_R4",20),("BANK2_R5",21),("BANK2_R6",22),("BANK2_R7",23),("BANK3_R0",24),("BANK3_R1",25),("BANK3_R2",26),("BANK3_R3",27),("BANK3_R4",28),("BANK3_R5",29),("BANK3_R6",30),("BANK3_R7",31),("CCAP0H",250),("CCAP0L",234),("CCAP1H",251),("CCAP1L",235),("CCAP2H",252),("CCAP2L",236),("CCAP3H",253),("CCAP3L",237),("CCAP4H",254),("CCAP4L",238),("CCAPM0",218),("CCAPM1",219),("CCAPM2",220),("CCAPM3",221),("CCAPM4",222),("CCON",216),("CH",249),("CL",233),("CMOD",217),("DPH",131),("DPL",130),("DPX",147),("DPXL",132),("EPCON",225),("EPCONFIG",199),("EPINDEX",241),("FADDR",143),("FIE",162),("FIE1",163),("FIFLG",192),("FIFLG1",193),("HADDR",151),("HIE",161),("HIFLG",232),("HPCON",207),("HPINDEX",212),("HPSC",213),("HPSTAT",215),("HSTAT",174),("IE",168),("IEN1",177),("IP",184),("IPH0",183),("IPH1",179),("IPL1",178),("P0",128),("P1",144),("P2",160),("P3",176),("PCON",135),("PCON1",223),("PSW",208),("PSW1",209),("RCAP2H",203),("RCAP2L",202),("RXCNTH",231),("RXCNTL",230),("RXCON",228),("RXDAT",227),("RXFLG",229),("RXSTAT",226),("SADDR",169),("SADEN",185),("SBUF",153),("SCON",152),("SOFL",210),("SP",129),("SPH",190),("T2CON",200),("T2MOD",201),("TCON",136),("TH0",140),("TH1",141),("TH2",205),("TL0",138),("TL1",139),("TL2",204),("TMOD",137),("TXCNTH",247),("TXCNTL",246),("TXCON",244),("TXDAT",243),("TXFLG",245),("TXSTAT",242),("WCON",167),("WDTRST",166),],name_index:2,comma_names:0,encoded_width:8,domain_index:2},];
static OPERANDS_22:&[Operand]=&[Operand{name:"ri",kind:"register",class:"Ri",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:1},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:3,comma_names:2,encoded_width:1,domain_index:3},Operand{name:"data",kind:"immediate",class:"Data",signed:false,input_signed_bits:8,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:8,domain_index:2},];
static OPERANDS_23:&[Operand]=&[Operand{name:"data24",kind:"immediate",class:"Data24",signed:false,input_signed_bits:24,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:false,bits:&[BitSlice{instruction:8,value:16,width:8},BitSlice{instruction:16,value:8,width:8},BitSlice{instruction:24,value:0,width:8},],names:&[],lookup:&[],aliases:&[],name_index:0,comma_names:0,encoded_width:24,domain_index:5},];
static OPERANDS_24:&[Operand]=&[Operand{name:"rix",kind:"register",class:"RiX",signed:false,input_signed_bits:0,implicit:false,optional:false,scale:1,bias:0,bias_operand:"",bias_scale:0,xor:0,relative:false,pc_bias:0,pc_pre_align_bias:0,pc_align_bits:0,pc_region_bits:0,pc_wrap_bits:0,pc_low_wrap_bits:0,pc_bank_bits:0,prefix:"",identity_names:true,bits:&[BitSlice{instruction:0,value:0,width:1},],names:REGISTER_NAMES_1,lookup:&[],aliases:&[],name_index:3,comma_names:2,encoded_width:1,domain_index:3},];
pub const ARCHITECTURE: &str = "mcs80390";
pub static ENCODINGS: &[Encoding] = &[
Encoding{id:"ACALL_Addr19",mnemonic:"acall",syntax:"acall {addr19}",mask:&[31,0,0],value:&[17,0,0],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"ADD_Areg_rn",mnemonic:"add",syntax:"add A,{rn}",mask:&[248],value:&[40],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"ADD_Areg_Direct",mnemonic:"add",syntax:"add A,{direct}",mask:&[255,0],value:&[37,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"ADD_Areg_Ri",mnemonic:"add",syntax:"add A,@{ri}",mask:&[254],value:&[38],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"ADD_Areg_Data",mnemonic:"add",syntax:"add A,#{data}",mask:&[255,0],value:&[36,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"ADDC_Areg_rn",mnemonic:"addc",syntax:"addc A,{rn}",mask:&[248],value:&[56],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"ADDC_Areg_Direct",mnemonic:"addc",syntax:"addc A,{direct}",mask:&[255,0],value:&[53,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"ADDC_Areg_Ri",mnemonic:"addc",syntax:"addc A,@{ri}",mask:&[254],value:&[54],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"ADDC_Areg_Data",mnemonic:"addc",syntax:"addc A,#{data}",mask:&[255,0],value:&[52,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"AJMP_Addr19",mnemonic:"ajmp",syntax:"ajmp {addr19}",mask:&[31,0,0],value:&[1,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_0,constraints:&[],},
Encoding{id:"ANL_Areg_rn",mnemonic:"anl",syntax:"anl A,{rn}",mask:&[248],value:&[88],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"ANL_Areg_Direct",mnemonic:"anl",syntax:"anl A,{direct}",mask:&[255,0],value:&[85,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"ANL_Areg_Ri",mnemonic:"anl",syntax:"anl A,@{ri}",mask:&[254],value:&[86],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"ANL_Areg_Data",mnemonic:"anl",syntax:"anl A,#{data}",mask:&[255,0],value:&[84,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"ANL_Direct_Areg",mnemonic:"anl",syntax:"anl {direct},A",mask:&[255,0],value:&[82,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"ANL_Direct_Data",mnemonic:"anl",syntax:"anl {direct},#{data}",mask:&[255,0,0],value:&[83,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"ANL_CY_BitAddr",mnemonic:"anl",syntax:"anl CY,{bitaddr}",mask:&[255,0],value:&[130,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"ANL_CY_BitAddr_C",mnemonic:"anl",syntax:"anl C,{bitaddr}",mask:&[255,0],value:&[130,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"ANL_CY_BitAddr2",mnemonic:"anl",syntax:"anl CY,/{bitaddr2}",mask:&[255,0],value:&[176,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"ANL_CY_BitAddr2_C",mnemonic:"anl",syntax:"anl C,/{bitaddr2}",mask:&[255,0],value:&[176,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"CJNE_Areg_Direct_Rel8",mnemonic:"cjne",syntax:"cjne A,{direct},{rel8}",mask:&[255,0,0],value:&[181,0,0],flow_control:"conditional-branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"CJNE_Areg_Data_Rel8",mnemonic:"cjne",syntax:"cjne A,#{data},{rel8}",mask:&[255,0,0],value:&[180,0,0],flow_control:"conditional-branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_9,constraints:&[],},
Encoding{id:"CJNE_rn_Data_Rel8",mnemonic:"cjne",syntax:"cjne {rn},#{data},{rel8}",mask:&[248,0,0],value:&[184,0,0],flow_control:"conditional-branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_10,constraints:&[],},
Encoding{id:"CJNE_Ri_Data_Rel8",mnemonic:"cjne",syntax:"cjne @{ri},#{data},{rel8}",mask:&[254,0,0],value:&[182,0,0],flow_control:"conditional-branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_11,constraints:&[],},
Encoding{id:"CLR_Areg",mnemonic:"clr",syntax:"clr A",mask:&[255],value:&[228],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"CLR_CY",mnemonic:"clr",syntax:"clr CY",mask:&[255],value:&[195],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"CLR_CY_C",mnemonic:"clr",syntax:"clr C",mask:&[255],value:&[195],flow_control:"",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"CLR_BitAddr",mnemonic:"clr",syntax:"clr {bitaddr}",mask:&[255,0],value:&[194,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"CPL_Areg",mnemonic:"cpl",syntax:"cpl A",mask:&[255],value:&[244],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"CPL_CY",mnemonic:"cpl",syntax:"cpl CY",mask:&[255],value:&[179],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"CPL_CY_C",mnemonic:"cpl",syntax:"cpl C",mask:&[255],value:&[179],flow_control:"",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"CPL_BitAddr",mnemonic:"cpl",syntax:"cpl {bitaddr}",mask:&[255,0],value:&[178,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"DA_Areg",mnemonic:"da",syntax:"da A",mask:&[255],value:&[212],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"DEC_Areg",mnemonic:"dec",syntax:"dec A",mask:&[255],value:&[20],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"DEC_rn",mnemonic:"dec",syntax:"dec {rn}",mask:&[248],value:&[24],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"DEC_Direct",mnemonic:"dec",syntax:"dec {direct}",mask:&[255,0],value:&[21,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"DEC_Ri",mnemonic:"dec",syntax:"dec @{ri}",mask:&[254],value:&[22],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"DIV_ABreg",mnemonic:"div",syntax:"div AB",mask:&[255],value:&[132],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"DJNZ_rn_Rel8",mnemonic:"djnz",syntax:"djnz {rn},{rel8}",mask:&[248,0],value:&[216,0],flow_control:"conditional-branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_12,constraints:&[],},
Encoding{id:"DJNZ_Direct_Rel8",mnemonic:"djnz",syntax:"djnz {direct},{rel8}",mask:&[255,0,0],value:&[213,0,0],flow_control:"conditional-branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_8,constraints:&[],},
Encoding{id:"INC_Areg",mnemonic:"inc",syntax:"inc A",mask:&[255],value:&[4],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"INC_rn",mnemonic:"inc",syntax:"inc {rn}",mask:&[248],value:&[8],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"INC_Direct",mnemonic:"inc",syntax:"inc {direct}",mask:&[255,0],value:&[5,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"INC_Ri",mnemonic:"inc",syntax:"inc @{ri}",mask:&[254],value:&[6],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"INC_DPTRreg",mnemonic:"inc",syntax:"inc DPTR",mask:&[255],value:&[163],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"JB_BitAddr_Rel8",mnemonic:"jb",syntax:"jb {bitaddr},{rel8}",mask:&[255,0,0],value:&[32,0,0],flow_control:"conditional-branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_13,constraints:&[],},
Encoding{id:"JBC_BitAddr_Rel8",mnemonic:"jbc",syntax:"jbc {bitaddr},{rel8}",mask:&[255,0,0],value:&[16,0,0],flow_control:"conditional-branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_13,constraints:&[],},
Encoding{id:"JC_Rel8",mnemonic:"jc",syntax:"jc {rel8}",mask:&[255,0],value:&[64,0],flow_control:"conditional-branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"JMP_ADPTR",mnemonic:"jmp",syntax:"jmp @A+DPTR",mask:&[255],value:&[115],flow_control:"indirect-branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"JNB_BitAddr_Rel8",mnemonic:"jnb",syntax:"jnb {bitaddr},{rel8}",mask:&[255,0,0],value:&[48,0,0],flow_control:"conditional-branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_13,constraints:&[],},
Encoding{id:"JNC_Rel8",mnemonic:"jnc",syntax:"jnc {rel8}",mask:&[255,0],value:&[80,0],flow_control:"conditional-branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"JNZ_Rel8",mnemonic:"jnz",syntax:"jnz {rel8}",mask:&[255,0],value:&[112,0],flow_control:"conditional-branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"JZ_Rel8",mnemonic:"jz",syntax:"jz {rel8}",mask:&[255,0],value:&[96,0],flow_control:"conditional-branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"LCALL_Addr24",mnemonic:"lcall",syntax:"lcall {addr24}",mask:&[255,0,0,0],value:&[18,0,0,0],flow_control:"call",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"LJMP_Addr24",mnemonic:"ljmp",syntax:"ljmp {addr24}",mask:&[255,0,0,0],value:&[2,0,0,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_15,constraints:&[],},
Encoding{id:"MOV_Areg_rn",mnemonic:"mov",syntax:"mov A,{rn}",mask:&[248],value:&[232],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"MOV_Areg_Direct",mnemonic:"mov",syntax:"mov A,{direct}",mask:&[255,0],value:&[229,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"MOV_Areg_Ri",mnemonic:"mov",syntax:"mov A,@{ri}",mask:&[254],value:&[230],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"MOV_Areg_Data",mnemonic:"mov",syntax:"mov A,#{data}",mask:&[255,0],value:&[116,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"MOV_rn_Areg",mnemonic:"mov",syntax:"mov {rn},A",mask:&[248],value:&[248],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"MOV_rn_Direct",mnemonic:"mov",syntax:"mov {rn},{direct}",mask:&[248,0],value:&[168,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_16,constraints:&[],},
Encoding{id:"MOV_rn_Data",mnemonic:"mov",syntax:"mov {rn},#{data}",mask:&[248,0],value:&[120,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_17,constraints:&[],},
Encoding{id:"MOV_Direct_Areg",mnemonic:"mov",syntax:"mov {direct},A",mask:&[255,0],value:&[245,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"MOV_Direct_rn",mnemonic:"mov",syntax:"mov {direct},{rn}",mask:&[248,0],value:&[136,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_18,constraints:&[],},
Encoding{id:"MOV_Direct2_Direct",mnemonic:"mov",syntax:"mov {direct2},{direct}",mask:&[255,0,0],value:&[133,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_19,constraints:&[],},
Encoding{id:"MOV_Direct_Ri",mnemonic:"mov",syntax:"mov {direct},@{ri}",mask:&[254,0],value:&[134,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_20,constraints:&[],},
Encoding{id:"MOV_Direct_Data",mnemonic:"mov",syntax:"mov {direct},#{data}",mask:&[255,0,0],value:&[117,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"MOV_Ri_Areg",mnemonic:"mov",syntax:"mov @{ri},A",mask:&[254],value:&[246],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"MOV_Ri_Direct",mnemonic:"mov",syntax:"mov @{ri},{direct}",mask:&[254,0],value:&[166,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_21,constraints:&[],},
Encoding{id:"MOV_Ri_Data",mnemonic:"mov",syntax:"mov @{ri},#{data}",mask:&[254,0],value:&[118,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_22,constraints:&[],},
Encoding{id:"MOV_DPTRreg_Data24",mnemonic:"mov",syntax:"mov DPTR,#{data24}",mask:&[255,0,0,0],value:&[144,0,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_23,constraints:&[],},
Encoding{id:"MOV_CY_BitAddr",mnemonic:"mov",syntax:"mov CY,{bitaddr}",mask:&[255,0],value:&[162,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"MOV_CY_BitAddr_C",mnemonic:"mov",syntax:"mov C,{bitaddr}",mask:&[255,0],value:&[162,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"MOV_BitAddr_CY",mnemonic:"mov",syntax:"mov {bitaddr},CY",mask:&[255,0],value:&[146,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"MOV_BitAddr_CY_C",mnemonic:"mov",syntax:"mov {bitaddr},C",mask:&[255,0],value:&[146,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"MOVC_Areg_ADPTR",mnemonic:"movc",syntax:"movc A,@A+DPTR",mask:&[255],value:&[147],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"MOVC_Areg_APC",mnemonic:"movc",syntax:"movc A,@A+PC",mask:&[255],value:&[131],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"MOVX_Areg_RiX",mnemonic:"movx",syntax:"movx A,@{rix}",mask:&[254],value:&[226],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_24,constraints:&[],},
Encoding{id:"MOVX_Areg_ATDPTR",mnemonic:"movx",syntax:"movx A,@DPTR",mask:&[255],value:&[224],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"MOVX_RiX_Areg",mnemonic:"movx",syntax:"movx @{rix},A",mask:&[254],value:&[242],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_24,constraints:&[],},
Encoding{id:"MOVX_ATDPTR_Areg",mnemonic:"movx",syntax:"movx @DPTR,A",mask:&[255],value:&[240],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"MUL_ABreg",mnemonic:"mul",syntax:"mul AB",mask:&[255],value:&[164],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"NOP_",mnemonic:"nop",syntax:"nop",mask:&[255],value:&[0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"ORL_Areg_rn",mnemonic:"orl",syntax:"orl A,{rn}",mask:&[248],value:&[72],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"ORL_Areg_Direct",mnemonic:"orl",syntax:"orl A,{direct}",mask:&[255,0],value:&[69,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"ORL_Areg_Ri",mnemonic:"orl",syntax:"orl A,@{ri}",mask:&[254],value:&[70],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"ORL_Areg_Data",mnemonic:"orl",syntax:"orl A,#{data}",mask:&[255,0],value:&[68,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"ORL_Direct_Areg",mnemonic:"orl",syntax:"orl {direct},A",mask:&[255,0],value:&[66,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"ORL_Direct_Data",mnemonic:"orl",syntax:"orl {direct},#{data}",mask:&[255,0,0],value:&[67,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
Encoding{id:"ORL_CY_BitAddr",mnemonic:"orl",syntax:"orl CY,{bitaddr}",mask:&[255,0],value:&[114,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"ORL_CY_BitAddr_C",mnemonic:"orl",syntax:"orl C,{bitaddr}",mask:&[255,0],value:&[114,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"ORL_CY_BitAddr2",mnemonic:"orl",syntax:"orl CY,/{bitaddr2}",mask:&[255,0],value:&[160,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"ORL_CY_BitAddr2_C",mnemonic:"orl",syntax:"orl C,/{bitaddr2}",mask:&[255,0],value:&[160,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_7,constraints:&[],},
Encoding{id:"POP_Direct",mnemonic:"pop",syntax:"pop {direct}",mask:&[255,0],value:&[208,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"PUSH_Direct",mnemonic:"push",syntax:"push {direct}",mask:&[255,0],value:&[192,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"RET_",mnemonic:"ret",syntax:"ret",mask:&[255],value:&[34],flow_control:"return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"RETI_",mnemonic:"reti",syntax:"reti",mask:&[255],value:&[50],flow_control:"return",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"RL_Areg",mnemonic:"rl",syntax:"rl A",mask:&[255],value:&[35],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"RLC_Areg",mnemonic:"rlc",syntax:"rlc A",mask:&[255],value:&[51],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"RR_Areg",mnemonic:"rr",syntax:"rr A",mask:&[255],value:&[3],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"RRC_Areg",mnemonic:"rrc",syntax:"rrc A",mask:&[255],value:&[19],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"SETB_CY",mnemonic:"setb",syntax:"setb CY",mask:&[255],value:&[211],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"SETB_CY_C",mnemonic:"setb",syntax:"setb C",mask:&[255],value:&[211],flow_control:"",fixed_target:None,target_mask:0,assembly_only:true,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"SETB_BitAddr",mnemonic:"setb",syntax:"setb {bitaddr}",mask:&[255,0],value:&[210,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_6,constraints:&[],},
Encoding{id:"SJMP_Rel8",mnemonic:"sjmp",syntax:"sjmp {rel8}",mask:&[255,0],value:&[128,0],flow_control:"branch",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_14,constraints:&[],},
Encoding{id:"SUBB_Areg_rn",mnemonic:"subb",syntax:"subb A,{rn}",mask:&[248],value:&[152],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"SUBB_Areg_Direct",mnemonic:"subb",syntax:"subb A,{direct}",mask:&[255,0],value:&[149,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"SUBB_Areg_Ri",mnemonic:"subb",syntax:"subb A,@{ri}",mask:&[254],value:&[150],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"SUBB_Areg_Data",mnemonic:"subb",syntax:"subb A,#{data}",mask:&[255,0],value:&[148,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"SWAP_Areg",mnemonic:"swap",syntax:"swap A",mask:&[255],value:&[196],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:&[],constraints:&[],},
Encoding{id:"XCH_Areg_rn",mnemonic:"xch",syntax:"xch A,{rn}",mask:&[248],value:&[200],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"XCH_Areg_Direct",mnemonic:"xch",syntax:"xch A,{direct}",mask:&[255,0],value:&[197,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"XCH_Areg_Ri",mnemonic:"xch",syntax:"xch A,@{ri}",mask:&[254],value:&[198],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"XCHD_Areg_Ri",mnemonic:"xchd",syntax:"xchd A,@{ri}",mask:&[254],value:&[214],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"XRL_Areg_rn",mnemonic:"xrl",syntax:"xrl A,{rn}",mask:&[248],value:&[104],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_1,constraints:&[],},
Encoding{id:"XRL_Areg_Direct",mnemonic:"xrl",syntax:"xrl A,{direct}",mask:&[255,0],value:&[101,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"XRL_Areg_Ri",mnemonic:"xrl",syntax:"xrl A,@{ri}",mask:&[254],value:&[102],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_3,constraints:&[],},
Encoding{id:"XRL_Areg_Data",mnemonic:"xrl",syntax:"xrl A,#{data}",mask:&[255,0],value:&[100,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_4,constraints:&[],},
Encoding{id:"XRL_Direct_Areg",mnemonic:"xrl",syntax:"xrl {direct},A",mask:&[255,0],value:&[98,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_2,constraints:&[],},
Encoding{id:"XRL_Direct_Data",mnemonic:"xrl",syntax:"xrl {direct},#{data}",mask:&[255,0,0],value:&[99,0,0],flow_control:"",fixed_target:None,target_mask:0,assembly_only:false,explicit_profile:false,value_flags:0,delay_slots:0,features:FEATURES_0,operands:OPERANDS_5,constraints:&[],},
];
pub const MAX_OPERANDS: usize = 3;
static ENCODING_IDS: &[(&str,usize)] = &[
("ACALL_Addr19",0),
("ADDC_Areg_Data",8),
("ADDC_Areg_Direct",6),
("ADDC_Areg_Ri",7),
("ADDC_Areg_rn",5),
("ADD_Areg_Data",4),
("ADD_Areg_Direct",2),
("ADD_Areg_Ri",3),
("ADD_Areg_rn",1),
("AJMP_Addr19",9),
("ANL_Areg_Data",13),
("ANL_Areg_Direct",11),
("ANL_Areg_Ri",12),
("ANL_Areg_rn",10),
("ANL_CY_BitAddr",16),
("ANL_CY_BitAddr2",18),
("ANL_CY_BitAddr2_C",19),
("ANL_CY_BitAddr_C",17),
("ANL_Direct_Areg",14),
("ANL_Direct_Data",15),
("CJNE_Areg_Data_Rel8",21),
("CJNE_Areg_Direct_Rel8",20),
("CJNE_Ri_Data_Rel8",23),
("CJNE_rn_Data_Rel8",22),
("CLR_Areg",24),
("CLR_BitAddr",27),
("CLR_CY",25),
("CLR_CY_C",26),
("CPL_Areg",28),
("CPL_BitAddr",31),
("CPL_CY",29),
("CPL_CY_C",30),
("DA_Areg",32),
("DEC_Areg",33),
("DEC_Direct",35),
("DEC_Ri",36),
("DEC_rn",34),
("DIV_ABreg",37),
("DJNZ_Direct_Rel8",39),
("DJNZ_rn_Rel8",38),
("INC_Areg",40),
("INC_DPTRreg",44),
("INC_Direct",42),
("INC_Ri",43),
("INC_rn",41),
("JBC_BitAddr_Rel8",46),
("JB_BitAddr_Rel8",45),
("JC_Rel8",47),
("JMP_ADPTR",48),
("JNB_BitAddr_Rel8",49),
("JNC_Rel8",50),
("JNZ_Rel8",51),
("JZ_Rel8",52),
("LCALL_Addr24",53),
("LJMP_Addr24",54),
("MOVC_Areg_ADPTR",75),
("MOVC_Areg_APC",76),
("MOVX_ATDPTR_Areg",80),
("MOVX_Areg_ATDPTR",78),
("MOVX_Areg_RiX",77),
("MOVX_RiX_Areg",79),
("MOV_Areg_Data",58),
("MOV_Areg_Direct",56),
("MOV_Areg_Ri",57),
("MOV_Areg_rn",55),
("MOV_BitAddr_CY",73),
("MOV_BitAddr_CY_C",74),
("MOV_CY_BitAddr",71),
("MOV_CY_BitAddr_C",72),
("MOV_DPTRreg_Data24",70),
("MOV_Direct2_Direct",64),
("MOV_Direct_Areg",62),
("MOV_Direct_Data",66),
("MOV_Direct_Ri",65),
("MOV_Direct_rn",63),
("MOV_Ri_Areg",67),
("MOV_Ri_Data",69),
("MOV_Ri_Direct",68),
("MOV_rn_Areg",59),
("MOV_rn_Data",61),
("MOV_rn_Direct",60),
("MUL_ABreg",81),
("NOP_",82),
("ORL_Areg_Data",86),
("ORL_Areg_Direct",84),
("ORL_Areg_Ri",85),
("ORL_Areg_rn",83),
("ORL_CY_BitAddr",89),
("ORL_CY_BitAddr2",91),
("ORL_CY_BitAddr2_C",92),
("ORL_CY_BitAddr_C",90),
("ORL_Direct_Areg",87),
("ORL_Direct_Data",88),
("POP_Direct",93),
("PUSH_Direct",94),
("RETI_",96),
("RET_",95),
("RLC_Areg",98),
("RL_Areg",97),
("RRC_Areg",100),
("RR_Areg",99),
("SETB_BitAddr",103),
("SETB_CY",101),
("SETB_CY_C",102),
("SJMP_Rel8",104),
("SUBB_Areg_Data",108),
("SUBB_Areg_Direct",106),
("SUBB_Areg_Ri",107),
("SUBB_Areg_rn",105),
("SWAP_Areg",109),
("XCHD_Areg_Ri",113),
("XCH_Areg_Direct",111),
("XCH_Areg_Ri",112),
("XCH_Areg_rn",110),
("XRL_Areg_Data",117),
("XRL_Areg_Direct",115),
("XRL_Areg_Ri",116),
("XRL_Areg_rn",114),
("XRL_Direct_Areg",118),
("XRL_Direct_Data",119),
];
pub static UNSUPPORTED: &[(&str,&str)] = &[
];
pub const DISPATCH_BYTE: usize = 0;
static ENCODING_FAULTS: &[EncodingFaultPattern] = &[
];
// (instruction bit, zero child/start, one child/count); u32::MAX marks a leaf.
static DECODE_TREE:&[(u32,u32,u32)]=&[
(4,1,16),
(6,2,9),
(5,3,6),
(7,4,5),
(4294967295,0,8),
(4294967295,8,8),
(7,7,8),
(4294967295,16,8),
(4294967295,24,7),
(5,10,13),
(7,11,12),
(4294967295,31,8),
(4294967295,39,8),
(7,14,15),
(4294967295,47,8),
(4294967295,55,7),
(5,17,24),
(6,18,21),
(7,19,20),
(4294967295,62,8),
(4294967295,70,8),
(7,22,23),
(4294967295,78,8),
(4294967295,86,8),
(6,25,28),
(7,26,27),
(4294967295,94,8),
(4294967295,102,8),
(7,29,30),
(4294967295,110,8),
(4294967295,118,7),
];
static DECODE_CANDIDATES:&[u32]=&[40,42,54,82,99,43,9,41,16,37,64,76,104,65,9,63,2,4,45,95,97,3,1,9,44,71,81,91,68,9,60,47,84,86,87,88,85,9,83,25,27,94,109,111,112,9,110,52,115,117,118,119,116,9,114,24,56,78,57,77,9,55,33,35,46,53,100,36,0,34,70,73,75,106,108,107,0,105,11,13,14,15,50,12,0,10,32,39,93,101,103,113,0,38,6,8,49,96,98,7,0,5,18,20,21,29,31,23,0,22,48,51,58,66,89,69,0,61,28,62,80,67,79,0,59,];
static DECODE_ORDER:&[u32]=&[2,4,6,8,11,13,14,15,16,18,20,21,24,25,27,28,29,31,32,33,35,37,39,40,42,44,45,46,47,48,49,50,51,52,53,54,56,58,62,64,66,70,71,73,75,76,78,80,81,82,84,86,87,88,89,91,93,94,95,96,97,98,99,100,101,103,104,106,108,109,111,115,117,118,119,3,7,12,23,36,43,57,65,67,68,69,77,79,85,107,112,113,116,0,1,5,9,10,22,34,38,41,55,59,60,61,63,83,105,110,114,];
static ASSEMBLY_LITERALS:&[u64]=&[];
const MAX_INSTRUCTION_BYTES:usize=4;
const MAX_SYNTAX_OPERANDS:usize=3;
struct Syntax{pattern:&'static[u8],display:&'static str,parts:&'static[(u32,u32)]}
static SYNTAXES:&[Syntax]=&[
Syntax{pattern:b"acall\xff\x00",display:"acall {addr19}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"adda,\xff\x00",display:"add A,{rn}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"adda,\xff\x00",display:"add A,{direct}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"adda,@\xff\x00",display:"add A,@{ri}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"adda,#\xff\x00",display:"add A,#{data}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"addca,\xff\x00",display:"addc A,{rn}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"addca,\xff\x00",display:"addc A,{direct}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"addca,@\xff\x00",display:"addc A,@{ri}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"addca,#\xff\x00",display:"addc A,#{data}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"ajmp\xff\x00",display:"ajmp {addr19}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"anla,\xff\x00",display:"anl A,{rn}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"anla,\xff\x00",display:"anl A,{direct}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"anla,@\xff\x00",display:"anl A,@{ri}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"anla,#\xff\x00",display:"anl A,#{data}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"anl\xff\x00,a",display:"anl {direct},A",parts:&[(0,4),(0,u32::MAX),(12,14),]},
Syntax{pattern:b"anl\xff\x00,#\xff\x01",display:"anl {direct},#{data}",parts:&[(0,4),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"anlcy,\xff\x00",display:"anl CY,{bitaddr}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"anlc,\xff\x00",display:"anl C,{bitaddr}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"anlcy,/\xff\x00",display:"anl CY,/{bitaddr2}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"anlc,/\xff\x00",display:"anl C,/{bitaddr2}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"cjnea,\xff\x00,\xff\x01",display:"cjne A,{direct},{rel8}",parts:&[(0,7),(0,u32::MAX),(15,16),(1,u32::MAX),]},
Syntax{pattern:b"cjnea,#\xff\x00,\xff\x01",display:"cjne A,#{data},{rel8}",parts:&[(0,8),(0,u32::MAX),(14,15),(1,u32::MAX),]},
Syntax{pattern:b"cjne\xff\x00,#\xff\x01,\xff\x02",display:"cjne {rn},#{data},{rel8}",parts:&[(0,5),(0,u32::MAX),(9,11),(1,u32::MAX),(17,18),(2,u32::MAX),]},
Syntax{pattern:b"cjne@\xff\x00,#\xff\x01,\xff\x02",display:"cjne @{ri},#{data},{rel8}",parts:&[(0,6),(0,u32::MAX),(10,12),(1,u32::MAX),(18,19),(2,u32::MAX),]},
Syntax{pattern:b"clra",display:"clr A",parts:&[(0,5),]},
Syntax{pattern:b"clrcy",display:"clr CY",parts:&[(0,6),]},
Syntax{pattern:b"clrc",display:"clr C",parts:&[(0,5),]},
Syntax{pattern:b"clr\xff\x00",display:"clr {bitaddr}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"cpla",display:"cpl A",parts:&[(0,5),]},
Syntax{pattern:b"cplcy",display:"cpl CY",parts:&[(0,6),]},
Syntax{pattern:b"cplc",display:"cpl C",parts:&[(0,5),]},
Syntax{pattern:b"cpl\xff\x00",display:"cpl {bitaddr}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"daa",display:"da A",parts:&[(0,4),]},
Syntax{pattern:b"deca",display:"dec A",parts:&[(0,5),]},
Syntax{pattern:b"dec\xff\x00",display:"dec {rn}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"dec\xff\x00",display:"dec {direct}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"dec@\xff\x00",display:"dec @{ri}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"divab",display:"div AB",parts:&[(0,6),]},
Syntax{pattern:b"djnz\xff\x00,\xff\x01",display:"djnz {rn},{rel8}",parts:&[(0,5),(0,u32::MAX),(9,10),(1,u32::MAX),]},
Syntax{pattern:b"djnz\xff\x00,\xff\x01",display:"djnz {direct},{rel8}",parts:&[(0,5),(0,u32::MAX),(13,14),(1,u32::MAX),]},
Syntax{pattern:b"inca",display:"inc A",parts:&[(0,5),]},
Syntax{pattern:b"inc\xff\x00",display:"inc {rn}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"inc\xff\x00",display:"inc {direct}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"inc@\xff\x00",display:"inc @{ri}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"incdptr",display:"inc DPTR",parts:&[(0,8),]},
Syntax{pattern:b"jb\xff\x00,\xff\x01",display:"jb {bitaddr},{rel8}",parts:&[(0,3),(0,u32::MAX),(12,13),(1,u32::MAX),]},
Syntax{pattern:b"jbc\xff\x00,\xff\x01",display:"jbc {bitaddr},{rel8}",parts:&[(0,4),(0,u32::MAX),(13,14),(1,u32::MAX),]},
Syntax{pattern:b"jc\xff\x00",display:"jc {rel8}",parts:&[(0,3),(0,u32::MAX),]},
Syntax{pattern:b"jmp@a+dptr",display:"jmp @A+DPTR",parts:&[(0,11),]},
Syntax{pattern:b"jnb\xff\x00,\xff\x01",display:"jnb {bitaddr},{rel8}",parts:&[(0,4),(0,u32::MAX),(13,14),(1,u32::MAX),]},
Syntax{pattern:b"jnc\xff\x00",display:"jnc {rel8}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"jnz\xff\x00",display:"jnz {rel8}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"jz\xff\x00",display:"jz {rel8}",parts:&[(0,3),(0,u32::MAX),]},
Syntax{pattern:b"lcall\xff\x00",display:"lcall {addr24}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"ljmp\xff\x00",display:"ljmp {addr24}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"mova,\xff\x00",display:"mov A,{rn}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"mova,\xff\x00",display:"mov A,{direct}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"mova,@\xff\x00",display:"mov A,@{ri}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"mova,#\xff\x00",display:"mov A,#{data}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"mov\xff\x00,a",display:"mov {rn},A",parts:&[(0,4),(0,u32::MAX),(8,10),]},
Syntax{pattern:b"mov\xff\x00,\xff\x01",display:"mov {rn},{direct}",parts:&[(0,4),(0,u32::MAX),(8,9),(1,u32::MAX),]},
Syntax{pattern:b"mov\xff\x00,#\xff\x01",display:"mov {rn},#{data}",parts:&[(0,4),(0,u32::MAX),(8,10),(1,u32::MAX),]},
Syntax{pattern:b"mov\xff\x00,a",display:"mov {direct},A",parts:&[(0,4),(0,u32::MAX),(12,14),]},
Syntax{pattern:b"mov\xff\x00,\xff\x01",display:"mov {direct},{rn}",parts:&[(0,4),(0,u32::MAX),(12,13),(1,u32::MAX),]},
Syntax{pattern:b"mov\xff\x00,\xff\x01",display:"mov {direct2},{direct}",parts:&[(0,4),(0,u32::MAX),(13,14),(1,u32::MAX),]},
Syntax{pattern:b"mov\xff\x00,@\xff\x01",display:"mov {direct},@{ri}",parts:&[(0,4),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"mov\xff\x00,#\xff\x01",display:"mov {direct},#{data}",parts:&[(0,4),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"mov@\xff\x00,a",display:"mov @{ri},A",parts:&[(0,5),(0,u32::MAX),(9,11),]},
Syntax{pattern:b"mov@\xff\x00,\xff\x01",display:"mov @{ri},{direct}",parts:&[(0,5),(0,u32::MAX),(9,10),(1,u32::MAX),]},
Syntax{pattern:b"mov@\xff\x00,#\xff\x01",display:"mov @{ri},#{data}",parts:&[(0,5),(0,u32::MAX),(9,11),(1,u32::MAX),]},
Syntax{pattern:b"movdptr,#\xff\x00",display:"mov DPTR,#{data24}",parts:&[(0,10),(0,u32::MAX),]},
Syntax{pattern:b"movcy,\xff\x00",display:"mov CY,{bitaddr}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"movc,\xff\x00",display:"mov C,{bitaddr}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"mov\xff\x00,cy",display:"mov {bitaddr},CY",parts:&[(0,4),(0,u32::MAX),(13,16),]},
Syntax{pattern:b"mov\xff\x00,c",display:"mov {bitaddr},C",parts:&[(0,4),(0,u32::MAX),(13,15),]},
Syntax{pattern:b"movca,@a+dptr",display:"movc A,@A+DPTR",parts:&[(0,14),]},
Syntax{pattern:b"movca,@a+pc",display:"movc A,@A+PC",parts:&[(0,12),]},
Syntax{pattern:b"movxa,@\xff\x00",display:"movx A,@{rix}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"movxa,@dptr",display:"movx A,@DPTR",parts:&[(0,12),]},
Syntax{pattern:b"movx@\xff\x00,a",display:"movx @{rix},A",parts:&[(0,6),(0,u32::MAX),(11,13),]},
Syntax{pattern:b"movx@dptr,a",display:"movx @DPTR,A",parts:&[(0,12),]},
Syntax{pattern:b"mulab",display:"mul AB",parts:&[(0,6),]},
Syntax{pattern:b"nop",display:"nop",parts:&[(0,3),]},
Syntax{pattern:b"orla,\xff\x00",display:"orl A,{rn}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"orla,\xff\x00",display:"orl A,{direct}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"orla,@\xff\x00",display:"orl A,@{ri}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"orla,#\xff\x00",display:"orl A,#{data}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"orl\xff\x00,a",display:"orl {direct},A",parts:&[(0,4),(0,u32::MAX),(12,14),]},
Syntax{pattern:b"orl\xff\x00,#\xff\x01",display:"orl {direct},#{data}",parts:&[(0,4),(0,u32::MAX),(12,14),(1,u32::MAX),]},
Syntax{pattern:b"orlcy,\xff\x00",display:"orl CY,{bitaddr}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"orlc,\xff\x00",display:"orl C,{bitaddr}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"orlcy,/\xff\x00",display:"orl CY,/{bitaddr2}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"orlc,/\xff\x00",display:"orl C,/{bitaddr2}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"pop\xff\x00",display:"pop {direct}",parts:&[(0,4),(0,u32::MAX),]},
Syntax{pattern:b"push\xff\x00",display:"push {direct}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"ret",display:"ret",parts:&[(0,3),]},
Syntax{pattern:b"reti",display:"reti",parts:&[(0,4),]},
Syntax{pattern:b"rla",display:"rl A",parts:&[(0,4),]},
Syntax{pattern:b"rlca",display:"rlc A",parts:&[(0,5),]},
Syntax{pattern:b"rra",display:"rr A",parts:&[(0,4),]},
Syntax{pattern:b"rrca",display:"rrc A",parts:&[(0,5),]},
Syntax{pattern:b"setbcy",display:"setb CY",parts:&[(0,7),]},
Syntax{pattern:b"setbc",display:"setb C",parts:&[(0,6),]},
Syntax{pattern:b"setb\xff\x00",display:"setb {bitaddr}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"sjmp\xff\x00",display:"sjmp {rel8}",parts:&[(0,5),(0,u32::MAX),]},
Syntax{pattern:b"subba,\xff\x00",display:"subb A,{rn}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"subba,\xff\x00",display:"subb A,{direct}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"subba,@\xff\x00",display:"subb A,@{ri}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"subba,#\xff\x00",display:"subb A,#{data}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"swapa",display:"swap A",parts:&[(0,6),]},
Syntax{pattern:b"xcha,\xff\x00",display:"xch A,{rn}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"xcha,\xff\x00",display:"xch A,{direct}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"xcha,@\xff\x00",display:"xch A,@{ri}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"xchda,@\xff\x00",display:"xchd A,@{ri}",parts:&[(0,8),(0,u32::MAX),]},
Syntax{pattern:b"xrla,\xff\x00",display:"xrl A,{rn}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"xrla,\xff\x00",display:"xrl A,{direct}",parts:&[(0,6),(0,u32::MAX),]},
Syntax{pattern:b"xrla,@\xff\x00",display:"xrl A,@{ri}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"xrla,#\xff\x00",display:"xrl A,#{data}",parts:&[(0,7),(0,u32::MAX),]},
Syntax{pattern:b"xrl\xff\x00,a",display:"xrl {direct},A",parts:&[(0,4),(0,u32::MAX),(12,14),]},
Syntax{pattern:b"xrl\xff\x00,#\xff\x01",display:"xrl {direct},#{data}",parts:&[(0,4),(0,u32::MAX),(12,14),(1,u32::MAX),]},
];
static SYNTAX_INDEX:&[u32]=&[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32,33,34,35,36,37,38,39,40,41,42,43,44,45,46,47,48,49,50,51,52,53,54,55,56,57,58,59,60,61,62,63,64,65,66,67,68,69,70,71,72,73,74,75,76,77,78,79,80,81,82,83,84,85,86,87,88,89,90,91,92,93,94,95,96,97,98,99,100,101,102,103,104,105,106,107,108,109,110,111,112,113,114,115,116,117,118,119,];
static MNEMONICS: &[(&str,&[u32],&[u32])] = &[
("acall",&[0,],&[]),
("add",&[1,2,3,4,],&[1,3,2,4,]),
("addc",&[5,6,7,8,],&[5,7,6,8,]),
("ajmp",&[9,],&[]),
("anl",&[10,11,12,13,14,15,16,17,18,19,],&[10,12,11,13,14,16,17,18,19,15,]),
("cjne",&[20,21,22,23,],&[]),
("clr",&[24,25,26,27,],&[]),
("cpl",&[28,29,30,31,],&[]),
("da",&[32,],&[]),
("dec",&[33,34,35,36,],&[33,34,36,35,]),
("div",&[37,],&[]),
("djnz",&[38,39,],&[]),
("inc",&[40,41,42,43,44,],&[40,41,43,44,42,]),
("jb",&[45,],&[]),
("jbc",&[46,],&[]),
("jc",&[47,],&[]),
("jmp",&[48,],&[]),
("jnb",&[49,],&[]),
("jnc",&[50,],&[]),
("jnz",&[51,],&[]),
("jz",&[52,],&[]),
("lcall",&[53,],&[]),
("ljmp",&[54,],&[]),
("mov",&[55,56,57,58,59,60,61,62,63,64,65,66,67,68,69,70,71,72,73,74,],&[55,57,59,67,56,58,60,61,62,63,65,68,69,71,72,73,74,64,66,70,]),
("movc",&[75,76,],&[]),
("movx",&[77,78,79,80,],&[]),
("mul",&[81,],&[]),
("nop",&[82,],&[]),
("orl",&[83,84,85,86,87,88,89,90,91,92,],&[83,85,84,86,87,89,90,91,92,88,]),
("pop",&[93,],&[]),
("push",&[94,],&[]),
("ret",&[95,],&[]),
("reti",&[96,],&[]),
("rl",&[97,],&[]),
("rlc",&[98,],&[]),
("rr",&[99,],&[]),
("rrc",&[100,],&[]),
("setb",&[101,102,103,],&[]),
("sjmp",&[104,],&[]),
("subb",&[105,106,107,108,],&[105,107,106,108,]),
("swap",&[109,],&[]),
("xch",&[110,111,112,],&[110,112,111,]),
("xchd",&[113,],&[]),
("xrl",&[114,115,116,117,118,119,],&[114,116,115,117,118,119,]),
];
static DYNAMIC_MNEMONICS:&[u32]=&[];
static DYNAMIC_MNEMONICS_SHORTEST:&[u32]=&[];
pub static FEATURE_SETS: &[(&str,&[&str])] = &[
("mcs80390",&["mcs80390",]),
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
