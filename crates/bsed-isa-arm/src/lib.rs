//! Template-only ARM32 (A32) and Thumb/Thumb-2 instruction codec derived from Arm's AArch32 XML.
#![forbid(unsafe_code)]
#![allow(dead_code, unused_imports, clippy::all, clippy::pedantic)]
#![cfg_attr(rustfmt, rustfmt::skip)]
use std::fmt::Write as _;

#[rustfmt::skip]
mod a32;
#[rustfmt::skip]
mod t16;
#[rustfmt::skip]
mod t32;
#[rustfmt::skip]
mod encoders;
#[rustfmt::skip]
pub mod analysis;
#[rustfmt::skip]
pub mod assembler;
pub use assembler::{
    assemble, assemble_at, describe, describe_at, describe_at_into, AssembleError, ClassDomain,
    Described, Domain,
    Hole, OperandClass, OperandValue, Position, Template,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode { Arm, Thumb }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Endian { Little, Big }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError { Truncated, UnknownEncoding(u32) }
impl std::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{self:?}") }
}
impl std::error::Error for DecodeError {}

#[derive(Debug, Clone)]
enum Encoding { Arm(a32::Decoded), Thumb16(t16::Decoded), Thumb32(t32::Decoded) }
#[derive(Debug, Clone)]
pub struct Decoded { encoding: Encoding, pub mode: Mode, pub length: usize }

pub fn decode(bytes: &[u8], mode: Mode, endian: Endian) -> Result<Decoded, DecodeError> {
    let halfword = |offset: usize| -> Result<u16, DecodeError> {
        let b: [u8;2] = bytes.get(offset..offset+2).ok_or(DecodeError::Truncated)?.try_into().unwrap();
        Ok(match endian { Endian::Little => u16::from_le_bytes(b), Endian::Big => u16::from_be_bytes(b) })
    };
    let (encoding, length) = match mode {
        Mode::Arm => {
            let b: [u8;4] = bytes.get(..4).ok_or(DecodeError::Truncated)?.try_into().unwrap();
            let word = match endian { Endian::Little => u32::from_le_bytes(b), Endian::Big => u32::from_be_bytes(b) };
            (Encoding::Arm(a32::decode(word).map_err(|_| DecodeError::UnknownEncoding(word))?),4)
        }
        Mode::Thumb => {
            let first = halfword(0)?;
            if first >> 11 >= 0b11101 {
                let word = (u32::from(first)<<16) | u32::from(halfword(2)?);
                (Encoding::Thumb32(t32::decode(word).map_err(|_| DecodeError::UnknownEncoding(word))?),4)
            } else {
                let word = u32::from(first);
                (Encoding::Thumb16(t16::decode(word).map_err(|_| DecodeError::UnknownEncoding(word))?),2)
            }
        }
    };
    Ok(Decoded { encoding, mode, length })
}

impl Decoded {
    /// Exact encoding fields, excluding fields belonging only to other forms
    /// in the same instruction class. Validate their combined values when
    /// re-encoding; a partial field set can violate an allocation constraint.
    pub fn encoding_fields(&self) -> impl Iterator<Item=(&'static str,u64)> + '_ {
        encoders::encoding_field_names(self.encoding_id()).map(move |name| (name,u64::from(self.field(name).expect("encoding field absent from decoder"))))
    }
    #[inline]
    pub fn field(&self, name: &str) -> Option<u32> {
        match &self.encoding { Encoding::Arm(d) => d.field(name), Encoding::Thumb16(d) => d.field(name), Encoding::Thumb32(d) => d.field(name) }.map(|v| v as u32)
    }
    #[inline]
    fn f(&self, name: &str) -> u32 { self.field(name).unwrap_or(0) }
    pub fn encoding_id(&self) -> &'static str {
        match &self.encoding { Encoding::Arm(d) => d.encoding_id, Encoding::Thumb16(d) => d.encoding_id, Encoding::Thumb32(d) => d.encoding_id }
    }
    pub fn mnemonic(&self) -> &'static str {
        match &self.encoding { Encoding::Arm(d) => d.asm_mnemonic, Encoding::Thumb16(d) => d.asm_mnemonic, Encoding::Thumb32(d) => d.asm_mnemonic }
    }
    pub fn class(&self) -> &'static str {
        match &self.encoding { Encoding::Arm(d) => d.class, Encoding::Thumb16(d) => d.class, Encoding::Thumb32(d) => d.class }
    }
    /// Whether the preferred or any alternate allocation matches this word.
    pub fn matches_encoding(&self, id: &str) -> bool {
        self.encoding_id() == id || match &self.encoding {
            Encoding::Arm(d) => d.ambiguous.contains(id),
            Encoding::Thumb16(d) => d.ambiguous.contains(id),
            Encoding::Thumb32(d) => d.ambiguous.contains(id),
        }
    }
    pub fn alias_of(&self) -> &'static str {
        match &self.encoding { Encoding::Arm(d) => d.alias_of, Encoding::Thumb16(d) => d.alias_of, Encoding::Thumb32(d) => d.alias_of }
    }
    pub fn alternatives(&self) -> usize {
        match &self.encoding { Encoding::Arm(d) => d.ambiguous.len(), Encoding::Thumb16(d) => d.ambiguous.len(), Encoding::Thumb32(d) => d.ambiguous.len() }
    }
    pub fn raw(&self) -> u32 {
        match &self.encoding { Encoding::Arm(d) => d.raw, Encoding::Thumb16(d) => d.raw, Encoding::Thumb32(d) => d.raw }
    }
    fn form(&self) -> &'static Form {
        let index = match &self.encoding {
            Encoding::Arm(d) => A32_FORM_INDICES[d.ambiguous.best as usize],
            Encoding::Thumb16(d) => T16_FORM_INDICES[d.ambiguous.best as usize],
            Encoding::Thumb32(d) => T32_FORM_INDICES[d.ambiguous.best as usize],
        };
        &FORMS[index as usize]
    }
    pub fn condition(&self) -> u8 { self.field("cond").filter(|&c| c!=15).unwrap_or(14) as u8 }
    pub fn update_flags(&self) -> bool {
        (self.f("S") != 0 && !self.encoding_id().starts_with("B_") && !self.encoding_id().starts_with("BL_")) || matches!(self.mnemonic().trim_end_matches('{'), "CMP"|"CMN"|"TST"|"TEQ") ||
            (self.mode == Mode::Thumb && self.length == 2 && self.form().parts.first().is_some_and(|p| p.prefix.split(['{','<',' ']).next().is_some_and(|s| s.ends_with('S') && s != "CPS")))
    }
    pub fn branch_target(&self, address: u64) -> Option<u32> {
        let id = self.encoding_id();
        let pc = (address as u32).wrapping_add(if self.mode == Mode::Arm { 8 } else { 4 });
        let sign = |value: u32, width: u32| ((value << (32-width)) as i32) >> (32-width);
        let (offset, align) = if self.mode == Mode::Arm && (id.starts_with("B_") || id.starts_with("BL_")) {
            let v = (self.f("imm24")<<2) | if self.mnemonic().starts_with("BLX") {self.f("H")<<1} else {0};
            (sign(v,26), false)
        } else if id.starts_with("CB") {
            (((self.f("i")<<5 | self.f("imm5"))<<1) as i32, false)
        } else if self.mode == Mode::Thumb && id.starts_with("B_T1") { (sign(self.f("imm8")<<1,9),false)
        } else if self.mode == Mode::Thumb && id.starts_with("B_T2") { (sign(self.f("imm11")<<1,12),false)
        } else if self.mode == Mode::Thumb && id.starts_with("B_T3") {
            (sign(self.f("S")<<20 | self.f("J2")<<19 | self.f("J1")<<18 | self.f("imm6")<<12 | self.f("imm11")<<1,21),false)
        } else if self.mode == Mode::Thumb && (id.starts_with("B_T4") || id.starts_with("BL_")) {
            let s = self.f("S");
            let i1 = !(self.f("J1") ^ s) & 1; let i2 = !(self.f("J2") ^ s) & 1;
            let low = if self.field("imm10L").is_some() { self.f("imm10L")<<2 } else { self.f("imm11")<<1 };
            (sign(s<<24 | i1<<23 | i2<<22 | self.field("imm10H").unwrap_or_else(||self.f("imm10"))<<12 | low,25), self.mnemonic().starts_with("BLX"))
        } else { return None };
        Some((if align { pc & !3 } else { pc }).wrapping_add_signed(offset))
    }
    /// Render only the mnemonic and its condition/flags/size suffixes. Operand
    /// values are never rendered. The returned spelling matches presentation().
    pub fn mnemonic_text(&self)->String{self.try_mnemonic_text().unwrap_or_else(|_|self.mnemonic().to_ascii_lowercase())}
    pub fn try_mnemonic_text(&self)->Result<String,FormatError>{
        if self.encoding_id().starts_with("IT_"){
            let mask=self.f("mask");let first=self.f("firstcond");let mut name="it".to_string();
            for bit in ((mask.trailing_zeros()+1)..4).rev(){name.push(if (mask>>bit)&1==first&1{'t'}else{'e'})}return Ok(name)
        }
        let mut name=String::new();let mut groups=OptionalGroups::new();let mut stopped=false;
        for p in self.form().parts{
            let end=p.prefix.find(char::is_whitespace).unwrap_or(p.prefix.len());
            append_literal(&mut name,&mut groups,&p.prefix[..end]);
            if end<p.prefix.len(){stopped=true;break}
            let value=self.text_value(p,0)?;
            if value.is_empty(){if let Some(group)=groups.last_mut(){group.1=true}}
            name.push_str(&value);
        }
        if !stopped{let suffix=self.form().suffix;let end=suffix.find(char::is_whitespace).unwrap_or(suffix.len());append_literal(&mut name,&mut groups,&suffix[..end]);}
        if name.is_empty(){name.push_str(self.mnemonic())}
        name.make_ascii_lowercase();
        // The presentation normalizer absorbs a separator after an empty CPS
        // interrupt-mask operand into its mnemonic token.
        if name.starts_with("cps") && self.f("A")==0 && self.f("I")==0 && self.f("F")==0 && self.form().parts.iter().any(|p|p.symbol=="<iflags>") && self.form().parts.iter().any(|p|p.symbol=="<mode>"){name.push(',')}

        if self.encoding_id()=="MOV_i_A2"||self.encoding_id()=="MOV_i_T3"{name=name.replacen("mov","movw",1)}
        if matches!(self.encoding_id(),"ADD_i_T4"|"ADD_SP_i_T4"|"SUB_i_T4"|"SUB_SP_i_T3"){name.insert(3,'w')}
        Ok(name)
    }
    pub fn format(&self, address: u64) -> Result<String, FormatError> {
        let mut output=String::with_capacity(64);
        self.format_into(address,&mut output)?;
        Ok(output)
    }
    /// Replace `output`, reusing its capacity. No allocations occur when the
    /// buffer can hold the unnormalized template text. It is empty on error.
    pub fn format_into(&self, address: u64, output: &mut String) -> Result<(), FormatError> {
        output.clear();
        if let Err(error)=self.project::<false>(address,true,output) {output.clear();return Err(error)}
        Ok(())
    }
    pub fn details(&self, address: u64) -> Result<Details, FormatError> { self.project::<true>(address,false,&mut String::new()) }
    pub fn presentation(&self, address: u64) -> Result<(String, Details), FormatError> { self.render(address) }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Register { Gpr(u8), BankedSp(u8), D(u8), Q(u8), S(u8), Cpsr, Spsr, Fpscr, Apsr, ItState }
impl Register {
    fn valid(self) -> bool {match self {Self::Gpr(n)=>n<16,Self::BankedSp(mode)=>matches!(mode,0x10..=0x13|0x16|0x17|0x1a|0x1b|0x1f),Self::D(n)|Self::S(n)=>n<32,Self::Q(n)=>n<16,_=>true}}
    pub fn name(self) -> String {
        let mut output=String::new();self.write_name(&mut output);output
    }
    fn write_name(self, output:&mut String) {
        match self {
            Self::Gpr(13)=>output.push_str("sp"),Self::Gpr(14)=>output.push_str("lr"),Self::Gpr(15)=>output.push_str("pc"),
            Self::BankedSp(mode)=>output.push_str(match mode {0x10|0x1f=>"sp_usr",0x11=>"sp_fiq",0x12=>"sp_irq",0x13=>"sp_svc",0x16=>"sp_mon",0x17=>"sp_abt",0x1a=>"sp_hyp",0x1b=>"sp_und",_=>"sp_unknown"}),
            Self::Gpr(n)=>{output.push('r');let _=number_text::unsigned(output,u64::from(n));},Self::D(n)=>{output.push('d');let _=number_text::unsigned(output,u64::from(n));},Self::Q(n)=>{output.push('q');let _=number_text::unsigned(output,u64::from(n));},Self::S(n)=>{output.push('s');let _=number_text::unsigned(output,u64::from(n));},
            Self::Cpsr=>output.push_str("cpsr"),Self::Spsr=>output.push_str("spsr"),Self::Fpscr=>output.push_str("fpscr"),Self::Apsr=>output.push_str("apsr"),Self::ItState=>output.push_str("itstate"),
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access { Read, Write, ReadWrite }
impl Access {
    pub fn is_readable(self) -> bool { self != Self::Write }
    pub fn is_writable(self) -> bool { self != Self::Read }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shift { None, Lsl(u32), Lsr(u32), Asr(u32), Ror(u32), Rrx, LslReg(Register), LsrReg(Register), AsrReg(Register), RorReg(Register) }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Memory { pub base: Register, pub index: Option<Register>, pub displacement: i32, pub subtract: bool, pub shift: Shift }
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OperandKind { Register(Register), Immediate(i64), Memory(Memory), FloatingPoint(f64), SystemRegister(Register), Other }
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Operand { pub kind: OperandKind, pub access: Access, pub shift: Shift, pub lane: Option<u32> }
#[derive(Debug, Clone, PartialEq)]
pub struct Details { pub operands: Vec<Operand>, pub condition: u8, pub update_flags: bool, pub reads: Vec<Register>, pub writes: Vec<Register>, pub writeback: bool }
impl Details {
    pub fn operands(&self) -> impl Iterator<Item=Operand> + '_ { self.operands.iter().copied() }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatError { pub encoding: &'static str, pub symbol: &'static str }
impl std::fmt::Display for FormatError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f,"cannot format {} operand {}",self.encoding,self.symbol) }
}
impl std::error::Error for FormatError {}

#[derive(Clone, Copy)]
struct Bits { lo: u8, width: u8 }
struct Check { bits: &'static [Bits], mask: u32, value: u32 }
struct Value { checks: &'static [Check], text: &'static str }
enum Transform { Plain, ArmImmediate, ThumbImmediate, PlusOne, BitfieldWidth, ShiftAmount, RightShift, NarrowShift, LeftShift, FractionBits, Successor, FloatImmediate, SimdImmediate }
struct Part { prefix: &'static str, symbol: &'static str, bits: &'static [Bits], values: &'static [Value], scale: u32, transform: Transform }
struct Form { id: &'static str, parts: &'static [Part], suffix: &'static str, width: usize, thumb: bool, wide: bool, mask: u32, value: u32 }
#[derive(Debug, Clone, Copy)]
pub struct EncodingInfo { pub id: &'static str, pub mode: Mode, pub length: usize, pub mask: u32, pub value: u32 }
pub fn encoding_count() -> usize { FORMS.len() }
pub fn encoding_info(index: usize) -> Option<EncodingInfo> {
    FORMS.get(index).map(|f| EncodingInfo { id:f.id, mode:if f.thumb {Mode::Thumb}else{Mode::Arm},length:f.width/8,mask:f.mask,value:f.value })
}
static A32_FORM_INDICES:&[u16]=&[0,2,3,6,7,9,10,14,15,17,18,21,23,24,27,28,31,36,37,42,47,48,53,54,55,59,61,63,65,67,69,70,73,74,76,77,81,82,84,88,91,94,96,98,100,101,104,105,107,108,112,113,115,117,118,121,123,125,132,134,136,138,140,141,145,146,149,150,155,156,157,161,162,166,168,170,172,174,176,178,180,182,187,189,191,193,194,197,198,200,201,205,206,208,210,212,214,216,218,220,222,225,227,229,231,233,235,237,239,240,241,242,247,249,250,252,253,256,257,258,259,261,262,263,269,271,272,273,276,277,278,282,284,285,286,287,289,291,293,295,296,298,299,300,306,308,309,310,313,314,316,317,318,323,325,326,327,330,331,333,334,335,340,342,343,344,347,348,350,351,352,359,362,363,364,367,369,373,376,379,381,385,388,391,393,395,396,398,400,402,403,406,408,410,411,415,416,421,427,429,431,433,435,437,438,440,441,444,446,447,450,451,453,454,458,459,468,470,471,474,475,477,478,482,483,485,487,490,491,493,496,498,499,501,505,506,508,510,513,515,517,520,522,524,526,528,530,532,534,536,538,540,542,545,548,551,552,553,554,557,559,562,564,567,569,571,573,574,577,578,581,582,585,586,587,588,589,590,591,592,593,594,596,598,600,602,603,606,607,609,610,614,615,617,619,621,623,625,627,630,633,635,637,639,641,643,645,647,649,651,653,655,657,659,661,663,665,667,669,671,673,675,677,679,681,683,684,686,688,690,692,694,696,698,700,702,704,706,708,710,712,714,716,718,720,722,724,726,727,729,731,733,735,737,739,741,742,743,744,747,749,750,753,755,757,759,761,762,763,764,769,771,773,775,777,779,781,783,784,786,787,790,791,792,794,795,796,802,803,804,807,808,809,813,814,815,816,818,820,822,824,825,827,828,829,835,836,837,840,841,843,844,845,852,853,854,858,860,861,864,866,867,870,871,873,877,878,881,886,887,891,892,894,896,898,900,902,905,910,912,913,916,917,919,921,922,926,927,929,931,933,935,938,940,942,944,946,948,950,952,954,955,957,958,960,962,964,966,968,970,972,974,976,978,979,982,984,986,988,990,992,994,996,999,1002,1004,1005,1008,1010,1011,1014,1015,1018,1019,1020,1021,1022,1028,1029,1032,1033,1036,1037,1040,1041,1044,1046,1048,1050,1051,1052,1053,1054,1060,1061,1064,1065,1066,1067,1072,1073,1076,1077,1078,1079,1084,1085,1088,1089,1092,1093,1096,1097,1100,1101,1104,1105,1108,1109,1110,1111,1116,1117,1120,1121,1122,1123,1128,1129,1132,1133,1134,1135,1140,1141,1142,1143,1148,1149,1152,1153,1156,1157,1158,1159,1164,1165,1168,1169,1172,1173,1176,1177,1178,1179,1184,1185,1186,1187,1188,1189,1196,1197,1198,1199,1200,1201,1208,1209,1212,1213,1216,1217,1218,1222,1223,1224,1225,1226,1232,1233,1236,1237,1238,1242,1243,1246,1247,1248,1252,1253,1256,1257,1258,1262,1263,1264,1268,1269,1270,1274,1275,1276,1277,1278,1284,1286,1288,1290,1291,1294,1296,1298,1299,1300,1304,1305,1306,1310,1311,1312,1316,1317,1318,1322,1323,1326,1327,1328,1332,1333,1334,1338,1339,1342,1343,1346,1347,1350,1351,1354,1355,1358,1359,1362,1363,1366,1367,1370,1371,1374,1375,1376,1377,1378,1384,1386,1388,1389,1392,1393,1396,1397,1398,1399,1400,1406,1407,1408,1412,1413,1414,1418,1419,1422,1423,1426,1428,1430,1431,1432,1433,1434,1435,1436,1437,1438,1448,1449,1450,1454,1455,1456,1457,1458,1459,1460,1461,1462,1463,1464,1465,1478,1479,1480,1481,1482,1483,1484,1485,1486,1496,1497,1498,1502,1503,1504,1505,1506,1507,1514,1515,1516,1517,1518,1519,1520,1521,1522,1532,1533,1534,1538,1539,1540,1544,1545,1546,1547,1548,1549,1550,1551,1552,1562,1563,1564,1568,1569,1570,1574,1575,1578,1579,1582,1583,1584,1588,1589,1590,1594,1595,1596,1597,1598,1604,1605,1608,1609,1612,1613,1614,1615,1616,1622,1623,1626,1627,1630,1632,1634,1635,1636,1637,1638,1644,1645,1648,1649,1652,1654,1656,1657,1658,1659,1660,1666,1667,1670,1671,1674,1676,1678,1680,1682,1683,1686,1688,1690,1691,1692,1693,1694,1695,1696,1697,1698,1699,1700,1712,1713,1716,1718,1720,1722,1724,1726,1728,1730,1732,1734,1736,1738,1740,1741,1742,1743,1744,1750,1751,1754,1755,1758,1759,1760,1761,1762,1763,1770,1771,1774,1775,1776,1777,1778,1784,1785,1786,1790,1791,1792,1796,1797,1798,1802,1803,1804,1805,1810,1811,1814,1815,1816,1817,1822,1823,1826,1827,1830,1831,1834,1836,1838,1840,1842,1844,1846,1847,1850,1851,1854,1855,1858,1859,1862,1863,1866,1867,1870,1871,1872,1873,1878,1879,1882,1884,1886,1887,1890,1891,1892,1893,1898,1899,1900,1901,1906,1907,1908,1909,1914,1915,1918,1920,1922,1924,1926,1927,1930,1931,1934,1935,1938,1940,1942,1944,1946,1947,1950,1952,1953,1956,1957,1960,1961,1964,1965,1968,1969,1972,1973,1976,1977,1980,1981,1982,1986,1987,1990,1991,1992,1996,1997,2000,2001,2002,2006,2007,2010,2011,2012,2016,2017,2018,2022,2023,2026,2027,2028,2032,2033,2036,2037,2038,2042,2043,2046,2048,2050,2051,2054,2055,2058,2059,2062,2063,2066,2067,2070,2072,2073,2076,2077,2080,2081,2082,2086,2087,2088,2092,2093,2094,2098,2099,2100,2104,2105,2108,2109,2112,2113,2116,2118,2120,2121,2124,2125,2128,2129,2132,2134,2135,2136,2140,2141,2144,2145,2148,2149,2150,2151,2152,2153,2154,2155,2156,2166,2167,2168,2169,2170,2171,2172,2173,2174,2175,2176,2177,2190,2191,2192,2193,2194,2195,2196,2197,2198,2208,2209,2210,2211,2212,2213,2220,2221,2222,2223,2224,2225,2226,2227,2228,2238,2239,2240,2244,2245,2246,2247,2248,2249,2250,2251,2252,2262,2263,2264,2268,2269,2272,2273,2276,2277,2278,2282,2284,2286,2288,2289,2290,2291,2292,2298,2299,2302,2303,2306,2307,2310,2312,2314,2315,2318,2319,2322,2323,2326,2327,2330,2332,2333,2336,2337,2340,2342,2343,2346,2348,2349,2352,2354,2357,2360,];
static T16_FORM_INDICES:&[u16]=&[11,29,32,33,38,39,43,44,49,50,56,78,86,87,89,92,109,114,116,124,126,127,130,131,142,147,151,152,158,163,202,219,224,254,264,274,301,311,328,345,353,354,360,365,371,372,374,377,383,384,386,389,412,417,418,422,423,424,425,442,455,460,479,512,519,543,546,549,561,565,579,611,624,626,628,631,788,797,805,830,838,846,847,855,874,882,883,888,893,903,906,923,936,997,1000,2355,2358,2361,];
static T32_FORM_INDICES:&[u16]=&[1,4,5,8,12,13,16,19,20,22,25,26,30,34,35,40,41,45,46,51,52,57,58,60,62,64,66,68,71,72,75,79,80,83,85,90,93,95,97,99,102,103,106,110,111,119,120,122,128,129,133,135,137,139,143,144,148,153,154,159,160,164,165,167,169,171,173,175,177,179,181,183,184,185,186,188,190,192,195,196,199,203,204,207,209,211,213,215,217,221,223,226,228,230,232,234,236,238,243,244,245,246,248,251,255,260,265,266,267,268,270,275,279,280,281,283,288,290,292,294,297,302,303,304,305,307,312,315,319,320,321,322,324,329,332,336,337,338,339,341,346,349,355,356,357,358,361,366,368,370,375,378,380,382,387,390,392,394,397,399,401,404,405,407,409,413,414,419,420,426,428,430,432,434,436,439,443,445,448,449,452,456,457,461,462,463,464,465,466,467,469,472,473,476,480,481,484,486,488,489,492,494,495,497,500,502,503,504,507,509,511,514,516,518,521,523,525,527,529,531,533,535,537,539,541,544,547,550,555,556,558,560,563,566,568,570,572,575,576,580,583,584,595,597,599,601,604,605,608,612,613,616,618,620,622,629,632,634,636,638,640,642,644,646,648,650,652,654,656,658,660,662,664,666,668,670,672,674,676,678,680,682,685,687,689,691,693,695,697,699,701,703,705,707,709,711,713,715,717,719,721,723,725,728,730,732,734,736,738,740,745,746,748,751,752,754,756,758,760,765,766,767,768,770,772,774,776,778,780,782,785,789,793,798,799,800,801,806,810,811,812,817,819,821,823,826,831,832,833,834,839,842,848,849,850,851,856,857,859,862,863,865,868,869,872,875,876,879,880,884,885,889,890,895,897,899,901,904,907,908,909,911,914,915,918,920,924,925,928,930,932,934,937,939,941,943,945,947,949,951,953,956,959,961,963,965,967,969,971,973,975,977,980,981,983,985,987,989,991,993,995,998,1001,1003,1006,1007,1009,1012,1013,1016,1017,1023,1024,1025,1026,1027,1030,1031,1034,1035,1038,1039,1042,1043,1045,1047,1049,1055,1056,1057,1058,1059,1062,1063,1068,1069,1070,1071,1074,1075,1080,1081,1082,1083,1086,1087,1090,1091,1094,1095,1098,1099,1102,1103,1106,1107,1112,1113,1114,1115,1118,1119,1124,1125,1126,1127,1130,1131,1136,1137,1138,1139,1144,1145,1146,1147,1150,1151,1154,1155,1160,1161,1162,1163,1166,1167,1170,1171,1174,1175,1180,1181,1182,1183,1190,1191,1192,1193,1194,1195,1202,1203,1204,1205,1206,1207,1210,1211,1214,1215,1219,1220,1221,1227,1228,1229,1230,1231,1234,1235,1239,1240,1241,1244,1245,1249,1250,1251,1254,1255,1259,1260,1261,1265,1266,1267,1271,1272,1273,1279,1280,1281,1282,1283,1285,1287,1289,1292,1293,1295,1297,1301,1302,1303,1307,1308,1309,1313,1314,1315,1319,1320,1321,1324,1325,1329,1330,1331,1335,1336,1337,1340,1341,1344,1345,1348,1349,1352,1353,1356,1357,1360,1361,1364,1365,1368,1369,1372,1373,1379,1380,1381,1382,1383,1385,1387,1390,1391,1394,1395,1401,1402,1403,1404,1405,1409,1410,1411,1415,1416,1417,1420,1421,1424,1425,1427,1429,1439,1440,1441,1442,1443,1444,1445,1446,1447,1451,1452,1453,1466,1467,1468,1469,1470,1471,1472,1473,1474,1475,1476,1477,1487,1488,1489,1490,1491,1492,1493,1494,1495,1499,1500,1501,1508,1509,1510,1511,1512,1513,1523,1524,1525,1526,1527,1528,1529,1530,1531,1535,1536,1537,1541,1542,1543,1553,1554,1555,1556,1557,1558,1559,1560,1561,1565,1566,1567,1571,1572,1573,1576,1577,1580,1581,1585,1586,1587,1591,1592,1593,1599,1600,1601,1602,1603,1606,1607,1610,1611,1617,1618,1619,1620,1621,1624,1625,1628,1629,1631,1633,1639,1640,1641,1642,1643,1646,1647,1650,1651,1653,1655,1661,1662,1663,1664,1665,1668,1669,1672,1673,1675,1677,1679,1681,1684,1685,1687,1689,1701,1702,1703,1704,1705,1706,1707,1708,1709,1710,1711,1714,1715,1717,1719,1721,1723,1725,1727,1729,1731,1733,1735,1737,1739,1745,1746,1747,1748,1749,1752,1753,1756,1757,1764,1765,1766,1767,1768,1769,1772,1773,1779,1780,1781,1782,1783,1787,1788,1789,1793,1794,1795,1799,1800,1801,1806,1807,1808,1809,1812,1813,1818,1819,1820,1821,1824,1825,1828,1829,1832,1833,1835,1837,1839,1841,1843,1845,1848,1849,1852,1853,1856,1857,1860,1861,1864,1865,1868,1869,1874,1875,1876,1877,1880,1881,1883,1885,1888,1889,1894,1895,1896,1897,1902,1903,1904,1905,1910,1911,1912,1913,1916,1917,1919,1921,1923,1925,1928,1929,1932,1933,1936,1937,1939,1941,1943,1945,1948,1949,1951,1954,1955,1958,1959,1962,1963,1966,1967,1970,1971,1974,1975,1978,1979,1983,1984,1985,1988,1989,1993,1994,1995,1998,1999,2003,2004,2005,2008,2009,2013,2014,2015,2019,2020,2021,2024,2025,2029,2030,2031,2034,2035,2039,2040,2041,2044,2045,2047,2049,2052,2053,2056,2057,2060,2061,2064,2065,2068,2069,2071,2074,2075,2078,2079,2083,2084,2085,2089,2090,2091,2095,2096,2097,2101,2102,2103,2106,2107,2110,2111,2114,2115,2117,2119,2122,2123,2126,2127,2130,2131,2133,2137,2138,2139,2142,2143,2146,2147,2157,2158,2159,2160,2161,2162,2163,2164,2165,2178,2179,2180,2181,2182,2183,2184,2185,2186,2187,2188,2189,2199,2200,2201,2202,2203,2204,2205,2206,2207,2214,2215,2216,2217,2218,2219,2229,2230,2231,2232,2233,2234,2235,2236,2237,2241,2242,2243,2253,2254,2255,2256,2257,2258,2259,2260,2261,2265,2266,2267,2270,2271,2274,2275,2279,2280,2281,2283,2285,2287,2293,2294,2295,2296,2297,2300,2301,2304,2305,2308,2309,2311,2313,2316,2317,2320,2321,2324,2325,2328,2329,2331,2334,2335,2338,2339,2341,2344,2345,2347,2350,2351,2353,2356,2359,2362,];

static FORMS: std::sync::LazyLock<Vec<Form>> = std::sync::LazyLock::new(|| {
    static STR: &str = include_str!("forms-str.utf8");
    const BB: &[u8] = include_bytes!("forms-bits.tbl");
    const CB: &[u8] = include_bytes!("forms-checks.tbl");
    const VB: &[u8] = include_bytes!("forms-vals.tbl");
    const PB: &[u8] = include_bytes!("forms-parts.tbl");
    const FB: &[u8] = include_bytes!("forms.tbl");
    let u = |c: &[u8], o: usize| u32::from_le_bytes([c[o], c[o + 1], c[o + 2], c[o + 3]]);
    let s = |o: u32, l: u32| &STR[o as usize..o as usize + l as usize];
    let bits: &'static [Bits] = Box::leak(
        BB.chunks_exact(2).map(|c| Bits { lo: c[0], width: c[1] }).collect::<Vec<_>>().into_boxed_slice(),
    );
    let checks: &'static [Check] = Box::leak(
        CB.chunks_exact(16).map(|c| Check {
            bits: &bits[u(c, 0) as usize..u(c, 0) as usize + u(c, 4) as usize],
            mask: u(c, 8),
            value: u(c, 12),
        }).collect::<Vec<_>>().into_boxed_slice(),
    );
    let vals: &'static [Value] = Box::leak(
        VB.chunks_exact(16).map(|c| Value {
            checks: &checks[u(c, 0) as usize..u(c, 0) as usize + u(c, 4) as usize],
            text: s(u(c, 8), u(c, 12)),
        }).collect::<Vec<_>>().into_boxed_slice(),
    );
    let parts: &'static [Part] = Box::leak(
        PB.chunks_exact(40).map(|c| Part {
            prefix: s(u(c, 0), u(c, 4)),
            symbol: s(u(c, 8), u(c, 12)),
            bits: &bits[u(c, 16) as usize..u(c, 16) as usize + u(c, 20) as usize],
            values: &vals[u(c, 24) as usize..u(c, 24) as usize + u(c, 28) as usize],
            scale: u(c, 32),
            transform: match u(c, 36) {
                0 => Transform::Plain,
                1 => Transform::ArmImmediate,
                2 => Transform::ThumbImmediate,
                3 => Transform::PlusOne,
                4 => Transform::BitfieldWidth,
                5 => Transform::ShiftAmount,
                6 => Transform::RightShift,
                7 => Transform::NarrowShift,
                8 => Transform::LeftShift,
                9 => Transform::FractionBits,
                10 => Transform::Successor,
                11 => Transform::FloatImmediate,
                _ => Transform::SimdImmediate,
            },
        }).collect::<Vec<_>>().into_boxed_slice(),
    );
    FB.chunks_exact(36).map(|c| Form {
        id: s(u(c, 0), u(c, 4)),
        parts: &parts[u(c, 8) as usize..u(c, 8) as usize + u(c, 12) as usize],
        suffix: s(u(c, 16), u(c, 20)),
        width: usize::from(c[24]),
        thumb: (c[25] & 1) != 0,
        wide: (c[25] & 2) != 0,
        mask: u(c, 28),
        value: u(c, 32),
    }).collect()
});

fn extract(word: u32, parts: &[Bits]) -> u32 {
    let mut out = 0_u32;
    for p in parts { out = out.checked_shl(u32::from(p.width)).unwrap_or(0) | ((word >> p.lo) & (u32::MAX >> (32-p.width))); }
    out
}
fn condition_name(condition: u8) -> &'static str { ["eq","ne","hs","lo","mi","pl","vs","vc","hi","ls","ge","lt","gt","le","","nv"][usize::from(condition & 15)] }
fn thumb_immediate(value: u32) -> u32 {
    if value>>10 == 0 {
        let b = value & 255;
        match (value>>8)&3 { 0 => b, 1 => b<<16 | b, 2 => b<<24 | b<<8, _ => b*0x01010101 }
    } else { ((value&127)|128).rotate_right((value>>7)&31) }
}
fn simd_immediate(cmode: u32, op: u32, imm: u32) -> u64 {
    match cmode {
        0..=7 => u64::from(imm << (8*(cmode>>1))),
        8..=11 => u64::from(imm << (8*((cmode>>1)&1))),
        12 => u64::from(imm<<8 | 255), 13 => u64::from(imm<<16 | 65535),
        14 if op == 0 => u64::from(imm),
        14 => (0..8).fold(0,|v,i| v | if imm & (1<<i) != 0 { 255_u64<<(i*8) } else { 0 }),
        _ => u64::from(imm),
    }
}
fn float_immediate(imm: u32) -> f64 {
    let sign = if imm&128 != 0 { -1.0 } else { 1.0 };
    let exponent = if imm&64 != 0 { -3 } else { 1 } + ((imm>>4)&3) as i32;
    sign * (1.0 + f64::from(imm&15)/16.0) * 2_f64.powi(exponent)
}

// Braces in Arm's templates delimit optional syntax; register-list braces
// arrive as operand values and are never interpreted here.
struct OptionalGroups { entries:[(usize,bool); 5], len:usize }
impl OptionalGroups {
    fn new()->Self{Self{entries:[(0,false); 5],len:0}}
    fn is_empty(&self)->bool{self.len==0}
    fn last_mut(&mut self)->Option<&mut (usize,bool)>{self.len.checked_sub(1).map(|i|&mut self.entries[i])}
}
fn append_literal(text: &mut String, groups: &mut OptionalGroups, literal: &str) {
    for ch in literal.chars() {
        match ch {
            '{' => {groups.entries[groups.len]=(text.len(),false);groups.len+=1;},
            '}' => if groups.len!=0 {groups.len-=1;let(start,empty)=groups.entries[groups.len];if empty{text.truncate(start)}},
            _ => text.push(ch),
        }
    }
}

impl Decoded {
    fn value(&self, p: &Part) -> u32 {
        if matches!(p.transform,Transform::Successor) {return self.f("Rt")+1}
        if !p.bits.is_empty() { return extract(self.raw(),p.bits) }
        match p.symbol {
            "<Rd>" => (self.f("D")<<3) | self.f("Rd"),
            "<Rn>" => self.f("Rn"), "<Rm>" => self.f("Rm"), "<Rt>" => self.f("Rt"),
            "<Rdn>" => self.f("Rdn"), "<Rdm>" => self.f("Rdm"),
            "<Ra>" => self.f("Ra"), "<Rs>" => self.f("Rs"),
            "<Rt2>" => self.field("Rt2").unwrap_or_else(||self.f("Rt")+1),
            "<RdLo>" => self.f("RdLo"), "<RdHi>" => self.f("RdHi"),
            "<Dd>" | "<Ddm>" | "<Qd>" => self.f("D")<<4 | self.f("Vd"),
            "<Dn>" | "<Qn>" => self.f("N")<<4 | self.f("Vn"),
            "<Dm>" | "<Qm>" | "<Dm[x]>" => self.f("M")<<4 | self.f("Vm"),
            "<Sd>" | "<Sdm>" => self.f("Vd")<<1 | self.f("D"),
            "<Sm1>" => (self.f("Vm")<<1 | self.f("M"))+1,
            "<Sn>" => self.f("Vn")<<1 | self.f("N"), "<Sm>" => self.f("Vm")<<1 | self.f("M"),
            "<const>" => self.field("imm12").unwrap_or_else(||self.f("i")<<11 | self.f("imm3")<<8 | self.f("imm8")),
            "<imm>" | "<amount>" => self.field("imm12").or_else(||self.field("imm8")).or_else(||self.field("imm5")).or_else(||self.field("imm6")).or_else(||self.field("imm2")).or_else(||self.field("sat_imm")).unwrap_or_else(||self.f("imm3")<<2 | self.f("imm2")),
            "<size>" => 8<<self.f("size"), "<shift>" | "<type>" => self.field("stype").unwrap_or_else(||self.f("op")),
            "<lsb>" => self.field("lsb").unwrap_or_else(||self.f("imm3")<<2 | self.f("imm2")),
            "<width>" => self.field("widthm1").unwrap_or_else(||self.f("msb")),
            "<option>" => self.f("option"), "<align>" => self.f("align"),
            "<index>" => self.f("index_align")>>(self.f("size")+1),
            _ => self.f(p.symbol.trim_matches(['<','>'])),
        }
    }
    fn scalar_register(&self, p: &Part) -> Option<Register> {
        let class=match p.symbol {
            "SP"=>return Some(Register::Gpr(13)),
            "<Rd>"|"<Rn>"|"<Rm>"|"<Rt>"|"<Rt2>"|"<Rdn>"|"<Rdm>"|"<Ra>"|"<Rs>"|"<RdLo>"|"<RdHi>"=>0,
            "<Dd>"|"<Dn>"|"<Dm>"|"<Ddm>"|"<Dd[x]>"|"<Dn[x]>"|"<Dm[x]>"=>1,
            "<Qd>"|"<Qn>"|"<Qm>"=>2,
            "<Sd>"|"<Sn>"|"<Sm>"|"<Sdm>"|"<Sm1>"=>3,
            _=>return None,
        };
        if (p.symbol=="<Dm[x]>" || p.symbol=="<Dm>" && self.form().parts.iter().any(|p|p.symbol=="<index>")) && self.field("size").is_some() {return Some(Register::D((self.f("Vm")&if self.f("size")==1 {7}else{15}) as u8))}
        let n=self.value(p) as u8 & 31;
        Some(match class {0=>Register::Gpr(n),1=>Register::D(n),2=>Register::Q(n/2),_=>Register::S(n)})
    }
    fn element_size(&self) -> u32 {
        if self.mnemonic().starts_with("VSHLL") && self.field("size").is_some() {8<<self.f("size")}
        else if self.mnemonic().starts_with("VLD4") && self.encoding_id().contains("_a_") {8<<self.f("size").min(2)}
        else if self.field("B").is_some() { if self.f("B")!=0 {8} else if self.f("E")!=0 {16} else {32} }
        else if self.field("opc1").is_some() { if self.f("opc1")&2!=0 {8} else if self.f("opc2")&1!=0 {16} else {32} }
        else if self.field("imm4").is_some() {8<<self.f("imm4").trailing_zeros().min(2)}
        else {8<<self.f("size").min(3)}
    }
    fn lane_index(&self) -> u32 {
        if self.field("opc1").is_some() { match self.element_size() {8=>(self.f("opc1")&1)<<2|self.f("opc2"),16=>(self.f("opc1")&1)<<1|self.f("opc2")>>1,_=>self.f("opc1")&1} }
        else if self.field("index_align").is_some() {self.f("index_align")>>(self.f("size")+1)}
        else if self.field("imm4").is_some() {self.f("imm4")>>(self.f("imm4").trailing_zeros().min(2)+1)}
        else if self.field("size")==Some(1) {self.f("M")<<1|self.f("Vm")>>3}
        else {self.f("M")}
    }
    fn register_mask(&self,p:&Part)->Option<u32> {
        if !p.symbol.contains("registers"){return None}
        let mut mask=self.field("register_list").or_else(||self.field("registers"))?;
        if p.symbol=="<registers_with_pc>"{mask|=1<<15}
        if self.mode==Mode::Thumb {
            if self.length==2 && self.raw()&0xf600==0xb400{mask|=self.f("M")<<14|self.f("P")<<15}
            else if self.length==4{mask|=self.raw()&0xc000}
        }
        Some(mask&0xffff)
    }
    fn shift_amount(&self)->Option<u32> {
        self.field("imm5").or_else(||self.field("imm3").zip(self.field("imm2")).map(|(hi,lo)|hi<<2|lo))
    }
    fn writeback(&self)->bool {
        if self.encoding_id()=="LDM_T1"{self.f("register_list")&(1<<self.f("Rn"))==0}else{self.f("W")!=0}
    }
    fn alignment_bits(&self)->Option<u32> {
        if let Some(align)=self.field("align"){return if align==0{None}else{Some(32<<align)}}
        let n=self.mnemonic().as_bytes().get(3).filter(|b|b.is_ascii_digit()).map_or(1,|b|u32::from(*b-b'0'));
        let size=self.element_size();
        if let Some(index)=self.field("index_align") {
            let raw=index&if size==32{3}else{1};
            return if raw==0{None}else{Some(if n==4&&size==32{raw*64}else{n*size})}
        }
        if self.field("a")==Some(1){return Some(if n==4&&self.f("size")>=2{64<<(self.f("size")&1)}else{n*size})}
        None
    }
    fn register_sequence(&self,p:&Part)->Option<(Register,u32,u32)> {
        let sym=p.symbol;
        if !matches!(sym,"<list>"|"<dreglist>"|"<sreglist>"){return None}
        let mnemonic=self.mnemonic();
        let table=mnemonic.starts_with("VTBL")||mnemonic.starts_with("VTBX");
        let count=if sym=="<sreglist>"{self.f("imm8")}else if sym=="<dreglist>"{self.f("imm8")/2}
            else if table{self.f("len")+1}
            else if mnemonic.starts_with("VLD1")||mnemonic.starts_with("VST1"){
                if self.field("itype").is_some(){match self.f("itype"){7=>1,10=>2,6=>3,2=>4,_=>1}}
                else if self.encoding_id().contains("_a_"){self.f("T")+1}else{1}
            }else if (mnemonic.starts_with("VLD2")||mnemonic.starts_with("VST2")) && self.field("itype")==Some(3){4}
            else{mnemonic.as_bytes().get(3).filter(|b|b.is_ascii_digit()).map_or(1,|b|u32::from(*b-b'0'))};
        let stride=if sym=="<list>" && self.encoding_id().contains("_a_") && !mnemonic.starts_with("VLD1"){self.f("T")+1}
            else if sym=="<list>" && ((self.field("itype").is_some() && self.f("itype")&1!=0 && self.f("itype")!=3 && !mnemonic.starts_with("VLD1") && !mnemonic.starts_with("VST1")) || (self.field("index_align").is_some() && self.f("size")!=0 && self.f("index_align")&(1<<self.f("size"))!=0)){2}else{1};
        let first=if sym=="<sreglist>"{Register::S((self.f("Vd")<<1|self.f("D")) as u8)}
            else{Register::D((if table{self.f("N")<<4|self.f("Vn")}else{self.f("D")<<4|self.f("Vd")}) as u8)};
        Some((first,count,stride))
    }
    fn register_iter(&self, p: &Part) -> Option<impl Iterator<Item=Register>> {
        let sym = p.symbol;
        let (mut mask,start,count,stride,class) = if let Some(mask)=self.register_mask(p) {
            (mask&0xffff,0,(mask&0xffff).count_ones(),0,0)
        } else if sym == "<single_register_list>" { (0,self.f("Rt"),1,1,3) }
        else if let Some((first,count,stride))=self.register_sequence(p) {
            match first{Register::S(n)=>(0,u32::from(n),count,stride,1),Register::D(n)=>(0,u32::from(n),count,stride,2),_=>return None}
        } else {return None};
        // Preserve the exact size hint so details can allocate each list once.
        Some((0..count).map(move|index| {
            if class==0 {
                let n=mask.trailing_zeros();mask&=mask-1;return Register::Gpr(n as u8)
            }
            let n=(start+index*stride) as u8;
            match class {1=>Register::S(n),2=>Register::D(n),_=>Register::Gpr(n)}
        }))
    }

    fn registers(&self,p:&Part)->Option<Vec<Register>> {self.register_iter(p).map(Iterator::collect)}
    fn text_value(&self,p:&Part,address:u64)->Result<String,FormatError> {
        let mut output=String::new();self.text_value_into(p,address,&mut output)?;Ok(output)
    }
    fn text_value_into(&self, p: &Part, address: u64, output:&mut String) -> Result<(), FormatError> {
        let error = || FormatError { encoding: self.encoding_id(), symbol: p.symbol };
        macro_rules! emit {($($arg:tt)*)=>{ {let _=write!(output,$($arg)*);return Ok(())} }}
        macro_rules! dec {($value:expr)=>{ {let _=number_text::unsigned(output,($value) as u64);return Ok(())} }}
        macro_rules! hex {($value:expr)=>{ {let _=number_text::hex(output,($value) as u64);return Ok(())} }}
        macro_rules! push {($text:expr)=>{ {output.push_str($text);return Ok(())} }}
        if p.symbol=="<Rt>" && self.mnemonic().starts_with("VMRS") && self.value(p)==15 && self.f("reg")==1 {push!("apsr_nzcv")}
        if p.symbol=="<Rt>" && self.mnemonic().starts_with("MRC") && self.value(p)==15 {push!("apsr_nzcv")}
        if let Some(r)=self.scalar_register(p) {
            if !r.valid() || p.symbol.starts_with("<Q") && self.value(p)&1!=0 {return Err(error())}
            r.write_name(output);if p.symbol.contains("[x]"){output.push('[');let _=number_text::unsigned(output,u64::from(self.lane_index()));output.push(']');}return Ok(())
        }
        if let Some(rs)=self.register_iter(p) {
            output.push('{');let mut first=true;
            for r in rs {
                if !r.valid(){return Err(error())}
                if !first{output.push_str(", ")}first=false;r.write_name(output);
                if p.symbol=="<list>" && self.field("index_align").is_some(){output.push('[');let _=number_text::unsigned(output,u64::from(self.lane_index()));output.push(']');}
                else if p.symbol=="<list>" && self.encoding_id().contains("_a_"){output.push_str("[]")}
            }
            if first{return Err(error())}output.push('}');return Ok(())
        }
        if p.symbol=="<size>" && self.field("imm4").is_some() {dec!(self.element_size())}
        if p.symbol=="<size>" && p.values.is_empty() && self.field("imm6").is_some() {dec!(1u32<< (31-self.f("imm6").max(1).leading_zeros()))}
        if p.symbol=="<index>" && self.field("size").is_some() {dec!(self.lane_index())}
        if p.symbol=="<type>" && self.mnemonic().starts_with("VQSHLU") {push!("s")}
        if p.symbol=="<spec_reg>" && self.mnemonic().starts_with("MSR") {
            let mask=self.f("mask");output.push_str(if self.f("R")==0 {"cpsr_"}else{"spsr_"});
            for (bit,name) in [(1,"c"),(2,"x"),(4,"s"),(8,"f")] {if mask&bit!=0{output.push_str(name)}}return Ok(())
        }
        if let Some(row)=p.values.iter().find(|row|row.checks.iter().all(|c|extract(self.raw(),c.bits)&c.mask==c.value)) {
            if matches!(row.text,"reserved"|"unallocated"|"undefined"|"unpredictable") {if p.symbol=="<option>"{output.push('#');dec!(self.value(p))}return Err(error())}
            if row.text=="[absent]"{return Ok(())}
            let start=output.len();
            if row.text=="[present]" {output.push_str(p.symbol);output[start..].make_ascii_lowercase();}
            else {
                // Both replacements shorten the borrowed table spelling.
                for (i,piece) in row.text.split("cpsr|apsr").enumerate() {
                    if i!=0{output.push_str("cpsr")}
                    for (j,part) in piece.split("<type>").enumerate() {if j!=0{output.push_str(if self.f("U")==0{"s"}else{"u"})}output.push_str(part)}
                }
            }
            return Ok(())
        }
        let mut value=self.value(p);
        match p.symbol {
            "<q>"=>push!(if self.mode==Mode::Thumb&&self.length==4&&self.form().wide{".w"}else{""}),
            "+"=>return Ok(()),
            "<c>"=>push!(condition_name(self.condition())),
            "<cond>"=>push!(condition_name(self.f("firstcond") as u8)),
            "+/-"=>push!(if self.f("U")!=0{""}else{"-"}),
            "!"=>push!(if self.writeback(){"!"}else{""}),
            "IA"=>push!("ia"),".32"|".64"=>push!(if p.prefix.ends_with('.') {&p.symbol[1..]}else{p.symbol}),
            "<label>"=>{
                if let Some(target)=self.branch_target(address){output.push('#');hex!(target)}
                let imm=if p.bits.is_empty(){self.field("imm12").unwrap_or(self.f("i")<<11|self.f("imm3")<<8|self.f("imm8"))}else{value};
                if self.mnemonic().starts_with("ADR") {
                    let imm=if self.mode==Mode::Arm{(imm&255).rotate_right(((imm>>8)&15)*2)}else if self.length==2{imm*4}else{imm};
                    let add=!matches!(self.encoding_id(),"ADR_A2"|"ADR_T2");
                    let pc=(address as u32).wrapping_add(if self.mode==Mode::Arm{8}else{4})&!3;
                    output.push('#');hex!(if add{pc.wrapping_add(imm)}else{pc.wrapping_sub(imm)})
                }
                let offset=if self.mode==Mode::Thumb&&self.length==2{imm*4}else{imm*p.scale};
                output.push_str("[pc, #");if self.field("U").unwrap_or(1)==0{output.push('-')}let _=number_text::unsigned(output,u64::from(offset));output.push(']');return Ok(())
            }
            "<shift>" if self.shift_amount().is_some()=>{
                let kind=self.f("stype");let n=self.shift_amount().unwrap_or(0);
                match (kind,n){(0,0)=>return Ok(()),(3,0)=>push!("rrx"),_=>{output.push_str(["lsl","lsr","asr","ror"][kind as usize]);output.push_str(" #");dec!(if n==0{32}else{n})}}
            }
            "<shift>"|"<type>" if self.field("stype").is_some()||!self.mnemonic().starts_with('V')=>push!(["lsl","lsr","asr","ror"][(value&3) as usize]),
            "<iflags>"=>{if self.f("A")!=0{output.push('a')}if self.f("I")!=0{output.push('i')}if self.f("F")!=0{output.push('f')}return Ok(())},
            "<endian_specifier>"=>push!(if self.f("E")==0{"le"}else{"be"}),
            "<spec_reg>"=>push!(if self.f("R")==0{"apsr"}else{"spsr"}),
            "<option>" if ["DMB","DSB","ISB"].iter().any(|name|self.mnemonic().starts_with(name))=>push!(match value{15=>"sy",14=>"st",11=>"ish",10=>"ishst",7=>"nsh",6=>"nshst",3=>"osh",2=>"oshst",_=>{output.push('#');dec!(value)}}),
            "<option>"=>dec!(value),
            "<coproc>"=>{output.push('p');dec!(value)},"<CRn>"|"<CRm>"=>{output.push('c');dec!(value)},
            "<size>" if self.field("B").is_some()||self.field("opc1").is_some()=>dec!(self.element_size()),
            "<type>" if self.mnemonic().starts_with('V')=>push!(if self.mnemonic().starts_with("VSHLL")&&self.field("size").is_some(){"i"}else if self.f("U")==0||self.mnemonic().starts_with("VQSHLU")||self.mnemonic().starts_with("VQSHRUN")||self.mnemonic().starts_with("VQRSHRUN"){"s"}else{"u"}),
            "<dt>" if self.field("opc1").is_some()=>{if self.element_size()==32{push!("32")}output.push(if self.f("U")==0{'s'}else{'u'});dec!(self.element_size())}
            "<align>"=>{if let Some(bits)=self.alignment_bits(){dec!(bits)}return Ok(())}
            "<size>" if p.bits.is_empty()=>{value=if self.mnemonic().starts_with("VSHLL"){8<<self.f("size")}else if self.field("imm4").is_some(){8<<self.f("imm4").trailing_zeros().min(2)}else if self.field("B").is_some(){if self.f("B")!=0{8}else if self.f("E")!=0{16}else{32}}else if self.field("opc1").is_some(){if self.f("opc1")&2!=0{8}else if self.f("opc2")&1!=0{16}else{32}}else if self.encoding_id().contains("Double")||self.field("sz")==Some(1){64}else{32}}
            "<dt>" if p.bits.is_empty()=>return Ok(()),
            "<amode>"=>push!(match(self.f("P"),self.f("U")){(0,1)=>"ia",(1,1)=>"ib",(0,0)=>"da",_=>"db"}),
            "<x>"|"<y>"|"<z>"=>push!("t"),_=>(),
        }
        match p.transform {
            Transform::FloatImmediate=>emit!("{:.8}",float_immediate(self.f("imm4H")<<4|self.f("imm4L"))),
            Transform::SimdImmediate=>{if self.f("cmode")==15&&self.f("op")==0{emit!("{:.8}",float_immediate(self.f("i")<<7|self.f("imm3")<<4|self.f("imm4")))}hex!(simd_immediate(self.f("cmode"),self.f("op"),self.f("i")<<7|self.f("imm3")<<4|self.f("imm4")))}
            _=>(),
        }
        value=self.analysis_integer(p,value).ok_or_else(error)?;
        if matches!(p.symbol,"<dt>"|"<dt1>"|"<dt2>"|"<banked_reg>"){return Err(error())}
        dec!(value)
    }
    fn render(&self,address:u64)->Result<(String,Details),FormatError> {
        let mut text=String::with_capacity(64);let details=self.project::<true>(address,true,&mut text)?;Ok((text,details))
    }
    fn validate_part(&self,p:&Part)->Result<(),FormatError>{
        let error=||FormatError{encoding:self.encoding_id(),symbol:p.symbol};
        if let Some(r)=self.scalar_register(p){return if !r.valid()||p.symbol.starts_with("<Q")&&self.value(p)&1!=0{Err(error())}else{Ok(())}}
        if let Some(rs)=self.registers(p){return if rs.is_empty()||rs.iter().any(|r|!r.valid()){Err(error())}else{Ok(())}}
        if let Some(row)=p.values.iter().find(|row|row.checks.iter().all(|c|extract(self.raw(),c.bits)&c.mask==c.value)) {
            return if matches!(row.text,"reserved"|"unallocated"|"undefined"|"unpredictable")&&p.symbol!="<option>"{Err(error())}else{Ok(())}
        }
        if p.symbol=="<dt>" && self.field("opc1").is_some(){return Ok(())}
        if matches!(p.symbol,"<dt1>"|"<dt2>"|"<banked_reg>")||p.symbol=="<dt>"&&!p.bits.is_empty(){return Err(error())}
        Ok(())
    }
    fn project<const DETAILS:bool>(&self, address: u64, render_text:bool, text:&mut String) -> Result<Details, FormatError> {
        let form = self.form();
        let mut groups=OptionalGroups::new();
        let mut operands: Vec<Operand> = Vec::new();
        let mut roles=Vec::new();
        let mut memory: Option<Memory> = None;
        let mut details = Details { operands: Vec::new(), condition: if DETAILS {self.condition()} else {14}, update_flags: DETAILS && self.update_flags(), reads: Vec::new(), writes: Vec::new(), writeback: DETAILS && self.writeback() };
        let mut shift_kind = 0;
        for (index,p) in form.parts.iter().enumerate() {
            let prefix = p.prefix;
            // A post-index operand follows the closing bracket and is not
            // part of the address used for the memory access.
            if DETAILS && prefix.contains(']') {
                if let Some(m)=memory.take() {
                    operands.push(Operand{kind:OperandKind::Memory(m),access:Access::Read,shift:Shift::None,lane:None});roles.push("memory");
                    details.writeback |= prefix.contains(',');
                }
            }
            if DETAILS && prefix.contains('[') && (p.symbol=="<Rn>" || prefix.contains("SP") || prefix.contains("PC")) {
                memory = Some(Memory {base: Register::Gpr(if prefix.contains("PC") || prefix.contains("pc") {15} else {13}), index: None, displacement:0, subtract:self.field("U")==Some(0),shift:Shift::None});
            }
            let duplicate=prefix.ends_with('{') && form.parts.get(index+1).is_some_and(|next| next.symbol==p.symbol && next.prefix.contains('}') && next.prefix.chars().all(|c|c.is_ascii_whitespace()||matches!(c,','|'}')));
            let scalar=if DETAILS {analysis::value(self,p,address)} else {analysis::Value::Unknown};
            if render_text {
                append_literal(text,&mut groups,prefix);
                let start=text.len();
                if !duplicate{self.text_value_into(p,address,text)?;}
                if !groups.is_empty() && &text[start..]=="0" && self.field("U")!=Some(0) && (p.symbol.starts_with("<imm") || p.symbol=="<amount>"){text.truncate(start);}
                if text[..start].ends_with('#') && text[start..].starts_with('#'){text.remove(start);}
                if text.len()==start{if let Some(group)=groups.last_mut(){group.1=true}}
            }else if !duplicate{self.validate_part(p)?;}
            if duplicate || !DETAILS {continue}
            if memory.is_none() {
                for literal in prefix.split(|c:char| !c.is_ascii_alphabetic()).filter_map(|word|match word {"SP"=>Some(Register::Gpr(13)),"LR"=>Some(Register::Gpr(14)),"PC"=>Some(Register::Gpr(15)),_=>None}) {
                    operands.push(Operand{kind:OperandKind::Register(literal),access:Access::Read,shift:Shift::None,lane:None});
                    roles.push("literal");
                }
            }
            let before=operands.len();
            if let Some(r) = self.scalar_register(p) {
                if let Some(m) = &mut memory {
                    if p.symbol=="<Rn>" {m.base=r} else if p.symbol=="<Rm>" {m.index=Some(r)}
                } else {
                    if p.symbol=="<Rs>" && form.parts.iter().any(|p|p.symbol=="<shift>") {
                        if let Some(last)=operands.last_mut() {last.shift=match shift_kind {0=>Shift::LslReg(r),1=>Shift::LsrReg(r),2=>Shift::AsrReg(r),_=>Shift::RorReg(r)}}
                    }
                    let kind=if p.symbol=="<Rt>" && self.mnemonic().starts_with("VMRS") && r==Register::Gpr(15) && self.f("reg")==1 {OperandKind::SystemRegister(Register::Apsr)}else{OperandKind::Register(r)};
                    operands.push(Operand {kind, access:Access::Read, shift:Shift::None,lane:if p.symbol.contains("[x]") {Some(self.lane_index())}else{None}});
                }
            } else if let Some(rs) = self.registers(p) {
                for r in rs { operands.push(Operand {kind:OperandKind::Register(r),access:Access::Read,shift:Shift::None,lane:if self.field("index_align").is_some() && p.symbol=="<list>" {Some(self.f("index_align")>>(self.f("size")+1))}else{None}}); }
            } else if p.symbol=="<shift>" || p.symbol=="<type>" && self.field("stype").is_some() {
                shift_kind = self.field("stype").unwrap_or(self.value(p));
                if p.symbol=="<shift>" && self.shift_amount().is_some() {
                    let n=self.shift_amount().unwrap_or(0);let shift=match (shift_kind,n) {(0,0)=>Shift::None,(0,n)=>Shift::Lsl(n),(1,n)=>Shift::Lsr(if n==0 {32}else{n}),(2,n)=>Shift::Asr(if n==0 {32}else{n}),(3,0)=>Shift::Rrx,(_,n)=>Shift::Ror(n)};
                    if let Some(m)=&mut memory {m.shift=shift}else if let Some(last)=operands.last_mut() {last.shift=shift}
                }
            } else if p.symbol=="<amount>" || p.symbol=="<imm>" && (self.encoding_id().contains("_r_") || self.encoding_id().contains("_rr_")) && self.field("stype").is_some() {
                let n=if let analysis::Value::Integer(n)=scalar{n as u32}else{0};
                // Extend forms (SXTB/UXTH/SXTAB...) encode a rotation, not a shift.
                let shift=if self.field("rotate").is_some() {if n==0 {Shift::None} else {Shift::Ror(n)}} else {match shift_kind {0=>Shift::Lsl(n),1=>Shift::Lsr(n),2=>Shift::Asr(n),_ if n==0=>Shift::Rrx,_=>Shift::Ror(n)}};
                if let Some(m)=&mut memory {m.shift=shift} else if let Some(last)=operands.last_mut() {last.shift=shift}
            } else if p.symbol=="<index>" {
                if let Some(last)=operands.last_mut() {last.lane=Some(self.lane_index())}
            } else if p.symbol=="<label>" {
                if let Some(target)=self.branch_target(address){operands.push(Operand{kind:OperandKind::Immediate(i64::from(target)),access:Access::Read,shift:Shift::None,lane:None})}
                else if self.mnemonic().starts_with("ADR"){if let analysis::Value::Target(target)=scalar{operands.push(Operand{kind:OperandKind::Immediate(i64::from(target)),access:Access::Read,shift:Shift::None,lane:None})}}
                else {let raw=self.value(p);let displacement=if self.mode==Mode::Thumb && self.length==2{raw*4}else{raw*p.scale};operands.push(Operand{kind:OperandKind::Memory(Memory{base:Register::Gpr(15),index:None,displacement:displacement as i32,subtract:self.field("U")==Some(0),shift:Shift::None}),access:Access::Read,shift:Shift::None,lane:None})}
            } else if p.symbol.starts_with("<imm") || matches!(p.symbol,"<const>"|"<width>"|"<lsb>"|"<fbits>") {
                match scalar {
                    analysis::Value::Integer(n)=>if let Some(m)=&mut memory{m.displacement=n as i32}else{operands.push(Operand{kind:OperandKind::Immediate(n),access:Access::Read,shift:Shift::None,lane:None})},
                    analysis::Value::Float(n)=>operands.push(Operand{kind:OperandKind::FloatingPoint(n),access:Access::Read,shift:Shift::None,lane:None}),_=>{}
                }
            } else if p.symbol=="<spec_reg>" {
                let register=if self.mnemonic().starts_with("MSR"){Some(if self.f("R")==0{Register::Cpsr}else{Register::Spsr})}
                    else if let analysis::Value::Symbol(s)=scalar{match s.split('_').next().unwrap_or(""){s if s.eq_ignore_ascii_case("cpsr")=>Some(Register::Cpsr),s if s.eq_ignore_ascii_case("apsr")=>Some(Register::Apsr),s if s.eq_ignore_ascii_case("spsr")=>Some(Register::Spsr),s if s.eq_ignore_ascii_case("fpscr")=>Some(Register::Fpscr),_=>None}}
                    else {Some(if self.f("R")==0{Register::Apsr}else{Register::Spsr})};
                operands.push(Operand{kind:register.map_or(OperandKind::Other,OperandKind::SystemRegister),access:Access::Read,shift:Shift::None,lane:None})
            }
            roles.extend(std::iter::repeat_n(p.symbol,operands.len()-before));
            if p.symbol=="!" && self.writeback() {details.writeback=true}
        }
        if render_text{append_literal(text,&mut groups,form.suffix);}
        if let Some(m)=memory.take() {operands.push(Operand{kind:OperandKind::Memory(m),access:Access::Read,shift:Shift::None,lane:None});roles.push("memory")}
        if render_text {
        // No-symbol instructions retain their literal syntax.
        if text.trim().is_empty() {text.clear();text.push_str(self.mnemonic())}
        *text=normalize_text(std::mem::take(text));
        if self.encoding_id()=="MOV_i_A2" || self.encoding_id()=="MOV_i_T3" {if let Some(index)=text.find("mov"){text.insert(index+3,'w')}}
        if matches!(self.encoding_id(),"ADD_i_T4"|"ADD_SP_i_T4"|"SUB_i_T4"|"SUB_SP_i_T3") {text.insert(3,'w')}
        if self.encoding_id().starts_with("IT_") {
            let mask=self.f("mask"); let first=self.f("firstcond");
            text.clear();text.push_str("it");
            for bit in ((mask.trailing_zeros()+1)..4).rev() {text.push(if (mask>>bit)&1==first&1 {'t'}else{'e'})}
            text.push(' ');text.push_str(condition_name(first as u8));
        }
        }
        if !DETAILS {return Ok(details);}
        let name=SemanticName(self.mnemonic());
        details.writeback |= form.suffix.contains('!') || form.parts.iter().any(|p|p.prefix.contains('!'));
        let store=name.starts_with("str")||name.starts_with("stl")||name.starts_with("stm")||name.starts_with("push")||name.starts_with("vpush")||name.starts_with("vst")||name.starts_with("stc")||name.starts_with("fstm");
        let load_multiple=name.starts_with("ldm")||name.starts_with("pop")||name.starts_with("vld")||name.starts_with("vpop");
        let stack=name.starts_with("push")||name.starts_with("pop")||name.starts_with("vpush")||name.starts_with("vpop");
        if stack {details.writeback=true}
        if (stack||load_multiple||name.starts_with("stm")||name.starts_with("vstm")) && !operands.iter().any(|op|matches!(op.kind,OperandKind::Memory(_))) {
            let base=if stack {Register::Gpr(13)}else{Register::Gpr(self.f("Rn") as u8)};
            operands.push(Operand{kind:OperandKind::Memory(Memory{base,index:None,displacement:0,subtract:false,shift:Shift::None}),access:Access::Read,shift:Shift::None,lane:None});roles.push("memory");
        }
        let compare=name.starts_with("cmp")||name.starts_with("cmn")||name.starts_with("tst")||name.starts_with("teq")||self.encoding_id().starts_with("B_")||self.encoding_id().starts_with("BL_")||name.is("bx")||name.starts_with("blx")||name.starts_with("cb")||name.starts_with("vcm")||name.starts_with("mcr");
        for (i,op) in operands.iter_mut().enumerate() {
            let role=roles[i];
            op.access=match op.kind {
                OperandKind::Memory(_) if name.starts_with("swp")=>Access::ReadWrite,
                OperandKind::Memory(_) if store=>Access::Write,
                OperandKind::Memory(_)=>Access::Read,
                OperandKind::Register(_) if role=="<Rn>" && (load_multiple||store)=>if details.writeback {Access::ReadWrite}else{Access::Read},
                OperandKind::Register(_) if load_multiple && role!="<Rm>"=>Access::Write,
                OperandKind::Register(_) if role=="<Rd>" && (name.starts_with("strex")||name.starts_with("stlex"))=>Access::Write,
                OperandKind::Register(_) if ["vtrn","vzip","vuzp","vswp"].iter().any(|prefix|name.starts_with(prefix))=>Access::ReadWrite,
                OperandKind::Register(_) if !store&&!compare && (i==0 || matches!(role,"<Rt2>"|"<RdLo>"|"<RdHi>"|"<Sm1>"))=>if op.lane.is_some() || matches!(role,"<Rdn>"|"<Rdm>"|"<Ddm>"|"<Sdm>") || form.parts.iter().filter(|p|p.symbol==role).count()>1 || ["vmla","vmls","vaba","vfma","vfms","vqdmla","vqdmls","vqrdmla","vqrdmls","vsdot","vudot","vusdot","vsmmla","vummla","vusmmla","vpadal","umlal","smlal","umaal","bfi"].iter().any(|prefix|name.starts_with(prefix)) || ["vbit","vbif","vbsl"].iter().any(|s|name.is(s)) {Access::ReadWrite}else{Access::Write},
                OperandKind::SystemRegister(_) if name.starts_with("msr")||name.starts_with("vmsr")||name.starts_with("vmrs")&&i==0=>Access::Write,
                _=>Access::Read
            };
            if let OperandKind::Register(r)|OperandKind::SystemRegister(r)=op.kind {
                if op.access.is_readable()&&!details.reads.contains(&r) {details.reads.push(r)}
                if op.access.is_writable()&&!details.writes.contains(&r) {details.writes.push(r)}
            }
            if let OperandKind::Memory(m)=op.kind {details.reads.push(m.base);if let Some(r)=m.index {details.reads.push(r)};if details.writeback {details.writes.push(m.base)}}
        }
        if self.update_flags() {details.writes.push(Register::Apsr)}
        if name.starts_with("v") && !name.starts_with("vmrs") && !name.starts_with("vmsr") {details.reads.push(Register::Fpscr);details.writes.push(Register::Fpscr)}
        if name.starts_with("bl") {details.writes.push(Register::Gpr(14))}
        details.operands=operands;
        Ok(details)
    }
}


// Architectural spellings are ASCII. Retain the owned allocation while
// lowercasing, collapsing whitespace and closing punctuation in one pass.
fn normalize_text(mut text:String)->String {
    if !text.is_ascii() {
        let mut index=0;
        while index<text.len() {
            let ch=text[index..].chars().next().unwrap();let width=ch.len_utf8();
            if ch.is_whitespace() && !ch.is_ascii(){text.replace_range(index..index+width," ");index+=1;}else{index+=width;}
        }
    }
    let mut bytes=text.into_bytes();let mut written=0;let mut space=false;
    for read in 0..bytes.len() {
        let byte=bytes[read];
        if byte.is_ascii_whitespace() || byte==0x0b {space=true;continue;}
        if space && written!=0 && !matches!(byte,b']'|b',') {bytes[written]=b' ';written+=1;}
        space=false;bytes[written]=byte.to_ascii_lowercase();written+=1;
    }
    bytes.truncate(written);
    String::from_utf8(bytes).expect("ASCII normalization preserves UTF-8")
}

struct SemanticName(&'static str);
impl SemanticName {
    fn starts_with(&self,prefix:&str)->bool{self.0.get(..prefix.len()).is_some_and(|s|s.eq_ignore_ascii_case(prefix))}
    fn is(&self,name:&str)->bool{self.0.split(['{','<','.',' ']).next().is_some_and(|s|s.eq_ignore_ascii_case(name))}
}

/// Encode exact fields and serialize using instruction-state-aware byte order.
pub fn encode(encoding_id: &str, fields: &[(&str,u64)], endian: Endian) -> Result<Vec<u8>, encoders::EncodeError> {
    let word=encoders::encode_with_fields(encoding_id,fields)?;
    let form=&FORMS[FORMS.binary_search_by_key(&encoding_id,|f|f.id).map_err(|_|encoders::EncodeError::UnknownEncoding(encoding_id.into()))?];
    let half=|v:u16|match endian {Endian::Little=>v.to_le_bytes(),Endian::Big=>v.to_be_bytes()};
    Ok(if form.width==16 {half(word as u16).to_vec()} else if form.thumb {[half((word>>16) as u16),half(word as u16)].concat()} else {match endian {Endian::Little=>word.to_le_bytes(),Endian::Big=>word.to_be_bytes()}.to_vec()})
}

#[cfg(test)]
mod form_index_tests {
    use super::*;
    #[test]
    fn text_only_matches_combined_presentation_in_all_instruction_banks() {
        let check = |d:Decoded| {
            assert_eq!(d.format(0x1234), d.presentation(0x1234).map(|pair| pair.0), "{}", d.encoding_id());
        };
        for i in 0..a32::catalog_entry_count() {
            let entry=a32::catalog_entry(i).unwrap();
            for word in [entry.value,entry.value|!entry.mask] {
                if let Ok(d)=a32::decode(word) {check(Decoded{encoding:Encoding::Arm(d),mode:Mode::Arm,length:4});}
            }
        }
        for i in 0..t16::catalog_entry_count() {
            let entry=t16::catalog_entry(i).unwrap();
            for word in [entry.value,(entry.value|!entry.mask)&0xffff] {
                if let Ok(d)=t16::decode(word) {check(Decoded{encoding:Encoding::Thumb16(d),mode:Mode::Thumb,length:2});}
            }
        }
        for i in 0..t32::catalog_entry_count() {
            let entry=t32::catalog_entry(i).unwrap();
            for word in [entry.value,entry.value|!entry.mask] {
                if let Ok(d)=t32::decode(word) {check(Decoded{encoding:Encoding::Thumb32(d),mode:Mode::Thumb,length:4});}
            }
        }
    }
    #[test]
    fn in_place_normalization_preserves_text_rules() {
        let tokens=["a","B"," ","\t","\n","\x0b","[","]",",","#","İ","é","\u{a0}"];
        let mut state=0x815d_42e1_u32;
        for _ in 0..2048 {
            let mut input=String::new();
            for _ in 0..16 {
                state=state.wrapping_mul(1664525).wrapping_add(1013904223);
                input.push_str(tokens[(state as usize)%tokens.len()]);
            }
            let expected=input.to_ascii_lowercase().split_whitespace().collect::<Vec<_>>().join(" ").replace(" ]","]").replace(" ,",",");
            assert_eq!(normalize_text(input),expected);
        }
    }
    #[test]
    fn decoder_ordinals_reopen_the_same_print_forms() {
        assert_eq!(A32_FORM_INDICES.len(), a32::catalog_entry_count());
        for (i, &index) in A32_FORM_INDICES.iter().enumerate() {
            assert_eq!(FORMS[index as usize].id, a32::catalog_entry(i).unwrap().encoding_id);
        }
        assert_eq!(T16_FORM_INDICES.len(), t16::catalog_entry_count());
        for (i, &index) in T16_FORM_INDICES.iter().enumerate() {
            assert_eq!(FORMS[index as usize].id, t16::catalog_entry(i).unwrap().encoding_id);
        }
        assert_eq!(T32_FORM_INDICES.len(), t32::catalog_entry_count());
        for (i, &index) in T32_FORM_INDICES.iter().enumerate() {
            assert_eq!(FORMS[index as usize].id, t32::catalog_entry(i).unwrap().encoding_id);
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn architectural_halfword_order_and_signed_targets() {
        for (b,mode,target) in [(&[0x02,0,0,0xeb][..],Mode::Arm,0x1010),(&[0,0xf0,0,0xf8][..],Mode::Thumb,0x1004),(&[0xff,0xf7,0xfc,0xff][..],Mode::Thumb,0xffc)] {
            let d=decode(b,mode,Endian::Little).unwrap();assert_eq!(d.branch_target(0x1000),Some(target));
            let fields:Vec<_>=d.encoding_fields().collect();
            assert_eq!(encode(d.encoding_id(),&fields,Endian::Little).unwrap(),b);
            let big=encode(d.encoding_id(),&fields,Endian::Big).unwrap();let be=decode(&big,mode,Endian::Big).unwrap();assert_eq!(be.raw(),d.raw());
        }
        assert_eq!(decode(&[0,0xf0],Mode::Thumb,Endian::Little).unwrap_err(),DecodeError::Truncated);
        assert_eq!(decode(&[0,0xbf],Mode::Thumb,Endian::Little).unwrap().format(0).unwrap(),"nop");
    }
    #[test]
    fn integer_and_simd_operand_regressions() {
        for (word,expected) in [
            (0xe3000000,"movw r0, #0"),
            (0xe14000d0,"ldrd r0, r1, [r0, #-0]"),
            (0xe6ef0070,"uxtb r0, r0 "),
            (0xeeb00b00,"vmov.f64 d0, #2.00000000"),
            (0xf2800110,"vorr.i32 d0, #0x0"),
            (0xf2000110,"vand d0, d0, d0"),
            (0xf3e3795a,"vqrshrn.u64 d23, q5, #29"),
            (0xf3e36a1b,"vshll.u32 q11, d11, #3"),
            (0xf4a0000f,"vld1.8 {d0[0]}, [r0]"),
            (0xf4622aef,"vld1.64 {d18, d19}, [r2:128]"),
        ] {
            let d=decode(&u32::to_le_bytes(word),Mode::Arm,Endian::Little).unwrap();
            assert_eq!(d.format(0x1000).unwrap().trim(),expected.trim(),"{}",d.encoding_id());
        }
        let d=decode(&[0,0x30],Mode::Thumb,Endian::Little).unwrap();
        assert!(d.update_flags());assert_eq!(d.format(0).unwrap(),"adds r0, #0");
        let d=decode(&[0xff,0xf7,0xfc,0xff],Mode::Thumb,Endian::Little).unwrap();
        assert!(!d.update_flags(),"branch sign bit is not a flag-write bit");
    }
    #[test]
    fn structured_effects_distinguish_bit_clear_from_branch_and_store_status() {
        let d=decode(&0xe3c10001_u32.to_le_bytes(),Mode::Arm,Endian::Little).unwrap();
        let details=d.details(0).unwrap();
        assert!(details.writes.contains(&Register::Gpr(0)));
        assert!(details.reads.contains(&Register::Gpr(1)));
        let d=decode(&0xf2800110_u32.to_le_bytes(),Mode::Arm,Endian::Little).unwrap();
        let details=d.details(0).unwrap();assert!(details.reads.contains(&Register::D(0)));assert!(details.writes.contains(&Register::D(0)));
        let d=decode(&0xe1820f91_u32.to_le_bytes(),Mode::Arm,Endian::Little).unwrap();
        let details=d.details(0).unwrap();
        assert!(details.writes.contains(&Register::Gpr(0)));
        assert!(details.reads.contains(&Register::Gpr(1)));
        assert!(details.operands.iter().any(|op|matches!(op.kind,OperandKind::Memory(_))&&op.access==Access::Write));
        let d=decode(&0xe8900000_u32.to_le_bytes(),Mode::Arm,Endian::Little).unwrap();
        assert!(d.format(0).is_err(),"empty register lists are unpredictable");
    }
    #[test]
    fn shifted_register_stack_and_status_accesses() {
        let d=decode(&0xe0010312_u32.to_le_bytes(),Mode::Arm,Endian::Little).unwrap();
        let details=d.details(0).unwrap();
        assert!(details.operands.iter().any(|op|op.kind==OperandKind::Register(Register::Gpr(2))&&op.shift==Shift::LslReg(Register::Gpr(3))));
        assert!(details.reads.contains(&Register::Gpr(3)));
        for (word,access) in [(0xed2d8b04_u32,Access::Write),(0xecbd8b04,Access::Read)] {
            let d=decode(&word.to_le_bytes(),Mode::Arm,Endian::Little).unwrap();
            let details=d.details(0).unwrap();
            assert!(details.reads.contains(&Register::Gpr(13)));
            assert!(details.writes.contains(&Register::Gpr(13)));
            assert!(details.operands.iter().any(|op|matches!(op.kind,OperandKind::Memory(m) if m.base==Register::Gpr(13))&&op.access==access));
            assert_eq!(details.writes.contains(&Register::D(8)),access==Access::Read);
            assert_eq!(details.reads.contains(&Register::D(8)),access==Access::Write);
        }
        for (word,fpscr_access) in [(0xeef10a10_u32,Access::Read),(0xeee10a10,Access::Write)] {
            let d=decode(&word.to_le_bytes(),Mode::Arm,Endian::Little).unwrap();
            let details=d.details(0).unwrap();
            assert!(details.operands.iter().any(|op|op.kind==OperandKind::SystemRegister(Register::Fpscr)&&op.access==fpscr_access));
            assert_eq!(details.writes.contains(&Register::Gpr(0)),fpscr_access==Access::Read);
            assert_eq!(details.reads.contains(&Register::Gpr(0)),fpscr_access==Access::Write);
        }
        let d=decode(&0xeef1fa10_u32.to_le_bytes(),Mode::Arm,Endian::Little).unwrap();
        assert_eq!(d.format(0).unwrap(),"vmrs apsr_nzcv, fpscr");
        let details=d.details(0).unwrap();
        assert!(details.writes.contains(&Register::Apsr));
        assert!(!details.writes.contains(&Register::Gpr(15)));
        let d=decode(&0xf3b20081_u32.to_le_bytes(),Mode::Arm,Endian::Little).unwrap();
        let details=d.details(0).unwrap();
        for r in [Register::D(0),Register::D(1)] {assert!(details.reads.contains(&r)&&details.writes.contains(&r));}
    }
    #[test]
    fn post_index_updates_are_separate_from_access_addresses() {
        for (word,offset) in [(0xe4910004_u32,0),(0xe5b10004,4)] {
            let d=decode(&word.to_le_bytes(),Mode::Arm,Endian::Little).unwrap();
            let details=d.details(0).unwrap();
            assert!(details.operands.iter().any(|op|matches!(op.kind,OperandKind::Memory(m) if m.base==Register::Gpr(1)&&m.displacement==offset)));
            assert!(details.writes.contains(&Register::Gpr(1)));
        }
        let d=decode(&0xf4200701_u32.to_le_bytes(),Mode::Arm,Endian::Little).unwrap();
        let details=d.details(0).unwrap();
        assert!(details.operands.iter().any(|op|matches!(op.kind,OperandKind::Memory(m) if m.base==Register::Gpr(0)&&m.index.is_none())));
        assert!(details.reads.contains(&Register::Gpr(1)));
        assert!(details.writes.contains(&Register::Gpr(0)));
    }
    #[test]
    fn adr_subtraction_and_extend_rotations_follow_encoding_fields() {
        for (word,target) in [(0xe28f0004_u32,0x100c),(0xe24f0004,0x1004)] {
            let d=decode(&word.to_le_bytes(),Mode::Arm,Endian::Little).unwrap();
            assert_eq!(d.format(0x1000).unwrap(),format!("adr r0, #0x{target:x}"));
        }
        for (first,target) in [(0xf20f_u16,0x1008),(0xf2af,0x1000)] {
            let mut bytes=first.to_le_bytes().to_vec();bytes.extend(0x0004_u16.to_le_bytes());
            let d=decode(&bytes,Mode::Thumb,Endian::Little).unwrap();
            assert_eq!(d.format(0x1000).unwrap(),format!("adr.w r0, #0x{target:x}"));
        }
        for rotation in 0..4_u32 {
            let expected=if rotation==0 {Shift::None} else {Shift::Ror(rotation*8)};
            let arm=(0xe6ef0071_u32|(rotation<<10)).to_le_bytes();
            let second=(0xf081_u16|((rotation as u16)<<4)).to_le_bytes();
            let thumb=[0x5f,0xfa,second[0],second[1]];
            for (bytes,mode) in [(&arm[..],Mode::Arm),(&thumb[..],Mode::Thumb)] {
                let d=decode(bytes,mode,Endian::Little).unwrap();
                assert!(d.details(0).unwrap().operands.iter().any(|op|op.kind==OperandKind::Register(Register::Gpr(1))&&op.shift==expected),"{} rotation {rotation}",d.encoding_id());
            }
        }
    }
}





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

