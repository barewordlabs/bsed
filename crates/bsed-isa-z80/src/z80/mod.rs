//! Z80/Z180 codec with exact unbounded index-prefix framing.
#![cfg_attr(rustfmt, rustfmt::skip)]
mod core;
pub use core::{
    catalog_entry, encoding_count, profile, representative, BitSlice, Constraint, Encoding, Error,
    representative_with_seed, ByteFilter, Described, Domain, Hole, HoleDomain, OperandSpan, Position,
    Decoded as DecodedBody, Assembler as BodyAssembler, Template as BodyTemplate, describe as describe_body, describe_with_features as describe_body_with_features,
    decode_with_features as decode_body_with_features,
    Operand, ARCHITECTURE, ENCODINGS, FEATURE_SETS, MAX_OPERANDS, UNSUPPORTED,
};
#[derive(Clone, Debug)]
pub struct Decoded {
    pub encoding_index: usize,
    pub values: [i128; MAX_OPERANDS],
    pub length: usize,
    pub prefixes: Vec<u8>,
    pub body: Vec<u8>,
}
impl Decoded {
    pub fn encoding(&self) -> &'static Encoding {
        &ENCODINGS[self.encoding_index]
    }
    fn core(&self) -> core::Decoded {
        core::Decoded::from_parts(self.encoding_index, self.values, &self.body)
    }
    pub fn operands(&self) -> impl Iterator<Item = (&'static Operand, i128)> + '_ {
        self.encoding()
            .operands
            .iter()
            .zip(self.values.iter().copied())
    }
    pub fn operand(&self, name: &str) -> Option<i128> {
        self.core().operand(name)
    }
    pub fn canonical_format(&self, address: u64) -> String {
        self.core()
            .format((address.wrapping_add(self.prefixes.len() as u64)) & 65535)
            .replace("+-", "-")
    }
    pub fn format(&self, address: u64) -> String {
        let mut text = self.canonical_format(address);
        if match assemble_core(
            &text,
            (address.wrapping_add(self.prefixes.len() as u64)) & 65535,
            "",
            None,
        ) {
            Ok(v) => v.first() != Some(&self.body),
            Err(_) => true,
        } {
            text = format!("enc[{}] {}", self.encoding().id, text);
        }
        if !self.prefixes.is_empty() {
            let hex = self
                .prefixes
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>();
            text = format!("prefix[{hex}] {text}");
        }
        text
    }
    pub fn branch_target(&self, address: u64) -> Option<u64> {
        let at = (address.wrapping_add(self.prefixes.len() as u64)) & 65535;
        if let Some(target) = self.core().branch_target(at) {
            return Some(target);
        }
        if self.encoding().flow_control.contains("branch")
            || self.encoding().flow_control.contains("call")
        {
            if let Some((_, v)) = self
                .operands()
                .find(|(o, _)| o.name == "target" || o.name == "vector")
            {
                return Some(v as u64 & 65535);
            }
        }
        match self.encoding().mnemonic {
            "ldir" | "lddr" | "cpir" | "cpdr" | "inir" | "indr" | "otir" | "otdr" | "otimr"
            | "otdmr" => Some(at),
            _ => None,
        }
    }
    pub fn reencode(&self) -> Result<Vec<u8>, Error> {
        encode_with_prefixes(
            self.encoding().id,
            &self.values[..self.encoding().operands.len()],
            &self.prefixes,
        )
    }
    pub fn reencode_into(&self, output: &mut [u8]) -> Result<usize, Error> {
        let b = self.reencode()?;
        if output.len() < b.len() {
            return Err(Error::BufferTooSmall);
        }
        output[..b.len()].copy_from_slice(&b);
        Ok(b.len())
    }
}
pub fn decode(src: &[u8]) -> Result<Decoded, Error> {
    decode_with_features(src, None)
}
fn hex_nibble(n: u8) -> u8 {
    match n & 0xf {
        d @ 0..=9 => b'0' + d,
        d => b'a' + (d - 10),
    }
}
fn catalog_has_id2(a: u8, b: u8) -> bool {
    let buf = [hex_nibble(a >> 4), hex_nibble(a), hex_nibble(b >> 4), hex_nibble(b)];
    let Ok(s) = std::str::from_utf8(&buf) else { return false };
    catalog_entry(s).is_some()
}
fn catalog_has_ddcb(prefix: u8, op: u8) -> bool {
    let buf = [
        hex_nibble(prefix >> 4),
        hex_nibble(prefix),
        b'c',
        b'b',
        hex_nibble(op >> 4),
        hex_nibble(op),
    ];
    let Ok(s) = std::str::from_utf8(&buf) else { return false };
    catalog_entry(s).is_some()
}
fn frame_prefix(src: &[u8]) -> Result<(usize, usize), Error> {
    let mut p = 0;
    while p < src.len() && (src[p] == 0xdd || src[p] == 0xfd) {
        p += 1;
    }
    if p == src.len() {
        return Err(Error::Truncated);
    }
    let mut ignored = p;
    let mut start = p;
    if p > 0 && src[p] != 0xed {
        if src[p] == 0xcb {
            if src.len() < p + 3 {
                return Err(Error::Truncated);
            }
            ignored = p - 1;
            start = p - 1;
        } else if catalog_has_id2(src[p - 1], src[p]) {
            ignored = p - 1;
            start = p - 1;
        }
    }
    if ARCHITECTURE == "z180" && ignored != 0 {
        return Err(Error::Unknown);
    }
    let body = &src[start..];
    let known = match body[0] {
        0xcb | 0xed => {
            if body.len() < 2 {
                return Err(Error::Truncated);
            }
            catalog_has_id2(body[0], body[1])
        }
        0xdd | 0xfd => {
            if body.len() < 2 {
                return Err(Error::Truncated);
            }
            if body[1] == 0xcb {
                if body.len() < 4 {
                    return Err(Error::Truncated);
                }
                catalog_has_ddcb(body[0], body[3])
            } else {
                catalog_has_id2(body[0], body[1])
            }
        }
        _ => catalog_has_id2(0, body[0]),
    };
    if !known {
        return Err(Error::Unknown);
    }
    Ok((ignored, start))
}
pub fn decode_with_features(src: &[u8], active: Option<&[&str]>) -> Result<Decoded, Error> {
    let (ignored, start) = frame_prefix(src)?;
    let body = &src[start..];
    let d = core::decode_with_features(body, active)?;
    Ok(Decoded {
        encoding_index: d.encoding_index,
        values: d.values,
        length: ignored + d.length,
        prefixes: src[..ignored].to_vec(),
        body: src[start..start + d.length].to_vec(),
    })
}
pub fn encode_into(index: usize, values: &[i128], output: &mut [u8]) -> Result<usize, Error> {
    core::encode_into(index, values, output)
}
pub fn encode(id: &str, values: &[i128]) -> Result<Vec<u8>, Error> {
    encode_with_prefixes(id, values, &[])
}
pub fn encode_with_prefixes(id: &str, values: &[i128], prefixes: &[u8]) -> Result<Vec<u8>, Error> {
    if prefixes.iter().any(|p| *p != 0xdd && *p != 0xfd) {
        return Err(Error::Operand);
    }
    let b = core::encode(id, values)?;
    let mut all = prefixes.to_vec();
    all.extend(&b);
    let d = decode(&all)?;
    if d.length != all.len() || d.prefixes.len() != prefixes.len() || d.body != b {
        return Err(Error::Operand);
    }
    Ok(all)
}
fn qualifiers(text: &str) -> Result<(Vec<u8>, String, String), Error> {
    let mut text = text.trim();
    let mut prefix = Vec::new();
    let mut id = String::new();
    if text.to_ascii_lowercase().starts_with("prefix[") {
        let p = text.find(']').ok_or(Error::Syntax)?;
        let hex = text[7..p]
            .to_ascii_lowercase()
            .replace("0x", "")
            .replace([' ', ','], "");
        if !hex.is_ascii() || hex.len() % 2 != 0 {
            return Err(Error::Syntax);
        }
        for i in (0..hex.len()).step_by(2) {
            let b = u8::from_str_radix(&hex[i..i + 2], 16).map_err(|_| Error::Syntax)?;
            if b != 0xdd && b != 0xfd {
                return Err(Error::Operand);
            }
            prefix.push(b);
        }
        text = text[p + 1..].trim();
    }
    if text.to_ascii_lowercase().starts_with("enc[") {
        let p = text.find(']').ok_or(Error::Syntax)?;
        id = text[4..p].to_ascii_lowercase();
        text = text[p + 1..].trim();
    }
    Ok((prefix, id, text.to_owned()))
}
fn assembly_text(s: &str) -> String {
    fn literal(s: &str) -> String {s.to_ascii_lowercase().replace("sli ", "sll ").replace("af_", "af'").replace("ix-", "ix+-").replace("iy-", "iy+-")}
    let mut out=String::new();let mut rest=s;
    while let Some(i)=rest.find('$'){
        out.push_str(&literal(&rest[..i]));rest=&rest[i..];
        let end=if rest.starts_with("${"){rest.find('}').map(|j|j+1).unwrap_or(rest.len())}else{1+rest[1..].bytes().take_while(|b|b.is_ascii_alphanumeric()||*b==b'_'||*b==b':').count()};
        out.push_str(&rest[..end]);rest=&rest[end..];
    }
    out.push_str(&literal(rest));out
}
fn ordered(mut out: Vec<Vec<u8>>) -> Vec<Vec<u8>> {
    fn rank(b: &[u8]) -> u8 {
        if b.len() == 4
            && (b[0] == 0xdd || b[0] == 0xfd)
            && b[1] == 0xcb
            && b[3] & 0xc0 == 0x40
            && b[3] & 7 != 6
        {
            1
        } else {
            0
        }
    }
    out.sort_by(|a, b| {
        a.len()
            .cmp(&b.len())
            .then(rank(a).cmp(&rank(b)))
            .then(a.cmp(b))
    });
    out.dedup();
    out
}
fn assemble_core(
    text: &str,
    address: u64,
    id: &str,
    active: Option<&[&str]>,
) -> Result<Vec<Vec<u8>>, Error> {
    let text = assembly_text(text);
    let all = if address == 0 && active.is_none() {
        core::assemble(&text)?
    } else {
        core::assemble_with_features(&text, address, active)?
    };
    let out = ordered(
        all.into_iter()
            .filter(|b| id.is_empty() || core::decode(b).is_ok_and(|d| d.encoding().id == id))
            .collect(),
    );
    if out.is_empty() {
        Err(Error::Syntax)
    } else {
        Ok(out)
    }
}
pub fn assemble(text: &str) -> Result<Vec<Vec<u8>>, Error> {
    assemble_at(text, 0)
}
pub fn assemble_at(text: &str, address: u64) -> Result<Vec<Vec<u8>>, Error> {
    assemble_with_features(text, address, None)
}
pub fn assemble_with_features(
    text: &str,
    address: u64,
    active: Option<&[&str]>,
) -> Result<Vec<Vec<u8>>, Error> {
    let (prefix, id, body) = qualifiers(text)?;
    let all = assemble_core(
        &body,
        (address.wrapping_add(prefix.len() as u64)) & 65535,
        &id,
        active,
    )?;
    let mut out = Vec::new();
    for b in all {
        let mut raw = prefix.clone();
        raw.extend(&b);
        if decode_with_features(&raw, active)
            .is_ok_and(|d| d.length == raw.len() && d.prefixes.len() == prefix.len() && d.body == b)
        {
            out.push(raw);
        }
    }
    if out.is_empty() {
        Err(Error::Operand)
    } else {
        Ok(out)
    }
}
#[derive(Clone, Debug)]
pub struct Template {
    inner: core::Template,
    prefixes: Vec<u8>,
    id: String,
}
impl Template {
    pub fn parse(text: &str) -> Result<Self, Error> {
        Self::parse_at(text, 0)
    }
    pub fn parse_at(text: &str, address: u64) -> Result<Self, Error> {
        Self::parse_with_features(text, address, None)
    }
    pub fn parse_with_features(text: &str, address: u64, active: Option<&[&str]>) -> Result<Self, Error> {
        let (prefixes, id, body) = qualifiers(text)?;
        let body = assembly_text(&body);
        let address = (address.wrapping_add(prefixes.len() as u64)) & 65535;
        let inner = core::Template::parse_with_features(&body, address, active)?;
        if !id.is_empty() && catalog_entry(&id).is_none() {
            return Err(Error::Unknown);
        }
        Ok(Self {
            inner,
            prefixes,
            id,
        })
    }
    /// Captures borrow names from this template without heap allocation.
    /// Returns instruction length and capture count; a short buffer is left unchanged.
    pub fn matches_into<'a>(
        &'a self,
        src: &[u8],
        captures: &mut [(&'a str, i128)],
    ) -> Result<Option<(usize, usize)>, Error> {
        let Ok((ignored, start)) = frame_prefix(src) else {
            return Ok(None);
        };
        if &src[..ignored] != self.prefixes.as_slice() {
            return Ok(None);
        }
        let body = &src[start..];
        if !self.id.is_empty() {
            let Ok(d) = core::decode(body) else {
                return Ok(None);
            };
            if d.encoding().id != self.id {
                return Ok(None);
            }
        }
        match self.inner.matches_into(body, captures)? {
            Some((body_len, count)) => Ok(Some((ignored + body_len, count))),
            None => Ok(None),
        }
    }
    pub fn matches(&self, src: &[u8]) -> Option<(usize, Vec<(String, i128)>)> {
        let (ignored, start) = frame_prefix(src).ok()?;
        if &src[..ignored] != self.prefixes.as_slice() {
            return None;
        }
        let body = &src[start..];
        if !self.id.is_empty() && core::decode(body).ok()?.encoding().id != self.id {
            return None;
        }
        let (body_len, holes) = self.inner.matches(body)?;
        Some((ignored + body_len, holes))
    }
    pub fn encode(&self, holes: &[(&str, i128)]) -> Result<Vec<Vec<u8>>, Error> {
        let all = self.inner.encode(holes)?;
        let mut out = Vec::new();
        for b in all {
            if !self.id.is_empty() && core::decode(&b).is_ok_and(|d| d.encoding().id != self.id) {
                continue;
            }
            let mut raw = self.prefixes.clone();
            raw.extend(&b);
            if decode(&raw)
                .is_ok_and(|d| d.length == raw.len() && d.prefixes == self.prefixes && d.body == b)
            {
                out.push(raw);
            }
        }
        let out = ordered(out);
        if out.is_empty() {
            Err(Error::Operand)
        } else {
            Ok(out)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_framed_encodings_round_trip() {
        for (i, e) in ENCODINGS.iter().enumerate() {
            let v = representative(i).unwrap();
            let b = encode(e.id, &v).unwrap();
            let d = decode(&b).unwrap();
            assert_eq!(d.reencode().unwrap(), b, "{}", e.id);
            assert_eq!(
                assemble_at(&d.format(0x1000), 0x1000).unwrap()[0],
                b,
                "{}",
                e.id
            );
        }
    }
    #[test]
    fn arbitrary_prefix_train() {
        if ARCHITECTURE != "z80" {
            return;
        }
        let mut raw = vec![0xdd; 65537];
        raw.extend([0xfd, 0x21, 0x34, 0x12]);
        let d = decode(&raw).unwrap();
        assert_eq!(d.length, raw.len());
        assert_eq!(d.reencode().unwrap(), raw);
        assert_eq!(assemble_at(&d.format(0x1000), 0x1000).unwrap()[0], raw);
    }
}


fn prefix_position(position:Position,prefixes:usize)->Position{match position{Position::Fixed=>Position::Fixed,Position::Relative{bias,pre_align_bias,align_bits,region_bits,wrap_bits,low_wrap_bits,bank_bits}=>Position::Relative{bias,pre_align_bias:pre_align_bias+prefixes as i128,align_bits,region_bits,wrap_bits,low_wrap_bits,bank_bits}}}
pub fn describe(src:&[u8],address:u64)->Result<Described,Error>{describe_with_features(src,address,None)}
pub fn describe_with_features(src:&[u8],address:u64,active:Option<&[&str]>)->Result<Described,Error>{Ok(decode_with_features(src,active)?.describe(address))}
impl Decoded {
    pub fn describe(&self,address:u64)->Described{
        let mut a=self.core().describe(address.wrapping_add(self.prefixes.len() as u64)&65535);let final_text=self.format(address);
        let removed=a.text.as_bytes().windows(2).enumerate().filter(|(_,b)|*b==b"+-").map(|(i,_)|i).collect::<Vec<_>>();
        let canonical=a.text.replace("+-","-");let offset=final_text.len()-canonical.len();
        for s in &mut a.operands{s.start=s.start-removed.iter().filter(|&&i|i<s.start).count()+offset;s.end=s.end-removed.iter().filter(|&&i|i<s.end).count()+offset;s.position=prefix_position(s.position,self.prefixes.len());}
        a.text=final_text;a
    }
    pub fn encode_into(&self,output:&mut[u8])->Result<usize,Error>{self.reencode_into(output)}
    pub fn set_operand(&mut self,name:&str,value:i128)->Result<(),Error>{let mut next=self.clone();let mut body=next.core();body.set_operand(name,value)?;next.values=body.values;next.body=core::encode(body.encoding().id,&body.values[..body.encoding().operands.len()])?;next.reencode()?;*self=next;Ok(())}
    pub fn relocated(&self,from:u64,to:u64)->Result<Self,Error>{let mut next=self.clone();let n=self.prefixes.len() as u64;let body=self.core().relocated(from.wrapping_add(n)&65535,to.wrapping_add(n)&65535)?;next.values=body.values;next.body=core::encode(body.encoding().id,&body.values[..body.encoding().operands.len()])?;next.reencode()?;Ok(next)}
    pub fn relocate_into(&self,from:u64,to:u64,output:&mut[u8])->Result<usize,Error>{self.relocated(from,to)?.reencode_into(output)}
}
impl Template {
    pub fn encodings(&self)->Vec<&'static str>{self.inner.encodings().into_iter().filter(|id|self.id.is_empty()||*id==self.id).collect()}
    pub fn holes(&self)->Vec<Hole>{let mut holes=self.inner.holes();for h in &mut holes{h.domains.retain(|d|self.id.is_empty()||d.encoding==self.id);for d in &mut h.domains{d.position=prefix_position(d.position,self.prefixes.len());}}holes.retain(|h|!h.domains.is_empty());holes}
    pub fn hole_position(&self,index:usize)->Option<Position>{self.holes().get(index)?.position()}
    pub fn could_match(&self,src:&[u8])->bool{src.starts_with(&self.prefixes)&&self.inner.byte_filters().any(|f|(self.id.is_empty()||f.encoding==self.id)&&f.matches(&src[self.prefixes.len()..]))}
}
#[cfg(test)]mod prefix_analysis_tests{
    use super::*;
    #[test]fn full_stream_spans_templates_and_relocation(){
        for(i,e)in ENCODINGS.iter().enumerate(){let b=encode(e.id,&representative_with_seed(i,1).unwrap()).unwrap();let d=decode(&b).unwrap();let a=d.describe(0x1000);assert_eq!(a.text,d.format(0x1000));for s in &a.operands{assert!(s.domain.contains(s.value));assert!(!a.text[s.start..s.end].is_empty());}let t=Template::parse_at(&a.text,0x1000).unwrap();assert!(t.could_match(&b));assert_eq!(d.relocated(0x1000,0x1000).unwrap().reencode().unwrap(),b);}
        let t=Template::parse("ld $Upper:register,$lower:integer").unwrap();assert!(t.holes().iter().any(|h|h.name=="Upper"));let enc=t.encode(&[("Upper",7),("lower",17)]).unwrap();let mut buf=[("",0i128);4];let(len,n)=t.matches_into(&enc[0],&mut buf).unwrap().unwrap();assert_eq!(len,enc[0].len());assert_eq!(n,2);assert!(buf[..n].contains(&("Upper",7)));assert!(buf[..n].contains(&("lower",17)));let mut small=[("",0i128);1];assert_eq!(t.matches_into(&enc[0],&mut small),Err(Error::BufferTooSmall));
        if ARCHITECTURE=="z80"{let b=[0xdd,0xfd,0x18,0xfd];let d=decode(&b).unwrap();let a=d.describe(0xffff);assert_eq!(a.text,d.format(0xffff));let s=a.operands.iter().find(|s|s.position_dependent()).unwrap();assert_eq!(s.position.target(0xffff,s.value),d.branch_target(0xffff));let m=d.relocated(0xffff,1).unwrap();assert_eq!(m.prefixes,d.prefixes);assert_eq!(m.branch_target(1),d.branch_target(0xffff));let mut output=[0xcc;4];assert!(d.relocate_into(0,0x1000,&mut output).is_err());assert_eq!(output,[0xcc;4]);}
    }
}
