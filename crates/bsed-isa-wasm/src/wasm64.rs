// Generated from wasm-tools 0.262.0 (e22db44da4eaf17a0e46ec55b911c7539589a3cc). Instruction codec; module validation is separate.
#![cfg_attr(rustfmt, rustfmt::skip)]
pub const ADDRESS_BITS:u32=64;
pub const ARCHITECTURE:&str="wasm64";
use std::fmt;
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    U(u64),
    I(i64),
    Text(String),
    List(Vec<Value>),
}
impl Value {
    fn u(&self, bits: u32) -> Result<u64, String> {
        let n = match self {
            Self::U(n) => *n,
            Self::I(n) if *n >= 0 => *n as u64,
            _ => return Err("expected unsigned integer".into()),
        };
        if bits < 64 && n >= 1u64 << bits {
            return Err("unsigned integer overflow".into());
        };
        Ok(n)
    }
    fn i(&self, bits: u32) -> Result<i64, String> {
        let n = match self {
            Self::I(n) => *n,
            Self::U(n) if *n <= i64::MAX as u64 => *n as i64,
            _ => return Err("expected signed integer".into()),
        };
        if bits < 64 && (n < -(1i64 << (bits - 1)) || n >= 1i64 << (bits - 1)) {
            return Err("signed integer overflow".into());
        };
        Ok(n)
    }
    fn list(&self, n: Option<usize>) -> Result<&[Value], String> {
        match self {
            Self::List(v) if n.map(|n| n == v.len()).unwrap_or(true) => Ok(v),
            _ => Err("invalid operand array".into()),
        }
    }
    fn text(&self) -> Option<&str> {
        if let Self::Text(s) = self {
            Some(s)
        } else {
            None
        }
    }
}
impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::U(n) => write!(f, "{n}"),
            Self::I(n) => write!(f, "{n}"),
            Self::Text(s) => write!(f, "\"{}\"", s),
            Self::List(items) => {
                write!(f, "[")?;
                for (i, v) in items.iter().enumerate() {
                    if i != 0 {
                        write!(f, ",")?
                    };
                    write!(f, "{v}")?
                }
                write!(f, "]")
            }
        }
    }
}
#[derive(Debug)]
pub struct Field {
    pub name: &'static str,
    pub kind: &'static str,
}
#[derive(Debug)]
pub struct Opcode {
    pub id: &'static str,
    pub mnemonic: &'static str,
    pub prefix: u32,
    pub code: u32,
    /// Fixed inputs and outputs from wasmparser, when independent of module types.
    pub stack_arity: Option<(u8, u8)>,
    pub feature: &'static str,
    pub nullable: Option<bool>,
    /// Architectural natural alignment exponent (`log2` of access width in bytes)
    /// for instructions with a `memarg` operand.
    pub natural_align: Option<u8>,
    pub fields: &'static [Field],
}
#[derive(Debug)]
pub struct Instruction {
    pub opcode: &'static Opcode,
    pub operands: Vec<Value>,
    pub length: usize,
}
impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = if self.opcode.nullable.is_some() {
            self.opcode.id
        } else {
            self.opcode.mnemonic
        };
        write!(f, "{name}")?;
        if !self.operands.is_empty() {
            write!(f, " {}", Value::List(self.operands.clone()))?
        };
        Ok(())
    }
}
impl Instruction {
    /// Format this instruction in standard WebAssembly text (WAT) syntax when
    /// representable without module context, falling back to canonical
    /// `Display` syntax for structured control/GC/table operands so
    /// `assemble(&i.format_wat())` always round-trips losslessly.
    pub fn format_wat(&self) -> String {
        let mut out = String::new();
        self.write_wat(&mut out);
        out
    }

    pub fn write_wat(&self, out: &mut String) {
        use std::fmt::Write as _;
        out.clear();
        let op = self.opcode;
        if self.operands.is_empty() {
            out.push_str(op.mnemonic);
            return;
        }
        if op.nullable.is_some()
            || definitions(op.mnemonic)
                .filter(|cand| cand.fields.len() == self.operands.len())
                .count()
                != 1
        {
            let _ = write!(out, "{self}");
            return;
        }
        if op.fields.first().is_some_and(|f| f.kind == "memarg") {
            if let (Some(nat), Some(Value::List(parts))) =
                (op.natural_align, self.operands.first())
            {
                if let [Value::U(align_exp), Value::U(offset), Value::U(memory)] = parts.as_slice()
                {
                    out.push_str(op.mnemonic);
                    if *memory != 0 {
                        let _ = write!(out, " {memory}");
                    }
                    if *offset != 0 {
                        let _ = write!(out, " offset={offset}");
                    }
                    if *align_exp != u64::from(nat) && *align_exp < 64 {
                        let _ = write!(out, " align={}", 1u64 << *align_exp);
                    }
                    let mut ok = true;
                    for extra in &self.operands[1..] {
                        match extra {
                            Value::U(v) => {
                                let _ = write!(out, " {v}");
                            }
                            Value::I(v) => {
                                let _ = write!(out, " {v}");
                            }
                            _ => {
                                ok = false;
                                break;
                            }
                        }
                    }
                    if ok {
                        return;
                    }
                    out.clear();
                }
            }
        }
        if let [field] = op.fields {
            if matches!(field.kind, "v128" | "shuffle") {
                if let [Value::List(bytes)] = self.operands.as_slice() {
                    if bytes.len() == 16 && bytes.iter().all(|b| matches!(b, Value::U(_))) {
                        out.push_str(op.mnemonic);
                        if field.kind == "v128" {
                            out.push_str(" i8x16");
                        }
                        for b in bytes {
                            if let Value::U(v) = b {
                                let _ = write!(out, " {v}");
                            }
                        }
                        return;
                    }
                }
            }
        }
        if op.fields.iter().all(|f| {
            matches!(
                f.kind,
                "u32" | "s32" | "s64" | "f32" | "f64" | "lane" | "ordering" | "zero"
            )
        }) && self
            .operands
            .iter()
            .all(|v| matches!(v, Value::U(_) | Value::I(_)))
        {
            out.push_str(op.mnemonic);
            for v in &self.operands {
                match v {
                    Value::U(n) => {
                        let _ = write!(out, " {n}");
                    }
                    Value::I(n) => {
                        let _ = write!(out, " {n}");
                    }
                    _ => unreachable!(),
                }
            }
            return;
        }
        let _ = write!(out, "{self}");
    }
}
struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
    truncated: bool,
}
impl Reader<'_> {
    fn peek(&mut self) -> Result<u8, String> {
        self.bytes.get(self.pos).copied().ok_or_else(|| {
            self.truncated = true;
            "truncated instruction".into()
        })
    }
    fn byte(&mut self) -> Result<u8, String> {
        let n = self.peek()?;
        self.pos += 1;
        Ok(n)
    }
    fn uleb(&mut self, bits: u32) -> Result<u64, String> {
        let mut n = 0;
        for i in 0..(bits + 6) / 7 {
            let b = self.byte()?;
            let remain = bits - i * 7;
            if remain < 7 && u64::from(b & 127) >= 1u64 << remain {
                return Err("unsigned LEB overflow".into());
            };
            n |= u64::from(b & 127) << (i * 7);
            if b & 128 == 0 {
                return Ok(n);
            }
        }
        Err("unsigned LEB too long".into())
    }
    fn sleb(&mut self, bits: u32) -> Result<i64, String> {
        let mut n = 0u64;
        for i in 0..(bits + 6) / 7 {
            let b = self.byte()?;
            let shift = i * 7;
            let remain = bits - shift;
            if remain < 7 {
                let mask = ((127u16 << remain) & 127) as u8;
                let sign = 1u8 << (remain - 1);
                if (b & sign == 0 && b & mask != 0) || (b & sign != 0 && b & mask != mask) {
                    return Err("signed LEB overflow".into());
                }
            };
            n |= u64::from(b & 127) << shift;
            if b & 128 == 0 {
                let end = shift + 7;
                if end < 64 && b & 64 != 0 {
                    n |= u64::MAX << end
                };
                return Ok(n as i64);
            }
        }
        Err("signed LEB too long".into())
    }
    fn count(&mut self) -> Result<usize, String> {
        let n = self.uleb(32)?;
        if n > (self.bytes.len() - self.pos) as u64 {
            self.truncated = true;
            return Err("truncated vector".into());
        };
        Ok(n as usize)
    }
}
fn put_u(b: &mut Vec<u8>, mut n: u64) {
    loop {
        let mut v = (n & 127) as u8;
        n >>= 7;
        if n != 0 {
            v |= 128
        };
        b.push(v);
        if n == 0 {
            return;
        }
    }
}
fn put_s(b: &mut Vec<u8>, mut n: i64) {
    loop {
        let mut v = (n & 127) as u8;
        n >>= 7;
        let done = (n == 0 && v & 64 == 0) || (n == -1 && v & 64 != 0);
        if !done {
            v |= 128
        };
        b.push(v);
        if done {
            return;
        }
    }
}
fn types() -> &'static [(&'static str, u8)] {
    &[
        ("i32", 127),
        ("i64", 126),
        ("f32", 125),
        ("f64", 124),
        ("v128", 123),
    ]
}
fn heaps() -> &'static [(&'static str, u8)] {
    &[
        ("func", 112),
        ("extern", 111),
        ("any", 110),
        ("none", 113),
        ("noextern", 114),
        ("nofunc", 115),
        ("eq", 109),
        ("struct", 107),
        ("array", 106),
        ("i31", 108),
        ("exn", 105),
        ("noexn", 116),
        ("cont", 104),
        ("nocont", 117),
    ]
}
fn lane_limit(o: &Opcode) -> u64 {
    for (s, n) in [
        ("i8x16", 16),
        ("i16x8", 8),
        ("i32x4", 4),
        ("f32x4", 4),
        ("i64x2", 2),
        ("f64x2", 2),
    ] {
        if o.mnemonic.starts_with(s) {
            return n;
        }
    }
    for (s, n) in [
        ("8_lane", 16),
        ("16_lane", 8),
        ("32_lane", 4),
        ("64_lane", 2),
    ] {
        if o.mnemonic.contains(s) {
            return n;
        }
    }
    256
}
fn read_value(r: &mut Reader<'_>, kind: &str, o: &Opcode) -> Result<Value, String> {
    Ok(match kind {
        "u32" | "ordering" => {
            let n = r.uleb(32)?;
            if kind == "ordering" && n > 1 {
                return Err("invalid atomic ordering".into());
            };
            Value::U(n)
        }
        "s32" | "s64" => Value::I(r.sleb(if kind == "s32" { 32 } else { 64 })?),
        "f32" | "f64" => {
            let n = if kind == "f32" { 4 } else { 8 };
            let mut x = 0u64;
            for i in 0..n {
                x |= u64::from(r.byte()?) << (8 * i)
            }
            Value::U(x)
        }
        "v128" | "shuffle" => {
            let mut items = Vec::new();
            for _ in 0..16 {
                let b = r.byte()?;
                if kind == "shuffle" && b >= 32 {
                    return Err("invalid shuffle lane".into());
                };
                items.push(Value::U(b.into()))
            }
            Value::List(items)
        }
        "zero" | "lane" => {
            let n = r.byte()? as u64;
            if (kind == "zero" && n != 0) || (kind == "lane" && n >= lane_limit(o)) {
                return Err("invalid reserved byte or SIMD lane".into());
            };
            Value::U(n)
        }
        "memarg" => {
            let mut flags = r.uleb(32)?;
            let mut memory = 0;
            if flags & 64 != 0 {
                flags ^= 64;
                memory = r.uleb(32)?
            };
            if flags >= 64 {
                return Err("invalid memory alignment flags".into());
            };
            let offset = r.uleb(ADDRESS_BITS)?;
            Value::List(vec![Value::U(flags), Value::U(offset), Value::U(memory)])
        }
        "heaptype" => {
            let b = r.peek()?;
            if b == 0x65 || b == 0x62 {
                r.pos += 1;
                if b == 0x62 {
                    Value::List(vec![Value::Text("exact".into()), Value::U(r.uleb(32)?)])
                } else {
                    let code = r.byte()?;
                    let name = heaps()
                        .iter()
                        .find(|(_, b)| *b == code)
                        .ok_or("shared heap type must be abstract")?
                        .0;
                    Value::List(vec![Value::Text("shared".into()), Value::Text(name.into())])
                }
            } else {
                let n = r.sleb(33)?;
                if n >= 0 {
                    Value::U(n as u64)
                } else {
                    let s = heaps()
                        .iter()
                        .find(|(_, b)| n == i64::from(*b) - 128)
                        .ok_or("invalid abstract heap type")?
                        .0;
                    Value::Text(s.into())
                }
            }
        }
        "valtype" | "reftype" | "block" => {
            let b = r.peek()?;
            if kind == "block" && b == 0x40 {
                r.pos += 1;
                Value::Text("empty".into())
            } else if kind != "reftype" && types().iter().any(|(_, v)| *v == b) {
                r.pos += 1;
                Value::Text(types().iter().find(|(_, v)| *v == b).unwrap().0.into())
            } else if b == 0x63 || b == 0x64 {
                r.pos += 1;
                Value::List(vec![
                    Value::Text(if b == 0x63 { "refnull" } else { "ref" }.into()),
                    read_value(r, "heaptype", o)?,
                ])
            } else if heaps().iter().any(|(_, v)| *v == b) || b == 0x65 {
                Value::List(vec![
                    Value::Text("refnull".into()),
                    read_value(r, "heaptype", o)?,
                ])
            } else if kind == "block" {
                let n = r.sleb(33)?;
                if n < 0 {
                    return Err("invalid block type".into());
                };
                Value::U(n as u64)
            } else {
                return Err("invalid value type".into());
            }
        }
        "br_table" | "valtypes" | "resume_table" => {
            let mut n = r.count()?;
            if kind == "br_table" {
                n += 1
            };
            let mut items = Vec::new();
            for _ in 0..n {
                items.push(if kind == "resume_table" {
                    let tag = r.byte()?;
                    if tag > 1 {
                        return Err("invalid resume handle".into());
                    };
                    let mut entry = vec![Value::U(tag.into()), Value::U(r.uleb(32)?)];
                    if tag == 0 {
                        entry.push(Value::U(r.uleb(32)?))
                    };
                    Value::List(entry)
                } else {
                    read_value(r, if kind == "valtypes" { "valtype" } else { "u32" }, o)?
                })
            }
            Value::List(items)
        }
        "try_table" => {
            let bt = read_value(r, "block", o)?;
            let n = r.count()?;
            let mut catches = Vec::new();
            for _ in 0..n {
                let tag = r.byte()?;
                if tag > 3 {
                    return Err("invalid catch tag".into());
                };
                let mut entry = vec![Value::U(tag.into())];
                if tag < 2 {
                    entry.push(Value::U(r.uleb(32)?))
                };
                entry.push(Value::U(r.uleb(32)?));
                catches.push(Value::List(entry))
            }
            Value::List(vec![bt, Value::List(catches)])
        }
        "cast" => {
            let flags = r.byte()?;
            if flags > 3 {
                return Err("invalid cast flags".into());
            };
            Value::List(vec![
                Value::U(flags.into()),
                Value::U(r.uleb(32)?),
                read_value(r, "heaptype", o)?,
                read_value(r, "heaptype", o)?,
            ])
        }
        _ => return Err(format!("unknown operand kind {kind}")),
    })
}
fn write_value(b: &mut Vec<u8>, v: &Value, kind: &str, o: &Opcode) -> Result<(), String> {
    match kind {
        "u32" | "ordering" => {
            let n = v.u(32)?;
            if kind == "ordering" && n > 1 {
                return Err("invalid atomic ordering".into());
            };
            put_u(b, n)
        }
        "s32" | "s64" => put_s(b, v.i(if kind == "s32" { 32 } else { 64 })?),
        "zero" | "lane" => {
            let n = v.u(8)?;
            if (kind == "zero" && n != 0) || (kind == "lane" && n >= lane_limit(o)) {
                return Err("invalid reserved byte or SIMD lane".into());
            };
            b.push(n as u8)
        }
        "f32" | "f64" => {
            let count = if kind == "f32" { 4 } else { 8 };
            let n = v.u(count * 8)?;
            for i in 0..count {
                b.push((n >> (8 * i)) as u8)
            }
        }
        "v128" | "shuffle" => {
            for v in v.list(Some(16))? {
                let n = v.u(8)?;
                if kind == "shuffle" && n >= 32 {
                    return Err("invalid shuffle lane".into());
                };
                b.push(n as u8)
            }
        }
        "memarg" => {
            let a = v.list(Some(3))?;
            let mut align = a[0].u(6)?;
            let offset = a[1].u(ADDRESS_BITS)?;
            let memory = a[2].u(32)?;
            if memory != 0 {
                align |= 64
            };
            put_u(b, align);
            if memory != 0 {
                put_u(b, memory)
            };
            put_u(b, offset)
        }
        "heaptype" => {
            if let Some(s) = v.text() {
                b.push(
                    heaps()
                        .iter()
                        .find(|(n, _)| *n == s)
                        .ok_or("unknown heap type")?
                        .1,
                )
            } else if matches!(v, Value::U(_) | Value::I(_)) {
                put_s(b, v.u(32)? as i64)
            } else {
                let a = v.list(Some(2))?;
                match a[0].text() {
                    Some("shared") => {
                        if a[1].text().is_none() {
                            return Err("shared heap type must be abstract".into());
                        };
                        b.push(0x65);
                        write_value(b, &a[1], "heaptype", o)?
                    }
                    Some("exact") => {
                        b.push(0x62);
                        put_u(b, a[1].u(32)?)
                    }
                    _ => return Err("invalid heap type".into()),
                }
            }
        }
        "valtype" | "reftype" | "block" => {
            if let Some(s) = v.text() {
                if kind == "block" && s == "empty" {
                    b.push(0x40)
                } else {
                    if kind == "reftype" {
                        return Err("invalid reference type".into());
                    };
                    b.push(
                        types()
                            .iter()
                            .find(|(n, _)| *n == s)
                            .ok_or("invalid value type")?
                            .1,
                    )
                }
            } else if kind == "block" && matches!(v, Value::U(_) | Value::I(_)) {
                put_s(b, v.u(32)? as i64)
            } else {
                let a = v.list(Some(2))?;
                match a[0].text() {
                    Some("refnull") => {
                        let shorthand = a[1].text().is_some()
                            || a[1]
                                .list(Some(2))
                                .map(|a| a[0].text() == Some("shared"))
                                .unwrap_or(false);
                        if !shorthand {
                            b.push(0x63)
                        };
                        write_value(b, &a[1], "heaptype", o)?
                    }
                    Some("ref") => {
                        b.push(0x64);
                        write_value(b, &a[1], "heaptype", o)?
                    }
                    _ => return Err("invalid reference type".into()),
                }
            }
        }
        "br_table" | "valtypes" | "resume_table" => {
            let a = v.list(None)?;
            let mut n = a.len();
            if kind == "br_table" {
                if n == 0 {
                    return Err("br_table requires default target".into());
                };
                n -= 1
            };
            put_u(b, n as u64);
            for v in a {
                if kind == "resume_table" {
                    let a = v.list(None)?;
                    let tag = a.first().ok_or("invalid resume handle")?.u(1)?;
                    if a.len() != if tag == 0 { 3 } else { 2 } {
                        return Err("invalid resume handle length".into());
                    };
                    b.push(tag as u8);
                    for v in &a[1..] {
                        write_value(b, v, "u32", o)?
                    }
                } else {
                    write_value(b, v, if kind == "valtypes" { "valtype" } else { "u32" }, o)?
                }
            }
        }
        "try_table" => {
            let a = v.list(Some(2))?;
            write_value(b, &a[0], "block", o)?;
            let catches = a[1].list(None)?;
            put_u(b, catches.len() as u64);
            for v in catches {
                let a = v.list(None)?;
                let tag = a.first().ok_or("invalid catch")?.u(2)?;
                if a.len() != if tag < 2 { 3 } else { 2 } {
                    return Err("invalid catch length".into());
                };
                b.push(tag as u8);
                for v in &a[1..] {
                    write_value(b, v, "u32", o)?
                }
            }
        }
        "cast" => {
            let a = v.list(Some(4))?;
            b.push(a[0].u(2)? as u8);
            for (i, k) in ["u32", "heaptype", "heaptype"].iter().enumerate() {
                write_value(b, &a[i + 1], k, o)?
            }
        }
        _ => return Err(format!("unknown operand kind {kind}")),
    };
    Ok(())
}
/// Decode one instruction without validating surrounding module/control context.
static BASE_OPCODE_INDEX: [u16; 256] = {
    let mut index = [u16::MAX; 256];
    let mut i = 0;
    while i < OPCODES.len() {
        if OPCODES[i].prefix == 0 && OPCODES[i].code < 256 {
            index[OPCODES[i].code as usize] = i as u16;
        }
        i += 1;
    }
    index
};
pub fn decode(src: &[u8]) -> Result<Instruction, String> {
    decode_with_fields(src, |_, _| {})
}

#[derive(Clone, Copy)]
enum ScalarValue {
    U(u64),
    I(i64),
}

fn is_scalar_kind(kind: &str) -> bool {
    matches!(
        kind,
        "u32" | "s32" | "s64" | "f32" | "f64" | "lane" | "ordering" | "zero"
    )
}

fn read_scalar(r: &mut Reader<'_>, kind: &str, op: &Opcode) -> Option<ScalarValue> {
    match kind {
        "u32" => Some(ScalarValue::U(r.uleb(32).ok()?)),
        "ordering" => {
            let n = r.uleb(32).ok()?;
            (n <= 1).then_some(ScalarValue::U(n))
        }
        "s32" => Some(ScalarValue::I(r.sleb(32).ok()?)),
        "s64" => Some(ScalarValue::I(r.sleb(64).ok()?)),
        "f32" | "f64" => {
            let n = if kind == "f32" { 4 } else { 8 };
            let mut x = 0u64;
            for i in 0..n {
                x |= u64::from(r.byte().ok()?) << (8 * i);
            }
            Some(ScalarValue::U(x))
        }
        "zero" => (r.byte().ok()? == 0).then_some(ScalarValue::U(0)),
        "lane" => {
            let n = u64::from(r.byte().ok()?);
            (n < lane_limit(op)).then_some(ScalarValue::U(n))
        }
        _ => None,
    }
}

/// Decode one instruction and format it in standard WAT syntax directly into
/// `out` without intermediate heap allocations for zero-operand, scalar,
/// memory (`memarg`), and SIMD (`v128`/`shuffle`) instructions. Falls back to
/// `decode(src)?.write_wat(out)` for structured control, GC, and table ops.
pub fn describe_wat_into(src: &[u8], out: &mut String) -> Option<usize> {
    use std::fmt::Write as _;
    let mut r = Reader {
        bytes: src,
        pos: 0,
        truncated: false,
    };
    let op = read_opcode(&mut r).ok()?;
    if op.fields.is_empty() {
        out.clear();
        out.push_str(op.mnemonic);
        return Some(r.pos);
    }
    if op.nullable.is_none()
        && definitions(op.mnemonic)
            .filter(|cand| cand.fields.len() == op.fields.len())
            .count()
            == 1
    {
        if op.fields.first().is_some_and(|f| f.kind == "memarg")
            && op.fields.len() <= 5
            && op.fields[1..].iter().all(|f| is_scalar_kind(f.kind))
        {
            if let Some(nat) = op.natural_align {
                let mut flags = r.uleb(32).ok()?;
                let mut memory = 0u64;
                if flags & 64 != 0 {
                    flags ^= 64;
                    memory = r.uleb(32).ok()?;
                }
                if flags >= 64 {
                    return None;
                }
                let offset = r.uleb(ADDRESS_BITS).ok()?;
                let mut extras = [ScalarValue::U(0); 4];
                let extra_len = op.fields.len() - 1;
                for (slot, field) in extras[..extra_len].iter_mut().zip(&op.fields[1..]) {
                    *slot = read_scalar(&mut r, field.kind, op)?;
                }
                out.clear();
                out.push_str(op.mnemonic);
                if memory != 0 {
                    let _ = write!(out, " {memory}");
                }
                if offset != 0 {
                    let _ = write!(out, " offset={offset}");
                }
                if flags != u64::from(nat) {
                    let _ = write!(out, " align={}", 1u64 << flags);
                }
                for v in &extras[..extra_len] {
                    match *v {
                        ScalarValue::U(n) => {
                            let _ = write!(out, " {n}");
                        }
                        ScalarValue::I(n) => {
                            let _ = write!(out, " {n}");
                        }
                    }
                }
                return Some(r.pos);
            }
        }
        if let [field] = op.fields {
            if matches!(field.kind, "v128" | "shuffle") {
                let mut bytes = [0u8; 16];
                for slot in &mut bytes {
                    let b = r.byte().ok()?;
                    if field.kind == "shuffle" && b >= 32 {
                        return None;
                    }
                    *slot = b;
                }
                out.clear();
                out.push_str(op.mnemonic);
                if field.kind == "v128" {
                    out.push_str(" i8x16");
                }
                for b in bytes {
                    let _ = write!(out, " {b}");
                }
                return Some(r.pos);
            }
            if field.kind == "block" {
                let b = r.peek().ok()?;
                if b == 0x40 {
                    r.pos += 1;
                    out.clear();
                    let _ = write!(out, "{} [\"empty\"]", op.mnemonic);
                    return Some(r.pos);
                }
                if let Some(&(ty, _)) = types().iter().find(|(_, v)| *v == b) {
                    r.pos += 1;
                    out.clear();
                    let _ = write!(out, "{} [\"{ty}\"]", op.mnemonic);
                    return Some(r.pos);
                }
                if b != 0x63 && b != 0x64 && b != 0x65 && !heaps().iter().any(|(_, v)| *v == b) {
                    let n = r.sleb(33).ok()?;
                    if n < 0 {
                        return None;
                    }
                    out.clear();
                    let _ = write!(out, "{} [{}]", op.mnemonic, n as u64);
                    return Some(r.pos);
                }
            }
            if field.kind == "br_table" {
                let n = r.count().ok()? + 1;
                let items_start = r.pos;
                for _ in 0..n {
                    r.uleb(32).ok()?;
                }
                let end_pos = r.pos;
                r.pos = items_start;
                out.clear();
                out.push_str(op.mnemonic);
                out.push_str(" [[");
                for idx in 0..n {
                    if idx != 0 {
                        out.push(',');
                    }
                    let target = r.uleb(32).ok()?;
                    let _ = write!(out, "{target}");
                }
                out.push_str("]]");
                return Some(end_pos);
            }
        }
        if op.fields.len() <= 8 && op.fields.iter().all(|f| is_scalar_kind(f.kind)) {
            let mut scalars = [ScalarValue::U(0); 8];
            let count = op.fields.len();
            for (slot, field) in scalars[..count].iter_mut().zip(op.fields) {
                *slot = read_scalar(&mut r, field.kind, op)?;
            }
            out.clear();
            out.push_str(op.mnemonic);
            for v in &scalars[..count] {
                match *v {
                    ScalarValue::U(n) => {
                        let _ = write!(out, " {n}");
                    }
                    ScalarValue::I(n) => {
                        let _ = write!(out, " {n}");
                    }
                }
            }
            return Some(r.pos);
        }
    }
    let i = decode(src).ok()?;
    i.write_wat(out);
    Some(i.length)
}
fn read_opcode(r: &mut Reader<'_>) -> Result<&'static Opcode, String> {
    let first = r.byte()?;
    let (prefix, code) = if first >= 0xfb && first <= 0xfe {
        (first as u32, r.uleb(32)? as u32)
    } else {
        (0, first as u32)
    };
    opcode_by_encoding(prefix, code).ok_or_else(|| "unknown opcode".into())
}

/// Read only the opcode and its physical header length. Immediates follow this range.
pub fn decode_opcode(src: &[u8]) -> Result<(&'static Opcode, usize), DecodeFailure> {
    let mut reader = Reader { bytes: src, pos: 0, truncated: false };
    read_opcode(&mut reader).map(|op| (op, reader.pos)).map_err(|message| DecodeFailure {
        truncated: reader.truncated, offset: reader.pos, message,
    })
}

/// Indexed lookup by primary opcode or prefix/subopcode pair.
pub fn opcode_by_encoding(prefix: u32, code: u32) -> Option<&'static Opcode> {
    let index = if prefix == 0 {
        *BASE_OPCODE_INDEX.get(code as usize)?
    } else {
        let pos = OPCODE_INDEX
            .binary_search_by_key(&(prefix, code), |&index| {
                let op = &OPCODES[index as usize];
                (op.prefix, op.code)
            })
            .ok()?;
        OPCODE_INDEX[pos]
    };
    OPCODES.get(index as usize)
}

/// Decode one instruction and optionally retain physical byte spans (including padded LEBs).
pub fn decode_with_fields(
    src: &[u8],
    mut field: impl FnMut(&Field, std::ops::Range<usize>),
) -> Result<Instruction, String> {
    decode_typed_with_fields(src, &mut field).map_err(|e| e.message)
}
#[derive(Debug)]
pub struct DecodeFailure {
    pub truncated: bool,
    pub offset: usize,
    pub message: String,
}
pub fn decode_typed_with_fields(
    src: &[u8],
    mut field: impl FnMut(&Field, std::ops::Range<usize>),
) -> Result<Instruction, DecodeFailure> {
    let mut r = Reader {
        bytes: src,
        pos: 0,
        truncated: false,
    };
    let result = read_instruction(&mut r, &mut field);
    result.map_err(|message| DecodeFailure {
        truncated: r.truncated,
        offset: r.pos,
        message,
    })
}
fn read_instruction(
    r: &mut Reader<'_>,
    field: &mut impl FnMut(&Field, std::ops::Range<usize>),
) -> Result<Instruction, String> {
    let opcode = read_opcode(r)?;
    let mut operands = Vec::with_capacity(opcode.fields.len());
    for f in opcode.fields {
        let start = r.pos;
        operands.push(
            read_value(r, f.kind, opcode).map_err(|e| format!("{} {}: {e}", opcode.id, f.name))?,
        );
        field(f, start..r.pos);
    }
    Ok(Instruction {
        opcode,
        operands,
        length: r.pos,
    })
}
/// All definitions matching an exact ID or assembly mnemonic.
pub fn definitions(name: &str) -> impl Iterator<Item = &'static Opcode> + '_ {
    OPCODES
        .iter()
        .filter(move |op| op.id == name || op.mnemonic == name)
}
impl Opcode {
    pub fn encode(&self, values: &[Value]) -> Result<Vec<u8>, String> {
        if values.len() != self.fields.len() {
            return Err("incorrect operand count".into());
        }
        let mut bytes = Vec::new();
        if self.prefix != 0 {
            bytes.push(self.prefix as u8);
            put_u(&mut bytes, self.code as u64);
        } else {
            bytes.push(self.code as u8);
        }
        for (value, field) in values.iter().zip(self.fields) {
            write_value(&mut bytes, value, field.kind, self)?;
        }
        Ok(bytes)
    }
}
pub fn encode(id: &str, values: &[Value]) -> Result<Vec<u8>, String> {
    let mut error = None;
    for op in definitions(id) {
        match op.encode(values) { Ok(bytes) => return Ok(bytes), Err(e) => error = Some(e) }
    }
    Err(error.unwrap_or_else(|| format!("unknown instruction {id}")))
}
pub fn decode_all(mut src: &[u8]) -> Result<Vec<Instruction>, String> {
    let mut result = Vec::new();
    while !src.is_empty() {
        let i = decode(src)?;
        src = &src[i.length..];
        result.push(i)
    }
    Ok(result)
}
struct Text<'a> {
    pattern: bool,
    s: &'a [u8],
    p: usize,
}
impl Text<'_> {
    fn space(&mut self) {
        while self
            .s
            .get(self.p)
            .map(|b| b.is_ascii_whitespace())
            .unwrap_or(false)
        {
            self.p += 1
        }
    }
    fn value(&mut self, depth: usize) -> Result<Value, String> {
        if depth > 32 {
            return Err("operand nesting too deep".into());
        };
        self.space();
        match *self.s.get(self.p).ok_or("missing value")? {
            b'[' => {
                self.p += 1;
                let mut a = Vec::new();
                loop {
                    self.space();
                    if self.s.get(self.p) == Some(&b']') {
                        self.p += 1;
                        return Ok(Value::List(a));
                    };
                    if !a.is_empty() {
                        if self.s.get(self.p) != Some(&b',') {
                            return Err("expected comma".into());
                        };
                        self.p += 1
                    };
                    a.push(self.value(depth + 1)?)
                }
            }
            b'"' => {
                self.p += 1;
                let start = self.p;
                while self.s.get(self.p).map(|b| *b != b'"').unwrap_or(false) {
                    if self.s[self.p] == b'\\' {
                        return Err("escaped type names are unsupported".into());
                    };
                    self.p += 1
                }
                if self.s.get(self.p) != Some(&b'"') {
                    return Err("unterminated type name".into());
                };
                let s = std::str::from_utf8(&self.s[start..self.p])
                    .map_err(|_| "invalid utf8")?
                    .to_string();
                self.p += 1;
                Ok(Value::Text(s))
            }
            _ => {
                let start = self.p;
                while self
                    .s
                    .get(self.p)
                    .map(|b| !b.is_ascii_whitespace() && *b != b',' && *b != b']')
                    .unwrap_or(false)
                {
                    self.p += 1
                }
                let s = std::str::from_utf8(&self.s[start..self.p]).map_err(|_| "invalid utf8")?;
                if self.pattern && (s.starts_with('$') || s == "_") { return Ok(Value::Text(s.into())); }
                let digits = s.strip_prefix('-').unwrap_or(s);
                if digits.is_empty()
                    || !digits.bytes().all(|b| b.is_ascii_digit())
                    || (digits.len() > 1 && digits.starts_with('0'))
                {
                    return Err("invalid JSON integer".into());
                }
                if s.starts_with('-') {
                    Ok(Value::I(s.parse().map_err(|_| "invalid signed number")?))
                } else {
                    Ok(Value::U(s.parse().map_err(|_| "invalid unsigned number")?))
                }
            }
        }
    }
}
fn parse_wat_u64(s: &str) -> Option<u64> {
    if s.is_empty() || s.starts_with(['+', '-']) {
        return None;
    }
    let clean: std::borrow::Cow<'_, str> = if s.contains('_') {
        std::borrow::Cow::Owned(s.replace('_', ""))
    } else {
        std::borrow::Cow::Borrowed(s)
    };
    if let Some(hex) = clean.strip_prefix("0x").or_else(|| clean.strip_prefix("0X")) {
        u64::from_str_radix(hex, 16).ok()
    } else {
        clean.parse::<u64>().ok()
    }
}
fn parse_wat_i128(s: &str) -> Option<i128> {
    let clean: std::borrow::Cow<'_, str> = if s.contains('_') {
        std::borrow::Cow::Owned(s.replace('_', ""))
    } else {
        std::borrow::Cow::Borrowed(s)
    };
    if let Some(rest) = clean.strip_prefix('-') {
        let mag = if let Some(hex) = rest.strip_prefix("0x").or_else(|| rest.strip_prefix("0X")) {
            u128::from_str_radix(hex, 16).ok()?
        } else {
            rest.parse::<u128>().ok()?
        };
        if mag == 1u128 << 127 {
            Some(i128::MIN)
        } else {
            i128::try_from(mag).ok()?.checked_neg()
        }
    } else if let Some(hex) = clean
        .strip_prefix('+')
        .unwrap_or(&clean)
        .strip_prefix("0x")
        .or_else(|| clean.strip_prefix('+').unwrap_or(&clean).strip_prefix("0X"))
    {
        i128::from_str_radix(hex, 16).ok()
    } else {
        clean.parse::<i128>().ok()
    }
}
fn parse_wat_operands(name: &str, rest: &str, pattern: bool) -> Result<Option<Vec<Value>>, String> {
    let mut cands = definitions(name);
    let Some(op) = cands.next() else {
        return Ok(None);
    };
    if cands.next().is_some() {
        return Ok(None);
    }

    // 1. Standard WAT `memarg` syntax (`i32.load`, `i32.load offset=16 align=4`,
    // `i32.load 1 offset=8`, `v128.load8_lane offset=8 align=1 3`).
    if op.fields.first().is_some_and(|f| f.kind == "memarg") {
        let Some(nat) = op.natural_align else {
            return Ok(None);
        };
        if rest.starts_with('[') {
            return Ok(None);
        }
        let tokens: Vec<&str> = rest.split_whitespace().collect();
        if pattern
            && tokens.len() == op.fields.len()
            && tokens
                .first()
                .is_some_and(|t| *t == "_" || t.starts_with('$'))
        {
            return Ok(None);
        }
        let expected_trailing = op.fields.len().saturating_sub(1);
        let bare_memidx_and_trailing = tokens.len() == expected_trailing + 1
            && tokens.first().is_some_and(|t| parse_wat_u64(t).is_some());
        let mut idx = 0usize;
        let mut memory = 0u64;
        let mut offset = 0u64;
        let mut align_exp = u64::from(nat);
        let mut saw_offset = false;
        let mut saw_align = false;
        if let Some(&first) = tokens.first() {
            if !first.contains('=') {
                if let Some(m) = parse_wat_u64(first) {
                    if bare_memidx_and_trailing
                        || tokens
                            .get(1)
                            .is_some_and(|t| t.starts_with("offset=") || t.starts_with("align="))
                    {
                        memory = m;
                        idx = 1;
                    }
                }
            }
        }
        while idx < tokens.len() {
            let tok = tokens[idx];
            if let Some(val) = tok.strip_prefix("offset=") {
                if saw_offset {
                    return Err(format!("duplicate `offset=` operand on `{}`", op.mnemonic));
                }
                offset = parse_wat_u64(val)
                    .ok_or_else(|| format!("invalid memory offset `{val}` on `{}`", op.mnemonic))?;
                saw_offset = true;
                idx += 1;
            } else if let Some(val) = tok.strip_prefix("align=") {
                if saw_align {
                    return Err(format!("duplicate `align=` operand on `{}`", op.mnemonic));
                }
                let align_bytes = parse_wat_u64(val).ok_or_else(|| {
                    format!("invalid memory alignment `{val}` on `{}`", op.mnemonic)
                })?;
                if align_bytes == 0 || !align_bytes.is_power_of_two() {
                    return Err(format!(
                        "WebAssembly memory alignment `{val}` must be a power of two in bytes (e.g. align=1, align=2, align=4, align=8)"
                    ));
                }
                align_exp = u64::from(align_bytes.trailing_zeros());
                saw_align = true;
                idx += 1;
            } else {
                break;
            }
        }
        let trailing = &tokens[idx..];
        if trailing.len() != expected_trailing {
            return Err(format!(
                "`{}` expects {} operand(s) after memarg (e.g. `{} offset=8 align={}`)",
                op.mnemonic,
                expected_trailing,
                op.mnemonic,
                1u64 << nat
            ));
        }
        let mut values = Vec::with_capacity(op.fields.len());
        values.push(Value::List(vec![
            Value::U(align_exp),
            Value::U(offset),
            Value::U(memory),
        ]));
        for &tok in trailing {
            if pattern && (tok == "_" || tok.starts_with('$')) {
                values.push(Value::Text(tok.to_owned()));
            } else {
                values.push(scalar(tok));
            }
        }
        return Ok(Some(values));
    }

    // 2. Standard WAT `v128.const` / `i8x16.shuffle` syntax (and single-bracket `[0, ..., 15]`).
    if let [field] = op.fields {
        if matches!(field.kind, "v128" | "shuffle") {
            if rest.starts_with("[[")
                || (pattern && (rest == "_" || rest.starts_with('$')))
            {
                return Ok(None);
            }
            if rest.starts_with('[') && rest.ends_with(']') {
                let mut p = Text {
                    pattern,
                    s: rest.as_bytes(),
                    p: 0,
                };
                let v = p.value(0)?;
                p.space();
                if p.p != p.s.len() {
                    return Err("trailing operand text".into());
                }
                return Ok(Some(vec![v]));
            }
            let tokens: Vec<&str> = rest.split_whitespace().collect();
            if field.kind == "v128" {
                if let Some(&shape) = tokens.first() {
                    let (want_lanes, width, is_float) = match shape {
                        "i8x16" => (16usize, 1usize, false),
                        "i16x8" => (8, 2, false),
                        "i32x4" => (4, 4, false),
                        "i64x2" => (2, 8, false),
                        "f32x4" => (4, 4, true),
                        "f64x2" => (2, 8, true),
                        _ => {
                            return Err(format!(
                                "invalid `{}` vector shape `{shape}` (expected i8x16, i16x8, i32x4, i64x2, f32x4, or f64x2)",
                                op.mnemonic
                            ));
                        }
                    };
                    let lanes = &tokens[1..];
                    if lanes.len() != want_lanes {
                        return Err(format!(
                            "`{} {shape}` expects {want_lanes} lane values, got {}",
                            op.mnemonic,
                            lanes.len()
                        ));
                    }
                    let mut items = Vec::with_capacity(16);
                    for &tok in lanes {
                        if is_float {
                            let clean = tok.replace('_', "");
                            if width == 4 {
                                let f: f32 = clean.parse().map_err(|_| {
                                    format!("invalid `{shape}` lane value `{tok}`")
                                })?;
                                for b in f.to_le_bytes() {
                                    items.push(Value::U(u64::from(b)));
                                }
                            } else {
                                let f: f64 = clean.parse().map_err(|_| {
                                    format!("invalid `{shape}` lane value `{tok}`")
                                })?;
                                for b in f.to_le_bytes() {
                                    items.push(Value::U(u64::from(b)));
                                }
                            }
                            continue;
                        }
                        let v = parse_wat_i128(tok)
                            .ok_or_else(|| format!("invalid `{shape}` lane value `{tok}`"))?;
                        let raw: u64 = match width {
                            1 => {
                                if (-128..=255).contains(&v) {
                                    (v as i8) as u8 as u64
                                } else {
                                    return Err(format!(
                                        "`i8x16` lane `{tok}` out of range (-128..=255)"
                                    ));
                                }
                            }
                            2 => {
                                if (-32768..=65535).contains(&v) {
                                    (v as i16) as u16 as u64
                                } else {
                                    return Err(format!("`i16x8` lane `{tok}` out of range"));
                                }
                            }
                            4 => {
                                if (i128::from(i32::MIN)..=i128::from(u32::MAX)).contains(&v) {
                                    (v as i32) as u32 as u64
                                } else {
                                    return Err(format!("`i32x4` lane `{tok}` out of range"));
                                }
                            }
                            8 => {
                                if (i128::from(i64::MIN)..=i128::from(u64::MAX)).contains(&v) {
                                    v as u64
                                } else {
                                    return Err(format!("`i64x2` lane `{tok}` out of range"));
                                }
                            }
                            _ => unreachable!(),
                        };
                        for b in &raw.to_le_bytes()[..width] {
                            items.push(Value::U(u64::from(*b)));
                        }
                    }
                    return Ok(Some(vec![Value::List(items)]));
                }
                return Err(format!(
                    "invalid `{}` vector operand: use `v128.const i32x4 1 2 3 4` or `v128.const [0, 1, ..., 15]`",
                    op.mnemonic
                ));
            }
            if field.kind == "shuffle" {
                if tokens.len() != 16 {
                    return Err(format!(
                        "`{}` expects 16 lane indices, got {}",
                        op.mnemonic,
                        tokens.len()
                    ));
                }
                let mut items = Vec::with_capacity(16);
                for &tok in &tokens {
                    let lane = parse_wat_u64(tok)
                        .ok_or_else(|| format!("invalid `{}` lane `{tok}`", op.mnemonic))?;
                    items.push(Value::U(lane));
                }
                return Ok(Some(vec![Value::List(items)]));
            }
        }
    }
    Ok(None)
}
fn scalar(s: &str) -> Value {
    let clean: std::borrow::Cow<'_, str> = if s.contains('_') && !s.starts_with('$') {
        std::borrow::Cow::Owned(s.replace('_', ""))
    } else {
        std::borrow::Cow::Borrowed(s)
    };
    let s_ref = clean.as_ref();
    let negative = s_ref.starts_with('-');
    let raw = s_ref
        .strip_prefix('-')
        .or_else(|| s_ref.strip_prefix('+'))
        .unwrap_or(s_ref);
    let (radix, digits) = if let Some(s) = raw.strip_prefix("0x").or_else(|| raw.strip_prefix("0X"))
    {
        (16, s)
    } else if let Some(s) = raw.strip_prefix("0b").or_else(|| raw.strip_prefix("0B")) {
        (2, s)
    } else if let Some(s) = raw.strip_prefix("0o").or_else(|| raw.strip_prefix("0O")) {
        (8, s)
    } else if raw.len() > 1 && raw.starts_with('0') {
        (8, &raw[1..])
    } else {
        (10, raw)
    };
    if let Ok(n) = u64::from_str_radix(digits, radix) {
        if negative {
            if n <= 1u64 << 63 {
                return Value::I((n as i64).wrapping_neg());
            }
        } else {
            return Value::U(n);
        }
    };
    Value::Text(s.to_string())
}
/// Assemble canonical `mnemonic [structured, operands]` or standard WAT syntax.
pub fn assemble(text: &str) -> Result<Vec<u8>, String> {
    let (name, values) = parse_operands(text, false)?;
    encode(name, &values)
}
fn parse_operands(text:&str, pattern:bool) -> Result<(&str, Vec<Value>), String> {
    let text = text.trim();
    let (name, rest) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
    let rest = rest.trim();
    if let Some(wat_values) = parse_wat_operands(name, rest, pattern)? {
        return Ok((name, wat_values));
    }
    let values = if rest.starts_with('[') {
        let mut p = Text {
            pattern,
            s: rest.as_bytes(),
            p: 0,
        };
        let v = p.value(0)?;
        p.space();
        if p.p != p.s.len() {
            return Err("trailing operand text".into());
        };
        v.list(None)?.to_vec()
    } else {
        rest.split_whitespace().map(scalar).collect()
    };
    Ok((name, values))
}
/// Named, validated operand construction without source-text parsing.
#[derive(Clone, Debug)]
pub struct InstructionTemplate {
    opcode: &'static Opcode,
    values: Vec<Option<Value>>,
}
impl InstructionTemplate {
    pub fn new(id: &str) -> Result<Self, String> {
        let a: Vec<_> = OPCODES
            .iter()
            .filter(|o| o.id == id || o.mnemonic == id)
            .collect();
        if a.len() != 1 {
            return Err("template requires unique instruction ID".into());
        };
        Ok(Self {
            opcode: a[0],
            values: vec![None; a[0].fields.len()],
        })
    }
    pub fn set(&mut self, name: &str, value: Value) -> Result<&mut Self, String> {
        let i = self
            .opcode
            .fields
            .iter()
            .position(|f| f.name == name)
            .ok_or("unknown operand")?;
        write_value(
            &mut Vec::new(),
            &value,
            self.opcode.fields[i].kind,
            self.opcode,
        )?;
        self.values[i] = Some(value);
        Ok(self)
    }
    pub fn encode(&self) -> Result<Vec<u8>, String> {
        let mut v = Vec::new();
        for x in &self.values {
            v.push(x.clone().ok_or("missing operand")?)
        }
        self.opcode.encode(&v)
    }
    pub fn match_instruction(&self, src: &[u8]) -> Option<Instruction> {
        let instruction = decode(src).ok()?;
        if instruction.opcode.id != self.opcode.id {
            return None;
        }
        for (n, fixed) in self.values.iter().enumerate() {
            if let Some(fixed) = fixed {
                let mut want = Vec::new();
                let mut got = Vec::new();
                write_value(&mut want, fixed, self.opcode.fields[n].kind, self.opcode).ok()?;
                write_value(
                    &mut got,
                    &instruction.operands[n],
                    self.opcode.fields[n].kind,
                    self.opcode,
                )
                .ok()?;
                if want != got {
                    return None;
                }
            }
        }
        Some(instruction)
    }
}

#[derive(Clone,Debug,PartialEq,Eq)]
pub struct OperandSpan {pub start:usize,pub end:usize,pub name:&'static str,pub kind:&'static str,pub value:Value}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Described {pub text:String,pub operands:Vec<OperandSpan>}
impl Instruction {
    pub fn describe(&self)->Described{
        let mut text=if self.opcode.nullable.is_some(){self.opcode.id}else{self.opcode.mnemonic}.to_string();let mut operands=Vec::new();if !self.operands.is_empty(){text.push_str(" [");for(n,(field,value))in self.opcode.fields.iter().zip(&self.operands).enumerate(){if n>0{text.push(',');}let start=text.len();text.push_str(&value.to_string());operands.push(OperandSpan{start,end:text.len(),name:field.name,kind:field.kind,value:value.clone()});}text.push(']');}Described{text,operands}
    }
    pub fn set_operand(&mut self,name:&str,value:Value)->Result<(),String>{let i=self.opcode.fields.iter().position(|f|f.name==name).ok_or("unknown operand")?;let mut values=self.operands.clone();*values.get_mut(i).ok_or("missing operand")?=value;let b=encode(self.opcode.id,&values)?;*self=decode(&b)?;Ok(())}
    pub fn encode_into(&self,output:&mut[u8])->Result<usize,String>{let b=encode(self.opcode.id,&self.operands)?;if output.len()<b.len(){return Err("output buffer too small".into());}output[..b.len()].copy_from_slice(&b);Ok(b.len())}
}
#[cfg(test)]mod analysis_tests{use super::*;
    #[test]fn opcode_filters_accept_bounded_overlong_lebs(){
        for op in OPCODES.iter().filter(|op|op.prefix!=0){
            let mut bytes=vec![op.prefix as u8];put_u(&mut bytes,op.code as u64);let end=bytes.len()-1;bytes[end]|=128;bytes.push(0);
            let t=InstructionTemplate::new(op.id).unwrap();assert!(t.could_match(&bytes),"{} padded opcode filter",op.id);
        }
        let bytes=[0xfc,0x80,0x00];let t=InstructionTemplate::new("I32TruncSatF32S").unwrap();assert!(t.match_instruction(&bytes).is_some());assert!(t.could_match(&bytes));
        assert!(!t.could_match(&[0xfc,0x80]));assert!(!t.could_match(&[0xfc,0x80,0x80,0x80,0x80,0x10]));
    }
}
impl InstructionTemplate {
    pub fn definition(&self)->&'static Opcode{self.opcode}
    /// Structured labels and indices are address independent. Field.kind names
    /// the actual scalar, heap/reference, memory or list grammar.
    pub fn holes(&self)->Vec<&'static Field>{self.opcode.fields.iter().zip(&self.values).filter_map(|(f,v)|v.is_none().then_some(f)).collect()}
    pub fn could_match(&self,src:&[u8])->bool{if self.opcode.prefix==0{src.first()==Some(&(self.opcode.code as u8))}else{src.first()==Some(&(self.opcode.prefix as u8))&&Reader{bytes:src,pos:1,truncated:false}.uleb(32).is_ok_and(|code|code==self.opcode.code as u64)}}
}

/// Iterate over exact original byte ranges. A malformed instruction ends the stream.
pub fn instructions(
    src: &[u8],
) -> impl Iterator<Item = Result<(std::ops::Range<usize>, Instruction), String>> + '_ {
    let mut offset = 0;
    std::iter::from_fn(move || {
        if offset == src.len() {
            return None;
        }
        let start = offset;
        Some(match decode(&src[start..]) {
            Ok(i) => {
                offset += i.length;
                Ok((start..offset, i))
            }
            Err(e) => {
                offset = src.len();
                Err(format!("at byte {start}: {e}"))
            }
        })
    })
}

/// Assemble a sequence of instruction lines with WebAssembly line comments.
pub fn assemble_lines(source: &str) -> Result<Vec<u8>, (usize, String)> {
    let mut output = Vec::new();
    for (index, line) in source.lines().enumerate() {
        let line = line.split(";;").next().unwrap_or_default().trim();
        if !line.is_empty() {
            output.extend(assemble(line).map_err(|error| (index + 1, error))?);
        }
    }
    Ok(output)
}
impl Instruction {
    /// Count consumed and produced stack values whenever instruction data suffices.
    pub fn stack_arity(&self) -> Option<(u32, u32)> {
        if self.opcode.id == "ArrayNewFixed" {
            return Some((self.operands.get(1)?.u(32).ok()? as u32, 1));
        }
        if matches!(self.opcode.id, "Block" | "Loop" | "If" | "Try" | "TryTable") {
            let mut block_type = self.operands.first()?;
            if self.opcode.id == "TryTable" { block_type = block_type.list(Some(2)).ok()?.first()?; }
            if matches!(block_type, Value::Text(_) | Value::List(_)) {
                return Some((u32::from(self.opcode.id == "If"), 0));
            }
        }
        if self.opcode.id == "TypedSelect" {
            let Value::List(result_types) = self.operands.first()? else {
                return None;
            };
            let n = u32::try_from(result_types.len()).ok()?;
            return Some((n.checked_mul(2)?.checked_add(1)?, n));
        }
        self.opcode
            .stack_arity
            .map(|(a, b)| (u32::from(a), u32::from(b)))
    }
}

#[cfg(test)]
mod consumer_utilities {
    use super::*;
    #[test]
    fn source_extents_and_stack_counts() {
        let mut fields = Vec::new();
        let i = decode_with_fields(&[0x41, 0x81, 0, 0x0b], |f, span| {
            fields.push((f.name, span))
        })
        .unwrap();
        assert_eq!(fields, [("value", 1..3)]);
        assert_eq!(i.stack_arity(), Some((0, 1)));
        assert_eq!(decode(&[0x10, 1]).unwrap().stack_arity(), None);
        assert_eq!(
            decode(&[0x1c, 2, 0x7f, 0x7e]).unwrap().stack_arity(),
            Some((5, 2))
        );
        assert!(opcode_by_encoding(0, 256).is_none());
        assert_eq!(decode_opcode(&[0xfc, 0x80, 0]).unwrap().1, 3);
        assert!(decode_opcode(&[0xfc, 0x80]).unwrap_err().truncated);
        assert_eq!(decode(&[2, 0x7f]).unwrap().stack_arity(), Some((0, 0)));
        assert_eq!(decode(&[2, 0]).unwrap().stack_arity(), None);
        assert_eq!(decode(&assemble("array.new_fixed 1 12").unwrap()).unwrap().stack_arity(), Some((12, 1)));
        let bytes = assemble_lines("i32.const 1 ;; value\n\ni32.add").unwrap();
        let spans: Vec<_> = instructions(&bytes).map(|v| v.unwrap().0).collect();
        assert_eq!(spans, [0..2, 2..3]);
        assert_eq!(
            instructions(&[0x01, 0x41]).filter(Result::is_err).count(),
            1
        );
    }
}

/// Control behavior before resolving module function indices and structured labels.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Flow {
    Next,
    Jump,
    Conditional,
    Call,
    TailCall,
    Return,
    Trap,
    Exception,
    SwitchStack,
    End,
}
impl Opcode {
    pub fn flow(&self) -> Flow {
        match self.id {
            "Br" | "BrTable" | "Else" | "Catch" | "CatchAll" => Flow::Jump,
            "If" | "BrIf" | "BrOnNull" | "BrOnNonNull" | "BrOnCast" | "BrOnCastFail"
            | "BrOnCastDescEq" | "BrOnCastDescEqFail" => Flow::Conditional,
            "Call" | "CallIndirect" | "CallRef" => Flow::Call,
            "ReturnCall" | "ReturnCallIndirect" | "ReturnCallRef" => Flow::TailCall,
            "Return" => Flow::Return,
            "Unreachable" => Flow::Trap,
            "Throw" | "ThrowRef" | "Rethrow" | "Delegate" => Flow::Exception,
            "Resume" | "ResumeThrow" | "ResumeThrowRef" | "Suspend" | "Switch" => Flow::SwitchStack,
            "End" => Flow::End,
            _ => Flow::Next,
        }
    }
}

/// An explicit target in a complete function expression. Offsets are relative
/// to its first opcode (after local declarations), function indices include imports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Offset(usize),
    Function(u32),
    FunctionExit,
}
/// One explicit unsigned selector or the fallback label of `br_table`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BranchTableEntry {
    Case(u32),
    Default,
}

#[derive(Debug, Clone)]
pub struct Reference {
    pub source: usize,
    pub opcode: &'static Opcode,
    pub target: Target,
    pub table_entry: Option<BranchTableEntry>,
}

/// Resolve direct calls, function constants, if/else and structured branch depths.
/// An exception handler or an indirect call needs additional runtime context.
pub fn references(expression: &[u8]) -> Result<Vec<Reference>, String> {
    struct Frame {
        loop_entry: Option<usize>,
        exit: Option<usize>,
        alternative: Option<usize>,
        is_if: bool,
    }
    enum Pending {
        Label(usize),
        TableLabel(usize, BranchTableEntry),
        Alternative(usize),
        Function(u32),
    }
    let mut frames = vec![Frame {
        loop_entry: None,
        exit: None,
        alternative: None,
        is_if: false,
    }];
    let mut active = vec![0];
    let mut pending = Vec::new();
    for item in instructions(expression) {
        let (range, i) = item?;
        let frame = *active.last().ok_or("bytes after function end")?;
        let value_index = |v: &Value| v.u(32).map(|n| n as u32);
        let label = |depth: &Value| -> Result<usize, String> {
            let depth = value_index(depth)? as usize;
            let n = active
                .len()
                .checked_sub(1)
                .and_then(|last| last.checked_sub(depth))
                .ok_or("branch depth outside function")?;
            Ok(active[n])
        };
        let mut record = |p| pending.push((range.start, i.opcode, p));
        match i.opcode.id {
            "Block" | "Loop" | "If" | "Try" | "TryTable" => {
                if i.opcode.id == "TryTable" {
                    for catch in i.operands[0].list(Some(2))?[1].list(None)? {
                        record(Pending::Label(label(
                            catch.list(None)?.last().ok_or("missing catch label")?,
                        )?));
                    }
                }
                let id = frames.len();
                let is_if = i.opcode.id == "If";
                frames.push(Frame {
                    loop_entry: (i.opcode.id == "Loop").then_some(range.end),
                    exit: None,
                    alternative: None,
                    is_if,
                });
                active.push(id);
                if is_if {
                    record(Pending::Alternative(id));
                }
            }
            "Else" => {
                if !frames[frame].is_if || frames[frame].alternative.replace(range.end).is_some() {
                    return Err("misplaced else".into());
                }
                record(Pending::Label(frame));
            }
            "End" | "Delegate" => {
                frames[frame].exit = Some(range.end);
                active.pop();
            }
            "Call" | "ReturnCall" | "RefFunc" => {
                record(Pending::Function(value_index(&i.operands[0])?))
            }
            "Br" | "BrIf" | "BrOnNull" | "BrOnNonNull" => record(Pending::Label(label(&i.operands[0])?)),
            "BrTable" => {
                let (fallback, cases) = i.operands[0].list(None)?.split_last().ok_or("missing default label")?;
                for (index, depth) in cases.iter().enumerate() {
                    let index = u32::try_from(index).map_err(|_| "branch table index outside u32")?;
                    record(Pending::TableLabel(label(depth)?, BranchTableEntry::Case(index)));
                }
                record(Pending::TableLabel(label(fallback)?, BranchTableEntry::Default));
            }
            "BrOnCast" | "BrOnCastFail" | "BrOnCastDescEq" | "BrOnCastDescEqFail" => {
                record(Pending::Label(label(&i.operands[0].list(Some(4))?[1])?));
            }
            "Catch" | "CatchAll" => record(Pending::Label(frame)),
            "Resume" | "ResumeThrow" | "ResumeThrowRef" => {
                for handler in i
                    .operands
                    .last()
                    .ok_or("missing resume table")?
                    .list(None)?
                {
                    let fields = handler.list(None)?;
                    if fields.len() == 3 {
                        record(Pending::Label(label(&fields[2])?));
                    }
                }
            }
            "Return" => record(Pending::Label(0)),
            _ => {}
        }
    }
    if !active.is_empty() {
        return Err("unterminated function expression".into());
    }
    pending
        .into_iter()
        .map(|(source, opcode, p)| {
            let table_entry = match p {
                Pending::TableLabel(_, entry) => Some(entry),
                _ => None,
            };
            let target = match p {
                Pending::Function(i) => Target::Function(i),
                Pending::Label(0) | Pending::TableLabel(0, _) => Target::FunctionExit,
                Pending::Label(n) | Pending::TableLabel(n, _) => Target::Offset(
                    frames[n]
                        .loop_entry
                        .or(frames[n].exit)
                        .ok_or("unterminated label")?,
                ),
                Pending::Alternative(n) => Target::Offset(
                    frames[n]
                        .alternative
                        .or(frames[n].exit)
                        .ok_or("unterminated if")?,
                ),
            };
            Ok(Reference {
                source,
                opcode,
                target,
                table_entry,
            })
        })
        .collect()
}
#[cfg(test)]
mod label_tests {
    use super::*;
    #[test]
    fn resolves_nested_labels_and_calls() {
        let bytes = assemble_lines(
            "block [\"empty\"]\nloop [\"empty\"]\nbr_if 0\nbr 1\nend\nend\ncall 3\nend",
        )
        .unwrap();
        let refs = references(&bytes).unwrap();
        assert_eq!(
            refs.iter()
                .map(|r| (r.source, r.target))
                .collect::<Vec<_>>(),
            [
                (4, Target::Offset(4)),
                (6, Target::Offset(10)),
                (10, Target::Function(3))
            ]
        );
        assert!(references(&[0x0c, 1, 0x0b]).is_err());
    }

    #[test]
    fn preserves_duplicate_branch_cases_and_the_explicit_default() {
        let bytes = assemble_lines("block [\"empty\"]\nbr_table [[0,0,1]]\nend\nend").unwrap();
        let refs = references(&bytes).unwrap();
        assert_eq!(refs.iter().map(|r| (r.table_entry, r.target)).collect::<Vec<_>>(), [
            (Some(BranchTableEntry::Case(0)), Target::Offset(8)),
            (Some(BranchTableEntry::Case(1)), Target::Offset(8)),
            (Some(BranchTableEntry::Default), Target::FunctionExit),
        ]);
    }
}

/// The encoded numeric range when an entire immediate has a scalar representation.
pub fn scalar_domain(kind: &str) -> Option<(i128, i128)> {
    Some(match kind {
        "u32" | "f32" => (0, u32::MAX.into()),
        "s32" => (i32::MIN.into(), i32::MAX.into()),
        "s64" => (i64::MIN.into(), i64::MAX.into()),
        "f64" => (0, u64::MAX.into()),
        "lane" => (0, 15),
        "ordering" => (0, 1),
        "zero" => (0, 0),
        _ => return None,
    })
}

#[derive(Clone, Debug)]
pub struct Capture {
    pub name: String,
    pub field: &'static Field,
    pub restricted: bool,
    pub domain: Option<(i128, i128)>,
}

/// Compiled assembly pattern with named top-level fields and anonymous wildcards.
/// Captures preserve structured values including memargs, vectors, and tables.
#[derive(Clone, Debug)]
pub struct Pattern {
    template: InstructionTemplate,
    pub captures: Vec<Capture>,
    bindings: Vec<(usize, usize)>,
    wildcard: bool,
}
impl Pattern {
    pub fn parse(text: &str) -> Result<Self, String> {
        let (name, values) = parse_operands(text, true)?;
        let mut candidates = definitions(name).filter(|op| op.fields.len() == values.len());
        let op = candidates
            .next()
            .ok_or("unknown opcode or incorrect operand count")?;
        if candidates.next().is_some() {
            return Err("ambiguous mnemonic: use the opcode ID".into());
        }
        let mut pattern = Self {
            template: InstructionTemplate::new(op.id)?,
            captures: Vec::new(),
            bindings: Vec::new(),
            wildcard: false,
        };
        for (index, (field, value)) in op.fields.iter().zip(values).enumerate() {
            if let Value::Text(token) = &value {
                if token == "_" {
                    pattern.wildcard = true;
                    continue;
                }
                if let Some(label) = token.strip_prefix('$') {
                    let (name, class) = label
                        .split_once(':')
                        .map_or((label, None), |(a, b)| (a, Some(b)));
                    if name.is_empty()
                        || !name.bytes().enumerate().all(|(i, b)| {
                            b == b'_' || b.is_ascii_alphabetic() || i > 0 && b.is_ascii_digit()
                        })
                    {
                        return Err("invalid capture name".into());
                    }
                    if class.is_some_and(|c| c != field.kind) {
                        return Err("capture class differs from operand grammar".into());
                    }
                    let mut domain = scalar_domain(field.kind);
                    if field.kind == "lane" {
                        domain = Some((0, i128::from(lane_limit(op) - 1)));
                    }
                    let slot = if let Some(i) = pattern.captures.iter().position(|c| c.name == name)
                    {
                        let capture = &mut pattern.captures[i];
                        if capture.field.kind != field.kind {
                            return Err("repeated capture has incompatible operand kinds".into());
                        }
                        capture.restricted |= class.is_some();
                        i
                    } else {
                        pattern.captures.push(Capture {
                            name: name.into(),
                            field,
                            restricted: class.is_some(),
                            domain,
                        });
                        pattern.captures.len() - 1
                    };
                    pattern.bindings.push((index, slot));
                    continue;
                }
            }
            pattern.template.set(field.name, value)?;
        }
        Ok(pattern)
    }
    pub fn definition(&self) -> &'static Opcode {
        self.template.definition()
    }
    pub fn could_match(&self, bytes: &[u8]) -> bool {
        self.template.could_match(bytes)
    }
    pub fn matches_into(&self, bytes: &[u8], out: &mut Vec<Value>) -> Option<usize> {
        let op = self.template.opcode;
        let mut r = Reader {
            bytes,
            pos: 0,
            truncated: false,
        };
        let first = r.byte().ok()?;
        if op.prefix == 0 {
            if u32::from(first) != op.code {
                return None;
            }
        } else {
            if u32::from(first) != op.prefix {
                return None;
            }
            if r.uleb(32).ok()? != u64::from(op.code) {
                return None;
            }
        }
        let cap_len = self.captures.len();
        out.clear();
        out.resize(cap_len, Value::U(0));
        let mut bound_mask = 0u64;
        let mut bound_extra: Option<Vec<bool>> = (cap_len > 64).then(|| vec![false; cap_len]);
        for (index, field) in op.fields.iter().enumerate() {
            let is_bound = self.bindings.iter().any(|&(f_idx, _)| f_idx == index);
            if !is_bound {
                match field.kind {
                    "memarg" => {
                        let Ok(mut flags) = r.uleb(32) else {
                            out.clear();
                            return None;
                        };
                        let mut memory = 0u64;
                        if flags & 64 != 0 {
                            flags ^= 64;
                            let Ok(m) = r.uleb(32) else {
                                out.clear();
                                return None;
                            };
                            memory = m;
                        }
                        if flags >= 64 {
                            out.clear();
                            return None;
                        }
                        let Ok(offset) = r.uleb(ADDRESS_BITS) else {
                            out.clear();
                            return None;
                        };
                        if let Some(fixed) = &self.template.values[index] {
                            let Ok(a) = fixed.list(Some(3)) else {
                                out.clear();
                                return None;
                            };
                            if a[0].u(6).ok() != Some(flags)
                                || a[1].u(ADDRESS_BITS).ok() != Some(offset)
                                || a[2].u(32).ok() != Some(memory)
                            {
                                out.clear();
                                return None;
                            }
                        }
                        continue;
                    }
                    "v128" | "shuffle" => {
                        let mut raw = [0u8; 16];
                        for slot in &mut raw {
                            let Ok(b) = r.byte() else {
                                out.clear();
                                return None;
                            };
                            if field.kind == "shuffle" && b >= 32 {
                                out.clear();
                                return None;
                            }
                            *slot = b;
                        }
                        if let Some(fixed) = &self.template.values[index] {
                            let Ok(a) = fixed.list(Some(16)) else {
                                out.clear();
                                return None;
                            };
                            if !a
                                .iter()
                                .zip(raw)
                                .all(|(item, b)| item.u(8).ok() == Some(u64::from(b)))
                            {
                                out.clear();
                                return None;
                            }
                        }
                        continue;
                    }
                    _ => {}
                }
            }
            let val = read_value(&mut r, field.kind, op).ok()?;
            if let Some(fixed) = &self.template.values[index] {
                let same = match (fixed, &val) {
                    (Value::U(a), Value::U(b)) => a == b,
                    (Value::I(a), Value::I(b)) => a == b,
                    (Value::U(a), Value::I(b)) => *b >= 0 && *a == *b as u64,
                    (Value::I(a), Value::U(b)) => *a >= 0 && *a as u64 == *b,
                    _ => {
                        thread_local! {
                            static CMP_SCRATCH: std::cell::RefCell<(Vec<u8>, Vec<u8>)> =
                                const { std::cell::RefCell::new((Vec::new(), Vec::new())) };
                        }
                        let matched = CMP_SCRATCH.with(|cell| {
                            let (want, got) = &mut *cell.borrow_mut();
                            want.clear();
                            got.clear();
                            write_value(want, fixed, field.kind, op).ok()?;
                            write_value(got, &val, field.kind, op).ok()?;
                            Some(want == got)
                        });
                        matched?
                    }
                };
                if !same {
                    out.clear();
                    return None;
                }
            }
            for &(f_idx, slot) in &self.bindings {
                if f_idx != index {
                    continue;
                }
                let already = if let Some(extra) = &mut bound_extra {
                    let prev = extra[slot];
                    extra[slot] = true;
                    prev
                } else {
                    let bit = 1u64 << slot;
                    let prev = (bound_mask & bit) != 0;
                    bound_mask |= bit;
                    prev
                };
                if already {
                    if out[slot] != val {
                        out.clear();
                        return None;
                    }
                } else {
                    out[slot] = val.clone();
                }
            }
        }
        Some(r.pos)
    }
    pub fn matches(&self, bytes: &[u8]) -> Option<(usize, Vec<Value>)> {
        let mut values = Vec::with_capacity(self.captures.len());
        let len = self.matches_into(bytes, &mut values)?;
        Some((len, values))
    }
    pub fn encode(&self, values: &[Value]) -> Result<Vec<u8>, String> {
        if self.wildcard || values.len() != self.captures.len() {
            return Err("unbound operands".into());
        }
        let mut t = self.template.clone();
        for &(field, slot) in &self.bindings {
            t.set(t.opcode.fields[field].name, values[slot].clone())?;
        }
        t.encode()
    }
}
#[cfg(test)]
mod pattern_tests {
    use super::*;
    #[test]
    fn captures_fields_and_preserves_exact_ranges() {
        let scalar = Pattern::parse("i32.const [$x:s32]").unwrap();
        assert_eq!(
            scalar.matches(&[0x41, 0x81, 0]).unwrap(),
            (3, vec![Value::I(1)])
        );
        assert_eq!(
            scalar.encode(&[Value::I(-8)]).unwrap(),
            build::encode_I32Const(-8).unwrap()
        );
        let aggregate = Pattern::parse("i32.load [$m]").unwrap();
        let bytes = assemble("i32.load [[1,28,0]]").unwrap();
        assert_eq!(
            aggregate
                .encode(&aggregate.matches(&bytes).unwrap().1)
                .unwrap(),
            bytes
        );
        let repeat = Pattern::parse("memory.copy [$i,$i]").unwrap();
        assert!(repeat.matches(&[0xfc, 10, 0, 1]).is_none());
        assert!(repeat.matches(&[0xfc, 10, 3, 3]).is_some());
        let mut scratch = Vec::with_capacity(4);
        assert_eq!(scalar.matches_into(&[0x41, 0x81, 0], &mut scratch), Some(3));
        assert_eq!(scratch, vec![Value::I(1)]);
        assert_eq!(repeat.matches_into(&[0xfc, 10, 0, 1], &mut scratch), None);
        assert!(scratch.is_empty());
    }

    #[test]
    fn wat_syntax_and_format_wat_round_trip() {
        // Default natural alignment, explicit offset/align, multi-memory, and lane instructions.
        assert_eq!(assemble("i32.load").unwrap(), assemble("i32.load [[2,0,0]]").unwrap());
        assert_eq!(assemble("i32.load offset=16 align=4").unwrap(), assemble("i32.load [[2,16,0]]").unwrap());
        assert_eq!(assemble("i32.load 1 offset=16 align=2").unwrap(), assemble("i32.load [[1,16,1]]").unwrap());
        assert_eq!(assemble("i32.load 1").unwrap(), assemble("i32.load [[2,0,1]]").unwrap());
        assert_eq!(assemble("v128.load8_lane offset=8 align=1 3").unwrap(), assemble("v128.load8_lane [[0,8,0],3]").unwrap());
        assert_eq!(assemble("v128.load8_lane 3").unwrap(), assemble("v128.load8_lane [[0,0,0],3]").unwrap());
        assert_eq!(assemble("v128.load8_lane 1 3").unwrap(), assemble("v128.load8_lane [[0,0,1],3]").unwrap());

        // WAT memarg + trailing lane capture and wildcard patterns.
        let lane_pat = Pattern::parse("v128.load8_lane offset=8 $lane").unwrap();
        let lane_bytes = assemble("v128.load8_lane offset=8 align=1 5").unwrap();
        let mut scratch = Vec::new();
        assert_eq!(lane_pat.matches_into(&lane_bytes, &mut scratch), Some(lane_bytes.len()));
        assert_eq!(scratch, vec![Value::U(5)]);
        assert_eq!(lane_pat.encode(&[Value::U(5)]).unwrap(), lane_bytes);
        let default_lane_pat = Pattern::parse("v128.load8_lane $lane").unwrap();
        let default_lane_bytes = assemble("v128.load8_lane 7").unwrap();
        assert_eq!(default_lane_pat.matches_into(&default_lane_bytes, &mut scratch), Some(default_lane_bytes.len()));
        assert_eq!(scratch, vec![Value::U(7)]);
        let wild_memarg = Pattern::parse("v128.load8_lane _ $lane").unwrap();
        assert_eq!(wild_memarg.matches_into(&lane_bytes, &mut scratch), Some(lane_bytes.len()));
        assert_eq!(scratch, vec![Value::U(5)]);
        let whole_memarg = Pattern::parse("i32.load $m").unwrap();
        assert!(whole_memarg.matches(&assemble("i32.load offset=16").unwrap()).is_some());

        // WAT v128.const shapes and i8x16.shuffle + single-bracket shorthand.
        assert_eq!(
            assemble("v128.const i32x4 1 2 3 4").unwrap(),
            assemble("v128.const [[1,0,0,0,2,0,0,0,3,0,0,0,4,0,0,0]]").unwrap()
        );
        assert_eq!(
            assemble("v128.const [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]").unwrap(),
            assemble("v128.const i8x16 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15").unwrap()
        );
        assert_eq!(
            assemble("v128.const f32x4 1.0 -0.5 0.0 2.5").unwrap(),
            assemble("v128.const [[0,0,128,63,0,0,0,191,0,0,0,0,0,0,32,64]]").unwrap()
        );
        assert_eq!(
            assemble("i8x16.shuffle 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15").unwrap(),
            assemble("i8x16.shuffle [0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15]").unwrap()
        );

        // format_wat round-trips cleanly.
        assert_eq!(decode(&assemble("i32.load").unwrap()).unwrap().format_wat(), "i32.load");
        assert_eq!(decode(&assemble("i32.load offset=16 align=4").unwrap()).unwrap().format_wat(), "i32.load offset=16");
        assert_eq!(decode(&assemble("i32.load 1 offset=16 align=2").unwrap()).unwrap().format_wat(), "i32.load 1 offset=16 align=2");
        assert_eq!(decode(&assemble("i32.const -17").unwrap()).unwrap().format_wat(), "i32.const -17");

        // Negative WAT syntax rejections.
        for bad in [
            "i32.load align=3",
            "i32.load align=0",
            "i32.load offset=4 offset=8",
            "i32.load align=2 align=4",
            "i32.load bogus",
            "v128.const i32x4 1 2 3",
            "v128.const i8x16 256 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0",
            "i8x16.shuffle 0 1 2",
        ] {
            assert!(assemble(bad).is_err(), "expected error for `{bad}`");
        }
    }
}

pub static OPCODES:&[Opcode]=&[
Opcode{stack_arity:Some((0,0)),id:"Unreachable",mnemonic:"unreachable",prefix:0,code:0,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((0,0)),id:"Nop",mnemonic:"nop",prefix:0,code:1,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:None,id:"Block",mnemonic:"block",prefix:0,code:2,feature:"mvp",nullable:None,natural_align:None,fields:&[Field{name:"blockty",kind:"block"},]},
Opcode{stack_arity:None,id:"Loop",mnemonic:"loop",prefix:0,code:3,feature:"mvp",nullable:None,natural_align:None,fields:&[Field{name:"blockty",kind:"block"},]},
Opcode{stack_arity:None,id:"If",mnemonic:"if",prefix:0,code:4,feature:"mvp",nullable:None,natural_align:None,fields:&[Field{name:"blockty",kind:"block"},]},
Opcode{stack_arity:None,id:"Else",mnemonic:"else",prefix:0,code:5,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:None,id:"Try",mnemonic:"try",prefix:0,code:6,feature:"legacy_exceptions",nullable:None,natural_align:None,fields:&[Field{name:"blockty",kind:"block"},]},
Opcode{stack_arity:None,id:"Catch",mnemonic:"catch",prefix:0,code:7,feature:"legacy_exceptions",nullable:None,natural_align:None,fields:&[Field{name:"tag_index",kind:"u32"},]},
Opcode{stack_arity:None,id:"Throw",mnemonic:"throw",prefix:0,code:8,feature:"exceptions",nullable:None,natural_align:None,fields:&[Field{name:"tag_index",kind:"u32"},]},
Opcode{stack_arity:Some((0,0)),id:"Rethrow",mnemonic:"rethrow",prefix:0,code:9,feature:"legacy_exceptions",nullable:None,natural_align:None,fields:&[Field{name:"relative_depth",kind:"u32"},]},
Opcode{stack_arity:Some((1,0)),id:"ThrowRef",mnemonic:"throw_ref",prefix:0,code:10,feature:"exceptions",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:None,id:"End",mnemonic:"end",prefix:0,code:11,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:None,id:"Br",mnemonic:"br",prefix:0,code:12,feature:"mvp",nullable:None,natural_align:None,fields:&[Field{name:"relative_depth",kind:"u32"},]},
Opcode{stack_arity:None,id:"BrIf",mnemonic:"br_if",prefix:0,code:13,feature:"mvp",nullable:None,natural_align:None,fields:&[Field{name:"relative_depth",kind:"u32"},]},
Opcode{stack_arity:None,id:"BrTable",mnemonic:"br_table",prefix:0,code:14,feature:"mvp",nullable:None,natural_align:None,fields:&[Field{name:"targets",kind:"br_table"},]},
Opcode{stack_arity:None,id:"Return",mnemonic:"return",prefix:0,code:15,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:None,id:"Call",mnemonic:"call",prefix:0,code:16,feature:"mvp",nullable:None,natural_align:None,fields:&[Field{name:"function_index",kind:"u32"},]},
Opcode{stack_arity:None,id:"CallIndirect",mnemonic:"call_indirect",prefix:0,code:17,feature:"mvp",nullable:None,natural_align:None,fields:&[Field{name:"type_index",kind:"u32"},Field{name:"table_index",kind:"u32"},]},
Opcode{stack_arity:None,id:"ReturnCall",mnemonic:"return_call",prefix:0,code:18,feature:"tail_call",nullable:None,natural_align:None,fields:&[Field{name:"function_index",kind:"u32"},]},
Opcode{stack_arity:None,id:"ReturnCallIndirect",mnemonic:"return_call_indirect",prefix:0,code:19,feature:"tail_call",nullable:None,natural_align:None,fields:&[Field{name:"type_index",kind:"u32"},Field{name:"table_index",kind:"u32"},]},
Opcode{stack_arity:None,id:"CallRef",mnemonic:"call_ref",prefix:0,code:20,feature:"function_references",nullable:None,natural_align:None,fields:&[Field{name:"type_index",kind:"u32"},]},
Opcode{stack_arity:None,id:"ReturnCallRef",mnemonic:"return_call_ref",prefix:0,code:21,feature:"function_references",nullable:None,natural_align:None,fields:&[Field{name:"type_index",kind:"u32"},]},
Opcode{stack_arity:None,id:"Delegate",mnemonic:"delegate",prefix:0,code:24,feature:"legacy_exceptions",nullable:None,natural_align:None,fields:&[Field{name:"relative_depth",kind:"u32"},]},
Opcode{stack_arity:None,id:"CatchAll",mnemonic:"catch_all",prefix:0,code:25,feature:"legacy_exceptions",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,0)),id:"Drop",mnemonic:"drop",prefix:0,code:26,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((3,1)),id:"Select",mnemonic:"select",prefix:0,code:27,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:None,id:"TypedSelect",mnemonic:"select",prefix:0,code:28,feature:"reference_types",nullable:None,natural_align:None,fields:&[Field{name:"types",kind:"valtypes"},]},
Opcode{stack_arity:None,id:"TryTable",mnemonic:"try_table",prefix:0,code:31,feature:"exceptions",nullable:None,natural_align:None,fields:&[Field{name:"try_table",kind:"try_table"},]},
Opcode{stack_arity:Some((0,1)),id:"LocalGet",mnemonic:"local.get",prefix:0,code:32,feature:"mvp",nullable:None,natural_align:None,fields:&[Field{name:"local_index",kind:"u32"},]},
Opcode{stack_arity:Some((1,0)),id:"LocalSet",mnemonic:"local.set",prefix:0,code:33,feature:"mvp",nullable:None,natural_align:None,fields:&[Field{name:"local_index",kind:"u32"},]},
Opcode{stack_arity:Some((1,1)),id:"LocalTee",mnemonic:"local.tee",prefix:0,code:34,feature:"mvp",nullable:None,natural_align:None,fields:&[Field{name:"local_index",kind:"u32"},]},
Opcode{stack_arity:Some((0,1)),id:"GlobalGet",mnemonic:"global.get",prefix:0,code:35,feature:"mvp",nullable:None,natural_align:None,fields:&[Field{name:"global_index",kind:"u32"},]},
Opcode{stack_arity:Some((1,0)),id:"GlobalSet",mnemonic:"global.set",prefix:0,code:36,feature:"mvp",nullable:None,natural_align:None,fields:&[Field{name:"global_index",kind:"u32"},]},
Opcode{stack_arity:Some((1,1)),id:"TableGet",mnemonic:"table.get",prefix:0,code:37,feature:"reference_types",nullable:None,natural_align:None,fields:&[Field{name:"table",kind:"u32"},]},
Opcode{stack_arity:Some((2,0)),id:"TableSet",mnemonic:"table.set",prefix:0,code:38,feature:"reference_types",nullable:None,natural_align:None,fields:&[Field{name:"table",kind:"u32"},]},
Opcode{stack_arity:Some((1,1)),id:"I32Load",mnemonic:"i32.load",prefix:0,code:40,feature:"mvp",nullable:None,natural_align:Some(2),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((1,1)),id:"I64Load",mnemonic:"i64.load",prefix:0,code:41,feature:"mvp",nullable:None,natural_align:Some(3),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((1,1)),id:"F32Load",mnemonic:"f32.load",prefix:0,code:42,feature:"mvp",nullable:None,natural_align:Some(2),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((1,1)),id:"F64Load",mnemonic:"f64.load",prefix:0,code:43,feature:"mvp",nullable:None,natural_align:Some(3),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((1,1)),id:"I32Load8S",mnemonic:"i32.load8_s",prefix:0,code:44,feature:"mvp",nullable:None,natural_align:Some(0),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((1,1)),id:"I32Load8U",mnemonic:"i32.load8_u",prefix:0,code:45,feature:"mvp",nullable:None,natural_align:Some(0),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((1,1)),id:"I32Load16S",mnemonic:"i32.load16_s",prefix:0,code:46,feature:"mvp",nullable:None,natural_align:Some(1),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((1,1)),id:"I32Load16U",mnemonic:"i32.load16_u",prefix:0,code:47,feature:"mvp",nullable:None,natural_align:Some(1),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((1,1)),id:"I64Load8S",mnemonic:"i64.load8_s",prefix:0,code:48,feature:"mvp",nullable:None,natural_align:Some(0),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((1,1)),id:"I64Load8U",mnemonic:"i64.load8_u",prefix:0,code:49,feature:"mvp",nullable:None,natural_align:Some(0),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((1,1)),id:"I64Load16S",mnemonic:"i64.load16_s",prefix:0,code:50,feature:"mvp",nullable:None,natural_align:Some(1),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((1,1)),id:"I64Load16U",mnemonic:"i64.load16_u",prefix:0,code:51,feature:"mvp",nullable:None,natural_align:Some(1),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((1,1)),id:"I64Load32S",mnemonic:"i64.load32_s",prefix:0,code:52,feature:"mvp",nullable:None,natural_align:Some(2),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((1,1)),id:"I64Load32U",mnemonic:"i64.load32_u",prefix:0,code:53,feature:"mvp",nullable:None,natural_align:Some(2),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,0)),id:"I32Store",mnemonic:"i32.store",prefix:0,code:54,feature:"mvp",nullable:None,natural_align:Some(2),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,0)),id:"I64Store",mnemonic:"i64.store",prefix:0,code:55,feature:"mvp",nullable:None,natural_align:Some(3),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,0)),id:"F32Store",mnemonic:"f32.store",prefix:0,code:56,feature:"mvp",nullable:None,natural_align:Some(2),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,0)),id:"F64Store",mnemonic:"f64.store",prefix:0,code:57,feature:"mvp",nullable:None,natural_align:Some(3),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,0)),id:"I32Store8",mnemonic:"i32.store8",prefix:0,code:58,feature:"mvp",nullable:None,natural_align:Some(0),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,0)),id:"I32Store16",mnemonic:"i32.store16",prefix:0,code:59,feature:"mvp",nullable:None,natural_align:Some(1),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,0)),id:"I64Store8",mnemonic:"i64.store8",prefix:0,code:60,feature:"mvp",nullable:None,natural_align:Some(0),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,0)),id:"I64Store16",mnemonic:"i64.store16",prefix:0,code:61,feature:"mvp",nullable:None,natural_align:Some(1),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,0)),id:"I64Store32",mnemonic:"i64.store32",prefix:0,code:62,feature:"mvp",nullable:None,natural_align:Some(2),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((0,1)),id:"MemorySize",mnemonic:"memory.size",prefix:0,code:63,feature:"mvp",nullable:None,natural_align:None,fields:&[Field{name:"mem",kind:"u32"},]},
Opcode{stack_arity:Some((1,1)),id:"MemoryGrow",mnemonic:"memory.grow",prefix:0,code:64,feature:"mvp",nullable:None,natural_align:None,fields:&[Field{name:"mem",kind:"u32"},]},
Opcode{stack_arity:Some((0,1)),id:"I32Const",mnemonic:"i32.const",prefix:0,code:65,feature:"mvp",nullable:None,natural_align:None,fields:&[Field{name:"value",kind:"s32"},]},
Opcode{stack_arity:Some((0,1)),id:"I64Const",mnemonic:"i64.const",prefix:0,code:66,feature:"mvp",nullable:None,natural_align:None,fields:&[Field{name:"value",kind:"s64"},]},
Opcode{stack_arity:Some((0,1)),id:"F32Const",mnemonic:"f32.const",prefix:0,code:67,feature:"mvp",nullable:None,natural_align:None,fields:&[Field{name:"value",kind:"f32"},]},
Opcode{stack_arity:Some((0,1)),id:"F64Const",mnemonic:"f64.const",prefix:0,code:68,feature:"mvp",nullable:None,natural_align:None,fields:&[Field{name:"value",kind:"f64"},]},
Opcode{stack_arity:Some((1,1)),id:"I32Eqz",mnemonic:"i32.eqz",prefix:0,code:69,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32Eq",mnemonic:"i32.eq",prefix:0,code:70,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32Ne",mnemonic:"i32.ne",prefix:0,code:71,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32LtS",mnemonic:"i32.lt_s",prefix:0,code:72,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32LtU",mnemonic:"i32.lt_u",prefix:0,code:73,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32GtS",mnemonic:"i32.gt_s",prefix:0,code:74,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32GtU",mnemonic:"i32.gt_u",prefix:0,code:75,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32LeS",mnemonic:"i32.le_s",prefix:0,code:76,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32LeU",mnemonic:"i32.le_u",prefix:0,code:77,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32GeS",mnemonic:"i32.ge_s",prefix:0,code:78,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32GeU",mnemonic:"i32.ge_u",prefix:0,code:79,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I64Eqz",mnemonic:"i64.eqz",prefix:0,code:80,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64Eq",mnemonic:"i64.eq",prefix:0,code:81,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64Ne",mnemonic:"i64.ne",prefix:0,code:82,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64LtS",mnemonic:"i64.lt_s",prefix:0,code:83,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64LtU",mnemonic:"i64.lt_u",prefix:0,code:84,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64GtS",mnemonic:"i64.gt_s",prefix:0,code:85,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64GtU",mnemonic:"i64.gt_u",prefix:0,code:86,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64LeS",mnemonic:"i64.le_s",prefix:0,code:87,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64LeU",mnemonic:"i64.le_u",prefix:0,code:88,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64GeS",mnemonic:"i64.ge_s",prefix:0,code:89,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64GeU",mnemonic:"i64.ge_u",prefix:0,code:90,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F32Eq",mnemonic:"f32.eq",prefix:0,code:91,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F32Ne",mnemonic:"f32.ne",prefix:0,code:92,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F32Lt",mnemonic:"f32.lt",prefix:0,code:93,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F32Gt",mnemonic:"f32.gt",prefix:0,code:94,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F32Le",mnemonic:"f32.le",prefix:0,code:95,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F32Ge",mnemonic:"f32.ge",prefix:0,code:96,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F64Eq",mnemonic:"f64.eq",prefix:0,code:97,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F64Ne",mnemonic:"f64.ne",prefix:0,code:98,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F64Lt",mnemonic:"f64.lt",prefix:0,code:99,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F64Gt",mnemonic:"f64.gt",prefix:0,code:100,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F64Le",mnemonic:"f64.le",prefix:0,code:101,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F64Ge",mnemonic:"f64.ge",prefix:0,code:102,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I32Clz",mnemonic:"i32.clz",prefix:0,code:103,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I32Ctz",mnemonic:"i32.ctz",prefix:0,code:104,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I32Popcnt",mnemonic:"i32.popcnt",prefix:0,code:105,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32Add",mnemonic:"i32.add",prefix:0,code:106,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32Sub",mnemonic:"i32.sub",prefix:0,code:107,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32Mul",mnemonic:"i32.mul",prefix:0,code:108,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32DivS",mnemonic:"i32.div_s",prefix:0,code:109,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32DivU",mnemonic:"i32.div_u",prefix:0,code:110,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32RemS",mnemonic:"i32.rem_s",prefix:0,code:111,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32RemU",mnemonic:"i32.rem_u",prefix:0,code:112,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32And",mnemonic:"i32.and",prefix:0,code:113,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32Or",mnemonic:"i32.or",prefix:0,code:114,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32Xor",mnemonic:"i32.xor",prefix:0,code:115,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32Shl",mnemonic:"i32.shl",prefix:0,code:116,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32ShrS",mnemonic:"i32.shr_s",prefix:0,code:117,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32ShrU",mnemonic:"i32.shr_u",prefix:0,code:118,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32Rotl",mnemonic:"i32.rotl",prefix:0,code:119,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32Rotr",mnemonic:"i32.rotr",prefix:0,code:120,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I64Clz",mnemonic:"i64.clz",prefix:0,code:121,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I64Ctz",mnemonic:"i64.ctz",prefix:0,code:122,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I64Popcnt",mnemonic:"i64.popcnt",prefix:0,code:123,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64Add",mnemonic:"i64.add",prefix:0,code:124,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64Sub",mnemonic:"i64.sub",prefix:0,code:125,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64Mul",mnemonic:"i64.mul",prefix:0,code:126,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64DivS",mnemonic:"i64.div_s",prefix:0,code:127,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64DivU",mnemonic:"i64.div_u",prefix:0,code:128,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64RemS",mnemonic:"i64.rem_s",prefix:0,code:129,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64RemU",mnemonic:"i64.rem_u",prefix:0,code:130,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64And",mnemonic:"i64.and",prefix:0,code:131,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64Or",mnemonic:"i64.or",prefix:0,code:132,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64Xor",mnemonic:"i64.xor",prefix:0,code:133,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64Shl",mnemonic:"i64.shl",prefix:0,code:134,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64ShrS",mnemonic:"i64.shr_s",prefix:0,code:135,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64ShrU",mnemonic:"i64.shr_u",prefix:0,code:136,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64Rotl",mnemonic:"i64.rotl",prefix:0,code:137,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64Rotr",mnemonic:"i64.rotr",prefix:0,code:138,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F32Abs",mnemonic:"f32.abs",prefix:0,code:139,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F32Neg",mnemonic:"f32.neg",prefix:0,code:140,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F32Ceil",mnemonic:"f32.ceil",prefix:0,code:141,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F32Floor",mnemonic:"f32.floor",prefix:0,code:142,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F32Trunc",mnemonic:"f32.trunc",prefix:0,code:143,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F32Nearest",mnemonic:"f32.nearest",prefix:0,code:144,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F32Sqrt",mnemonic:"f32.sqrt",prefix:0,code:145,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F32Add",mnemonic:"f32.add",prefix:0,code:146,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F32Sub",mnemonic:"f32.sub",prefix:0,code:147,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F32Mul",mnemonic:"f32.mul",prefix:0,code:148,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F32Div",mnemonic:"f32.div",prefix:0,code:149,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F32Min",mnemonic:"f32.min",prefix:0,code:150,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F32Max",mnemonic:"f32.max",prefix:0,code:151,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F32Copysign",mnemonic:"f32.copysign",prefix:0,code:152,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F64Abs",mnemonic:"f64.abs",prefix:0,code:153,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F64Neg",mnemonic:"f64.neg",prefix:0,code:154,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F64Ceil",mnemonic:"f64.ceil",prefix:0,code:155,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F64Floor",mnemonic:"f64.floor",prefix:0,code:156,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F64Trunc",mnemonic:"f64.trunc",prefix:0,code:157,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F64Nearest",mnemonic:"f64.nearest",prefix:0,code:158,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F64Sqrt",mnemonic:"f64.sqrt",prefix:0,code:159,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F64Add",mnemonic:"f64.add",prefix:0,code:160,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F64Sub",mnemonic:"f64.sub",prefix:0,code:161,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F64Mul",mnemonic:"f64.mul",prefix:0,code:162,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F64Div",mnemonic:"f64.div",prefix:0,code:163,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F64Min",mnemonic:"f64.min",prefix:0,code:164,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F64Max",mnemonic:"f64.max",prefix:0,code:165,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F64Copysign",mnemonic:"f64.copysign",prefix:0,code:166,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I32WrapI64",mnemonic:"i32.wrap_i64",prefix:0,code:167,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I32TruncF32S",mnemonic:"i32.trunc_f32_s",prefix:0,code:168,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I32TruncF32U",mnemonic:"i32.trunc_f32_u",prefix:0,code:169,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I32TruncF64S",mnemonic:"i32.trunc_f64_s",prefix:0,code:170,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I32TruncF64U",mnemonic:"i32.trunc_f64_u",prefix:0,code:171,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I64ExtendI32S",mnemonic:"i64.extend_i32_s",prefix:0,code:172,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I64ExtendI32U",mnemonic:"i64.extend_i32_u",prefix:0,code:173,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I64TruncF32S",mnemonic:"i64.trunc_f32_s",prefix:0,code:174,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I64TruncF32U",mnemonic:"i64.trunc_f32_u",prefix:0,code:175,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I64TruncF64S",mnemonic:"i64.trunc_f64_s",prefix:0,code:176,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I64TruncF64U",mnemonic:"i64.trunc_f64_u",prefix:0,code:177,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F32ConvertI32S",mnemonic:"f32.convert_i32_s",prefix:0,code:178,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F32ConvertI32U",mnemonic:"f32.convert_i32_u",prefix:0,code:179,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F32ConvertI64S",mnemonic:"f32.convert_i64_s",prefix:0,code:180,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F32ConvertI64U",mnemonic:"f32.convert_i64_u",prefix:0,code:181,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F32DemoteF64",mnemonic:"f32.demote_f64",prefix:0,code:182,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F64ConvertI32S",mnemonic:"f64.convert_i32_s",prefix:0,code:183,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F64ConvertI32U",mnemonic:"f64.convert_i32_u",prefix:0,code:184,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F64ConvertI64S",mnemonic:"f64.convert_i64_s",prefix:0,code:185,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F64ConvertI64U",mnemonic:"f64.convert_i64_u",prefix:0,code:186,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F64PromoteF32",mnemonic:"f64.promote_f32",prefix:0,code:187,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I32ReinterpretF32",mnemonic:"i32.reinterpret_f32",prefix:0,code:188,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I64ReinterpretF64",mnemonic:"i64.reinterpret_f64",prefix:0,code:189,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F32ReinterpretI32",mnemonic:"f32.reinterpret_i32",prefix:0,code:190,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F64ReinterpretI64",mnemonic:"f64.reinterpret_i64",prefix:0,code:191,feature:"mvp",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I32Extend8S",mnemonic:"i32.extend8_s",prefix:0,code:192,feature:"sign_extension",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I32Extend16S",mnemonic:"i32.extend16_s",prefix:0,code:193,feature:"sign_extension",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I64Extend8S",mnemonic:"i64.extend8_s",prefix:0,code:194,feature:"sign_extension",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I64Extend16S",mnemonic:"i64.extend16_s",prefix:0,code:195,feature:"sign_extension",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I64Extend32S",mnemonic:"i64.extend32_s",prefix:0,code:196,feature:"sign_extension",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((0,1)),id:"RefNull",mnemonic:"ref.null",prefix:0,code:208,feature:"reference_types",nullable:None,natural_align:None,fields:&[Field{name:"hty",kind:"heaptype"},]},
Opcode{stack_arity:Some((1,1)),id:"RefIsNull",mnemonic:"ref.is_null",prefix:0,code:209,feature:"reference_types",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((0,1)),id:"RefFunc",mnemonic:"ref.func",prefix:0,code:210,feature:"reference_types",nullable:None,natural_align:None,fields:&[Field{name:"function_index",kind:"u32"},]},
Opcode{stack_arity:Some((2,1)),id:"RefEq",mnemonic:"ref.eq",prefix:0,code:211,feature:"gc",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"RefAsNonNull",mnemonic:"ref.as_non_null",prefix:0,code:212,feature:"function_references",nullable:Some(false),natural_align:None,fields:&[]},
Opcode{stack_arity:None,id:"BrOnNull",mnemonic:"br_on_null",prefix:0,code:213,feature:"function_references",nullable:None,natural_align:None,fields:&[Field{name:"relative_depth",kind:"u32"},]},
Opcode{stack_arity:None,id:"BrOnNonNull",mnemonic:"br_on_non_null",prefix:0,code:214,feature:"function_references",nullable:Some(false),natural_align:None,fields:&[Field{name:"relative_depth",kind:"u32"},]},
Opcode{stack_arity:Some((1,1)),id:"ContNew",mnemonic:"cont.new",prefix:0,code:224,feature:"stack_switching",nullable:None,natural_align:None,fields:&[Field{name:"cont_type_index",kind:"u32"},]},
Opcode{stack_arity:None,id:"ContBind",mnemonic:"cont.bind",prefix:0,code:225,feature:"stack_switching",nullable:None,natural_align:None,fields:&[Field{name:"argument_index",kind:"u32"},Field{name:"result_index",kind:"u32"},]},
Opcode{stack_arity:None,id:"Suspend",mnemonic:"suspend",prefix:0,code:226,feature:"stack_switching",nullable:None,natural_align:None,fields:&[Field{name:"tag_index",kind:"u32"},]},
Opcode{stack_arity:None,id:"Resume",mnemonic:"resume",prefix:0,code:227,feature:"stack_switching",nullable:None,natural_align:None,fields:&[Field{name:"cont_type_index",kind:"u32"},Field{name:"resume_table",kind:"resume_table"},]},
Opcode{stack_arity:None,id:"ResumeThrow",mnemonic:"resume_throw",prefix:0,code:228,feature:"stack_switching",nullable:None,natural_align:None,fields:&[Field{name:"cont_type_index",kind:"u32"},Field{name:"tag_index",kind:"u32"},Field{name:"resume_table",kind:"resume_table"},]},
Opcode{stack_arity:None,id:"ResumeThrowRef",mnemonic:"resume_throw_ref",prefix:0,code:229,feature:"stack_switching",nullable:None,natural_align:None,fields:&[Field{name:"cont_type_index",kind:"u32"},Field{name:"resume_table",kind:"resume_table"},]},
Opcode{stack_arity:None,id:"Switch",mnemonic:"switch",prefix:0,code:230,feature:"stack_switching",nullable:None,natural_align:None,fields:&[Field{name:"cont_type_index",kind:"u32"},Field{name:"tag_index",kind:"u32"},]},
Opcode{stack_arity:None,id:"StructNew",mnemonic:"struct.new",prefix:251,code:0,feature:"gc",nullable:None,natural_align:None,fields:&[Field{name:"struct_type_index",kind:"u32"},]},
Opcode{stack_arity:Some((0,1)),id:"StructNewDefault",mnemonic:"struct.new_default",prefix:251,code:1,feature:"gc",nullable:None,natural_align:None,fields:&[Field{name:"struct_type_index",kind:"u32"},]},
Opcode{stack_arity:Some((1,1)),id:"StructGet",mnemonic:"struct.get",prefix:251,code:2,feature:"gc",nullable:None,natural_align:None,fields:&[Field{name:"struct_type_index",kind:"u32"},Field{name:"field_index",kind:"u32"},]},
Opcode{stack_arity:Some((1,1)),id:"StructGetS",mnemonic:"struct.get_s",prefix:251,code:3,feature:"gc",nullable:None,natural_align:None,fields:&[Field{name:"struct_type_index",kind:"u32"},Field{name:"field_index",kind:"u32"},]},
Opcode{stack_arity:Some((1,1)),id:"StructGetU",mnemonic:"struct.get_u",prefix:251,code:4,feature:"gc",nullable:None,natural_align:None,fields:&[Field{name:"struct_type_index",kind:"u32"},Field{name:"field_index",kind:"u32"},]},
Opcode{stack_arity:Some((2,0)),id:"StructSet",mnemonic:"struct.set",prefix:251,code:5,feature:"gc",nullable:None,natural_align:None,fields:&[Field{name:"struct_type_index",kind:"u32"},Field{name:"field_index",kind:"u32"},]},
Opcode{stack_arity:Some((2,1)),id:"ArrayNew",mnemonic:"array.new",prefix:251,code:6,feature:"gc",nullable:None,natural_align:None,fields:&[Field{name:"array_type_index",kind:"u32"},]},
Opcode{stack_arity:Some((1,1)),id:"ArrayNewDefault",mnemonic:"array.new_default",prefix:251,code:7,feature:"gc",nullable:None,natural_align:None,fields:&[Field{name:"array_type_index",kind:"u32"},]},
Opcode{stack_arity:None,id:"ArrayNewFixed",mnemonic:"array.new_fixed",prefix:251,code:8,feature:"gc",nullable:None,natural_align:None,fields:&[Field{name:"array_type_index",kind:"u32"},Field{name:"array_size",kind:"u32"},]},
Opcode{stack_arity:Some((2,1)),id:"ArrayNewData",mnemonic:"array.new_data",prefix:251,code:9,feature:"gc",nullable:None,natural_align:None,fields:&[Field{name:"array_type_index",kind:"u32"},Field{name:"array_data_index",kind:"u32"},]},
Opcode{stack_arity:Some((2,1)),id:"ArrayNewElem",mnemonic:"array.new_elem",prefix:251,code:10,feature:"gc",nullable:None,natural_align:None,fields:&[Field{name:"array_type_index",kind:"u32"},Field{name:"array_elem_index",kind:"u32"},]},
Opcode{stack_arity:Some((2,1)),id:"ArrayGet",mnemonic:"array.get",prefix:251,code:11,feature:"gc",nullable:None,natural_align:None,fields:&[Field{name:"array_type_index",kind:"u32"},]},
Opcode{stack_arity:Some((2,1)),id:"ArrayGetS",mnemonic:"array.get_s",prefix:251,code:12,feature:"gc",nullable:None,natural_align:None,fields:&[Field{name:"array_type_index",kind:"u32"},]},
Opcode{stack_arity:Some((2,1)),id:"ArrayGetU",mnemonic:"array.get_u",prefix:251,code:13,feature:"gc",nullable:None,natural_align:None,fields:&[Field{name:"array_type_index",kind:"u32"},]},
Opcode{stack_arity:Some((3,0)),id:"ArraySet",mnemonic:"array.set",prefix:251,code:14,feature:"gc",nullable:None,natural_align:None,fields:&[Field{name:"array_type_index",kind:"u32"},]},
Opcode{stack_arity:Some((1,1)),id:"ArrayLen",mnemonic:"array.len",prefix:251,code:15,feature:"gc",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((4,0)),id:"ArrayFill",mnemonic:"array.fill",prefix:251,code:16,feature:"gc",nullable:None,natural_align:None,fields:&[Field{name:"array_type_index",kind:"u32"},]},
Opcode{stack_arity:Some((5,0)),id:"ArrayCopy",mnemonic:"array.copy",prefix:251,code:17,feature:"gc",nullable:None,natural_align:None,fields:&[Field{name:"array_type_index_dst",kind:"u32"},Field{name:"array_type_index_src",kind:"u32"},]},
Opcode{stack_arity:Some((4,0)),id:"ArrayInitData",mnemonic:"array.init_data",prefix:251,code:18,feature:"gc",nullable:None,natural_align:None,fields:&[Field{name:"array_type_index",kind:"u32"},Field{name:"array_data_index",kind:"u32"},]},
Opcode{stack_arity:Some((4,0)),id:"ArrayInitElem",mnemonic:"array.init_elem",prefix:251,code:19,feature:"gc",nullable:None,natural_align:None,fields:&[Field{name:"array_type_index",kind:"u32"},Field{name:"array_elem_index",kind:"u32"},]},
Opcode{stack_arity:Some((1,1)),id:"RefTestNonNull",mnemonic:"ref.test",prefix:251,code:20,feature:"gc",nullable:Some(false),natural_align:None,fields:&[Field{name:"hty",kind:"heaptype"},]},
Opcode{stack_arity:Some((1,1)),id:"RefTestNullable",mnemonic:"ref.test",prefix:251,code:21,feature:"gc",nullable:Some(true),natural_align:None,fields:&[Field{name:"hty",kind:"heaptype"},]},
Opcode{stack_arity:Some((1,1)),id:"RefCastNonNull",mnemonic:"ref.cast",prefix:251,code:22,feature:"gc",nullable:Some(false),natural_align:None,fields:&[Field{name:"hty",kind:"heaptype"},]},
Opcode{stack_arity:Some((1,1)),id:"RefCastNullable",mnemonic:"ref.cast",prefix:251,code:23,feature:"gc",nullable:Some(true),natural_align:None,fields:&[Field{name:"hty",kind:"heaptype"},]},
Opcode{stack_arity:None,id:"BrOnCast",mnemonic:"br_on_cast",prefix:251,code:24,feature:"gc",nullable:None,natural_align:None,fields:&[Field{name:"cast",kind:"cast"},]},
Opcode{stack_arity:None,id:"BrOnCastFail",mnemonic:"br_on_cast_fail",prefix:251,code:25,feature:"gc",nullable:None,natural_align:None,fields:&[Field{name:"cast",kind:"cast"},]},
Opcode{stack_arity:Some((1,1)),id:"AnyConvertExtern",mnemonic:"any.convert_extern",prefix:251,code:26,feature:"gc",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"ExternConvertAny",mnemonic:"extern.convert_any",prefix:251,code:27,feature:"gc",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"RefI31",mnemonic:"ref.i31",prefix:251,code:28,feature:"gc",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I31GetS",mnemonic:"i31.get_s",prefix:251,code:29,feature:"gc",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I31GetU",mnemonic:"i31.get_u",prefix:251,code:30,feature:"gc",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:None,id:"StructNewDesc",mnemonic:"struct.new_desc",prefix:251,code:32,feature:"custom_descriptors",nullable:None,natural_align:None,fields:&[Field{name:"struct_type_index",kind:"u32"},]},
Opcode{stack_arity:Some((1,1)),id:"StructNewDefaultDesc",mnemonic:"struct.new_default_desc",prefix:251,code:33,feature:"custom_descriptors",nullable:None,natural_align:None,fields:&[Field{name:"struct_type_index",kind:"u32"},]},
Opcode{stack_arity:Some((1,1)),id:"RefGetDesc",mnemonic:"ref.get_desc",prefix:251,code:34,feature:"custom_descriptors",nullable:None,natural_align:None,fields:&[Field{name:"type_index",kind:"u32"},]},
Opcode{stack_arity:Some((2,1)),id:"RefCastDescEqNonNull",mnemonic:"ref.cast_desc_eq",prefix:251,code:35,feature:"custom_descriptors",nullable:Some(false),natural_align:None,fields:&[Field{name:"hty",kind:"heaptype"},]},
Opcode{stack_arity:Some((2,1)),id:"RefCastDescEqNullable",mnemonic:"ref.cast_desc_eq",prefix:251,code:36,feature:"custom_descriptors",nullable:Some(true),natural_align:None,fields:&[Field{name:"hty",kind:"heaptype"},]},
Opcode{stack_arity:None,id:"BrOnCastDescEq",mnemonic:"br_on_cast_desc_eq",prefix:251,code:37,feature:"custom_descriptors",nullable:None,natural_align:None,fields:&[Field{name:"cast",kind:"cast"},]},
Opcode{stack_arity:None,id:"BrOnCastDescEqFail",mnemonic:"br_on_cast_desc_eq_fail",prefix:251,code:38,feature:"custom_descriptors",nullable:None,natural_align:None,fields:&[Field{name:"cast",kind:"cast"},]},
Opcode{stack_arity:Some((1,1)),id:"I32TruncSatF32S",mnemonic:"i32.trunc_sat_f32_s",prefix:252,code:0,feature:"saturating_float_to_int",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I32TruncSatF32U",mnemonic:"i32.trunc_sat_f32_u",prefix:252,code:1,feature:"saturating_float_to_int",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I32TruncSatF64S",mnemonic:"i32.trunc_sat_f64_s",prefix:252,code:2,feature:"saturating_float_to_int",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I32TruncSatF64U",mnemonic:"i32.trunc_sat_f64_u",prefix:252,code:3,feature:"saturating_float_to_int",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I64TruncSatF32S",mnemonic:"i64.trunc_sat_f32_s",prefix:252,code:4,feature:"saturating_float_to_int",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I64TruncSatF32U",mnemonic:"i64.trunc_sat_f32_u",prefix:252,code:5,feature:"saturating_float_to_int",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I64TruncSatF64S",mnemonic:"i64.trunc_sat_f64_s",prefix:252,code:6,feature:"saturating_float_to_int",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I64TruncSatF64U",mnemonic:"i64.trunc_sat_f64_u",prefix:252,code:7,feature:"saturating_float_to_int",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((3,0)),id:"MemoryInit",mnemonic:"memory.init",prefix:252,code:8,feature:"bulk_memory",nullable:None,natural_align:None,fields:&[Field{name:"data_index",kind:"u32"},Field{name:"mem",kind:"u32"},]},
Opcode{stack_arity:Some((0,0)),id:"DataDrop",mnemonic:"data.drop",prefix:252,code:9,feature:"bulk_memory",nullable:None,natural_align:None,fields:&[Field{name:"data_index",kind:"u32"},]},
Opcode{stack_arity:Some((3,0)),id:"MemoryCopy",mnemonic:"memory.copy",prefix:252,code:10,feature:"bulk_memory",nullable:None,natural_align:None,fields:&[Field{name:"dst_mem",kind:"u32"},Field{name:"src_mem",kind:"u32"},]},
Opcode{stack_arity:Some((3,0)),id:"MemoryFill",mnemonic:"memory.fill",prefix:252,code:11,feature:"bulk_memory",nullable:None,natural_align:None,fields:&[Field{name:"mem",kind:"u32"},]},
Opcode{stack_arity:Some((3,0)),id:"TableInit",mnemonic:"table.init",prefix:252,code:12,feature:"bulk_memory",nullable:None,natural_align:None,fields:&[Field{name:"elem_index",kind:"u32"},Field{name:"table",kind:"u32"},]},
Opcode{stack_arity:Some((0,0)),id:"ElemDrop",mnemonic:"elem.drop",prefix:252,code:13,feature:"bulk_memory",nullable:None,natural_align:None,fields:&[Field{name:"elem_index",kind:"u32"},]},
Opcode{stack_arity:Some((3,0)),id:"TableCopy",mnemonic:"table.copy",prefix:252,code:14,feature:"bulk_memory",nullable:None,natural_align:None,fields:&[Field{name:"dst_table",kind:"u32"},Field{name:"src_table",kind:"u32"},]},
Opcode{stack_arity:Some((2,1)),id:"TableGrow",mnemonic:"table.grow",prefix:252,code:15,feature:"reference_types",nullable:None,natural_align:None,fields:&[Field{name:"table",kind:"u32"},]},
Opcode{stack_arity:Some((0,1)),id:"TableSize",mnemonic:"table.size",prefix:252,code:16,feature:"reference_types",nullable:None,natural_align:None,fields:&[Field{name:"table",kind:"u32"},]},
Opcode{stack_arity:Some((3,0)),id:"TableFill",mnemonic:"table.fill",prefix:252,code:17,feature:"reference_types",nullable:None,natural_align:None,fields:&[Field{name:"table",kind:"u32"},]},
Opcode{stack_arity:Some((2,0)),id:"MemoryDiscard",mnemonic:"memory.discard",prefix:252,code:18,feature:"memory_control",nullable:None,natural_align:None,fields:&[Field{name:"mem",kind:"u32"},]},
Opcode{stack_arity:Some((4,2)),id:"I64Add128",mnemonic:"i64.add128",prefix:252,code:19,feature:"wide_arithmetic",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((4,2)),id:"I64Sub128",mnemonic:"i64.sub128",prefix:252,code:20,feature:"wide_arithmetic",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,2)),id:"I64MulWideS",mnemonic:"i64.mul_wide_s",prefix:252,code:21,feature:"wide_arithmetic",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,2)),id:"I64MulWideU",mnemonic:"i64.mul_wide_u",prefix:252,code:22,feature:"wide_arithmetic",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"V128Load",mnemonic:"v128.load",prefix:253,code:0,feature:"simd",nullable:None,natural_align:Some(4),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((1,1)),id:"V128Load8x8S",mnemonic:"v128.load8x8_s",prefix:253,code:1,feature:"simd",nullable:None,natural_align:Some(3),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((1,1)),id:"V128Load8x8U",mnemonic:"v128.load8x8_u",prefix:253,code:2,feature:"simd",nullable:None,natural_align:Some(3),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((1,1)),id:"V128Load16x4S",mnemonic:"v128.load16x4_s",prefix:253,code:3,feature:"simd",nullable:None,natural_align:Some(3),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((1,1)),id:"V128Load16x4U",mnemonic:"v128.load16x4_u",prefix:253,code:4,feature:"simd",nullable:None,natural_align:Some(3),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((1,1)),id:"V128Load32x2S",mnemonic:"v128.load32x2_s",prefix:253,code:5,feature:"simd",nullable:None,natural_align:Some(3),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((1,1)),id:"V128Load32x2U",mnemonic:"v128.load32x2_u",prefix:253,code:6,feature:"simd",nullable:None,natural_align:Some(3),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((1,1)),id:"V128Load8Splat",mnemonic:"v128.load8_splat",prefix:253,code:7,feature:"simd",nullable:None,natural_align:Some(0),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((1,1)),id:"V128Load16Splat",mnemonic:"v128.load16_splat",prefix:253,code:8,feature:"simd",nullable:None,natural_align:Some(1),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((1,1)),id:"V128Load32Splat",mnemonic:"v128.load32_splat",prefix:253,code:9,feature:"simd",nullable:None,natural_align:Some(2),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((1,1)),id:"V128Load64Splat",mnemonic:"v128.load64_splat",prefix:253,code:10,feature:"simd",nullable:None,natural_align:Some(3),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,0)),id:"V128Store",mnemonic:"v128.store",prefix:253,code:11,feature:"simd",nullable:None,natural_align:Some(4),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((0,1)),id:"V128Const",mnemonic:"v128.const",prefix:253,code:12,feature:"simd",nullable:None,natural_align:None,fields:&[Field{name:"value",kind:"v128"},]},
Opcode{stack_arity:Some((2,1)),id:"I8x16Shuffle",mnemonic:"i8x16.shuffle",prefix:253,code:13,feature:"simd",nullable:None,natural_align:None,fields:&[Field{name:"lanes",kind:"shuffle"},]},
Opcode{stack_arity:Some((2,1)),id:"I8x16Swizzle",mnemonic:"i8x16.swizzle",prefix:253,code:14,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I8x16Splat",mnemonic:"i8x16.splat",prefix:253,code:15,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I16x8Splat",mnemonic:"i16x8.splat",prefix:253,code:16,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I32x4Splat",mnemonic:"i32x4.splat",prefix:253,code:17,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I64x2Splat",mnemonic:"i64x2.splat",prefix:253,code:18,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F32x4Splat",mnemonic:"f32x4.splat",prefix:253,code:19,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F64x2Splat",mnemonic:"f64x2.splat",prefix:253,code:20,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I8x16ExtractLaneS",mnemonic:"i8x16.extract_lane_s",prefix:253,code:21,feature:"simd",nullable:None,natural_align:None,fields:&[Field{name:"lane",kind:"lane"},]},
Opcode{stack_arity:Some((1,1)),id:"I8x16ExtractLaneU",mnemonic:"i8x16.extract_lane_u",prefix:253,code:22,feature:"simd",nullable:None,natural_align:None,fields:&[Field{name:"lane",kind:"lane"},]},
Opcode{stack_arity:Some((2,1)),id:"I8x16ReplaceLane",mnemonic:"i8x16.replace_lane",prefix:253,code:23,feature:"simd",nullable:None,natural_align:None,fields:&[Field{name:"lane",kind:"lane"},]},
Opcode{stack_arity:Some((1,1)),id:"I16x8ExtractLaneS",mnemonic:"i16x8.extract_lane_s",prefix:253,code:24,feature:"simd",nullable:None,natural_align:None,fields:&[Field{name:"lane",kind:"lane"},]},
Opcode{stack_arity:Some((1,1)),id:"I16x8ExtractLaneU",mnemonic:"i16x8.extract_lane_u",prefix:253,code:25,feature:"simd",nullable:None,natural_align:None,fields:&[Field{name:"lane",kind:"lane"},]},
Opcode{stack_arity:Some((2,1)),id:"I16x8ReplaceLane",mnemonic:"i16x8.replace_lane",prefix:253,code:26,feature:"simd",nullable:None,natural_align:None,fields:&[Field{name:"lane",kind:"lane"},]},
Opcode{stack_arity:Some((1,1)),id:"I32x4ExtractLane",mnemonic:"i32x4.extract_lane",prefix:253,code:27,feature:"simd",nullable:None,natural_align:None,fields:&[Field{name:"lane",kind:"lane"},]},
Opcode{stack_arity:Some((2,1)),id:"I32x4ReplaceLane",mnemonic:"i32x4.replace_lane",prefix:253,code:28,feature:"simd",nullable:None,natural_align:None,fields:&[Field{name:"lane",kind:"lane"},]},
Opcode{stack_arity:Some((1,1)),id:"I64x2ExtractLane",mnemonic:"i64x2.extract_lane",prefix:253,code:29,feature:"simd",nullable:None,natural_align:None,fields:&[Field{name:"lane",kind:"lane"},]},
Opcode{stack_arity:Some((2,1)),id:"I64x2ReplaceLane",mnemonic:"i64x2.replace_lane",prefix:253,code:30,feature:"simd",nullable:None,natural_align:None,fields:&[Field{name:"lane",kind:"lane"},]},
Opcode{stack_arity:Some((1,1)),id:"F32x4ExtractLane",mnemonic:"f32x4.extract_lane",prefix:253,code:31,feature:"simd",nullable:None,natural_align:None,fields:&[Field{name:"lane",kind:"lane"},]},
Opcode{stack_arity:Some((2,1)),id:"F32x4ReplaceLane",mnemonic:"f32x4.replace_lane",prefix:253,code:32,feature:"simd",nullable:None,natural_align:None,fields:&[Field{name:"lane",kind:"lane"},]},
Opcode{stack_arity:Some((1,1)),id:"F64x2ExtractLane",mnemonic:"f64x2.extract_lane",prefix:253,code:33,feature:"simd",nullable:None,natural_align:None,fields:&[Field{name:"lane",kind:"lane"},]},
Opcode{stack_arity:Some((2,1)),id:"F64x2ReplaceLane",mnemonic:"f64x2.replace_lane",prefix:253,code:34,feature:"simd",nullable:None,natural_align:None,fields:&[Field{name:"lane",kind:"lane"},]},
Opcode{stack_arity:Some((2,1)),id:"I8x16Eq",mnemonic:"i8x16.eq",prefix:253,code:35,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I8x16Ne",mnemonic:"i8x16.ne",prefix:253,code:36,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I8x16LtS",mnemonic:"i8x16.lt_s",prefix:253,code:37,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I8x16LtU",mnemonic:"i8x16.lt_u",prefix:253,code:38,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I8x16GtS",mnemonic:"i8x16.gt_s",prefix:253,code:39,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I8x16GtU",mnemonic:"i8x16.gt_u",prefix:253,code:40,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I8x16LeS",mnemonic:"i8x16.le_s",prefix:253,code:41,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I8x16LeU",mnemonic:"i8x16.le_u",prefix:253,code:42,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I8x16GeS",mnemonic:"i8x16.ge_s",prefix:253,code:43,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I8x16GeU",mnemonic:"i8x16.ge_u",prefix:253,code:44,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I16x8Eq",mnemonic:"i16x8.eq",prefix:253,code:45,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I16x8Ne",mnemonic:"i16x8.ne",prefix:253,code:46,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I16x8LtS",mnemonic:"i16x8.lt_s",prefix:253,code:47,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I16x8LtU",mnemonic:"i16x8.lt_u",prefix:253,code:48,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I16x8GtS",mnemonic:"i16x8.gt_s",prefix:253,code:49,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I16x8GtU",mnemonic:"i16x8.gt_u",prefix:253,code:50,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I16x8LeS",mnemonic:"i16x8.le_s",prefix:253,code:51,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I16x8LeU",mnemonic:"i16x8.le_u",prefix:253,code:52,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I16x8GeS",mnemonic:"i16x8.ge_s",prefix:253,code:53,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I16x8GeU",mnemonic:"i16x8.ge_u",prefix:253,code:54,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32x4Eq",mnemonic:"i32x4.eq",prefix:253,code:55,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32x4Ne",mnemonic:"i32x4.ne",prefix:253,code:56,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32x4LtS",mnemonic:"i32x4.lt_s",prefix:253,code:57,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32x4LtU",mnemonic:"i32x4.lt_u",prefix:253,code:58,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32x4GtS",mnemonic:"i32x4.gt_s",prefix:253,code:59,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32x4GtU",mnemonic:"i32x4.gt_u",prefix:253,code:60,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32x4LeS",mnemonic:"i32x4.le_s",prefix:253,code:61,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32x4LeU",mnemonic:"i32x4.le_u",prefix:253,code:62,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32x4GeS",mnemonic:"i32x4.ge_s",prefix:253,code:63,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32x4GeU",mnemonic:"i32x4.ge_u",prefix:253,code:64,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F32x4Eq",mnemonic:"f32x4.eq",prefix:253,code:65,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F32x4Ne",mnemonic:"f32x4.ne",prefix:253,code:66,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F32x4Lt",mnemonic:"f32x4.lt",prefix:253,code:67,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F32x4Gt",mnemonic:"f32x4.gt",prefix:253,code:68,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F32x4Le",mnemonic:"f32x4.le",prefix:253,code:69,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F32x4Ge",mnemonic:"f32x4.ge",prefix:253,code:70,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F64x2Eq",mnemonic:"f64x2.eq",prefix:253,code:71,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F64x2Ne",mnemonic:"f64x2.ne",prefix:253,code:72,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F64x2Lt",mnemonic:"f64x2.lt",prefix:253,code:73,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F64x2Gt",mnemonic:"f64x2.gt",prefix:253,code:74,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F64x2Le",mnemonic:"f64x2.le",prefix:253,code:75,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F64x2Ge",mnemonic:"f64x2.ge",prefix:253,code:76,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"V128Not",mnemonic:"v128.not",prefix:253,code:77,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"V128And",mnemonic:"v128.and",prefix:253,code:78,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"V128AndNot",mnemonic:"v128.andnot",prefix:253,code:79,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"V128Or",mnemonic:"v128.or",prefix:253,code:80,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"V128Xor",mnemonic:"v128.xor",prefix:253,code:81,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((3,1)),id:"V128Bitselect",mnemonic:"v128.bitselect",prefix:253,code:82,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"V128AnyTrue",mnemonic:"v128.any_true",prefix:253,code:83,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"V128Load8Lane",mnemonic:"v128.load8_lane",prefix:253,code:84,feature:"simd",nullable:None,natural_align:Some(0),fields:&[Field{name:"memarg",kind:"memarg"},Field{name:"lane",kind:"lane"},]},
Opcode{stack_arity:Some((2,1)),id:"V128Load16Lane",mnemonic:"v128.load16_lane",prefix:253,code:85,feature:"simd",nullable:None,natural_align:Some(1),fields:&[Field{name:"memarg",kind:"memarg"},Field{name:"lane",kind:"lane"},]},
Opcode{stack_arity:Some((2,1)),id:"V128Load32Lane",mnemonic:"v128.load32_lane",prefix:253,code:86,feature:"simd",nullable:None,natural_align:Some(2),fields:&[Field{name:"memarg",kind:"memarg"},Field{name:"lane",kind:"lane"},]},
Opcode{stack_arity:Some((2,1)),id:"V128Load64Lane",mnemonic:"v128.load64_lane",prefix:253,code:87,feature:"simd",nullable:None,natural_align:Some(3),fields:&[Field{name:"memarg",kind:"memarg"},Field{name:"lane",kind:"lane"},]},
Opcode{stack_arity:Some((2,0)),id:"V128Store8Lane",mnemonic:"v128.store8_lane",prefix:253,code:88,feature:"simd",nullable:None,natural_align:Some(0),fields:&[Field{name:"memarg",kind:"memarg"},Field{name:"lane",kind:"lane"},]},
Opcode{stack_arity:Some((2,0)),id:"V128Store16Lane",mnemonic:"v128.store16_lane",prefix:253,code:89,feature:"simd",nullable:None,natural_align:Some(1),fields:&[Field{name:"memarg",kind:"memarg"},Field{name:"lane",kind:"lane"},]},
Opcode{stack_arity:Some((2,0)),id:"V128Store32Lane",mnemonic:"v128.store32_lane",prefix:253,code:90,feature:"simd",nullable:None,natural_align:Some(2),fields:&[Field{name:"memarg",kind:"memarg"},Field{name:"lane",kind:"lane"},]},
Opcode{stack_arity:Some((2,0)),id:"V128Store64Lane",mnemonic:"v128.store64_lane",prefix:253,code:91,feature:"simd",nullable:None,natural_align:Some(3),fields:&[Field{name:"memarg",kind:"memarg"},Field{name:"lane",kind:"lane"},]},
Opcode{stack_arity:Some((1,1)),id:"V128Load32Zero",mnemonic:"v128.load32_zero",prefix:253,code:92,feature:"simd",nullable:None,natural_align:Some(2),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((1,1)),id:"V128Load64Zero",mnemonic:"v128.load64_zero",prefix:253,code:93,feature:"simd",nullable:None,natural_align:Some(3),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((1,1)),id:"F32x4DemoteF64x2Zero",mnemonic:"f32x4.demote_f64x2_zero",prefix:253,code:94,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F64x2PromoteLowF32x4",mnemonic:"f64x2.promote_low_f32x4",prefix:253,code:95,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I8x16Abs",mnemonic:"i8x16.abs",prefix:253,code:96,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I8x16Neg",mnemonic:"i8x16.neg",prefix:253,code:97,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I8x16Popcnt",mnemonic:"i8x16.popcnt",prefix:253,code:98,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I8x16AllTrue",mnemonic:"i8x16.all_true",prefix:253,code:99,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I8x16Bitmask",mnemonic:"i8x16.bitmask",prefix:253,code:100,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I8x16NarrowI16x8S",mnemonic:"i8x16.narrow_i16x8_s",prefix:253,code:101,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I8x16NarrowI16x8U",mnemonic:"i8x16.narrow_i16x8_u",prefix:253,code:102,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F32x4Ceil",mnemonic:"f32x4.ceil",prefix:253,code:103,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F32x4Floor",mnemonic:"f32x4.floor",prefix:253,code:104,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F32x4Trunc",mnemonic:"f32x4.trunc",prefix:253,code:105,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F32x4Nearest",mnemonic:"f32x4.nearest",prefix:253,code:106,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I8x16Shl",mnemonic:"i8x16.shl",prefix:253,code:107,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I8x16ShrS",mnemonic:"i8x16.shr_s",prefix:253,code:108,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I8x16ShrU",mnemonic:"i8x16.shr_u",prefix:253,code:109,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I8x16Add",mnemonic:"i8x16.add",prefix:253,code:110,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I8x16AddSatS",mnemonic:"i8x16.add_sat_s",prefix:253,code:111,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I8x16AddSatU",mnemonic:"i8x16.add_sat_u",prefix:253,code:112,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I8x16Sub",mnemonic:"i8x16.sub",prefix:253,code:113,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I8x16SubSatS",mnemonic:"i8x16.sub_sat_s",prefix:253,code:114,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I8x16SubSatU",mnemonic:"i8x16.sub_sat_u",prefix:253,code:115,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F64x2Ceil",mnemonic:"f64x2.ceil",prefix:253,code:116,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F64x2Floor",mnemonic:"f64x2.floor",prefix:253,code:117,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I8x16MinS",mnemonic:"i8x16.min_s",prefix:253,code:118,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I8x16MinU",mnemonic:"i8x16.min_u",prefix:253,code:119,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I8x16MaxS",mnemonic:"i8x16.max_s",prefix:253,code:120,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I8x16MaxU",mnemonic:"i8x16.max_u",prefix:253,code:121,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F64x2Trunc",mnemonic:"f64x2.trunc",prefix:253,code:122,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I8x16AvgrU",mnemonic:"i8x16.avgr_u",prefix:253,code:123,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I16x8ExtAddPairwiseI8x16S",mnemonic:"i16x8.extadd_pairwise_i8x16_s",prefix:253,code:124,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I16x8ExtAddPairwiseI8x16U",mnemonic:"i16x8.extadd_pairwise_i8x16_u",prefix:253,code:125,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I32x4ExtAddPairwiseI16x8S",mnemonic:"i32x4.extadd_pairwise_i16x8_s",prefix:253,code:126,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I32x4ExtAddPairwiseI16x8U",mnemonic:"i32x4.extadd_pairwise_i16x8_u",prefix:253,code:127,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I16x8Abs",mnemonic:"i16x8.abs",prefix:253,code:128,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I16x8Neg",mnemonic:"i16x8.neg",prefix:253,code:129,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I16x8Q15MulrSatS",mnemonic:"i16x8.q15mulr_sat_s",prefix:253,code:130,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I16x8AllTrue",mnemonic:"i16x8.all_true",prefix:253,code:131,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I16x8Bitmask",mnemonic:"i16x8.bitmask",prefix:253,code:132,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I16x8NarrowI32x4S",mnemonic:"i16x8.narrow_i32x4_s",prefix:253,code:133,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I16x8NarrowI32x4U",mnemonic:"i16x8.narrow_i32x4_u",prefix:253,code:134,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I16x8ExtendLowI8x16S",mnemonic:"i16x8.extend_low_i8x16_s",prefix:253,code:135,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I16x8ExtendHighI8x16S",mnemonic:"i16x8.extend_high_i8x16_s",prefix:253,code:136,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I16x8ExtendLowI8x16U",mnemonic:"i16x8.extend_low_i8x16_u",prefix:253,code:137,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I16x8ExtendHighI8x16U",mnemonic:"i16x8.extend_high_i8x16_u",prefix:253,code:138,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I16x8Shl",mnemonic:"i16x8.shl",prefix:253,code:139,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I16x8ShrS",mnemonic:"i16x8.shr_s",prefix:253,code:140,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I16x8ShrU",mnemonic:"i16x8.shr_u",prefix:253,code:141,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I16x8Add",mnemonic:"i16x8.add",prefix:253,code:142,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I16x8AddSatS",mnemonic:"i16x8.add_sat_s",prefix:253,code:143,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I16x8AddSatU",mnemonic:"i16x8.add_sat_u",prefix:253,code:144,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I16x8Sub",mnemonic:"i16x8.sub",prefix:253,code:145,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I16x8SubSatS",mnemonic:"i16x8.sub_sat_s",prefix:253,code:146,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I16x8SubSatU",mnemonic:"i16x8.sub_sat_u",prefix:253,code:147,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F64x2Nearest",mnemonic:"f64x2.nearest",prefix:253,code:148,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I16x8Mul",mnemonic:"i16x8.mul",prefix:253,code:149,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I16x8MinS",mnemonic:"i16x8.min_s",prefix:253,code:150,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I16x8MinU",mnemonic:"i16x8.min_u",prefix:253,code:151,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I16x8MaxS",mnemonic:"i16x8.max_s",prefix:253,code:152,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I16x8MaxU",mnemonic:"i16x8.max_u",prefix:253,code:153,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I16x8AvgrU",mnemonic:"i16x8.avgr_u",prefix:253,code:155,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I16x8ExtMulLowI8x16S",mnemonic:"i16x8.extmul_low_i8x16_s",prefix:253,code:156,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I16x8ExtMulHighI8x16S",mnemonic:"i16x8.extmul_high_i8x16_s",prefix:253,code:157,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I16x8ExtMulLowI8x16U",mnemonic:"i16x8.extmul_low_i8x16_u",prefix:253,code:158,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I16x8ExtMulHighI8x16U",mnemonic:"i16x8.extmul_high_i8x16_u",prefix:253,code:159,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I32x4Abs",mnemonic:"i32x4.abs",prefix:253,code:160,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I32x4Neg",mnemonic:"i32x4.neg",prefix:253,code:161,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I32x4AllTrue",mnemonic:"i32x4.all_true",prefix:253,code:163,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I32x4Bitmask",mnemonic:"i32x4.bitmask",prefix:253,code:164,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I32x4ExtendLowI16x8S",mnemonic:"i32x4.extend_low_i16x8_s",prefix:253,code:167,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I32x4ExtendHighI16x8S",mnemonic:"i32x4.extend_high_i16x8_s",prefix:253,code:168,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I32x4ExtendLowI16x8U",mnemonic:"i32x4.extend_low_i16x8_u",prefix:253,code:169,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I32x4ExtendHighI16x8U",mnemonic:"i32x4.extend_high_i16x8_u",prefix:253,code:170,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32x4Shl",mnemonic:"i32x4.shl",prefix:253,code:171,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32x4ShrS",mnemonic:"i32x4.shr_s",prefix:253,code:172,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32x4ShrU",mnemonic:"i32x4.shr_u",prefix:253,code:173,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32x4Add",mnemonic:"i32x4.add",prefix:253,code:174,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32x4Sub",mnemonic:"i32x4.sub",prefix:253,code:177,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32x4Mul",mnemonic:"i32x4.mul",prefix:253,code:181,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32x4MinS",mnemonic:"i32x4.min_s",prefix:253,code:182,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32x4MinU",mnemonic:"i32x4.min_u",prefix:253,code:183,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32x4MaxS",mnemonic:"i32x4.max_s",prefix:253,code:184,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32x4MaxU",mnemonic:"i32x4.max_u",prefix:253,code:185,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32x4DotI16x8S",mnemonic:"i32x4.dot_i16x8_s",prefix:253,code:186,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32x4ExtMulLowI16x8S",mnemonic:"i32x4.extmul_low_i16x8_s",prefix:253,code:188,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32x4ExtMulHighI16x8S",mnemonic:"i32x4.extmul_high_i16x8_s",prefix:253,code:189,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32x4ExtMulLowI16x8U",mnemonic:"i32x4.extmul_low_i16x8_u",prefix:253,code:190,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I32x4ExtMulHighI16x8U",mnemonic:"i32x4.extmul_high_i16x8_u",prefix:253,code:191,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I64x2Abs",mnemonic:"i64x2.abs",prefix:253,code:192,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I64x2Neg",mnemonic:"i64x2.neg",prefix:253,code:193,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I64x2AllTrue",mnemonic:"i64x2.all_true",prefix:253,code:195,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I64x2Bitmask",mnemonic:"i64x2.bitmask",prefix:253,code:196,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I64x2ExtendLowI32x4S",mnemonic:"i64x2.extend_low_i32x4_s",prefix:253,code:199,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I64x2ExtendHighI32x4S",mnemonic:"i64x2.extend_high_i32x4_s",prefix:253,code:200,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I64x2ExtendLowI32x4U",mnemonic:"i64x2.extend_low_i32x4_u",prefix:253,code:201,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I64x2ExtendHighI32x4U",mnemonic:"i64x2.extend_high_i32x4_u",prefix:253,code:202,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64x2Shl",mnemonic:"i64x2.shl",prefix:253,code:203,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64x2ShrS",mnemonic:"i64x2.shr_s",prefix:253,code:204,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64x2ShrU",mnemonic:"i64x2.shr_u",prefix:253,code:205,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64x2Add",mnemonic:"i64x2.add",prefix:253,code:206,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64x2Sub",mnemonic:"i64x2.sub",prefix:253,code:209,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64x2Mul",mnemonic:"i64x2.mul",prefix:253,code:213,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64x2Eq",mnemonic:"i64x2.eq",prefix:253,code:214,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64x2Ne",mnemonic:"i64x2.ne",prefix:253,code:215,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64x2LtS",mnemonic:"i64x2.lt_s",prefix:253,code:216,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64x2GtS",mnemonic:"i64x2.gt_s",prefix:253,code:217,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64x2LeS",mnemonic:"i64x2.le_s",prefix:253,code:218,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64x2GeS",mnemonic:"i64x2.ge_s",prefix:253,code:219,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64x2ExtMulLowI32x4S",mnemonic:"i64x2.extmul_low_i32x4_s",prefix:253,code:220,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64x2ExtMulHighI32x4S",mnemonic:"i64x2.extmul_high_i32x4_s",prefix:253,code:221,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64x2ExtMulLowI32x4U",mnemonic:"i64x2.extmul_low_i32x4_u",prefix:253,code:222,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I64x2ExtMulHighI32x4U",mnemonic:"i64x2.extmul_high_i32x4_u",prefix:253,code:223,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F32x4Abs",mnemonic:"f32x4.abs",prefix:253,code:224,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F32x4Neg",mnemonic:"f32x4.neg",prefix:253,code:225,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F32x4Sqrt",mnemonic:"f32x4.sqrt",prefix:253,code:227,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F32x4Add",mnemonic:"f32x4.add",prefix:253,code:228,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F32x4Sub",mnemonic:"f32x4.sub",prefix:253,code:229,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F32x4Mul",mnemonic:"f32x4.mul",prefix:253,code:230,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F32x4Div",mnemonic:"f32x4.div",prefix:253,code:231,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F32x4Min",mnemonic:"f32x4.min",prefix:253,code:232,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F32x4Max",mnemonic:"f32x4.max",prefix:253,code:233,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F32x4PMin",mnemonic:"f32x4.pmin",prefix:253,code:234,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F32x4PMax",mnemonic:"f32x4.pmax",prefix:253,code:235,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F64x2Abs",mnemonic:"f64x2.abs",prefix:253,code:236,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F64x2Neg",mnemonic:"f64x2.neg",prefix:253,code:237,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F64x2Sqrt",mnemonic:"f64x2.sqrt",prefix:253,code:239,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F64x2Add",mnemonic:"f64x2.add",prefix:253,code:240,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F64x2Sub",mnemonic:"f64x2.sub",prefix:253,code:241,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F64x2Mul",mnemonic:"f64x2.mul",prefix:253,code:242,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F64x2Div",mnemonic:"f64x2.div",prefix:253,code:243,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F64x2Min",mnemonic:"f64x2.min",prefix:253,code:244,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F64x2Max",mnemonic:"f64x2.max",prefix:253,code:245,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F64x2PMin",mnemonic:"f64x2.pmin",prefix:253,code:246,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F64x2PMax",mnemonic:"f64x2.pmax",prefix:253,code:247,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I32x4TruncSatF32x4S",mnemonic:"i32x4.trunc_sat_f32x4_s",prefix:253,code:248,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I32x4TruncSatF32x4U",mnemonic:"i32x4.trunc_sat_f32x4_u",prefix:253,code:249,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F32x4ConvertI32x4S",mnemonic:"f32x4.convert_i32x4_s",prefix:253,code:250,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F32x4ConvertI32x4U",mnemonic:"f32x4.convert_i32x4_u",prefix:253,code:251,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I32x4TruncSatF64x2SZero",mnemonic:"i32x4.trunc_sat_f64x2_s_zero",prefix:253,code:252,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I32x4TruncSatF64x2UZero",mnemonic:"i32x4.trunc_sat_f64x2_u_zero",prefix:253,code:253,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F64x2ConvertLowI32x4S",mnemonic:"f64x2.convert_low_i32x4_s",prefix:253,code:254,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"F64x2ConvertLowI32x4U",mnemonic:"f64x2.convert_low_i32x4_u",prefix:253,code:255,feature:"simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I8x16RelaxedSwizzle",mnemonic:"i8x16.relaxed_swizzle",prefix:253,code:256,feature:"relaxed_simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I32x4RelaxedTruncF32x4S",mnemonic:"i32x4.relaxed_trunc_f32x4_s",prefix:253,code:257,feature:"relaxed_simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I32x4RelaxedTruncF32x4U",mnemonic:"i32x4.relaxed_trunc_f32x4_u",prefix:253,code:258,feature:"relaxed_simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I32x4RelaxedTruncF64x2SZero",mnemonic:"i32x4.relaxed_trunc_f64x2_s_zero",prefix:253,code:259,feature:"relaxed_simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((1,1)),id:"I32x4RelaxedTruncF64x2UZero",mnemonic:"i32x4.relaxed_trunc_f64x2_u_zero",prefix:253,code:260,feature:"relaxed_simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((3,1)),id:"F32x4RelaxedMadd",mnemonic:"f32x4.relaxed_madd",prefix:253,code:261,feature:"relaxed_simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((3,1)),id:"F32x4RelaxedNmadd",mnemonic:"f32x4.relaxed_nmadd",prefix:253,code:262,feature:"relaxed_simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((3,1)),id:"F64x2RelaxedMadd",mnemonic:"f64x2.relaxed_madd",prefix:253,code:263,feature:"relaxed_simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((3,1)),id:"F64x2RelaxedNmadd",mnemonic:"f64x2.relaxed_nmadd",prefix:253,code:264,feature:"relaxed_simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((3,1)),id:"I8x16RelaxedLaneselect",mnemonic:"i8x16.relaxed_laneselect",prefix:253,code:265,feature:"relaxed_simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((3,1)),id:"I16x8RelaxedLaneselect",mnemonic:"i16x8.relaxed_laneselect",prefix:253,code:266,feature:"relaxed_simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((3,1)),id:"I32x4RelaxedLaneselect",mnemonic:"i32x4.relaxed_laneselect",prefix:253,code:267,feature:"relaxed_simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((3,1)),id:"I64x2RelaxedLaneselect",mnemonic:"i64x2.relaxed_laneselect",prefix:253,code:268,feature:"relaxed_simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F32x4RelaxedMin",mnemonic:"f32x4.relaxed_min",prefix:253,code:269,feature:"relaxed_simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F32x4RelaxedMax",mnemonic:"f32x4.relaxed_max",prefix:253,code:270,feature:"relaxed_simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F64x2RelaxedMin",mnemonic:"f64x2.relaxed_min",prefix:253,code:271,feature:"relaxed_simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"F64x2RelaxedMax",mnemonic:"f64x2.relaxed_max",prefix:253,code:272,feature:"relaxed_simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I16x8RelaxedQ15mulrS",mnemonic:"i16x8.relaxed_q15mulr_s",prefix:253,code:273,feature:"relaxed_simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"I16x8RelaxedDotI8x16I7x16S",mnemonic:"i16x8.relaxed_dot_i8x16_i7x16_s",prefix:253,code:274,feature:"relaxed_simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((3,1)),id:"I32x4RelaxedDotI8x16I7x16AddS",mnemonic:"i32x4.relaxed_dot_i8x16_i7x16_add_s",prefix:253,code:275,feature:"relaxed_simd",nullable:None,natural_align:None,fields:&[]},
Opcode{stack_arity:Some((2,1)),id:"MemoryAtomicNotify",mnemonic:"memory.atomic.notify",prefix:254,code:0,feature:"threads",nullable:None,natural_align:Some(2),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((3,1)),id:"MemoryAtomicWait32",mnemonic:"memory.atomic.wait32",prefix:254,code:1,feature:"threads",nullable:None,natural_align:Some(2),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((3,1)),id:"MemoryAtomicWait64",mnemonic:"memory.atomic.wait64",prefix:254,code:2,feature:"threads",nullable:None,natural_align:Some(3),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((0,0)),id:"AtomicFence",mnemonic:"atomic.fence",prefix:254,code:3,feature:"threads",nullable:None,natural_align:None,fields:&[Field{name:"reserved",kind:"zero"},]},
Opcode{stack_arity:Some((1,1)),id:"I32AtomicLoad",mnemonic:"i32.atomic.load",prefix:254,code:16,feature:"threads",nullable:None,natural_align:Some(2),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((1,1)),id:"I64AtomicLoad",mnemonic:"i64.atomic.load",prefix:254,code:17,feature:"threads",nullable:None,natural_align:Some(3),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((1,1)),id:"I32AtomicLoad8U",mnemonic:"i32.atomic.load8_u",prefix:254,code:18,feature:"threads",nullable:None,natural_align:Some(0),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((1,1)),id:"I32AtomicLoad16U",mnemonic:"i32.atomic.load16_u",prefix:254,code:19,feature:"threads",nullable:None,natural_align:Some(1),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((1,1)),id:"I64AtomicLoad8U",mnemonic:"i64.atomic.load8_u",prefix:254,code:20,feature:"threads",nullable:None,natural_align:Some(0),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((1,1)),id:"I64AtomicLoad16U",mnemonic:"i64.atomic.load16_u",prefix:254,code:21,feature:"threads",nullable:None,natural_align:Some(1),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((1,1)),id:"I64AtomicLoad32U",mnemonic:"i64.atomic.load32_u",prefix:254,code:22,feature:"threads",nullable:None,natural_align:Some(2),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,0)),id:"I32AtomicStore",mnemonic:"i32.atomic.store",prefix:254,code:23,feature:"threads",nullable:None,natural_align:Some(2),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,0)),id:"I64AtomicStore",mnemonic:"i64.atomic.store",prefix:254,code:24,feature:"threads",nullable:None,natural_align:Some(3),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,0)),id:"I32AtomicStore8",mnemonic:"i32.atomic.store8",prefix:254,code:25,feature:"threads",nullable:None,natural_align:Some(0),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,0)),id:"I32AtomicStore16",mnemonic:"i32.atomic.store16",prefix:254,code:26,feature:"threads",nullable:None,natural_align:Some(1),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,0)),id:"I64AtomicStore8",mnemonic:"i64.atomic.store8",prefix:254,code:27,feature:"threads",nullable:None,natural_align:Some(0),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,0)),id:"I64AtomicStore16",mnemonic:"i64.atomic.store16",prefix:254,code:28,feature:"threads",nullable:None,natural_align:Some(1),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,0)),id:"I64AtomicStore32",mnemonic:"i64.atomic.store32",prefix:254,code:29,feature:"threads",nullable:None,natural_align:Some(2),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I32AtomicRmwAdd",mnemonic:"i32.atomic.rmw.add",prefix:254,code:30,feature:"threads",nullable:None,natural_align:Some(2),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I64AtomicRmwAdd",mnemonic:"i64.atomic.rmw.add",prefix:254,code:31,feature:"threads",nullable:None,natural_align:Some(3),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I32AtomicRmw8AddU",mnemonic:"i32.atomic.rmw8.add_u",prefix:254,code:32,feature:"threads",nullable:None,natural_align:Some(0),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I32AtomicRmw16AddU",mnemonic:"i32.atomic.rmw16.add_u",prefix:254,code:33,feature:"threads",nullable:None,natural_align:Some(1),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I64AtomicRmw8AddU",mnemonic:"i64.atomic.rmw8.add_u",prefix:254,code:34,feature:"threads",nullable:None,natural_align:Some(0),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I64AtomicRmw16AddU",mnemonic:"i64.atomic.rmw16.add_u",prefix:254,code:35,feature:"threads",nullable:None,natural_align:Some(1),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I64AtomicRmw32AddU",mnemonic:"i64.atomic.rmw32.add_u",prefix:254,code:36,feature:"threads",nullable:None,natural_align:Some(2),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I32AtomicRmwSub",mnemonic:"i32.atomic.rmw.sub",prefix:254,code:37,feature:"threads",nullable:None,natural_align:Some(2),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I64AtomicRmwSub",mnemonic:"i64.atomic.rmw.sub",prefix:254,code:38,feature:"threads",nullable:None,natural_align:Some(3),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I32AtomicRmw8SubU",mnemonic:"i32.atomic.rmw8.sub_u",prefix:254,code:39,feature:"threads",nullable:None,natural_align:Some(0),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I32AtomicRmw16SubU",mnemonic:"i32.atomic.rmw16.sub_u",prefix:254,code:40,feature:"threads",nullable:None,natural_align:Some(1),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I64AtomicRmw8SubU",mnemonic:"i64.atomic.rmw8.sub_u",prefix:254,code:41,feature:"threads",nullable:None,natural_align:Some(0),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I64AtomicRmw16SubU",mnemonic:"i64.atomic.rmw16.sub_u",prefix:254,code:42,feature:"threads",nullable:None,natural_align:Some(1),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I64AtomicRmw32SubU",mnemonic:"i64.atomic.rmw32.sub_u",prefix:254,code:43,feature:"threads",nullable:None,natural_align:Some(2),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I32AtomicRmwAnd",mnemonic:"i32.atomic.rmw.and",prefix:254,code:44,feature:"threads",nullable:None,natural_align:Some(2),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I64AtomicRmwAnd",mnemonic:"i64.atomic.rmw.and",prefix:254,code:45,feature:"threads",nullable:None,natural_align:Some(3),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I32AtomicRmw8AndU",mnemonic:"i32.atomic.rmw8.and_u",prefix:254,code:46,feature:"threads",nullable:None,natural_align:Some(0),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I32AtomicRmw16AndU",mnemonic:"i32.atomic.rmw16.and_u",prefix:254,code:47,feature:"threads",nullable:None,natural_align:Some(1),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I64AtomicRmw8AndU",mnemonic:"i64.atomic.rmw8.and_u",prefix:254,code:48,feature:"threads",nullable:None,natural_align:Some(0),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I64AtomicRmw16AndU",mnemonic:"i64.atomic.rmw16.and_u",prefix:254,code:49,feature:"threads",nullable:None,natural_align:Some(1),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I64AtomicRmw32AndU",mnemonic:"i64.atomic.rmw32.and_u",prefix:254,code:50,feature:"threads",nullable:None,natural_align:Some(2),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I32AtomicRmwOr",mnemonic:"i32.atomic.rmw.or",prefix:254,code:51,feature:"threads",nullable:None,natural_align:Some(2),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I64AtomicRmwOr",mnemonic:"i64.atomic.rmw.or",prefix:254,code:52,feature:"threads",nullable:None,natural_align:Some(3),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I32AtomicRmw8OrU",mnemonic:"i32.atomic.rmw8.or_u",prefix:254,code:53,feature:"threads",nullable:None,natural_align:Some(0),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I32AtomicRmw16OrU",mnemonic:"i32.atomic.rmw16.or_u",prefix:254,code:54,feature:"threads",nullable:None,natural_align:Some(1),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I64AtomicRmw8OrU",mnemonic:"i64.atomic.rmw8.or_u",prefix:254,code:55,feature:"threads",nullable:None,natural_align:Some(0),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I64AtomicRmw16OrU",mnemonic:"i64.atomic.rmw16.or_u",prefix:254,code:56,feature:"threads",nullable:None,natural_align:Some(1),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I64AtomicRmw32OrU",mnemonic:"i64.atomic.rmw32.or_u",prefix:254,code:57,feature:"threads",nullable:None,natural_align:Some(2),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I32AtomicRmwXor",mnemonic:"i32.atomic.rmw.xor",prefix:254,code:58,feature:"threads",nullable:None,natural_align:Some(2),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I64AtomicRmwXor",mnemonic:"i64.atomic.rmw.xor",prefix:254,code:59,feature:"threads",nullable:None,natural_align:Some(3),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I32AtomicRmw8XorU",mnemonic:"i32.atomic.rmw8.xor_u",prefix:254,code:60,feature:"threads",nullable:None,natural_align:Some(0),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I32AtomicRmw16XorU",mnemonic:"i32.atomic.rmw16.xor_u",prefix:254,code:61,feature:"threads",nullable:None,natural_align:Some(1),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I64AtomicRmw8XorU",mnemonic:"i64.atomic.rmw8.xor_u",prefix:254,code:62,feature:"threads",nullable:None,natural_align:Some(0),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I64AtomicRmw16XorU",mnemonic:"i64.atomic.rmw16.xor_u",prefix:254,code:63,feature:"threads",nullable:None,natural_align:Some(1),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I64AtomicRmw32XorU",mnemonic:"i64.atomic.rmw32.xor_u",prefix:254,code:64,feature:"threads",nullable:None,natural_align:Some(2),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I32AtomicRmwXchg",mnemonic:"i32.atomic.rmw.xchg",prefix:254,code:65,feature:"threads",nullable:None,natural_align:Some(2),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I64AtomicRmwXchg",mnemonic:"i64.atomic.rmw.xchg",prefix:254,code:66,feature:"threads",nullable:None,natural_align:Some(3),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I32AtomicRmw8XchgU",mnemonic:"i32.atomic.rmw8.xchg_u",prefix:254,code:67,feature:"threads",nullable:None,natural_align:Some(0),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I32AtomicRmw16XchgU",mnemonic:"i32.atomic.rmw16.xchg_u",prefix:254,code:68,feature:"threads",nullable:None,natural_align:Some(1),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I64AtomicRmw8XchgU",mnemonic:"i64.atomic.rmw8.xchg_u",prefix:254,code:69,feature:"threads",nullable:None,natural_align:Some(0),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I64AtomicRmw16XchgU",mnemonic:"i64.atomic.rmw16.xchg_u",prefix:254,code:70,feature:"threads",nullable:None,natural_align:Some(1),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((2,1)),id:"I64AtomicRmw32XchgU",mnemonic:"i64.atomic.rmw32.xchg_u",prefix:254,code:71,feature:"threads",nullable:None,natural_align:Some(2),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((3,1)),id:"I32AtomicRmwCmpxchg",mnemonic:"i32.atomic.rmw.cmpxchg",prefix:254,code:72,feature:"threads",nullable:None,natural_align:Some(2),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((3,1)),id:"I64AtomicRmwCmpxchg",mnemonic:"i64.atomic.rmw.cmpxchg",prefix:254,code:73,feature:"threads",nullable:None,natural_align:Some(3),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((3,1)),id:"I32AtomicRmw8CmpxchgU",mnemonic:"i32.atomic.rmw8.cmpxchg_u",prefix:254,code:74,feature:"threads",nullable:None,natural_align:Some(0),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((3,1)),id:"I32AtomicRmw16CmpxchgU",mnemonic:"i32.atomic.rmw16.cmpxchg_u",prefix:254,code:75,feature:"threads",nullable:None,natural_align:Some(1),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((3,1)),id:"I64AtomicRmw8CmpxchgU",mnemonic:"i64.atomic.rmw8.cmpxchg_u",prefix:254,code:76,feature:"threads",nullable:None,natural_align:Some(0),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((3,1)),id:"I64AtomicRmw16CmpxchgU",mnemonic:"i64.atomic.rmw16.cmpxchg_u",prefix:254,code:77,feature:"threads",nullable:None,natural_align:Some(1),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((3,1)),id:"I64AtomicRmw32CmpxchgU",mnemonic:"i64.atomic.rmw32.cmpxchg_u",prefix:254,code:78,feature:"threads",nullable:None,natural_align:Some(2),fields:&[Field{name:"memarg",kind:"memarg"},]},
Opcode{stack_arity:Some((0,1)),id:"GlobalAtomicGet",mnemonic:"global.atomic.get",prefix:254,code:79,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[Field{name:"ordering",kind:"ordering"},Field{name:"global_index",kind:"u32"},]},
Opcode{stack_arity:Some((1,0)),id:"GlobalAtomicSet",mnemonic:"global.atomic.set",prefix:254,code:80,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[Field{name:"ordering",kind:"ordering"},Field{name:"global_index",kind:"u32"},]},
Opcode{stack_arity:Some((1,1)),id:"GlobalAtomicRmwAdd",mnemonic:"global.atomic.rmw.add",prefix:254,code:81,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[Field{name:"ordering",kind:"ordering"},Field{name:"global_index",kind:"u32"},]},
Opcode{stack_arity:Some((1,1)),id:"GlobalAtomicRmwSub",mnemonic:"global.atomic.rmw.sub",prefix:254,code:82,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[Field{name:"ordering",kind:"ordering"},Field{name:"global_index",kind:"u32"},]},
Opcode{stack_arity:Some((1,1)),id:"GlobalAtomicRmwAnd",mnemonic:"global.atomic.rmw.and",prefix:254,code:83,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[Field{name:"ordering",kind:"ordering"},Field{name:"global_index",kind:"u32"},]},
Opcode{stack_arity:Some((1,1)),id:"GlobalAtomicRmwOr",mnemonic:"global.atomic.rmw.or",prefix:254,code:84,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[Field{name:"ordering",kind:"ordering"},Field{name:"global_index",kind:"u32"},]},
Opcode{stack_arity:Some((1,1)),id:"GlobalAtomicRmwXor",mnemonic:"global.atomic.rmw.xor",prefix:254,code:85,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[Field{name:"ordering",kind:"ordering"},Field{name:"global_index",kind:"u32"},]},
Opcode{stack_arity:Some((1,1)),id:"GlobalAtomicRmwXchg",mnemonic:"global.atomic.rmw.xchg",prefix:254,code:86,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[Field{name:"ordering",kind:"ordering"},Field{name:"global_index",kind:"u32"},]},
Opcode{stack_arity:Some((2,1)),id:"GlobalAtomicRmwCmpxchg",mnemonic:"global.atomic.rmw.cmpxchg",prefix:254,code:87,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[Field{name:"ordering",kind:"ordering"},Field{name:"global_index",kind:"u32"},]},
Opcode{stack_arity:Some((1,1)),id:"TableAtomicGet",mnemonic:"table.atomic.get",prefix:254,code:88,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[Field{name:"ordering",kind:"ordering"},Field{name:"table_index",kind:"u32"},]},
Opcode{stack_arity:Some((2,0)),id:"TableAtomicSet",mnemonic:"table.atomic.set",prefix:254,code:89,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[Field{name:"ordering",kind:"ordering"},Field{name:"table_index",kind:"u32"},]},
Opcode{stack_arity:Some((2,1)),id:"TableAtomicRmwXchg",mnemonic:"table.atomic.rmw.xchg",prefix:254,code:90,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[Field{name:"ordering",kind:"ordering"},Field{name:"table_index",kind:"u32"},]},
Opcode{stack_arity:Some((3,1)),id:"TableAtomicRmwCmpxchg",mnemonic:"table.atomic.rmw.cmpxchg",prefix:254,code:91,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[Field{name:"ordering",kind:"ordering"},Field{name:"table_index",kind:"u32"},]},
Opcode{stack_arity:Some((1,1)),id:"StructAtomicGet",mnemonic:"struct.atomic.get",prefix:254,code:92,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[Field{name:"ordering",kind:"ordering"},Field{name:"struct_type_index",kind:"u32"},Field{name:"field_index",kind:"u32"},]},
Opcode{stack_arity:Some((1,1)),id:"StructAtomicGetS",mnemonic:"struct.atomic.get_s",prefix:254,code:93,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[Field{name:"ordering",kind:"ordering"},Field{name:"struct_type_index",kind:"u32"},Field{name:"field_index",kind:"u32"},]},
Opcode{stack_arity:Some((1,1)),id:"StructAtomicGetU",mnemonic:"struct.atomic.get_u",prefix:254,code:94,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[Field{name:"ordering",kind:"ordering"},Field{name:"struct_type_index",kind:"u32"},Field{name:"field_index",kind:"u32"},]},
Opcode{stack_arity:Some((2,0)),id:"StructAtomicSet",mnemonic:"struct.atomic.set",prefix:254,code:95,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[Field{name:"ordering",kind:"ordering"},Field{name:"struct_type_index",kind:"u32"},Field{name:"field_index",kind:"u32"},]},
Opcode{stack_arity:Some((2,1)),id:"StructAtomicRmwAdd",mnemonic:"struct.atomic.rmw.add",prefix:254,code:96,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[Field{name:"ordering",kind:"ordering"},Field{name:"struct_type_index",kind:"u32"},Field{name:"field_index",kind:"u32"},]},
Opcode{stack_arity:Some((2,1)),id:"StructAtomicRmwSub",mnemonic:"struct.atomic.rmw.sub",prefix:254,code:97,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[Field{name:"ordering",kind:"ordering"},Field{name:"struct_type_index",kind:"u32"},Field{name:"field_index",kind:"u32"},]},
Opcode{stack_arity:Some((2,1)),id:"StructAtomicRmwAnd",mnemonic:"struct.atomic.rmw.and",prefix:254,code:98,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[Field{name:"ordering",kind:"ordering"},Field{name:"struct_type_index",kind:"u32"},Field{name:"field_index",kind:"u32"},]},
Opcode{stack_arity:Some((2,1)),id:"StructAtomicRmwOr",mnemonic:"struct.atomic.rmw.or",prefix:254,code:99,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[Field{name:"ordering",kind:"ordering"},Field{name:"struct_type_index",kind:"u32"},Field{name:"field_index",kind:"u32"},]},
Opcode{stack_arity:Some((2,1)),id:"StructAtomicRmwXor",mnemonic:"struct.atomic.rmw.xor",prefix:254,code:100,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[Field{name:"ordering",kind:"ordering"},Field{name:"struct_type_index",kind:"u32"},Field{name:"field_index",kind:"u32"},]},
Opcode{stack_arity:Some((2,1)),id:"StructAtomicRmwXchg",mnemonic:"struct.atomic.rmw.xchg",prefix:254,code:101,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[Field{name:"ordering",kind:"ordering"},Field{name:"struct_type_index",kind:"u32"},Field{name:"field_index",kind:"u32"},]},
Opcode{stack_arity:Some((3,1)),id:"StructAtomicRmwCmpxchg",mnemonic:"struct.atomic.rmw.cmpxchg",prefix:254,code:102,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[Field{name:"ordering",kind:"ordering"},Field{name:"struct_type_index",kind:"u32"},Field{name:"field_index",kind:"u32"},]},
Opcode{stack_arity:Some((2,1)),id:"ArrayAtomicGet",mnemonic:"array.atomic.get",prefix:254,code:103,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[Field{name:"ordering",kind:"ordering"},Field{name:"array_type_index",kind:"u32"},]},
Opcode{stack_arity:Some((2,1)),id:"ArrayAtomicGetS",mnemonic:"array.atomic.get_s",prefix:254,code:104,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[Field{name:"ordering",kind:"ordering"},Field{name:"array_type_index",kind:"u32"},]},
Opcode{stack_arity:Some((2,1)),id:"ArrayAtomicGetU",mnemonic:"array.atomic.get_u",prefix:254,code:105,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[Field{name:"ordering",kind:"ordering"},Field{name:"array_type_index",kind:"u32"},]},
Opcode{stack_arity:Some((3,0)),id:"ArrayAtomicSet",mnemonic:"array.atomic.set",prefix:254,code:106,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[Field{name:"ordering",kind:"ordering"},Field{name:"array_type_index",kind:"u32"},]},
Opcode{stack_arity:Some((3,1)),id:"ArrayAtomicRmwAdd",mnemonic:"array.atomic.rmw.add",prefix:254,code:107,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[Field{name:"ordering",kind:"ordering"},Field{name:"array_type_index",kind:"u32"},]},
Opcode{stack_arity:Some((3,1)),id:"ArrayAtomicRmwSub",mnemonic:"array.atomic.rmw.sub",prefix:254,code:108,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[Field{name:"ordering",kind:"ordering"},Field{name:"array_type_index",kind:"u32"},]},
Opcode{stack_arity:Some((3,1)),id:"ArrayAtomicRmwAnd",mnemonic:"array.atomic.rmw.and",prefix:254,code:109,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[Field{name:"ordering",kind:"ordering"},Field{name:"array_type_index",kind:"u32"},]},
Opcode{stack_arity:Some((3,1)),id:"ArrayAtomicRmwOr",mnemonic:"array.atomic.rmw.or",prefix:254,code:110,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[Field{name:"ordering",kind:"ordering"},Field{name:"array_type_index",kind:"u32"},]},
Opcode{stack_arity:Some((3,1)),id:"ArrayAtomicRmwXor",mnemonic:"array.atomic.rmw.xor",prefix:254,code:111,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[Field{name:"ordering",kind:"ordering"},Field{name:"array_type_index",kind:"u32"},]},
Opcode{stack_arity:Some((3,1)),id:"ArrayAtomicRmwXchg",mnemonic:"array.atomic.rmw.xchg",prefix:254,code:112,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[Field{name:"ordering",kind:"ordering"},Field{name:"array_type_index",kind:"u32"},]},
Opcode{stack_arity:Some((4,1)),id:"ArrayAtomicRmwCmpxchg",mnemonic:"array.atomic.rmw.cmpxchg",prefix:254,code:113,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[Field{name:"ordering",kind:"ordering"},Field{name:"array_type_index",kind:"u32"},]},
Opcode{stack_arity:Some((1,1)),id:"RefI31Shared",mnemonic:"ref.i31_shared",prefix:254,code:114,feature:"shared_everything_threads",nullable:None,natural_align:None,fields:&[]},
];
/// One constructor per opcode ID, including forms sharing a mnemonic.
#[allow(non_snake_case)] pub mod build { use super::{Opcode,Value,OPCODES};
#[doc="unreachable"] pub fn encode_Unreachable()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[0],&[])}
#[doc="nop"] pub fn encode_Nop()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[1],&[])}
#[doc="block"] pub fn encode_Block(operand_blockty:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[2],&[operand_blockty])}
#[doc="loop"] pub fn encode_Loop(operand_blockty:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[3],&[operand_blockty])}
#[doc="if"] pub fn encode_If(operand_blockty:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[4],&[operand_blockty])}
#[doc="else"] pub fn encode_Else()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[5],&[])}
#[doc="try"] pub fn encode_Try(operand_blockty:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[6],&[operand_blockty])}
#[doc="catch"] pub fn encode_Catch(operand_tag_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[7],&[Value::U(u64::from(operand_tag_5f_index))])}
#[doc="throw"] pub fn encode_Throw(operand_tag_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[8],&[Value::U(u64::from(operand_tag_5f_index))])}
#[doc="rethrow"] pub fn encode_Rethrow(operand_relative_5f_depth:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[9],&[Value::U(u64::from(operand_relative_5f_depth))])}
#[doc="throw_ref"] pub fn encode_ThrowRef()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[10],&[])}
#[doc="end"] pub fn encode_End()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[11],&[])}
#[doc="br"] pub fn encode_Br(operand_relative_5f_depth:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[12],&[Value::U(u64::from(operand_relative_5f_depth))])}
#[doc="br_if"] pub fn encode_BrIf(operand_relative_5f_depth:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[13],&[Value::U(u64::from(operand_relative_5f_depth))])}
#[doc="br_table"] pub fn encode_BrTable(operand_targets:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[14],&[operand_targets])}
#[doc="return"] pub fn encode_Return()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[15],&[])}
#[doc="call"] pub fn encode_Call(operand_function_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[16],&[Value::U(u64::from(operand_function_5f_index))])}
#[doc="call_indirect"] pub fn encode_CallIndirect(operand_type_5f_index:u32,operand_table_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[17],&[Value::U(u64::from(operand_type_5f_index)),Value::U(u64::from(operand_table_5f_index))])}
#[doc="return_call"] pub fn encode_ReturnCall(operand_function_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[18],&[Value::U(u64::from(operand_function_5f_index))])}
#[doc="return_call_indirect"] pub fn encode_ReturnCallIndirect(operand_type_5f_index:u32,operand_table_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[19],&[Value::U(u64::from(operand_type_5f_index)),Value::U(u64::from(operand_table_5f_index))])}
#[doc="call_ref"] pub fn encode_CallRef(operand_type_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[20],&[Value::U(u64::from(operand_type_5f_index))])}
#[doc="return_call_ref"] pub fn encode_ReturnCallRef(operand_type_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[21],&[Value::U(u64::from(operand_type_5f_index))])}
#[doc="delegate"] pub fn encode_Delegate(operand_relative_5f_depth:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[22],&[Value::U(u64::from(operand_relative_5f_depth))])}
#[doc="catch_all"] pub fn encode_CatchAll()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[23],&[])}
#[doc="drop"] pub fn encode_Drop()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[24],&[])}
#[doc="select"] pub fn encode_Select()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[25],&[])}
#[doc="select"] pub fn encode_TypedSelect(operand_types:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[26],&[operand_types])}
#[doc="try_table"] pub fn encode_TryTable(operand_try_5f_table:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[27],&[operand_try_5f_table])}
#[doc="local.get"] pub fn encode_LocalGet(operand_local_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[28],&[Value::U(u64::from(operand_local_5f_index))])}
#[doc="local.set"] pub fn encode_LocalSet(operand_local_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[29],&[Value::U(u64::from(operand_local_5f_index))])}
#[doc="local.tee"] pub fn encode_LocalTee(operand_local_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[30],&[Value::U(u64::from(operand_local_5f_index))])}
#[doc="global.get"] pub fn encode_GlobalGet(operand_global_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[31],&[Value::U(u64::from(operand_global_5f_index))])}
#[doc="global.set"] pub fn encode_GlobalSet(operand_global_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[32],&[Value::U(u64::from(operand_global_5f_index))])}
#[doc="table.get"] pub fn encode_TableGet(operand_table:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[33],&[Value::U(u64::from(operand_table))])}
#[doc="table.set"] pub fn encode_TableSet(operand_table:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[34],&[Value::U(u64::from(operand_table))])}
#[doc="i32.load"] pub fn encode_I32Load(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[35],&[operand_memarg])}
#[doc="i64.load"] pub fn encode_I64Load(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[36],&[operand_memarg])}
#[doc="f32.load"] pub fn encode_F32Load(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[37],&[operand_memarg])}
#[doc="f64.load"] pub fn encode_F64Load(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[38],&[operand_memarg])}
#[doc="i32.load8_s"] pub fn encode_I32Load8S(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[39],&[operand_memarg])}
#[doc="i32.load8_u"] pub fn encode_I32Load8U(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[40],&[operand_memarg])}
#[doc="i32.load16_s"] pub fn encode_I32Load16S(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[41],&[operand_memarg])}
#[doc="i32.load16_u"] pub fn encode_I32Load16U(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[42],&[operand_memarg])}
#[doc="i64.load8_s"] pub fn encode_I64Load8S(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[43],&[operand_memarg])}
#[doc="i64.load8_u"] pub fn encode_I64Load8U(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[44],&[operand_memarg])}
#[doc="i64.load16_s"] pub fn encode_I64Load16S(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[45],&[operand_memarg])}
#[doc="i64.load16_u"] pub fn encode_I64Load16U(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[46],&[operand_memarg])}
#[doc="i64.load32_s"] pub fn encode_I64Load32S(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[47],&[operand_memarg])}
#[doc="i64.load32_u"] pub fn encode_I64Load32U(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[48],&[operand_memarg])}
#[doc="i32.store"] pub fn encode_I32Store(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[49],&[operand_memarg])}
#[doc="i64.store"] pub fn encode_I64Store(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[50],&[operand_memarg])}
#[doc="f32.store"] pub fn encode_F32Store(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[51],&[operand_memarg])}
#[doc="f64.store"] pub fn encode_F64Store(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[52],&[operand_memarg])}
#[doc="i32.store8"] pub fn encode_I32Store8(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[53],&[operand_memarg])}
#[doc="i32.store16"] pub fn encode_I32Store16(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[54],&[operand_memarg])}
#[doc="i64.store8"] pub fn encode_I64Store8(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[55],&[operand_memarg])}
#[doc="i64.store16"] pub fn encode_I64Store16(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[56],&[operand_memarg])}
#[doc="i64.store32"] pub fn encode_I64Store32(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[57],&[operand_memarg])}
#[doc="memory.size"] pub fn encode_MemorySize(operand_mem:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[58],&[Value::U(u64::from(operand_mem))])}
#[doc="memory.grow"] pub fn encode_MemoryGrow(operand_mem:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[59],&[Value::U(u64::from(operand_mem))])}
#[doc="i32.const"] pub fn encode_I32Const(operand_value:i32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[60],&[Value::I(i64::from(operand_value))])}
#[doc="i64.const"] pub fn encode_I64Const(operand_value:i64)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[61],&[Value::I(operand_value)])}
#[doc="f32.const"] pub fn encode_F32Const(operand_value:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[62],&[Value::U(u64::from(operand_value))])}
#[doc="f64.const"] pub fn encode_F64Const(operand_value:u64)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[63],&[Value::U(operand_value)])}
#[doc="i32.eqz"] pub fn encode_I32Eqz()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[64],&[])}
#[doc="i32.eq"] pub fn encode_I32Eq()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[65],&[])}
#[doc="i32.ne"] pub fn encode_I32Ne()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[66],&[])}
#[doc="i32.lt_s"] pub fn encode_I32LtS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[67],&[])}
#[doc="i32.lt_u"] pub fn encode_I32LtU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[68],&[])}
#[doc="i32.gt_s"] pub fn encode_I32GtS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[69],&[])}
#[doc="i32.gt_u"] pub fn encode_I32GtU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[70],&[])}
#[doc="i32.le_s"] pub fn encode_I32LeS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[71],&[])}
#[doc="i32.le_u"] pub fn encode_I32LeU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[72],&[])}
#[doc="i32.ge_s"] pub fn encode_I32GeS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[73],&[])}
#[doc="i32.ge_u"] pub fn encode_I32GeU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[74],&[])}
#[doc="i64.eqz"] pub fn encode_I64Eqz()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[75],&[])}
#[doc="i64.eq"] pub fn encode_I64Eq()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[76],&[])}
#[doc="i64.ne"] pub fn encode_I64Ne()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[77],&[])}
#[doc="i64.lt_s"] pub fn encode_I64LtS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[78],&[])}
#[doc="i64.lt_u"] pub fn encode_I64LtU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[79],&[])}
#[doc="i64.gt_s"] pub fn encode_I64GtS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[80],&[])}
#[doc="i64.gt_u"] pub fn encode_I64GtU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[81],&[])}
#[doc="i64.le_s"] pub fn encode_I64LeS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[82],&[])}
#[doc="i64.le_u"] pub fn encode_I64LeU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[83],&[])}
#[doc="i64.ge_s"] pub fn encode_I64GeS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[84],&[])}
#[doc="i64.ge_u"] pub fn encode_I64GeU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[85],&[])}
#[doc="f32.eq"] pub fn encode_F32Eq()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[86],&[])}
#[doc="f32.ne"] pub fn encode_F32Ne()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[87],&[])}
#[doc="f32.lt"] pub fn encode_F32Lt()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[88],&[])}
#[doc="f32.gt"] pub fn encode_F32Gt()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[89],&[])}
#[doc="f32.le"] pub fn encode_F32Le()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[90],&[])}
#[doc="f32.ge"] pub fn encode_F32Ge()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[91],&[])}
#[doc="f64.eq"] pub fn encode_F64Eq()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[92],&[])}
#[doc="f64.ne"] pub fn encode_F64Ne()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[93],&[])}
#[doc="f64.lt"] pub fn encode_F64Lt()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[94],&[])}
#[doc="f64.gt"] pub fn encode_F64Gt()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[95],&[])}
#[doc="f64.le"] pub fn encode_F64Le()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[96],&[])}
#[doc="f64.ge"] pub fn encode_F64Ge()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[97],&[])}
#[doc="i32.clz"] pub fn encode_I32Clz()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[98],&[])}
#[doc="i32.ctz"] pub fn encode_I32Ctz()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[99],&[])}
#[doc="i32.popcnt"] pub fn encode_I32Popcnt()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[100],&[])}
#[doc="i32.add"] pub fn encode_I32Add()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[101],&[])}
#[doc="i32.sub"] pub fn encode_I32Sub()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[102],&[])}
#[doc="i32.mul"] pub fn encode_I32Mul()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[103],&[])}
#[doc="i32.div_s"] pub fn encode_I32DivS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[104],&[])}
#[doc="i32.div_u"] pub fn encode_I32DivU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[105],&[])}
#[doc="i32.rem_s"] pub fn encode_I32RemS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[106],&[])}
#[doc="i32.rem_u"] pub fn encode_I32RemU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[107],&[])}
#[doc="i32.and"] pub fn encode_I32And()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[108],&[])}
#[doc="i32.or"] pub fn encode_I32Or()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[109],&[])}
#[doc="i32.xor"] pub fn encode_I32Xor()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[110],&[])}
#[doc="i32.shl"] pub fn encode_I32Shl()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[111],&[])}
#[doc="i32.shr_s"] pub fn encode_I32ShrS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[112],&[])}
#[doc="i32.shr_u"] pub fn encode_I32ShrU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[113],&[])}
#[doc="i32.rotl"] pub fn encode_I32Rotl()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[114],&[])}
#[doc="i32.rotr"] pub fn encode_I32Rotr()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[115],&[])}
#[doc="i64.clz"] pub fn encode_I64Clz()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[116],&[])}
#[doc="i64.ctz"] pub fn encode_I64Ctz()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[117],&[])}
#[doc="i64.popcnt"] pub fn encode_I64Popcnt()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[118],&[])}
#[doc="i64.add"] pub fn encode_I64Add()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[119],&[])}
#[doc="i64.sub"] pub fn encode_I64Sub()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[120],&[])}
#[doc="i64.mul"] pub fn encode_I64Mul()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[121],&[])}
#[doc="i64.div_s"] pub fn encode_I64DivS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[122],&[])}
#[doc="i64.div_u"] pub fn encode_I64DivU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[123],&[])}
#[doc="i64.rem_s"] pub fn encode_I64RemS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[124],&[])}
#[doc="i64.rem_u"] pub fn encode_I64RemU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[125],&[])}
#[doc="i64.and"] pub fn encode_I64And()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[126],&[])}
#[doc="i64.or"] pub fn encode_I64Or()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[127],&[])}
#[doc="i64.xor"] pub fn encode_I64Xor()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[128],&[])}
#[doc="i64.shl"] pub fn encode_I64Shl()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[129],&[])}
#[doc="i64.shr_s"] pub fn encode_I64ShrS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[130],&[])}
#[doc="i64.shr_u"] pub fn encode_I64ShrU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[131],&[])}
#[doc="i64.rotl"] pub fn encode_I64Rotl()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[132],&[])}
#[doc="i64.rotr"] pub fn encode_I64Rotr()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[133],&[])}
#[doc="f32.abs"] pub fn encode_F32Abs()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[134],&[])}
#[doc="f32.neg"] pub fn encode_F32Neg()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[135],&[])}
#[doc="f32.ceil"] pub fn encode_F32Ceil()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[136],&[])}
#[doc="f32.floor"] pub fn encode_F32Floor()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[137],&[])}
#[doc="f32.trunc"] pub fn encode_F32Trunc()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[138],&[])}
#[doc="f32.nearest"] pub fn encode_F32Nearest()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[139],&[])}
#[doc="f32.sqrt"] pub fn encode_F32Sqrt()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[140],&[])}
#[doc="f32.add"] pub fn encode_F32Add()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[141],&[])}
#[doc="f32.sub"] pub fn encode_F32Sub()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[142],&[])}
#[doc="f32.mul"] pub fn encode_F32Mul()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[143],&[])}
#[doc="f32.div"] pub fn encode_F32Div()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[144],&[])}
#[doc="f32.min"] pub fn encode_F32Min()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[145],&[])}
#[doc="f32.max"] pub fn encode_F32Max()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[146],&[])}
#[doc="f32.copysign"] pub fn encode_F32Copysign()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[147],&[])}
#[doc="f64.abs"] pub fn encode_F64Abs()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[148],&[])}
#[doc="f64.neg"] pub fn encode_F64Neg()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[149],&[])}
#[doc="f64.ceil"] pub fn encode_F64Ceil()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[150],&[])}
#[doc="f64.floor"] pub fn encode_F64Floor()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[151],&[])}
#[doc="f64.trunc"] pub fn encode_F64Trunc()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[152],&[])}
#[doc="f64.nearest"] pub fn encode_F64Nearest()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[153],&[])}
#[doc="f64.sqrt"] pub fn encode_F64Sqrt()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[154],&[])}
#[doc="f64.add"] pub fn encode_F64Add()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[155],&[])}
#[doc="f64.sub"] pub fn encode_F64Sub()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[156],&[])}
#[doc="f64.mul"] pub fn encode_F64Mul()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[157],&[])}
#[doc="f64.div"] pub fn encode_F64Div()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[158],&[])}
#[doc="f64.min"] pub fn encode_F64Min()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[159],&[])}
#[doc="f64.max"] pub fn encode_F64Max()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[160],&[])}
#[doc="f64.copysign"] pub fn encode_F64Copysign()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[161],&[])}
#[doc="i32.wrap_i64"] pub fn encode_I32WrapI64()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[162],&[])}
#[doc="i32.trunc_f32_s"] pub fn encode_I32TruncF32S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[163],&[])}
#[doc="i32.trunc_f32_u"] pub fn encode_I32TruncF32U()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[164],&[])}
#[doc="i32.trunc_f64_s"] pub fn encode_I32TruncF64S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[165],&[])}
#[doc="i32.trunc_f64_u"] pub fn encode_I32TruncF64U()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[166],&[])}
#[doc="i64.extend_i32_s"] pub fn encode_I64ExtendI32S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[167],&[])}
#[doc="i64.extend_i32_u"] pub fn encode_I64ExtendI32U()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[168],&[])}
#[doc="i64.trunc_f32_s"] pub fn encode_I64TruncF32S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[169],&[])}
#[doc="i64.trunc_f32_u"] pub fn encode_I64TruncF32U()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[170],&[])}
#[doc="i64.trunc_f64_s"] pub fn encode_I64TruncF64S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[171],&[])}
#[doc="i64.trunc_f64_u"] pub fn encode_I64TruncF64U()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[172],&[])}
#[doc="f32.convert_i32_s"] pub fn encode_F32ConvertI32S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[173],&[])}
#[doc="f32.convert_i32_u"] pub fn encode_F32ConvertI32U()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[174],&[])}
#[doc="f32.convert_i64_s"] pub fn encode_F32ConvertI64S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[175],&[])}
#[doc="f32.convert_i64_u"] pub fn encode_F32ConvertI64U()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[176],&[])}
#[doc="f32.demote_f64"] pub fn encode_F32DemoteF64()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[177],&[])}
#[doc="f64.convert_i32_s"] pub fn encode_F64ConvertI32S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[178],&[])}
#[doc="f64.convert_i32_u"] pub fn encode_F64ConvertI32U()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[179],&[])}
#[doc="f64.convert_i64_s"] pub fn encode_F64ConvertI64S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[180],&[])}
#[doc="f64.convert_i64_u"] pub fn encode_F64ConvertI64U()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[181],&[])}
#[doc="f64.promote_f32"] pub fn encode_F64PromoteF32()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[182],&[])}
#[doc="i32.reinterpret_f32"] pub fn encode_I32ReinterpretF32()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[183],&[])}
#[doc="i64.reinterpret_f64"] pub fn encode_I64ReinterpretF64()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[184],&[])}
#[doc="f32.reinterpret_i32"] pub fn encode_F32ReinterpretI32()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[185],&[])}
#[doc="f64.reinterpret_i64"] pub fn encode_F64ReinterpretI64()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[186],&[])}
#[doc="i32.extend8_s"] pub fn encode_I32Extend8S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[187],&[])}
#[doc="i32.extend16_s"] pub fn encode_I32Extend16S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[188],&[])}
#[doc="i64.extend8_s"] pub fn encode_I64Extend8S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[189],&[])}
#[doc="i64.extend16_s"] pub fn encode_I64Extend16S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[190],&[])}
#[doc="i64.extend32_s"] pub fn encode_I64Extend32S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[191],&[])}
#[doc="ref.null"] pub fn encode_RefNull(operand_hty:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[192],&[operand_hty])}
#[doc="ref.is_null"] pub fn encode_RefIsNull()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[193],&[])}
#[doc="ref.func"] pub fn encode_RefFunc(operand_function_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[194],&[Value::U(u64::from(operand_function_5f_index))])}
#[doc="ref.eq"] pub fn encode_RefEq()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[195],&[])}
#[doc="ref.as_non_null"] pub fn encode_RefAsNonNull()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[196],&[])}
#[doc="br_on_null"] pub fn encode_BrOnNull(operand_relative_5f_depth:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[197],&[Value::U(u64::from(operand_relative_5f_depth))])}
#[doc="br_on_non_null"] pub fn encode_BrOnNonNull(operand_relative_5f_depth:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[198],&[Value::U(u64::from(operand_relative_5f_depth))])}
#[doc="cont.new"] pub fn encode_ContNew(operand_cont_5f_type_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[199],&[Value::U(u64::from(operand_cont_5f_type_5f_index))])}
#[doc="cont.bind"] pub fn encode_ContBind(operand_argument_5f_index:u32,operand_result_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[200],&[Value::U(u64::from(operand_argument_5f_index)),Value::U(u64::from(operand_result_5f_index))])}
#[doc="suspend"] pub fn encode_Suspend(operand_tag_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[201],&[Value::U(u64::from(operand_tag_5f_index))])}
#[doc="resume"] pub fn encode_Resume(operand_cont_5f_type_5f_index:u32,operand_resume_5f_table:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[202],&[Value::U(u64::from(operand_cont_5f_type_5f_index)),operand_resume_5f_table])}
#[doc="resume_throw"] pub fn encode_ResumeThrow(operand_cont_5f_type_5f_index:u32,operand_tag_5f_index:u32,operand_resume_5f_table:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[203],&[Value::U(u64::from(operand_cont_5f_type_5f_index)),Value::U(u64::from(operand_tag_5f_index)),operand_resume_5f_table])}
#[doc="resume_throw_ref"] pub fn encode_ResumeThrowRef(operand_cont_5f_type_5f_index:u32,operand_resume_5f_table:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[204],&[Value::U(u64::from(operand_cont_5f_type_5f_index)),operand_resume_5f_table])}
#[doc="switch"] pub fn encode_Switch(operand_cont_5f_type_5f_index:u32,operand_tag_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[205],&[Value::U(u64::from(operand_cont_5f_type_5f_index)),Value::U(u64::from(operand_tag_5f_index))])}
#[doc="struct.new"] pub fn encode_StructNew(operand_struct_5f_type_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[206],&[Value::U(u64::from(operand_struct_5f_type_5f_index))])}
#[doc="struct.new_default"] pub fn encode_StructNewDefault(operand_struct_5f_type_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[207],&[Value::U(u64::from(operand_struct_5f_type_5f_index))])}
#[doc="struct.get"] pub fn encode_StructGet(operand_struct_5f_type_5f_index:u32,operand_field_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[208],&[Value::U(u64::from(operand_struct_5f_type_5f_index)),Value::U(u64::from(operand_field_5f_index))])}
#[doc="struct.get_s"] pub fn encode_StructGetS(operand_struct_5f_type_5f_index:u32,operand_field_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[209],&[Value::U(u64::from(operand_struct_5f_type_5f_index)),Value::U(u64::from(operand_field_5f_index))])}
#[doc="struct.get_u"] pub fn encode_StructGetU(operand_struct_5f_type_5f_index:u32,operand_field_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[210],&[Value::U(u64::from(operand_struct_5f_type_5f_index)),Value::U(u64::from(operand_field_5f_index))])}
#[doc="struct.set"] pub fn encode_StructSet(operand_struct_5f_type_5f_index:u32,operand_field_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[211],&[Value::U(u64::from(operand_struct_5f_type_5f_index)),Value::U(u64::from(operand_field_5f_index))])}
#[doc="array.new"] pub fn encode_ArrayNew(operand_array_5f_type_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[212],&[Value::U(u64::from(operand_array_5f_type_5f_index))])}
#[doc="array.new_default"] pub fn encode_ArrayNewDefault(operand_array_5f_type_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[213],&[Value::U(u64::from(operand_array_5f_type_5f_index))])}
#[doc="array.new_fixed"] pub fn encode_ArrayNewFixed(operand_array_5f_type_5f_index:u32,operand_array_5f_size:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[214],&[Value::U(u64::from(operand_array_5f_type_5f_index)),Value::U(u64::from(operand_array_5f_size))])}
#[doc="array.new_data"] pub fn encode_ArrayNewData(operand_array_5f_type_5f_index:u32,operand_array_5f_data_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[215],&[Value::U(u64::from(operand_array_5f_type_5f_index)),Value::U(u64::from(operand_array_5f_data_5f_index))])}
#[doc="array.new_elem"] pub fn encode_ArrayNewElem(operand_array_5f_type_5f_index:u32,operand_array_5f_elem_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[216],&[Value::U(u64::from(operand_array_5f_type_5f_index)),Value::U(u64::from(operand_array_5f_elem_5f_index))])}
#[doc="array.get"] pub fn encode_ArrayGet(operand_array_5f_type_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[217],&[Value::U(u64::from(operand_array_5f_type_5f_index))])}
#[doc="array.get_s"] pub fn encode_ArrayGetS(operand_array_5f_type_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[218],&[Value::U(u64::from(operand_array_5f_type_5f_index))])}
#[doc="array.get_u"] pub fn encode_ArrayGetU(operand_array_5f_type_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[219],&[Value::U(u64::from(operand_array_5f_type_5f_index))])}
#[doc="array.set"] pub fn encode_ArraySet(operand_array_5f_type_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[220],&[Value::U(u64::from(operand_array_5f_type_5f_index))])}
#[doc="array.len"] pub fn encode_ArrayLen()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[221],&[])}
#[doc="array.fill"] pub fn encode_ArrayFill(operand_array_5f_type_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[222],&[Value::U(u64::from(operand_array_5f_type_5f_index))])}
#[doc="array.copy"] pub fn encode_ArrayCopy(operand_array_5f_type_5f_index_5f_dst:u32,operand_array_5f_type_5f_index_5f_src:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[223],&[Value::U(u64::from(operand_array_5f_type_5f_index_5f_dst)),Value::U(u64::from(operand_array_5f_type_5f_index_5f_src))])}
#[doc="array.init_data"] pub fn encode_ArrayInitData(operand_array_5f_type_5f_index:u32,operand_array_5f_data_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[224],&[Value::U(u64::from(operand_array_5f_type_5f_index)),Value::U(u64::from(operand_array_5f_data_5f_index))])}
#[doc="array.init_elem"] pub fn encode_ArrayInitElem(operand_array_5f_type_5f_index:u32,operand_array_5f_elem_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[225],&[Value::U(u64::from(operand_array_5f_type_5f_index)),Value::U(u64::from(operand_array_5f_elem_5f_index))])}
#[doc="ref.test"] pub fn encode_RefTestNonNull(operand_hty:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[226],&[operand_hty])}
#[doc="ref.test"] pub fn encode_RefTestNullable(operand_hty:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[227],&[operand_hty])}
#[doc="ref.cast"] pub fn encode_RefCastNonNull(operand_hty:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[228],&[operand_hty])}
#[doc="ref.cast"] pub fn encode_RefCastNullable(operand_hty:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[229],&[operand_hty])}
#[doc="br_on_cast"] pub fn encode_BrOnCast(operand_cast:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[230],&[operand_cast])}
#[doc="br_on_cast_fail"] pub fn encode_BrOnCastFail(operand_cast:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[231],&[operand_cast])}
#[doc="any.convert_extern"] pub fn encode_AnyConvertExtern()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[232],&[])}
#[doc="extern.convert_any"] pub fn encode_ExternConvertAny()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[233],&[])}
#[doc="ref.i31"] pub fn encode_RefI31()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[234],&[])}
#[doc="i31.get_s"] pub fn encode_I31GetS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[235],&[])}
#[doc="i31.get_u"] pub fn encode_I31GetU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[236],&[])}
#[doc="struct.new_desc"] pub fn encode_StructNewDesc(operand_struct_5f_type_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[237],&[Value::U(u64::from(operand_struct_5f_type_5f_index))])}
#[doc="struct.new_default_desc"] pub fn encode_StructNewDefaultDesc(operand_struct_5f_type_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[238],&[Value::U(u64::from(operand_struct_5f_type_5f_index))])}
#[doc="ref.get_desc"] pub fn encode_RefGetDesc(operand_type_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[239],&[Value::U(u64::from(operand_type_5f_index))])}
#[doc="ref.cast_desc_eq"] pub fn encode_RefCastDescEqNonNull(operand_hty:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[240],&[operand_hty])}
#[doc="ref.cast_desc_eq"] pub fn encode_RefCastDescEqNullable(operand_hty:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[241],&[operand_hty])}
#[doc="br_on_cast_desc_eq"] pub fn encode_BrOnCastDescEq(operand_cast:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[242],&[operand_cast])}
#[doc="br_on_cast_desc_eq_fail"] pub fn encode_BrOnCastDescEqFail(operand_cast:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[243],&[operand_cast])}
#[doc="i32.trunc_sat_f32_s"] pub fn encode_I32TruncSatF32S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[244],&[])}
#[doc="i32.trunc_sat_f32_u"] pub fn encode_I32TruncSatF32U()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[245],&[])}
#[doc="i32.trunc_sat_f64_s"] pub fn encode_I32TruncSatF64S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[246],&[])}
#[doc="i32.trunc_sat_f64_u"] pub fn encode_I32TruncSatF64U()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[247],&[])}
#[doc="i64.trunc_sat_f32_s"] pub fn encode_I64TruncSatF32S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[248],&[])}
#[doc="i64.trunc_sat_f32_u"] pub fn encode_I64TruncSatF32U()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[249],&[])}
#[doc="i64.trunc_sat_f64_s"] pub fn encode_I64TruncSatF64S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[250],&[])}
#[doc="i64.trunc_sat_f64_u"] pub fn encode_I64TruncSatF64U()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[251],&[])}
#[doc="memory.init"] pub fn encode_MemoryInit(operand_data_5f_index:u32,operand_mem:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[252],&[Value::U(u64::from(operand_data_5f_index)),Value::U(u64::from(operand_mem))])}
#[doc="data.drop"] pub fn encode_DataDrop(operand_data_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[253],&[Value::U(u64::from(operand_data_5f_index))])}
#[doc="memory.copy"] pub fn encode_MemoryCopy(operand_dst_5f_mem:u32,operand_src_5f_mem:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[254],&[Value::U(u64::from(operand_dst_5f_mem)),Value::U(u64::from(operand_src_5f_mem))])}
#[doc="memory.fill"] pub fn encode_MemoryFill(operand_mem:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[255],&[Value::U(u64::from(operand_mem))])}
#[doc="table.init"] pub fn encode_TableInit(operand_elem_5f_index:u32,operand_table:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[256],&[Value::U(u64::from(operand_elem_5f_index)),Value::U(u64::from(operand_table))])}
#[doc="elem.drop"] pub fn encode_ElemDrop(operand_elem_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[257],&[Value::U(u64::from(operand_elem_5f_index))])}
#[doc="table.copy"] pub fn encode_TableCopy(operand_dst_5f_table:u32,operand_src_5f_table:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[258],&[Value::U(u64::from(operand_dst_5f_table)),Value::U(u64::from(operand_src_5f_table))])}
#[doc="table.grow"] pub fn encode_TableGrow(operand_table:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[259],&[Value::U(u64::from(operand_table))])}
#[doc="table.size"] pub fn encode_TableSize(operand_table:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[260],&[Value::U(u64::from(operand_table))])}
#[doc="table.fill"] pub fn encode_TableFill(operand_table:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[261],&[Value::U(u64::from(operand_table))])}
#[doc="memory.discard"] pub fn encode_MemoryDiscard(operand_mem:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[262],&[Value::U(u64::from(operand_mem))])}
#[doc="i64.add128"] pub fn encode_I64Add128()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[263],&[])}
#[doc="i64.sub128"] pub fn encode_I64Sub128()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[264],&[])}
#[doc="i64.mul_wide_s"] pub fn encode_I64MulWideS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[265],&[])}
#[doc="i64.mul_wide_u"] pub fn encode_I64MulWideU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[266],&[])}
#[doc="v128.load"] pub fn encode_V128Load(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[267],&[operand_memarg])}
#[doc="v128.load8x8_s"] pub fn encode_V128Load8x8S(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[268],&[operand_memarg])}
#[doc="v128.load8x8_u"] pub fn encode_V128Load8x8U(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[269],&[operand_memarg])}
#[doc="v128.load16x4_s"] pub fn encode_V128Load16x4S(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[270],&[operand_memarg])}
#[doc="v128.load16x4_u"] pub fn encode_V128Load16x4U(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[271],&[operand_memarg])}
#[doc="v128.load32x2_s"] pub fn encode_V128Load32x2S(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[272],&[operand_memarg])}
#[doc="v128.load32x2_u"] pub fn encode_V128Load32x2U(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[273],&[operand_memarg])}
#[doc="v128.load8_splat"] pub fn encode_V128Load8Splat(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[274],&[operand_memarg])}
#[doc="v128.load16_splat"] pub fn encode_V128Load16Splat(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[275],&[operand_memarg])}
#[doc="v128.load32_splat"] pub fn encode_V128Load32Splat(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[276],&[operand_memarg])}
#[doc="v128.load64_splat"] pub fn encode_V128Load64Splat(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[277],&[operand_memarg])}
#[doc="v128.store"] pub fn encode_V128Store(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[278],&[operand_memarg])}
#[doc="v128.const"] pub fn encode_V128Const(operand_value:[u8;16])->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[279],&[Value::List(operand_value.into_iter().map(|b|Value::U(u64::from(b))).collect())])}
#[doc="i8x16.shuffle"] pub fn encode_I8x16Shuffle(operand_lanes:[u8;16])->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[280],&[Value::List(operand_lanes.into_iter().map(|b|Value::U(u64::from(b))).collect())])}
#[doc="i8x16.swizzle"] pub fn encode_I8x16Swizzle()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[281],&[])}
#[doc="i8x16.splat"] pub fn encode_I8x16Splat()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[282],&[])}
#[doc="i16x8.splat"] pub fn encode_I16x8Splat()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[283],&[])}
#[doc="i32x4.splat"] pub fn encode_I32x4Splat()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[284],&[])}
#[doc="i64x2.splat"] pub fn encode_I64x2Splat()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[285],&[])}
#[doc="f32x4.splat"] pub fn encode_F32x4Splat()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[286],&[])}
#[doc="f64x2.splat"] pub fn encode_F64x2Splat()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[287],&[])}
#[doc="i8x16.extract_lane_s"] pub fn encode_I8x16ExtractLaneS(operand_lane:u8)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[288],&[Value::U(u64::from(operand_lane))])}
#[doc="i8x16.extract_lane_u"] pub fn encode_I8x16ExtractLaneU(operand_lane:u8)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[289],&[Value::U(u64::from(operand_lane))])}
#[doc="i8x16.replace_lane"] pub fn encode_I8x16ReplaceLane(operand_lane:u8)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[290],&[Value::U(u64::from(operand_lane))])}
#[doc="i16x8.extract_lane_s"] pub fn encode_I16x8ExtractLaneS(operand_lane:u8)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[291],&[Value::U(u64::from(operand_lane))])}
#[doc="i16x8.extract_lane_u"] pub fn encode_I16x8ExtractLaneU(operand_lane:u8)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[292],&[Value::U(u64::from(operand_lane))])}
#[doc="i16x8.replace_lane"] pub fn encode_I16x8ReplaceLane(operand_lane:u8)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[293],&[Value::U(u64::from(operand_lane))])}
#[doc="i32x4.extract_lane"] pub fn encode_I32x4ExtractLane(operand_lane:u8)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[294],&[Value::U(u64::from(operand_lane))])}
#[doc="i32x4.replace_lane"] pub fn encode_I32x4ReplaceLane(operand_lane:u8)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[295],&[Value::U(u64::from(operand_lane))])}
#[doc="i64x2.extract_lane"] pub fn encode_I64x2ExtractLane(operand_lane:u8)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[296],&[Value::U(u64::from(operand_lane))])}
#[doc="i64x2.replace_lane"] pub fn encode_I64x2ReplaceLane(operand_lane:u8)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[297],&[Value::U(u64::from(operand_lane))])}
#[doc="f32x4.extract_lane"] pub fn encode_F32x4ExtractLane(operand_lane:u8)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[298],&[Value::U(u64::from(operand_lane))])}
#[doc="f32x4.replace_lane"] pub fn encode_F32x4ReplaceLane(operand_lane:u8)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[299],&[Value::U(u64::from(operand_lane))])}
#[doc="f64x2.extract_lane"] pub fn encode_F64x2ExtractLane(operand_lane:u8)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[300],&[Value::U(u64::from(operand_lane))])}
#[doc="f64x2.replace_lane"] pub fn encode_F64x2ReplaceLane(operand_lane:u8)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[301],&[Value::U(u64::from(operand_lane))])}
#[doc="i8x16.eq"] pub fn encode_I8x16Eq()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[302],&[])}
#[doc="i8x16.ne"] pub fn encode_I8x16Ne()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[303],&[])}
#[doc="i8x16.lt_s"] pub fn encode_I8x16LtS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[304],&[])}
#[doc="i8x16.lt_u"] pub fn encode_I8x16LtU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[305],&[])}
#[doc="i8x16.gt_s"] pub fn encode_I8x16GtS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[306],&[])}
#[doc="i8x16.gt_u"] pub fn encode_I8x16GtU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[307],&[])}
#[doc="i8x16.le_s"] pub fn encode_I8x16LeS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[308],&[])}
#[doc="i8x16.le_u"] pub fn encode_I8x16LeU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[309],&[])}
#[doc="i8x16.ge_s"] pub fn encode_I8x16GeS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[310],&[])}
#[doc="i8x16.ge_u"] pub fn encode_I8x16GeU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[311],&[])}
#[doc="i16x8.eq"] pub fn encode_I16x8Eq()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[312],&[])}
#[doc="i16x8.ne"] pub fn encode_I16x8Ne()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[313],&[])}
#[doc="i16x8.lt_s"] pub fn encode_I16x8LtS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[314],&[])}
#[doc="i16x8.lt_u"] pub fn encode_I16x8LtU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[315],&[])}
#[doc="i16x8.gt_s"] pub fn encode_I16x8GtS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[316],&[])}
#[doc="i16x8.gt_u"] pub fn encode_I16x8GtU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[317],&[])}
#[doc="i16x8.le_s"] pub fn encode_I16x8LeS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[318],&[])}
#[doc="i16x8.le_u"] pub fn encode_I16x8LeU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[319],&[])}
#[doc="i16x8.ge_s"] pub fn encode_I16x8GeS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[320],&[])}
#[doc="i16x8.ge_u"] pub fn encode_I16x8GeU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[321],&[])}
#[doc="i32x4.eq"] pub fn encode_I32x4Eq()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[322],&[])}
#[doc="i32x4.ne"] pub fn encode_I32x4Ne()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[323],&[])}
#[doc="i32x4.lt_s"] pub fn encode_I32x4LtS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[324],&[])}
#[doc="i32x4.lt_u"] pub fn encode_I32x4LtU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[325],&[])}
#[doc="i32x4.gt_s"] pub fn encode_I32x4GtS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[326],&[])}
#[doc="i32x4.gt_u"] pub fn encode_I32x4GtU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[327],&[])}
#[doc="i32x4.le_s"] pub fn encode_I32x4LeS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[328],&[])}
#[doc="i32x4.le_u"] pub fn encode_I32x4LeU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[329],&[])}
#[doc="i32x4.ge_s"] pub fn encode_I32x4GeS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[330],&[])}
#[doc="i32x4.ge_u"] pub fn encode_I32x4GeU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[331],&[])}
#[doc="f32x4.eq"] pub fn encode_F32x4Eq()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[332],&[])}
#[doc="f32x4.ne"] pub fn encode_F32x4Ne()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[333],&[])}
#[doc="f32x4.lt"] pub fn encode_F32x4Lt()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[334],&[])}
#[doc="f32x4.gt"] pub fn encode_F32x4Gt()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[335],&[])}
#[doc="f32x4.le"] pub fn encode_F32x4Le()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[336],&[])}
#[doc="f32x4.ge"] pub fn encode_F32x4Ge()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[337],&[])}
#[doc="f64x2.eq"] pub fn encode_F64x2Eq()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[338],&[])}
#[doc="f64x2.ne"] pub fn encode_F64x2Ne()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[339],&[])}
#[doc="f64x2.lt"] pub fn encode_F64x2Lt()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[340],&[])}
#[doc="f64x2.gt"] pub fn encode_F64x2Gt()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[341],&[])}
#[doc="f64x2.le"] pub fn encode_F64x2Le()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[342],&[])}
#[doc="f64x2.ge"] pub fn encode_F64x2Ge()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[343],&[])}
#[doc="v128.not"] pub fn encode_V128Not()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[344],&[])}
#[doc="v128.and"] pub fn encode_V128And()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[345],&[])}
#[doc="v128.andnot"] pub fn encode_V128AndNot()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[346],&[])}
#[doc="v128.or"] pub fn encode_V128Or()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[347],&[])}
#[doc="v128.xor"] pub fn encode_V128Xor()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[348],&[])}
#[doc="v128.bitselect"] pub fn encode_V128Bitselect()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[349],&[])}
#[doc="v128.any_true"] pub fn encode_V128AnyTrue()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[350],&[])}
#[doc="v128.load8_lane"] pub fn encode_V128Load8Lane(operand_memarg:Value,operand_lane:u8)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[351],&[operand_memarg,Value::U(u64::from(operand_lane))])}
#[doc="v128.load16_lane"] pub fn encode_V128Load16Lane(operand_memarg:Value,operand_lane:u8)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[352],&[operand_memarg,Value::U(u64::from(operand_lane))])}
#[doc="v128.load32_lane"] pub fn encode_V128Load32Lane(operand_memarg:Value,operand_lane:u8)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[353],&[operand_memarg,Value::U(u64::from(operand_lane))])}
#[doc="v128.load64_lane"] pub fn encode_V128Load64Lane(operand_memarg:Value,operand_lane:u8)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[354],&[operand_memarg,Value::U(u64::from(operand_lane))])}
#[doc="v128.store8_lane"] pub fn encode_V128Store8Lane(operand_memarg:Value,operand_lane:u8)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[355],&[operand_memarg,Value::U(u64::from(operand_lane))])}
#[doc="v128.store16_lane"] pub fn encode_V128Store16Lane(operand_memarg:Value,operand_lane:u8)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[356],&[operand_memarg,Value::U(u64::from(operand_lane))])}
#[doc="v128.store32_lane"] pub fn encode_V128Store32Lane(operand_memarg:Value,operand_lane:u8)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[357],&[operand_memarg,Value::U(u64::from(operand_lane))])}
#[doc="v128.store64_lane"] pub fn encode_V128Store64Lane(operand_memarg:Value,operand_lane:u8)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[358],&[operand_memarg,Value::U(u64::from(operand_lane))])}
#[doc="v128.load32_zero"] pub fn encode_V128Load32Zero(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[359],&[operand_memarg])}
#[doc="v128.load64_zero"] pub fn encode_V128Load64Zero(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[360],&[operand_memarg])}
#[doc="f32x4.demote_f64x2_zero"] pub fn encode_F32x4DemoteF64x2Zero()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[361],&[])}
#[doc="f64x2.promote_low_f32x4"] pub fn encode_F64x2PromoteLowF32x4()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[362],&[])}
#[doc="i8x16.abs"] pub fn encode_I8x16Abs()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[363],&[])}
#[doc="i8x16.neg"] pub fn encode_I8x16Neg()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[364],&[])}
#[doc="i8x16.popcnt"] pub fn encode_I8x16Popcnt()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[365],&[])}
#[doc="i8x16.all_true"] pub fn encode_I8x16AllTrue()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[366],&[])}
#[doc="i8x16.bitmask"] pub fn encode_I8x16Bitmask()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[367],&[])}
#[doc="i8x16.narrow_i16x8_s"] pub fn encode_I8x16NarrowI16x8S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[368],&[])}
#[doc="i8x16.narrow_i16x8_u"] pub fn encode_I8x16NarrowI16x8U()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[369],&[])}
#[doc="f32x4.ceil"] pub fn encode_F32x4Ceil()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[370],&[])}
#[doc="f32x4.floor"] pub fn encode_F32x4Floor()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[371],&[])}
#[doc="f32x4.trunc"] pub fn encode_F32x4Trunc()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[372],&[])}
#[doc="f32x4.nearest"] pub fn encode_F32x4Nearest()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[373],&[])}
#[doc="i8x16.shl"] pub fn encode_I8x16Shl()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[374],&[])}
#[doc="i8x16.shr_s"] pub fn encode_I8x16ShrS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[375],&[])}
#[doc="i8x16.shr_u"] pub fn encode_I8x16ShrU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[376],&[])}
#[doc="i8x16.add"] pub fn encode_I8x16Add()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[377],&[])}
#[doc="i8x16.add_sat_s"] pub fn encode_I8x16AddSatS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[378],&[])}
#[doc="i8x16.add_sat_u"] pub fn encode_I8x16AddSatU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[379],&[])}
#[doc="i8x16.sub"] pub fn encode_I8x16Sub()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[380],&[])}
#[doc="i8x16.sub_sat_s"] pub fn encode_I8x16SubSatS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[381],&[])}
#[doc="i8x16.sub_sat_u"] pub fn encode_I8x16SubSatU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[382],&[])}
#[doc="f64x2.ceil"] pub fn encode_F64x2Ceil()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[383],&[])}
#[doc="f64x2.floor"] pub fn encode_F64x2Floor()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[384],&[])}
#[doc="i8x16.min_s"] pub fn encode_I8x16MinS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[385],&[])}
#[doc="i8x16.min_u"] pub fn encode_I8x16MinU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[386],&[])}
#[doc="i8x16.max_s"] pub fn encode_I8x16MaxS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[387],&[])}
#[doc="i8x16.max_u"] pub fn encode_I8x16MaxU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[388],&[])}
#[doc="f64x2.trunc"] pub fn encode_F64x2Trunc()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[389],&[])}
#[doc="i8x16.avgr_u"] pub fn encode_I8x16AvgrU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[390],&[])}
#[doc="i16x8.extadd_pairwise_i8x16_s"] pub fn encode_I16x8ExtAddPairwiseI8x16S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[391],&[])}
#[doc="i16x8.extadd_pairwise_i8x16_u"] pub fn encode_I16x8ExtAddPairwiseI8x16U()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[392],&[])}
#[doc="i32x4.extadd_pairwise_i16x8_s"] pub fn encode_I32x4ExtAddPairwiseI16x8S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[393],&[])}
#[doc="i32x4.extadd_pairwise_i16x8_u"] pub fn encode_I32x4ExtAddPairwiseI16x8U()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[394],&[])}
#[doc="i16x8.abs"] pub fn encode_I16x8Abs()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[395],&[])}
#[doc="i16x8.neg"] pub fn encode_I16x8Neg()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[396],&[])}
#[doc="i16x8.q15mulr_sat_s"] pub fn encode_I16x8Q15MulrSatS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[397],&[])}
#[doc="i16x8.all_true"] pub fn encode_I16x8AllTrue()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[398],&[])}
#[doc="i16x8.bitmask"] pub fn encode_I16x8Bitmask()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[399],&[])}
#[doc="i16x8.narrow_i32x4_s"] pub fn encode_I16x8NarrowI32x4S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[400],&[])}
#[doc="i16x8.narrow_i32x4_u"] pub fn encode_I16x8NarrowI32x4U()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[401],&[])}
#[doc="i16x8.extend_low_i8x16_s"] pub fn encode_I16x8ExtendLowI8x16S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[402],&[])}
#[doc="i16x8.extend_high_i8x16_s"] pub fn encode_I16x8ExtendHighI8x16S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[403],&[])}
#[doc="i16x8.extend_low_i8x16_u"] pub fn encode_I16x8ExtendLowI8x16U()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[404],&[])}
#[doc="i16x8.extend_high_i8x16_u"] pub fn encode_I16x8ExtendHighI8x16U()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[405],&[])}
#[doc="i16x8.shl"] pub fn encode_I16x8Shl()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[406],&[])}
#[doc="i16x8.shr_s"] pub fn encode_I16x8ShrS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[407],&[])}
#[doc="i16x8.shr_u"] pub fn encode_I16x8ShrU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[408],&[])}
#[doc="i16x8.add"] pub fn encode_I16x8Add()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[409],&[])}
#[doc="i16x8.add_sat_s"] pub fn encode_I16x8AddSatS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[410],&[])}
#[doc="i16x8.add_sat_u"] pub fn encode_I16x8AddSatU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[411],&[])}
#[doc="i16x8.sub"] pub fn encode_I16x8Sub()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[412],&[])}
#[doc="i16x8.sub_sat_s"] pub fn encode_I16x8SubSatS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[413],&[])}
#[doc="i16x8.sub_sat_u"] pub fn encode_I16x8SubSatU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[414],&[])}
#[doc="f64x2.nearest"] pub fn encode_F64x2Nearest()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[415],&[])}
#[doc="i16x8.mul"] pub fn encode_I16x8Mul()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[416],&[])}
#[doc="i16x8.min_s"] pub fn encode_I16x8MinS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[417],&[])}
#[doc="i16x8.min_u"] pub fn encode_I16x8MinU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[418],&[])}
#[doc="i16x8.max_s"] pub fn encode_I16x8MaxS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[419],&[])}
#[doc="i16x8.max_u"] pub fn encode_I16x8MaxU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[420],&[])}
#[doc="i16x8.avgr_u"] pub fn encode_I16x8AvgrU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[421],&[])}
#[doc="i16x8.extmul_low_i8x16_s"] pub fn encode_I16x8ExtMulLowI8x16S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[422],&[])}
#[doc="i16x8.extmul_high_i8x16_s"] pub fn encode_I16x8ExtMulHighI8x16S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[423],&[])}
#[doc="i16x8.extmul_low_i8x16_u"] pub fn encode_I16x8ExtMulLowI8x16U()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[424],&[])}
#[doc="i16x8.extmul_high_i8x16_u"] pub fn encode_I16x8ExtMulHighI8x16U()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[425],&[])}
#[doc="i32x4.abs"] pub fn encode_I32x4Abs()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[426],&[])}
#[doc="i32x4.neg"] pub fn encode_I32x4Neg()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[427],&[])}
#[doc="i32x4.all_true"] pub fn encode_I32x4AllTrue()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[428],&[])}
#[doc="i32x4.bitmask"] pub fn encode_I32x4Bitmask()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[429],&[])}
#[doc="i32x4.extend_low_i16x8_s"] pub fn encode_I32x4ExtendLowI16x8S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[430],&[])}
#[doc="i32x4.extend_high_i16x8_s"] pub fn encode_I32x4ExtendHighI16x8S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[431],&[])}
#[doc="i32x4.extend_low_i16x8_u"] pub fn encode_I32x4ExtendLowI16x8U()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[432],&[])}
#[doc="i32x4.extend_high_i16x8_u"] pub fn encode_I32x4ExtendHighI16x8U()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[433],&[])}
#[doc="i32x4.shl"] pub fn encode_I32x4Shl()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[434],&[])}
#[doc="i32x4.shr_s"] pub fn encode_I32x4ShrS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[435],&[])}
#[doc="i32x4.shr_u"] pub fn encode_I32x4ShrU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[436],&[])}
#[doc="i32x4.add"] pub fn encode_I32x4Add()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[437],&[])}
#[doc="i32x4.sub"] pub fn encode_I32x4Sub()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[438],&[])}
#[doc="i32x4.mul"] pub fn encode_I32x4Mul()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[439],&[])}
#[doc="i32x4.min_s"] pub fn encode_I32x4MinS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[440],&[])}
#[doc="i32x4.min_u"] pub fn encode_I32x4MinU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[441],&[])}
#[doc="i32x4.max_s"] pub fn encode_I32x4MaxS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[442],&[])}
#[doc="i32x4.max_u"] pub fn encode_I32x4MaxU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[443],&[])}
#[doc="i32x4.dot_i16x8_s"] pub fn encode_I32x4DotI16x8S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[444],&[])}
#[doc="i32x4.extmul_low_i16x8_s"] pub fn encode_I32x4ExtMulLowI16x8S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[445],&[])}
#[doc="i32x4.extmul_high_i16x8_s"] pub fn encode_I32x4ExtMulHighI16x8S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[446],&[])}
#[doc="i32x4.extmul_low_i16x8_u"] pub fn encode_I32x4ExtMulLowI16x8U()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[447],&[])}
#[doc="i32x4.extmul_high_i16x8_u"] pub fn encode_I32x4ExtMulHighI16x8U()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[448],&[])}
#[doc="i64x2.abs"] pub fn encode_I64x2Abs()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[449],&[])}
#[doc="i64x2.neg"] pub fn encode_I64x2Neg()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[450],&[])}
#[doc="i64x2.all_true"] pub fn encode_I64x2AllTrue()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[451],&[])}
#[doc="i64x2.bitmask"] pub fn encode_I64x2Bitmask()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[452],&[])}
#[doc="i64x2.extend_low_i32x4_s"] pub fn encode_I64x2ExtendLowI32x4S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[453],&[])}
#[doc="i64x2.extend_high_i32x4_s"] pub fn encode_I64x2ExtendHighI32x4S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[454],&[])}
#[doc="i64x2.extend_low_i32x4_u"] pub fn encode_I64x2ExtendLowI32x4U()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[455],&[])}
#[doc="i64x2.extend_high_i32x4_u"] pub fn encode_I64x2ExtendHighI32x4U()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[456],&[])}
#[doc="i64x2.shl"] pub fn encode_I64x2Shl()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[457],&[])}
#[doc="i64x2.shr_s"] pub fn encode_I64x2ShrS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[458],&[])}
#[doc="i64x2.shr_u"] pub fn encode_I64x2ShrU()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[459],&[])}
#[doc="i64x2.add"] pub fn encode_I64x2Add()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[460],&[])}
#[doc="i64x2.sub"] pub fn encode_I64x2Sub()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[461],&[])}
#[doc="i64x2.mul"] pub fn encode_I64x2Mul()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[462],&[])}
#[doc="i64x2.eq"] pub fn encode_I64x2Eq()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[463],&[])}
#[doc="i64x2.ne"] pub fn encode_I64x2Ne()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[464],&[])}
#[doc="i64x2.lt_s"] pub fn encode_I64x2LtS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[465],&[])}
#[doc="i64x2.gt_s"] pub fn encode_I64x2GtS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[466],&[])}
#[doc="i64x2.le_s"] pub fn encode_I64x2LeS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[467],&[])}
#[doc="i64x2.ge_s"] pub fn encode_I64x2GeS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[468],&[])}
#[doc="i64x2.extmul_low_i32x4_s"] pub fn encode_I64x2ExtMulLowI32x4S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[469],&[])}
#[doc="i64x2.extmul_high_i32x4_s"] pub fn encode_I64x2ExtMulHighI32x4S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[470],&[])}
#[doc="i64x2.extmul_low_i32x4_u"] pub fn encode_I64x2ExtMulLowI32x4U()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[471],&[])}
#[doc="i64x2.extmul_high_i32x4_u"] pub fn encode_I64x2ExtMulHighI32x4U()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[472],&[])}
#[doc="f32x4.abs"] pub fn encode_F32x4Abs()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[473],&[])}
#[doc="f32x4.neg"] pub fn encode_F32x4Neg()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[474],&[])}
#[doc="f32x4.sqrt"] pub fn encode_F32x4Sqrt()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[475],&[])}
#[doc="f32x4.add"] pub fn encode_F32x4Add()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[476],&[])}
#[doc="f32x4.sub"] pub fn encode_F32x4Sub()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[477],&[])}
#[doc="f32x4.mul"] pub fn encode_F32x4Mul()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[478],&[])}
#[doc="f32x4.div"] pub fn encode_F32x4Div()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[479],&[])}
#[doc="f32x4.min"] pub fn encode_F32x4Min()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[480],&[])}
#[doc="f32x4.max"] pub fn encode_F32x4Max()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[481],&[])}
#[doc="f32x4.pmin"] pub fn encode_F32x4PMin()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[482],&[])}
#[doc="f32x4.pmax"] pub fn encode_F32x4PMax()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[483],&[])}
#[doc="f64x2.abs"] pub fn encode_F64x2Abs()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[484],&[])}
#[doc="f64x2.neg"] pub fn encode_F64x2Neg()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[485],&[])}
#[doc="f64x2.sqrt"] pub fn encode_F64x2Sqrt()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[486],&[])}
#[doc="f64x2.add"] pub fn encode_F64x2Add()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[487],&[])}
#[doc="f64x2.sub"] pub fn encode_F64x2Sub()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[488],&[])}
#[doc="f64x2.mul"] pub fn encode_F64x2Mul()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[489],&[])}
#[doc="f64x2.div"] pub fn encode_F64x2Div()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[490],&[])}
#[doc="f64x2.min"] pub fn encode_F64x2Min()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[491],&[])}
#[doc="f64x2.max"] pub fn encode_F64x2Max()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[492],&[])}
#[doc="f64x2.pmin"] pub fn encode_F64x2PMin()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[493],&[])}
#[doc="f64x2.pmax"] pub fn encode_F64x2PMax()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[494],&[])}
#[doc="i32x4.trunc_sat_f32x4_s"] pub fn encode_I32x4TruncSatF32x4S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[495],&[])}
#[doc="i32x4.trunc_sat_f32x4_u"] pub fn encode_I32x4TruncSatF32x4U()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[496],&[])}
#[doc="f32x4.convert_i32x4_s"] pub fn encode_F32x4ConvertI32x4S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[497],&[])}
#[doc="f32x4.convert_i32x4_u"] pub fn encode_F32x4ConvertI32x4U()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[498],&[])}
#[doc="i32x4.trunc_sat_f64x2_s_zero"] pub fn encode_I32x4TruncSatF64x2SZero()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[499],&[])}
#[doc="i32x4.trunc_sat_f64x2_u_zero"] pub fn encode_I32x4TruncSatF64x2UZero()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[500],&[])}
#[doc="f64x2.convert_low_i32x4_s"] pub fn encode_F64x2ConvertLowI32x4S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[501],&[])}
#[doc="f64x2.convert_low_i32x4_u"] pub fn encode_F64x2ConvertLowI32x4U()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[502],&[])}
#[doc="i8x16.relaxed_swizzle"] pub fn encode_I8x16RelaxedSwizzle()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[503],&[])}
#[doc="i32x4.relaxed_trunc_f32x4_s"] pub fn encode_I32x4RelaxedTruncF32x4S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[504],&[])}
#[doc="i32x4.relaxed_trunc_f32x4_u"] pub fn encode_I32x4RelaxedTruncF32x4U()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[505],&[])}
#[doc="i32x4.relaxed_trunc_f64x2_s_zero"] pub fn encode_I32x4RelaxedTruncF64x2SZero()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[506],&[])}
#[doc="i32x4.relaxed_trunc_f64x2_u_zero"] pub fn encode_I32x4RelaxedTruncF64x2UZero()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[507],&[])}
#[doc="f32x4.relaxed_madd"] pub fn encode_F32x4RelaxedMadd()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[508],&[])}
#[doc="f32x4.relaxed_nmadd"] pub fn encode_F32x4RelaxedNmadd()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[509],&[])}
#[doc="f64x2.relaxed_madd"] pub fn encode_F64x2RelaxedMadd()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[510],&[])}
#[doc="f64x2.relaxed_nmadd"] pub fn encode_F64x2RelaxedNmadd()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[511],&[])}
#[doc="i8x16.relaxed_laneselect"] pub fn encode_I8x16RelaxedLaneselect()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[512],&[])}
#[doc="i16x8.relaxed_laneselect"] pub fn encode_I16x8RelaxedLaneselect()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[513],&[])}
#[doc="i32x4.relaxed_laneselect"] pub fn encode_I32x4RelaxedLaneselect()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[514],&[])}
#[doc="i64x2.relaxed_laneselect"] pub fn encode_I64x2RelaxedLaneselect()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[515],&[])}
#[doc="f32x4.relaxed_min"] pub fn encode_F32x4RelaxedMin()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[516],&[])}
#[doc="f32x4.relaxed_max"] pub fn encode_F32x4RelaxedMax()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[517],&[])}
#[doc="f64x2.relaxed_min"] pub fn encode_F64x2RelaxedMin()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[518],&[])}
#[doc="f64x2.relaxed_max"] pub fn encode_F64x2RelaxedMax()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[519],&[])}
#[doc="i16x8.relaxed_q15mulr_s"] pub fn encode_I16x8RelaxedQ15mulrS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[520],&[])}
#[doc="i16x8.relaxed_dot_i8x16_i7x16_s"] pub fn encode_I16x8RelaxedDotI8x16I7x16S()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[521],&[])}
#[doc="i32x4.relaxed_dot_i8x16_i7x16_add_s"] pub fn encode_I32x4RelaxedDotI8x16I7x16AddS()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[522],&[])}
#[doc="memory.atomic.notify"] pub fn encode_MemoryAtomicNotify(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[523],&[operand_memarg])}
#[doc="memory.atomic.wait32"] pub fn encode_MemoryAtomicWait32(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[524],&[operand_memarg])}
#[doc="memory.atomic.wait64"] pub fn encode_MemoryAtomicWait64(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[525],&[operand_memarg])}
#[doc="atomic.fence"] pub fn encode_AtomicFence(operand_reserved:u8)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[526],&[Value::U(u64::from(operand_reserved))])}
#[doc="i32.atomic.load"] pub fn encode_I32AtomicLoad(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[527],&[operand_memarg])}
#[doc="i64.atomic.load"] pub fn encode_I64AtomicLoad(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[528],&[operand_memarg])}
#[doc="i32.atomic.load8_u"] pub fn encode_I32AtomicLoad8U(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[529],&[operand_memarg])}
#[doc="i32.atomic.load16_u"] pub fn encode_I32AtomicLoad16U(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[530],&[operand_memarg])}
#[doc="i64.atomic.load8_u"] pub fn encode_I64AtomicLoad8U(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[531],&[operand_memarg])}
#[doc="i64.atomic.load16_u"] pub fn encode_I64AtomicLoad16U(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[532],&[operand_memarg])}
#[doc="i64.atomic.load32_u"] pub fn encode_I64AtomicLoad32U(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[533],&[operand_memarg])}
#[doc="i32.atomic.store"] pub fn encode_I32AtomicStore(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[534],&[operand_memarg])}
#[doc="i64.atomic.store"] pub fn encode_I64AtomicStore(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[535],&[operand_memarg])}
#[doc="i32.atomic.store8"] pub fn encode_I32AtomicStore8(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[536],&[operand_memarg])}
#[doc="i32.atomic.store16"] pub fn encode_I32AtomicStore16(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[537],&[operand_memarg])}
#[doc="i64.atomic.store8"] pub fn encode_I64AtomicStore8(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[538],&[operand_memarg])}
#[doc="i64.atomic.store16"] pub fn encode_I64AtomicStore16(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[539],&[operand_memarg])}
#[doc="i64.atomic.store32"] pub fn encode_I64AtomicStore32(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[540],&[operand_memarg])}
#[doc="i32.atomic.rmw.add"] pub fn encode_I32AtomicRmwAdd(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[541],&[operand_memarg])}
#[doc="i64.atomic.rmw.add"] pub fn encode_I64AtomicRmwAdd(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[542],&[operand_memarg])}
#[doc="i32.atomic.rmw8.add_u"] pub fn encode_I32AtomicRmw8AddU(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[543],&[operand_memarg])}
#[doc="i32.atomic.rmw16.add_u"] pub fn encode_I32AtomicRmw16AddU(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[544],&[operand_memarg])}
#[doc="i64.atomic.rmw8.add_u"] pub fn encode_I64AtomicRmw8AddU(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[545],&[operand_memarg])}
#[doc="i64.atomic.rmw16.add_u"] pub fn encode_I64AtomicRmw16AddU(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[546],&[operand_memarg])}
#[doc="i64.atomic.rmw32.add_u"] pub fn encode_I64AtomicRmw32AddU(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[547],&[operand_memarg])}
#[doc="i32.atomic.rmw.sub"] pub fn encode_I32AtomicRmwSub(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[548],&[operand_memarg])}
#[doc="i64.atomic.rmw.sub"] pub fn encode_I64AtomicRmwSub(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[549],&[operand_memarg])}
#[doc="i32.atomic.rmw8.sub_u"] pub fn encode_I32AtomicRmw8SubU(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[550],&[operand_memarg])}
#[doc="i32.atomic.rmw16.sub_u"] pub fn encode_I32AtomicRmw16SubU(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[551],&[operand_memarg])}
#[doc="i64.atomic.rmw8.sub_u"] pub fn encode_I64AtomicRmw8SubU(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[552],&[operand_memarg])}
#[doc="i64.atomic.rmw16.sub_u"] pub fn encode_I64AtomicRmw16SubU(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[553],&[operand_memarg])}
#[doc="i64.atomic.rmw32.sub_u"] pub fn encode_I64AtomicRmw32SubU(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[554],&[operand_memarg])}
#[doc="i32.atomic.rmw.and"] pub fn encode_I32AtomicRmwAnd(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[555],&[operand_memarg])}
#[doc="i64.atomic.rmw.and"] pub fn encode_I64AtomicRmwAnd(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[556],&[operand_memarg])}
#[doc="i32.atomic.rmw8.and_u"] pub fn encode_I32AtomicRmw8AndU(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[557],&[operand_memarg])}
#[doc="i32.atomic.rmw16.and_u"] pub fn encode_I32AtomicRmw16AndU(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[558],&[operand_memarg])}
#[doc="i64.atomic.rmw8.and_u"] pub fn encode_I64AtomicRmw8AndU(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[559],&[operand_memarg])}
#[doc="i64.atomic.rmw16.and_u"] pub fn encode_I64AtomicRmw16AndU(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[560],&[operand_memarg])}
#[doc="i64.atomic.rmw32.and_u"] pub fn encode_I64AtomicRmw32AndU(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[561],&[operand_memarg])}
#[doc="i32.atomic.rmw.or"] pub fn encode_I32AtomicRmwOr(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[562],&[operand_memarg])}
#[doc="i64.atomic.rmw.or"] pub fn encode_I64AtomicRmwOr(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[563],&[operand_memarg])}
#[doc="i32.atomic.rmw8.or_u"] pub fn encode_I32AtomicRmw8OrU(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[564],&[operand_memarg])}
#[doc="i32.atomic.rmw16.or_u"] pub fn encode_I32AtomicRmw16OrU(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[565],&[operand_memarg])}
#[doc="i64.atomic.rmw8.or_u"] pub fn encode_I64AtomicRmw8OrU(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[566],&[operand_memarg])}
#[doc="i64.atomic.rmw16.or_u"] pub fn encode_I64AtomicRmw16OrU(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[567],&[operand_memarg])}
#[doc="i64.atomic.rmw32.or_u"] pub fn encode_I64AtomicRmw32OrU(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[568],&[operand_memarg])}
#[doc="i32.atomic.rmw.xor"] pub fn encode_I32AtomicRmwXor(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[569],&[operand_memarg])}
#[doc="i64.atomic.rmw.xor"] pub fn encode_I64AtomicRmwXor(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[570],&[operand_memarg])}
#[doc="i32.atomic.rmw8.xor_u"] pub fn encode_I32AtomicRmw8XorU(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[571],&[operand_memarg])}
#[doc="i32.atomic.rmw16.xor_u"] pub fn encode_I32AtomicRmw16XorU(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[572],&[operand_memarg])}
#[doc="i64.atomic.rmw8.xor_u"] pub fn encode_I64AtomicRmw8XorU(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[573],&[operand_memarg])}
#[doc="i64.atomic.rmw16.xor_u"] pub fn encode_I64AtomicRmw16XorU(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[574],&[operand_memarg])}
#[doc="i64.atomic.rmw32.xor_u"] pub fn encode_I64AtomicRmw32XorU(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[575],&[operand_memarg])}
#[doc="i32.atomic.rmw.xchg"] pub fn encode_I32AtomicRmwXchg(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[576],&[operand_memarg])}
#[doc="i64.atomic.rmw.xchg"] pub fn encode_I64AtomicRmwXchg(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[577],&[operand_memarg])}
#[doc="i32.atomic.rmw8.xchg_u"] pub fn encode_I32AtomicRmw8XchgU(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[578],&[operand_memarg])}
#[doc="i32.atomic.rmw16.xchg_u"] pub fn encode_I32AtomicRmw16XchgU(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[579],&[operand_memarg])}
#[doc="i64.atomic.rmw8.xchg_u"] pub fn encode_I64AtomicRmw8XchgU(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[580],&[operand_memarg])}
#[doc="i64.atomic.rmw16.xchg_u"] pub fn encode_I64AtomicRmw16XchgU(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[581],&[operand_memarg])}
#[doc="i64.atomic.rmw32.xchg_u"] pub fn encode_I64AtomicRmw32XchgU(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[582],&[operand_memarg])}
#[doc="i32.atomic.rmw.cmpxchg"] pub fn encode_I32AtomicRmwCmpxchg(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[583],&[operand_memarg])}
#[doc="i64.atomic.rmw.cmpxchg"] pub fn encode_I64AtomicRmwCmpxchg(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[584],&[operand_memarg])}
#[doc="i32.atomic.rmw8.cmpxchg_u"] pub fn encode_I32AtomicRmw8CmpxchgU(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[585],&[operand_memarg])}
#[doc="i32.atomic.rmw16.cmpxchg_u"] pub fn encode_I32AtomicRmw16CmpxchgU(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[586],&[operand_memarg])}
#[doc="i64.atomic.rmw8.cmpxchg_u"] pub fn encode_I64AtomicRmw8CmpxchgU(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[587],&[operand_memarg])}
#[doc="i64.atomic.rmw16.cmpxchg_u"] pub fn encode_I64AtomicRmw16CmpxchgU(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[588],&[operand_memarg])}
#[doc="i64.atomic.rmw32.cmpxchg_u"] pub fn encode_I64AtomicRmw32CmpxchgU(operand_memarg:Value)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[589],&[operand_memarg])}
#[doc="global.atomic.get"] pub fn encode_GlobalAtomicGet(operand_ordering:u8,operand_global_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[590],&[Value::U(u64::from(operand_ordering)),Value::U(u64::from(operand_global_5f_index))])}
#[doc="global.atomic.set"] pub fn encode_GlobalAtomicSet(operand_ordering:u8,operand_global_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[591],&[Value::U(u64::from(operand_ordering)),Value::U(u64::from(operand_global_5f_index))])}
#[doc="global.atomic.rmw.add"] pub fn encode_GlobalAtomicRmwAdd(operand_ordering:u8,operand_global_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[592],&[Value::U(u64::from(operand_ordering)),Value::U(u64::from(operand_global_5f_index))])}
#[doc="global.atomic.rmw.sub"] pub fn encode_GlobalAtomicRmwSub(operand_ordering:u8,operand_global_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[593],&[Value::U(u64::from(operand_ordering)),Value::U(u64::from(operand_global_5f_index))])}
#[doc="global.atomic.rmw.and"] pub fn encode_GlobalAtomicRmwAnd(operand_ordering:u8,operand_global_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[594],&[Value::U(u64::from(operand_ordering)),Value::U(u64::from(operand_global_5f_index))])}
#[doc="global.atomic.rmw.or"] pub fn encode_GlobalAtomicRmwOr(operand_ordering:u8,operand_global_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[595],&[Value::U(u64::from(operand_ordering)),Value::U(u64::from(operand_global_5f_index))])}
#[doc="global.atomic.rmw.xor"] pub fn encode_GlobalAtomicRmwXor(operand_ordering:u8,operand_global_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[596],&[Value::U(u64::from(operand_ordering)),Value::U(u64::from(operand_global_5f_index))])}
#[doc="global.atomic.rmw.xchg"] pub fn encode_GlobalAtomicRmwXchg(operand_ordering:u8,operand_global_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[597],&[Value::U(u64::from(operand_ordering)),Value::U(u64::from(operand_global_5f_index))])}
#[doc="global.atomic.rmw.cmpxchg"] pub fn encode_GlobalAtomicRmwCmpxchg(operand_ordering:u8,operand_global_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[598],&[Value::U(u64::from(operand_ordering)),Value::U(u64::from(operand_global_5f_index))])}
#[doc="table.atomic.get"] pub fn encode_TableAtomicGet(operand_ordering:u8,operand_table_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[599],&[Value::U(u64::from(operand_ordering)),Value::U(u64::from(operand_table_5f_index))])}
#[doc="table.atomic.set"] pub fn encode_TableAtomicSet(operand_ordering:u8,operand_table_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[600],&[Value::U(u64::from(operand_ordering)),Value::U(u64::from(operand_table_5f_index))])}
#[doc="table.atomic.rmw.xchg"] pub fn encode_TableAtomicRmwXchg(operand_ordering:u8,operand_table_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[601],&[Value::U(u64::from(operand_ordering)),Value::U(u64::from(operand_table_5f_index))])}
#[doc="table.atomic.rmw.cmpxchg"] pub fn encode_TableAtomicRmwCmpxchg(operand_ordering:u8,operand_table_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[602],&[Value::U(u64::from(operand_ordering)),Value::U(u64::from(operand_table_5f_index))])}
#[doc="struct.atomic.get"] pub fn encode_StructAtomicGet(operand_ordering:u8,operand_struct_5f_type_5f_index:u32,operand_field_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[603],&[Value::U(u64::from(operand_ordering)),Value::U(u64::from(operand_struct_5f_type_5f_index)),Value::U(u64::from(operand_field_5f_index))])}
#[doc="struct.atomic.get_s"] pub fn encode_StructAtomicGetS(operand_ordering:u8,operand_struct_5f_type_5f_index:u32,operand_field_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[604],&[Value::U(u64::from(operand_ordering)),Value::U(u64::from(operand_struct_5f_type_5f_index)),Value::U(u64::from(operand_field_5f_index))])}
#[doc="struct.atomic.get_u"] pub fn encode_StructAtomicGetU(operand_ordering:u8,operand_struct_5f_type_5f_index:u32,operand_field_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[605],&[Value::U(u64::from(operand_ordering)),Value::U(u64::from(operand_struct_5f_type_5f_index)),Value::U(u64::from(operand_field_5f_index))])}
#[doc="struct.atomic.set"] pub fn encode_StructAtomicSet(operand_ordering:u8,operand_struct_5f_type_5f_index:u32,operand_field_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[606],&[Value::U(u64::from(operand_ordering)),Value::U(u64::from(operand_struct_5f_type_5f_index)),Value::U(u64::from(operand_field_5f_index))])}
#[doc="struct.atomic.rmw.add"] pub fn encode_StructAtomicRmwAdd(operand_ordering:u8,operand_struct_5f_type_5f_index:u32,operand_field_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[607],&[Value::U(u64::from(operand_ordering)),Value::U(u64::from(operand_struct_5f_type_5f_index)),Value::U(u64::from(operand_field_5f_index))])}
#[doc="struct.atomic.rmw.sub"] pub fn encode_StructAtomicRmwSub(operand_ordering:u8,operand_struct_5f_type_5f_index:u32,operand_field_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[608],&[Value::U(u64::from(operand_ordering)),Value::U(u64::from(operand_struct_5f_type_5f_index)),Value::U(u64::from(operand_field_5f_index))])}
#[doc="struct.atomic.rmw.and"] pub fn encode_StructAtomicRmwAnd(operand_ordering:u8,operand_struct_5f_type_5f_index:u32,operand_field_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[609],&[Value::U(u64::from(operand_ordering)),Value::U(u64::from(operand_struct_5f_type_5f_index)),Value::U(u64::from(operand_field_5f_index))])}
#[doc="struct.atomic.rmw.or"] pub fn encode_StructAtomicRmwOr(operand_ordering:u8,operand_struct_5f_type_5f_index:u32,operand_field_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[610],&[Value::U(u64::from(operand_ordering)),Value::U(u64::from(operand_struct_5f_type_5f_index)),Value::U(u64::from(operand_field_5f_index))])}
#[doc="struct.atomic.rmw.xor"] pub fn encode_StructAtomicRmwXor(operand_ordering:u8,operand_struct_5f_type_5f_index:u32,operand_field_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[611],&[Value::U(u64::from(operand_ordering)),Value::U(u64::from(operand_struct_5f_type_5f_index)),Value::U(u64::from(operand_field_5f_index))])}
#[doc="struct.atomic.rmw.xchg"] pub fn encode_StructAtomicRmwXchg(operand_ordering:u8,operand_struct_5f_type_5f_index:u32,operand_field_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[612],&[Value::U(u64::from(operand_ordering)),Value::U(u64::from(operand_struct_5f_type_5f_index)),Value::U(u64::from(operand_field_5f_index))])}
#[doc="struct.atomic.rmw.cmpxchg"] pub fn encode_StructAtomicRmwCmpxchg(operand_ordering:u8,operand_struct_5f_type_5f_index:u32,operand_field_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[613],&[Value::U(u64::from(operand_ordering)),Value::U(u64::from(operand_struct_5f_type_5f_index)),Value::U(u64::from(operand_field_5f_index))])}
#[doc="array.atomic.get"] pub fn encode_ArrayAtomicGet(operand_ordering:u8,operand_array_5f_type_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[614],&[Value::U(u64::from(operand_ordering)),Value::U(u64::from(operand_array_5f_type_5f_index))])}
#[doc="array.atomic.get_s"] pub fn encode_ArrayAtomicGetS(operand_ordering:u8,operand_array_5f_type_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[615],&[Value::U(u64::from(operand_ordering)),Value::U(u64::from(operand_array_5f_type_5f_index))])}
#[doc="array.atomic.get_u"] pub fn encode_ArrayAtomicGetU(operand_ordering:u8,operand_array_5f_type_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[616],&[Value::U(u64::from(operand_ordering)),Value::U(u64::from(operand_array_5f_type_5f_index))])}
#[doc="array.atomic.set"] pub fn encode_ArrayAtomicSet(operand_ordering:u8,operand_array_5f_type_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[617],&[Value::U(u64::from(operand_ordering)),Value::U(u64::from(operand_array_5f_type_5f_index))])}
#[doc="array.atomic.rmw.add"] pub fn encode_ArrayAtomicRmwAdd(operand_ordering:u8,operand_array_5f_type_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[618],&[Value::U(u64::from(operand_ordering)),Value::U(u64::from(operand_array_5f_type_5f_index))])}
#[doc="array.atomic.rmw.sub"] pub fn encode_ArrayAtomicRmwSub(operand_ordering:u8,operand_array_5f_type_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[619],&[Value::U(u64::from(operand_ordering)),Value::U(u64::from(operand_array_5f_type_5f_index))])}
#[doc="array.atomic.rmw.and"] pub fn encode_ArrayAtomicRmwAnd(operand_ordering:u8,operand_array_5f_type_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[620],&[Value::U(u64::from(operand_ordering)),Value::U(u64::from(operand_array_5f_type_5f_index))])}
#[doc="array.atomic.rmw.or"] pub fn encode_ArrayAtomicRmwOr(operand_ordering:u8,operand_array_5f_type_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[621],&[Value::U(u64::from(operand_ordering)),Value::U(u64::from(operand_array_5f_type_5f_index))])}
#[doc="array.atomic.rmw.xor"] pub fn encode_ArrayAtomicRmwXor(operand_ordering:u8,operand_array_5f_type_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[622],&[Value::U(u64::from(operand_ordering)),Value::U(u64::from(operand_array_5f_type_5f_index))])}
#[doc="array.atomic.rmw.xchg"] pub fn encode_ArrayAtomicRmwXchg(operand_ordering:u8,operand_array_5f_type_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[623],&[Value::U(u64::from(operand_ordering)),Value::U(u64::from(operand_array_5f_type_5f_index))])}
#[doc="array.atomic.rmw.cmpxchg"] pub fn encode_ArrayAtomicRmwCmpxchg(operand_ordering:u8,operand_array_5f_type_5f_index:u32)->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[624],&[Value::U(u64::from(operand_ordering)),Value::U(u64::from(operand_array_5f_type_5f_index))])}
#[doc="ref.i31_shared"] pub fn encode_RefI31Shared()->Result<Vec<u8>,String>{Opcode::encode(&OPCODES[625],&[])}
}
static OPCODE_INDEX:&[u16]=&[206,207,208,209,210,211,212,213,214,215,216,217,218,219,220,221,222,223,224,225,226,227,228,229,230,231,232,233,234,235,236,237,238,239,240,241,242,243,244,245,246,247,248,249,250,251,252,253,254,255,256,257,258,259,260,261,262,263,264,265,266,267,268,269,270,271,272,273,274,275,276,277,278,279,280,281,282,283,284,285,286,287,288,289,290,291,292,293,294,295,296,297,298,299,300,301,302,303,304,305,306,307,308,309,310,311,312,313,314,315,316,317,318,319,320,321,322,323,324,325,326,327,328,329,330,331,332,333,334,335,336,337,338,339,340,341,342,343,344,345,346,347,348,349,350,351,352,353,354,355,356,357,358,359,360,361,362,363,364,365,366,367,368,369,370,371,372,373,374,375,376,377,378,379,380,381,382,383,384,385,386,387,388,389,390,391,392,393,394,395,396,397,398,399,400,401,402,403,404,405,406,407,408,409,410,411,412,413,414,415,416,417,418,419,420,421,422,423,424,425,426,427,428,429,430,431,432,433,434,435,436,437,438,439,440,441,442,443,444,445,446,447,448,449,450,451,452,453,454,455,456,457,458,459,460,461,462,463,464,465,466,467,468,469,470,471,472,473,474,475,476,477,478,479,480,481,482,483,484,485,486,487,488,489,490,491,492,493,494,495,496,497,498,499,500,501,502,503,504,505,506,507,508,509,510,511,512,513,514,515,516,517,518,519,520,521,522,523,524,525,526,527,528,529,530,531,532,533,534,535,536,537,538,539,540,541,542,543,544,545,546,547,548,549,550,551,552,553,554,555,556,557,558,559,560,561,562,563,564,565,566,567,568,569,570,571,572,573,574,575,576,577,578,579,580,581,582,583,584,585,586,587,588,589,590,591,592,593,594,595,596,597,598,599,600,601,602,603,604,605,606,607,608,609,610,611,612,613,614,615,616,617,618,619,620,621,622,623,624,625,];

#[cfg(test)] mod generated_tests {use super::*;#[test] fn every_opcode() {let cases:&[(&str,&[u8],&str)]=&[
("Unreachable",&[0,],"unreachable"),
("Nop",&[1,],"nop"),
("Block",&[2,64,],"block [\"empty\"]"),
("Loop",&[3,64,],"loop [\"empty\"]"),
("If",&[4,64,],"if [\"empty\"]"),
("Else",&[5,],"else"),
("Try",&[6,64,],"try [\"empty\"]"),
("Catch",&[7,3,],"catch [3]"),
("Throw",&[8,3,],"throw [3]"),
("Rethrow",&[9,3,],"rethrow [3]"),
("ThrowRef",&[10,],"throw_ref"),
("End",&[11,],"end"),
("Br",&[12,3,],"br [3]"),
("BrIf",&[13,3,],"br_if [3]"),
("BrTable",&[14,2,0,172,2,4,],"br_table [[0,300,4]]"),
("Return",&[15,],"return"),
("Call",&[16,3,],"call [3]"),
("CallIndirect",&[17,3,3,],"call_indirect [3,3]"),
("ReturnCall",&[18,3,],"return_call [3]"),
("ReturnCallIndirect",&[19,3,3,],"return_call_indirect [3,3]"),
("CallRef",&[20,3,],"call_ref [3]"),
("ReturnCallRef",&[21,3,],"return_call_ref [3]"),
("Delegate",&[24,3,],"delegate [3]"),
("CatchAll",&[25,],"catch_all"),
("Drop",&[26,],"drop"),
("Select",&[27,],"select"),
("TypedSelect",&[28,2,127,112,],"select [[\"i32\",[\"refnull\",\"func\"]]]"),
("TryTable",&[31,64,4,0,1,2,1,1,3,2,4,3,5,],"try_table [[\"empty\",[[0,1,2],[1,1,3],[2,4],[3,5]]]]"),
("LocalGet",&[32,3,],"local.get [3]"),
("LocalSet",&[33,3,],"local.set [3]"),
("LocalTee",&[34,3,],"local.tee [3]"),
("GlobalGet",&[35,3,],"global.get [3]"),
("GlobalSet",&[36,3,],"global.set [3]"),
("TableGet",&[37,3,],"table.get [3]"),
("TableSet",&[38,3,],"table.set [3]"),
("I32Load",&[40,66,2,229,142,38,],"i32.load [[2,624485,2]]"),
("I64Load",&[41,66,2,229,142,38,],"i64.load [[2,624485,2]]"),
("F32Load",&[42,66,2,229,142,38,],"f32.load [[2,624485,2]]"),
("F64Load",&[43,66,2,229,142,38,],"f64.load [[2,624485,2]]"),
("I32Load8S",&[44,66,2,229,142,38,],"i32.load8_s [[2,624485,2]]"),
("I32Load8U",&[45,66,2,229,142,38,],"i32.load8_u [[2,624485,2]]"),
("I32Load16S",&[46,66,2,229,142,38,],"i32.load16_s [[2,624485,2]]"),
("I32Load16U",&[47,66,2,229,142,38,],"i32.load16_u [[2,624485,2]]"),
("I64Load8S",&[48,66,2,229,142,38,],"i64.load8_s [[2,624485,2]]"),
("I64Load8U",&[49,66,2,229,142,38,],"i64.load8_u [[2,624485,2]]"),
("I64Load16S",&[50,66,2,229,142,38,],"i64.load16_s [[2,624485,2]]"),
("I64Load16U",&[51,66,2,229,142,38,],"i64.load16_u [[2,624485,2]]"),
("I64Load32S",&[52,66,2,229,142,38,],"i64.load32_s [[2,624485,2]]"),
("I64Load32U",&[53,66,2,229,142,38,],"i64.load32_u [[2,624485,2]]"),
("I32Store",&[54,66,2,229,142,38,],"i32.store [[2,624485,2]]"),
("I64Store",&[55,66,2,229,142,38,],"i64.store [[2,624485,2]]"),
("F32Store",&[56,66,2,229,142,38,],"f32.store [[2,624485,2]]"),
("F64Store",&[57,66,2,229,142,38,],"f64.store [[2,624485,2]]"),
("I32Store8",&[58,66,2,229,142,38,],"i32.store8 [[2,624485,2]]"),
("I32Store16",&[59,66,2,229,142,38,],"i32.store16 [[2,624485,2]]"),
("I64Store8",&[60,66,2,229,142,38,],"i64.store8 [[2,624485,2]]"),
("I64Store16",&[61,66,2,229,142,38,],"i64.store16 [[2,624485,2]]"),
("I64Store32",&[62,66,2,229,142,38,],"i64.store32 [[2,624485,2]]"),
("MemorySize",&[63,3,],"memory.size [3]"),
("MemoryGrow",&[64,3,],"memory.grow [3]"),
("I32Const",&[65,192,187,120,],"i32.const [-123456]"),
("I64Const",&[66,150,210,191,154,91,],"i64.const [-9876543210]"),
("F32Const",&[67,52,18,192,127,],"f32.const [2143294004]"),
("F64Const",&[68,120,86,52,18,0,0,248,127,],"f64.const [9221120237346510456]"),
("I32Eqz",&[69,],"i32.eqz"),
("I32Eq",&[70,],"i32.eq"),
("I32Ne",&[71,],"i32.ne"),
("I32LtS",&[72,],"i32.lt_s"),
("I32LtU",&[73,],"i32.lt_u"),
("I32GtS",&[74,],"i32.gt_s"),
("I32GtU",&[75,],"i32.gt_u"),
("I32LeS",&[76,],"i32.le_s"),
("I32LeU",&[77,],"i32.le_u"),
("I32GeS",&[78,],"i32.ge_s"),
("I32GeU",&[79,],"i32.ge_u"),
("I64Eqz",&[80,],"i64.eqz"),
("I64Eq",&[81,],"i64.eq"),
("I64Ne",&[82,],"i64.ne"),
("I64LtS",&[83,],"i64.lt_s"),
("I64LtU",&[84,],"i64.lt_u"),
("I64GtS",&[85,],"i64.gt_s"),
("I64GtU",&[86,],"i64.gt_u"),
("I64LeS",&[87,],"i64.le_s"),
("I64LeU",&[88,],"i64.le_u"),
("I64GeS",&[89,],"i64.ge_s"),
("I64GeU",&[90,],"i64.ge_u"),
("F32Eq",&[91,],"f32.eq"),
("F32Ne",&[92,],"f32.ne"),
("F32Lt",&[93,],"f32.lt"),
("F32Gt",&[94,],"f32.gt"),
("F32Le",&[95,],"f32.le"),
("F32Ge",&[96,],"f32.ge"),
("F64Eq",&[97,],"f64.eq"),
("F64Ne",&[98,],"f64.ne"),
("F64Lt",&[99,],"f64.lt"),
("F64Gt",&[100,],"f64.gt"),
("F64Le",&[101,],"f64.le"),
("F64Ge",&[102,],"f64.ge"),
("I32Clz",&[103,],"i32.clz"),
("I32Ctz",&[104,],"i32.ctz"),
("I32Popcnt",&[105,],"i32.popcnt"),
("I32Add",&[106,],"i32.add"),
("I32Sub",&[107,],"i32.sub"),
("I32Mul",&[108,],"i32.mul"),
("I32DivS",&[109,],"i32.div_s"),
("I32DivU",&[110,],"i32.div_u"),
("I32RemS",&[111,],"i32.rem_s"),
("I32RemU",&[112,],"i32.rem_u"),
("I32And",&[113,],"i32.and"),
("I32Or",&[114,],"i32.or"),
("I32Xor",&[115,],"i32.xor"),
("I32Shl",&[116,],"i32.shl"),
("I32ShrS",&[117,],"i32.shr_s"),
("I32ShrU",&[118,],"i32.shr_u"),
("I32Rotl",&[119,],"i32.rotl"),
("I32Rotr",&[120,],"i32.rotr"),
("I64Clz",&[121,],"i64.clz"),
("I64Ctz",&[122,],"i64.ctz"),
("I64Popcnt",&[123,],"i64.popcnt"),
("I64Add",&[124,],"i64.add"),
("I64Sub",&[125,],"i64.sub"),
("I64Mul",&[126,],"i64.mul"),
("I64DivS",&[127,],"i64.div_s"),
("I64DivU",&[128,],"i64.div_u"),
("I64RemS",&[129,],"i64.rem_s"),
("I64RemU",&[130,],"i64.rem_u"),
("I64And",&[131,],"i64.and"),
("I64Or",&[132,],"i64.or"),
("I64Xor",&[133,],"i64.xor"),
("I64Shl",&[134,],"i64.shl"),
("I64ShrS",&[135,],"i64.shr_s"),
("I64ShrU",&[136,],"i64.shr_u"),
("I64Rotl",&[137,],"i64.rotl"),
("I64Rotr",&[138,],"i64.rotr"),
("F32Abs",&[139,],"f32.abs"),
("F32Neg",&[140,],"f32.neg"),
("F32Ceil",&[141,],"f32.ceil"),
("F32Floor",&[142,],"f32.floor"),
("F32Trunc",&[143,],"f32.trunc"),
("F32Nearest",&[144,],"f32.nearest"),
("F32Sqrt",&[145,],"f32.sqrt"),
("F32Add",&[146,],"f32.add"),
("F32Sub",&[147,],"f32.sub"),
("F32Mul",&[148,],"f32.mul"),
("F32Div",&[149,],"f32.div"),
("F32Min",&[150,],"f32.min"),
("F32Max",&[151,],"f32.max"),
("F32Copysign",&[152,],"f32.copysign"),
("F64Abs",&[153,],"f64.abs"),
("F64Neg",&[154,],"f64.neg"),
("F64Ceil",&[155,],"f64.ceil"),
("F64Floor",&[156,],"f64.floor"),
("F64Trunc",&[157,],"f64.trunc"),
("F64Nearest",&[158,],"f64.nearest"),
("F64Sqrt",&[159,],"f64.sqrt"),
("F64Add",&[160,],"f64.add"),
("F64Sub",&[161,],"f64.sub"),
("F64Mul",&[162,],"f64.mul"),
("F64Div",&[163,],"f64.div"),
("F64Min",&[164,],"f64.min"),
("F64Max",&[165,],"f64.max"),
("F64Copysign",&[166,],"f64.copysign"),
("I32WrapI64",&[167,],"i32.wrap_i64"),
("I32TruncF32S",&[168,],"i32.trunc_f32_s"),
("I32TruncF32U",&[169,],"i32.trunc_f32_u"),
("I32TruncF64S",&[170,],"i32.trunc_f64_s"),
("I32TruncF64U",&[171,],"i32.trunc_f64_u"),
("I64ExtendI32S",&[172,],"i64.extend_i32_s"),
("I64ExtendI32U",&[173,],"i64.extend_i32_u"),
("I64TruncF32S",&[174,],"i64.trunc_f32_s"),
("I64TruncF32U",&[175,],"i64.trunc_f32_u"),
("I64TruncF64S",&[176,],"i64.trunc_f64_s"),
("I64TruncF64U",&[177,],"i64.trunc_f64_u"),
("F32ConvertI32S",&[178,],"f32.convert_i32_s"),
("F32ConvertI32U",&[179,],"f32.convert_i32_u"),
("F32ConvertI64S",&[180,],"f32.convert_i64_s"),
("F32ConvertI64U",&[181,],"f32.convert_i64_u"),
("F32DemoteF64",&[182,],"f32.demote_f64"),
("F64ConvertI32S",&[183,],"f64.convert_i32_s"),
("F64ConvertI32U",&[184,],"f64.convert_i32_u"),
("F64ConvertI64S",&[185,],"f64.convert_i64_s"),
("F64ConvertI64U",&[186,],"f64.convert_i64_u"),
("F64PromoteF32",&[187,],"f64.promote_f32"),
("I32ReinterpretF32",&[188,],"i32.reinterpret_f32"),
("I64ReinterpretF64",&[189,],"i64.reinterpret_f64"),
("F32ReinterpretI32",&[190,],"f32.reinterpret_i32"),
("F64ReinterpretI64",&[191,],"f64.reinterpret_i64"),
("I32Extend8S",&[192,],"i32.extend8_s"),
("I32Extend16S",&[193,],"i32.extend16_s"),
("I64Extend8S",&[194,],"i64.extend8_s"),
("I64Extend16S",&[195,],"i64.extend16_s"),
("I64Extend32S",&[196,],"i64.extend32_s"),
("RefNull",&[208,112,],"ref.null [\"func\"]"),
("RefIsNull",&[209,],"ref.is_null"),
("RefFunc",&[210,3,],"ref.func [3]"),
("RefEq",&[211,],"ref.eq"),
("RefAsNonNull",&[212,],"RefAsNonNull"),
("BrOnNull",&[213,3,],"br_on_null [3]"),
("BrOnNonNull",&[214,3,],"BrOnNonNull [3]"),
("ContNew",&[224,3,],"cont.new [3]"),
("ContBind",&[225,3,3,],"cont.bind [3,3]"),
("Suspend",&[226,3,],"suspend [3]"),
("Resume",&[227,3,2,0,1,2,1,3,],"resume [3,[[0,1,2],[1,3]]]"),
("ResumeThrow",&[228,3,3,2,0,1,2,1,3,],"resume_throw [3,3,[[0,1,2],[1,3]]]"),
("ResumeThrowRef",&[229,3,2,0,1,2,1,3,],"resume_throw_ref [3,[[0,1,2],[1,3]]]"),
("Switch",&[230,3,3,],"switch [3,3]"),
("StructNew",&[251,0,3,],"struct.new [3]"),
("StructNewDefault",&[251,1,3,],"struct.new_default [3]"),
("StructGet",&[251,2,3,3,],"struct.get [3,3]"),
("StructGetS",&[251,3,3,3,],"struct.get_s [3,3]"),
("StructGetU",&[251,4,3,3,],"struct.get_u [3,3]"),
("StructSet",&[251,5,3,3,],"struct.set [3,3]"),
("ArrayNew",&[251,6,3,],"array.new [3]"),
("ArrayNewDefault",&[251,7,3,],"array.new_default [3]"),
("ArrayNewFixed",&[251,8,3,3,],"array.new_fixed [3,3]"),
("ArrayNewData",&[251,9,3,3,],"array.new_data [3,3]"),
("ArrayNewElem",&[251,10,3,3,],"array.new_elem [3,3]"),
("ArrayGet",&[251,11,3,],"array.get [3]"),
("ArrayGetS",&[251,12,3,],"array.get_s [3]"),
("ArrayGetU",&[251,13,3,],"array.get_u [3]"),
("ArraySet",&[251,14,3,],"array.set [3]"),
("ArrayLen",&[251,15,],"array.len"),
("ArrayFill",&[251,16,3,],"array.fill [3]"),
("ArrayCopy",&[251,17,3,3,],"array.copy [3,3]"),
("ArrayInitData",&[251,18,3,3,],"array.init_data [3,3]"),
("ArrayInitElem",&[251,19,3,3,],"array.init_elem [3,3]"),
("RefTestNonNull",&[251,20,112,],"RefTestNonNull [\"func\"]"),
("RefTestNullable",&[251,21,112,],"RefTestNullable [\"func\"]"),
("RefCastNonNull",&[251,22,112,],"RefCastNonNull [\"func\"]"),
("RefCastNullable",&[251,23,112,],"RefCastNullable [\"func\"]"),
("BrOnCast",&[251,24,3,5,110,107,],"br_on_cast [[3,5,\"any\",\"struct\"]]"),
("BrOnCastFail",&[251,25,3,5,110,107,],"br_on_cast_fail [[3,5,\"any\",\"struct\"]]"),
("AnyConvertExtern",&[251,26,],"any.convert_extern"),
("ExternConvertAny",&[251,27,],"extern.convert_any"),
("RefI31",&[251,28,],"ref.i31"),
("I31GetS",&[251,29,],"i31.get_s"),
("I31GetU",&[251,30,],"i31.get_u"),
("StructNewDesc",&[251,32,3,],"struct.new_desc [3]"),
("StructNewDefaultDesc",&[251,33,3,],"struct.new_default_desc [3]"),
("RefGetDesc",&[251,34,3,],"ref.get_desc [3]"),
("RefCastDescEqNonNull",&[251,35,112,],"RefCastDescEqNonNull [\"func\"]"),
("RefCastDescEqNullable",&[251,36,112,],"RefCastDescEqNullable [\"func\"]"),
("BrOnCastDescEq",&[251,37,3,5,110,107,],"br_on_cast_desc_eq [[3,5,\"any\",\"struct\"]]"),
("BrOnCastDescEqFail",&[251,38,3,5,110,107,],"br_on_cast_desc_eq_fail [[3,5,\"any\",\"struct\"]]"),
("I32TruncSatF32S",&[252,0,],"i32.trunc_sat_f32_s"),
("I32TruncSatF32U",&[252,1,],"i32.trunc_sat_f32_u"),
("I32TruncSatF64S",&[252,2,],"i32.trunc_sat_f64_s"),
("I32TruncSatF64U",&[252,3,],"i32.trunc_sat_f64_u"),
("I64TruncSatF32S",&[252,4,],"i64.trunc_sat_f32_s"),
("I64TruncSatF32U",&[252,5,],"i64.trunc_sat_f32_u"),
("I64TruncSatF64S",&[252,6,],"i64.trunc_sat_f64_s"),
("I64TruncSatF64U",&[252,7,],"i64.trunc_sat_f64_u"),
("MemoryInit",&[252,8,3,3,],"memory.init [3,3]"),
("DataDrop",&[252,9,3,],"data.drop [3]"),
("MemoryCopy",&[252,10,3,3,],"memory.copy [3,3]"),
("MemoryFill",&[252,11,3,],"memory.fill [3]"),
("TableInit",&[252,12,3,3,],"table.init [3,3]"),
("ElemDrop",&[252,13,3,],"elem.drop [3]"),
("TableCopy",&[252,14,3,3,],"table.copy [3,3]"),
("TableGrow",&[252,15,3,],"table.grow [3]"),
("TableSize",&[252,16,3,],"table.size [3]"),
("TableFill",&[252,17,3,],"table.fill [3]"),
("MemoryDiscard",&[252,18,3,],"memory.discard [3]"),
("I64Add128",&[252,19,],"i64.add128"),
("I64Sub128",&[252,20,],"i64.sub128"),
("I64MulWideS",&[252,21,],"i64.mul_wide_s"),
("I64MulWideU",&[252,22,],"i64.mul_wide_u"),
("V128Load",&[253,0,66,2,229,142,38,],"v128.load [[2,624485,2]]"),
("V128Load8x8S",&[253,1,66,2,229,142,38,],"v128.load8x8_s [[2,624485,2]]"),
("V128Load8x8U",&[253,2,66,2,229,142,38,],"v128.load8x8_u [[2,624485,2]]"),
("V128Load16x4S",&[253,3,66,2,229,142,38,],"v128.load16x4_s [[2,624485,2]]"),
("V128Load16x4U",&[253,4,66,2,229,142,38,],"v128.load16x4_u [[2,624485,2]]"),
("V128Load32x2S",&[253,5,66,2,229,142,38,],"v128.load32x2_s [[2,624485,2]]"),
("V128Load32x2U",&[253,6,66,2,229,142,38,],"v128.load32x2_u [[2,624485,2]]"),
("V128Load8Splat",&[253,7,66,2,229,142,38,],"v128.load8_splat [[2,624485,2]]"),
("V128Load16Splat",&[253,8,66,2,229,142,38,],"v128.load16_splat [[2,624485,2]]"),
("V128Load32Splat",&[253,9,66,2,229,142,38,],"v128.load32_splat [[2,624485,2]]"),
("V128Load64Splat",&[253,10,66,2,229,142,38,],"v128.load64_splat [[2,624485,2]]"),
("V128Store",&[253,11,66,2,229,142,38,],"v128.store [[2,624485,2]]"),
("V128Const",&[253,12,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,],"v128.const [[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15]]"),
("I8x16Shuffle",&[253,13,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,],"i8x16.shuffle [[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15]]"),
("I8x16Swizzle",&[253,14,],"i8x16.swizzle"),
("I8x16Splat",&[253,15,],"i8x16.splat"),
("I16x8Splat",&[253,16,],"i16x8.splat"),
("I32x4Splat",&[253,17,],"i32x4.splat"),
("I64x2Splat",&[253,18,],"i64x2.splat"),
("F32x4Splat",&[253,19,],"f32x4.splat"),
("F64x2Splat",&[253,20,],"f64x2.splat"),
("I8x16ExtractLaneS",&[253,21,1,],"i8x16.extract_lane_s [1]"),
("I8x16ExtractLaneU",&[253,22,1,],"i8x16.extract_lane_u [1]"),
("I8x16ReplaceLane",&[253,23,1,],"i8x16.replace_lane [1]"),
("I16x8ExtractLaneS",&[253,24,1,],"i16x8.extract_lane_s [1]"),
("I16x8ExtractLaneU",&[253,25,1,],"i16x8.extract_lane_u [1]"),
("I16x8ReplaceLane",&[253,26,1,],"i16x8.replace_lane [1]"),
("I32x4ExtractLane",&[253,27,1,],"i32x4.extract_lane [1]"),
("I32x4ReplaceLane",&[253,28,1,],"i32x4.replace_lane [1]"),
("I64x2ExtractLane",&[253,29,1,],"i64x2.extract_lane [1]"),
("I64x2ReplaceLane",&[253,30,1,],"i64x2.replace_lane [1]"),
("F32x4ExtractLane",&[253,31,1,],"f32x4.extract_lane [1]"),
("F32x4ReplaceLane",&[253,32,1,],"f32x4.replace_lane [1]"),
("F64x2ExtractLane",&[253,33,1,],"f64x2.extract_lane [1]"),
("F64x2ReplaceLane",&[253,34,1,],"f64x2.replace_lane [1]"),
("I8x16Eq",&[253,35,],"i8x16.eq"),
("I8x16Ne",&[253,36,],"i8x16.ne"),
("I8x16LtS",&[253,37,],"i8x16.lt_s"),
("I8x16LtU",&[253,38,],"i8x16.lt_u"),
("I8x16GtS",&[253,39,],"i8x16.gt_s"),
("I8x16GtU",&[253,40,],"i8x16.gt_u"),
("I8x16LeS",&[253,41,],"i8x16.le_s"),
("I8x16LeU",&[253,42,],"i8x16.le_u"),
("I8x16GeS",&[253,43,],"i8x16.ge_s"),
("I8x16GeU",&[253,44,],"i8x16.ge_u"),
("I16x8Eq",&[253,45,],"i16x8.eq"),
("I16x8Ne",&[253,46,],"i16x8.ne"),
("I16x8LtS",&[253,47,],"i16x8.lt_s"),
("I16x8LtU",&[253,48,],"i16x8.lt_u"),
("I16x8GtS",&[253,49,],"i16x8.gt_s"),
("I16x8GtU",&[253,50,],"i16x8.gt_u"),
("I16x8LeS",&[253,51,],"i16x8.le_s"),
("I16x8LeU",&[253,52,],"i16x8.le_u"),
("I16x8GeS",&[253,53,],"i16x8.ge_s"),
("I16x8GeU",&[253,54,],"i16x8.ge_u"),
("I32x4Eq",&[253,55,],"i32x4.eq"),
("I32x4Ne",&[253,56,],"i32x4.ne"),
("I32x4LtS",&[253,57,],"i32x4.lt_s"),
("I32x4LtU",&[253,58,],"i32x4.lt_u"),
("I32x4GtS",&[253,59,],"i32x4.gt_s"),
("I32x4GtU",&[253,60,],"i32x4.gt_u"),
("I32x4LeS",&[253,61,],"i32x4.le_s"),
("I32x4LeU",&[253,62,],"i32x4.le_u"),
("I32x4GeS",&[253,63,],"i32x4.ge_s"),
("I32x4GeU",&[253,64,],"i32x4.ge_u"),
("F32x4Eq",&[253,65,],"f32x4.eq"),
("F32x4Ne",&[253,66,],"f32x4.ne"),
("F32x4Lt",&[253,67,],"f32x4.lt"),
("F32x4Gt",&[253,68,],"f32x4.gt"),
("F32x4Le",&[253,69,],"f32x4.le"),
("F32x4Ge",&[253,70,],"f32x4.ge"),
("F64x2Eq",&[253,71,],"f64x2.eq"),
("F64x2Ne",&[253,72,],"f64x2.ne"),
("F64x2Lt",&[253,73,],"f64x2.lt"),
("F64x2Gt",&[253,74,],"f64x2.gt"),
("F64x2Le",&[253,75,],"f64x2.le"),
("F64x2Ge",&[253,76,],"f64x2.ge"),
("V128Not",&[253,77,],"v128.not"),
("V128And",&[253,78,],"v128.and"),
("V128AndNot",&[253,79,],"v128.andnot"),
("V128Or",&[253,80,],"v128.or"),
("V128Xor",&[253,81,],"v128.xor"),
("V128Bitselect",&[253,82,],"v128.bitselect"),
("V128AnyTrue",&[253,83,],"v128.any_true"),
("V128Load8Lane",&[253,84,66,2,229,142,38,1,],"v128.load8_lane [[2,624485,2],1]"),
("V128Load16Lane",&[253,85,66,2,229,142,38,1,],"v128.load16_lane [[2,624485,2],1]"),
("V128Load32Lane",&[253,86,66,2,229,142,38,1,],"v128.load32_lane [[2,624485,2],1]"),
("V128Load64Lane",&[253,87,66,2,229,142,38,1,],"v128.load64_lane [[2,624485,2],1]"),
("V128Store8Lane",&[253,88,66,2,229,142,38,1,],"v128.store8_lane [[2,624485,2],1]"),
("V128Store16Lane",&[253,89,66,2,229,142,38,1,],"v128.store16_lane [[2,624485,2],1]"),
("V128Store32Lane",&[253,90,66,2,229,142,38,1,],"v128.store32_lane [[2,624485,2],1]"),
("V128Store64Lane",&[253,91,66,2,229,142,38,1,],"v128.store64_lane [[2,624485,2],1]"),
("V128Load32Zero",&[253,92,66,2,229,142,38,],"v128.load32_zero [[2,624485,2]]"),
("V128Load64Zero",&[253,93,66,2,229,142,38,],"v128.load64_zero [[2,624485,2]]"),
("F32x4DemoteF64x2Zero",&[253,94,],"f32x4.demote_f64x2_zero"),
("F64x2PromoteLowF32x4",&[253,95,],"f64x2.promote_low_f32x4"),
("I8x16Abs",&[253,96,],"i8x16.abs"),
("I8x16Neg",&[253,97,],"i8x16.neg"),
("I8x16Popcnt",&[253,98,],"i8x16.popcnt"),
("I8x16AllTrue",&[253,99,],"i8x16.all_true"),
("I8x16Bitmask",&[253,100,],"i8x16.bitmask"),
("I8x16NarrowI16x8S",&[253,101,],"i8x16.narrow_i16x8_s"),
("I8x16NarrowI16x8U",&[253,102,],"i8x16.narrow_i16x8_u"),
("F32x4Ceil",&[253,103,],"f32x4.ceil"),
("F32x4Floor",&[253,104,],"f32x4.floor"),
("F32x4Trunc",&[253,105,],"f32x4.trunc"),
("F32x4Nearest",&[253,106,],"f32x4.nearest"),
("I8x16Shl",&[253,107,],"i8x16.shl"),
("I8x16ShrS",&[253,108,],"i8x16.shr_s"),
("I8x16ShrU",&[253,109,],"i8x16.shr_u"),
("I8x16Add",&[253,110,],"i8x16.add"),
("I8x16AddSatS",&[253,111,],"i8x16.add_sat_s"),
("I8x16AddSatU",&[253,112,],"i8x16.add_sat_u"),
("I8x16Sub",&[253,113,],"i8x16.sub"),
("I8x16SubSatS",&[253,114,],"i8x16.sub_sat_s"),
("I8x16SubSatU",&[253,115,],"i8x16.sub_sat_u"),
("F64x2Ceil",&[253,116,],"f64x2.ceil"),
("F64x2Floor",&[253,117,],"f64x2.floor"),
("I8x16MinS",&[253,118,],"i8x16.min_s"),
("I8x16MinU",&[253,119,],"i8x16.min_u"),
("I8x16MaxS",&[253,120,],"i8x16.max_s"),
("I8x16MaxU",&[253,121,],"i8x16.max_u"),
("F64x2Trunc",&[253,122,],"f64x2.trunc"),
("I8x16AvgrU",&[253,123,],"i8x16.avgr_u"),
("I16x8ExtAddPairwiseI8x16S",&[253,124,],"i16x8.extadd_pairwise_i8x16_s"),
("I16x8ExtAddPairwiseI8x16U",&[253,125,],"i16x8.extadd_pairwise_i8x16_u"),
("I32x4ExtAddPairwiseI16x8S",&[253,126,],"i32x4.extadd_pairwise_i16x8_s"),
("I32x4ExtAddPairwiseI16x8U",&[253,127,],"i32x4.extadd_pairwise_i16x8_u"),
("I16x8Abs",&[253,128,1,],"i16x8.abs"),
("I16x8Neg",&[253,129,1,],"i16x8.neg"),
("I16x8Q15MulrSatS",&[253,130,1,],"i16x8.q15mulr_sat_s"),
("I16x8AllTrue",&[253,131,1,],"i16x8.all_true"),
("I16x8Bitmask",&[253,132,1,],"i16x8.bitmask"),
("I16x8NarrowI32x4S",&[253,133,1,],"i16x8.narrow_i32x4_s"),
("I16x8NarrowI32x4U",&[253,134,1,],"i16x8.narrow_i32x4_u"),
("I16x8ExtendLowI8x16S",&[253,135,1,],"i16x8.extend_low_i8x16_s"),
("I16x8ExtendHighI8x16S",&[253,136,1,],"i16x8.extend_high_i8x16_s"),
("I16x8ExtendLowI8x16U",&[253,137,1,],"i16x8.extend_low_i8x16_u"),
("I16x8ExtendHighI8x16U",&[253,138,1,],"i16x8.extend_high_i8x16_u"),
("I16x8Shl",&[253,139,1,],"i16x8.shl"),
("I16x8ShrS",&[253,140,1,],"i16x8.shr_s"),
("I16x8ShrU",&[253,141,1,],"i16x8.shr_u"),
("I16x8Add",&[253,142,1,],"i16x8.add"),
("I16x8AddSatS",&[253,143,1,],"i16x8.add_sat_s"),
("I16x8AddSatU",&[253,144,1,],"i16x8.add_sat_u"),
("I16x8Sub",&[253,145,1,],"i16x8.sub"),
("I16x8SubSatS",&[253,146,1,],"i16x8.sub_sat_s"),
("I16x8SubSatU",&[253,147,1,],"i16x8.sub_sat_u"),
("F64x2Nearest",&[253,148,1,],"f64x2.nearest"),
("I16x8Mul",&[253,149,1,],"i16x8.mul"),
("I16x8MinS",&[253,150,1,],"i16x8.min_s"),
("I16x8MinU",&[253,151,1,],"i16x8.min_u"),
("I16x8MaxS",&[253,152,1,],"i16x8.max_s"),
("I16x8MaxU",&[253,153,1,],"i16x8.max_u"),
("I16x8AvgrU",&[253,155,1,],"i16x8.avgr_u"),
("I16x8ExtMulLowI8x16S",&[253,156,1,],"i16x8.extmul_low_i8x16_s"),
("I16x8ExtMulHighI8x16S",&[253,157,1,],"i16x8.extmul_high_i8x16_s"),
("I16x8ExtMulLowI8x16U",&[253,158,1,],"i16x8.extmul_low_i8x16_u"),
("I16x8ExtMulHighI8x16U",&[253,159,1,],"i16x8.extmul_high_i8x16_u"),
("I32x4Abs",&[253,160,1,],"i32x4.abs"),
("I32x4Neg",&[253,161,1,],"i32x4.neg"),
("I32x4AllTrue",&[253,163,1,],"i32x4.all_true"),
("I32x4Bitmask",&[253,164,1,],"i32x4.bitmask"),
("I32x4ExtendLowI16x8S",&[253,167,1,],"i32x4.extend_low_i16x8_s"),
("I32x4ExtendHighI16x8S",&[253,168,1,],"i32x4.extend_high_i16x8_s"),
("I32x4ExtendLowI16x8U",&[253,169,1,],"i32x4.extend_low_i16x8_u"),
("I32x4ExtendHighI16x8U",&[253,170,1,],"i32x4.extend_high_i16x8_u"),
("I32x4Shl",&[253,171,1,],"i32x4.shl"),
("I32x4ShrS",&[253,172,1,],"i32x4.shr_s"),
("I32x4ShrU",&[253,173,1,],"i32x4.shr_u"),
("I32x4Add",&[253,174,1,],"i32x4.add"),
("I32x4Sub",&[253,177,1,],"i32x4.sub"),
("I32x4Mul",&[253,181,1,],"i32x4.mul"),
("I32x4MinS",&[253,182,1,],"i32x4.min_s"),
("I32x4MinU",&[253,183,1,],"i32x4.min_u"),
("I32x4MaxS",&[253,184,1,],"i32x4.max_s"),
("I32x4MaxU",&[253,185,1,],"i32x4.max_u"),
("I32x4DotI16x8S",&[253,186,1,],"i32x4.dot_i16x8_s"),
("I32x4ExtMulLowI16x8S",&[253,188,1,],"i32x4.extmul_low_i16x8_s"),
("I32x4ExtMulHighI16x8S",&[253,189,1,],"i32x4.extmul_high_i16x8_s"),
("I32x4ExtMulLowI16x8U",&[253,190,1,],"i32x4.extmul_low_i16x8_u"),
("I32x4ExtMulHighI16x8U",&[253,191,1,],"i32x4.extmul_high_i16x8_u"),
("I64x2Abs",&[253,192,1,],"i64x2.abs"),
("I64x2Neg",&[253,193,1,],"i64x2.neg"),
("I64x2AllTrue",&[253,195,1,],"i64x2.all_true"),
("I64x2Bitmask",&[253,196,1,],"i64x2.bitmask"),
("I64x2ExtendLowI32x4S",&[253,199,1,],"i64x2.extend_low_i32x4_s"),
("I64x2ExtendHighI32x4S",&[253,200,1,],"i64x2.extend_high_i32x4_s"),
("I64x2ExtendLowI32x4U",&[253,201,1,],"i64x2.extend_low_i32x4_u"),
("I64x2ExtendHighI32x4U",&[253,202,1,],"i64x2.extend_high_i32x4_u"),
("I64x2Shl",&[253,203,1,],"i64x2.shl"),
("I64x2ShrS",&[253,204,1,],"i64x2.shr_s"),
("I64x2ShrU",&[253,205,1,],"i64x2.shr_u"),
("I64x2Add",&[253,206,1,],"i64x2.add"),
("I64x2Sub",&[253,209,1,],"i64x2.sub"),
("I64x2Mul",&[253,213,1,],"i64x2.mul"),
("I64x2Eq",&[253,214,1,],"i64x2.eq"),
("I64x2Ne",&[253,215,1,],"i64x2.ne"),
("I64x2LtS",&[253,216,1,],"i64x2.lt_s"),
("I64x2GtS",&[253,217,1,],"i64x2.gt_s"),
("I64x2LeS",&[253,218,1,],"i64x2.le_s"),
("I64x2GeS",&[253,219,1,],"i64x2.ge_s"),
("I64x2ExtMulLowI32x4S",&[253,220,1,],"i64x2.extmul_low_i32x4_s"),
("I64x2ExtMulHighI32x4S",&[253,221,1,],"i64x2.extmul_high_i32x4_s"),
("I64x2ExtMulLowI32x4U",&[253,222,1,],"i64x2.extmul_low_i32x4_u"),
("I64x2ExtMulHighI32x4U",&[253,223,1,],"i64x2.extmul_high_i32x4_u"),
("F32x4Abs",&[253,224,1,],"f32x4.abs"),
("F32x4Neg",&[253,225,1,],"f32x4.neg"),
("F32x4Sqrt",&[253,227,1,],"f32x4.sqrt"),
("F32x4Add",&[253,228,1,],"f32x4.add"),
("F32x4Sub",&[253,229,1,],"f32x4.sub"),
("F32x4Mul",&[253,230,1,],"f32x4.mul"),
("F32x4Div",&[253,231,1,],"f32x4.div"),
("F32x4Min",&[253,232,1,],"f32x4.min"),
("F32x4Max",&[253,233,1,],"f32x4.max"),
("F32x4PMin",&[253,234,1,],"f32x4.pmin"),
("F32x4PMax",&[253,235,1,],"f32x4.pmax"),
("F64x2Abs",&[253,236,1,],"f64x2.abs"),
("F64x2Neg",&[253,237,1,],"f64x2.neg"),
("F64x2Sqrt",&[253,239,1,],"f64x2.sqrt"),
("F64x2Add",&[253,240,1,],"f64x2.add"),
("F64x2Sub",&[253,241,1,],"f64x2.sub"),
("F64x2Mul",&[253,242,1,],"f64x2.mul"),
("F64x2Div",&[253,243,1,],"f64x2.div"),
("F64x2Min",&[253,244,1,],"f64x2.min"),
("F64x2Max",&[253,245,1,],"f64x2.max"),
("F64x2PMin",&[253,246,1,],"f64x2.pmin"),
("F64x2PMax",&[253,247,1,],"f64x2.pmax"),
("I32x4TruncSatF32x4S",&[253,248,1,],"i32x4.trunc_sat_f32x4_s"),
("I32x4TruncSatF32x4U",&[253,249,1,],"i32x4.trunc_sat_f32x4_u"),
("F32x4ConvertI32x4S",&[253,250,1,],"f32x4.convert_i32x4_s"),
("F32x4ConvertI32x4U",&[253,251,1,],"f32x4.convert_i32x4_u"),
("I32x4TruncSatF64x2SZero",&[253,252,1,],"i32x4.trunc_sat_f64x2_s_zero"),
("I32x4TruncSatF64x2UZero",&[253,253,1,],"i32x4.trunc_sat_f64x2_u_zero"),
("F64x2ConvertLowI32x4S",&[253,254,1,],"f64x2.convert_low_i32x4_s"),
("F64x2ConvertLowI32x4U",&[253,255,1,],"f64x2.convert_low_i32x4_u"),
("I8x16RelaxedSwizzle",&[253,128,2,],"i8x16.relaxed_swizzle"),
("I32x4RelaxedTruncF32x4S",&[253,129,2,],"i32x4.relaxed_trunc_f32x4_s"),
("I32x4RelaxedTruncF32x4U",&[253,130,2,],"i32x4.relaxed_trunc_f32x4_u"),
("I32x4RelaxedTruncF64x2SZero",&[253,131,2,],"i32x4.relaxed_trunc_f64x2_s_zero"),
("I32x4RelaxedTruncF64x2UZero",&[253,132,2,],"i32x4.relaxed_trunc_f64x2_u_zero"),
("F32x4RelaxedMadd",&[253,133,2,],"f32x4.relaxed_madd"),
("F32x4RelaxedNmadd",&[253,134,2,],"f32x4.relaxed_nmadd"),
("F64x2RelaxedMadd",&[253,135,2,],"f64x2.relaxed_madd"),
("F64x2RelaxedNmadd",&[253,136,2,],"f64x2.relaxed_nmadd"),
("I8x16RelaxedLaneselect",&[253,137,2,],"i8x16.relaxed_laneselect"),
("I16x8RelaxedLaneselect",&[253,138,2,],"i16x8.relaxed_laneselect"),
("I32x4RelaxedLaneselect",&[253,139,2,],"i32x4.relaxed_laneselect"),
("I64x2RelaxedLaneselect",&[253,140,2,],"i64x2.relaxed_laneselect"),
("F32x4RelaxedMin",&[253,141,2,],"f32x4.relaxed_min"),
("F32x4RelaxedMax",&[253,142,2,],"f32x4.relaxed_max"),
("F64x2RelaxedMin",&[253,143,2,],"f64x2.relaxed_min"),
("F64x2RelaxedMax",&[253,144,2,],"f64x2.relaxed_max"),
("I16x8RelaxedQ15mulrS",&[253,145,2,],"i16x8.relaxed_q15mulr_s"),
("I16x8RelaxedDotI8x16I7x16S",&[253,146,2,],"i16x8.relaxed_dot_i8x16_i7x16_s"),
("I32x4RelaxedDotI8x16I7x16AddS",&[253,147,2,],"i32x4.relaxed_dot_i8x16_i7x16_add_s"),
("MemoryAtomicNotify",&[254,0,66,2,229,142,38,],"memory.atomic.notify [[2,624485,2]]"),
("MemoryAtomicWait32",&[254,1,66,2,229,142,38,],"memory.atomic.wait32 [[2,624485,2]]"),
("MemoryAtomicWait64",&[254,2,66,2,229,142,38,],"memory.atomic.wait64 [[2,624485,2]]"),
("AtomicFence",&[254,3,0,],"atomic.fence [0]"),
("I32AtomicLoad",&[254,16,66,2,229,142,38,],"i32.atomic.load [[2,624485,2]]"),
("I64AtomicLoad",&[254,17,66,2,229,142,38,],"i64.atomic.load [[2,624485,2]]"),
("I32AtomicLoad8U",&[254,18,66,2,229,142,38,],"i32.atomic.load8_u [[2,624485,2]]"),
("I32AtomicLoad16U",&[254,19,66,2,229,142,38,],"i32.atomic.load16_u [[2,624485,2]]"),
("I64AtomicLoad8U",&[254,20,66,2,229,142,38,],"i64.atomic.load8_u [[2,624485,2]]"),
("I64AtomicLoad16U",&[254,21,66,2,229,142,38,],"i64.atomic.load16_u [[2,624485,2]]"),
("I64AtomicLoad32U",&[254,22,66,2,229,142,38,],"i64.atomic.load32_u [[2,624485,2]]"),
("I32AtomicStore",&[254,23,66,2,229,142,38,],"i32.atomic.store [[2,624485,2]]"),
("I64AtomicStore",&[254,24,66,2,229,142,38,],"i64.atomic.store [[2,624485,2]]"),
("I32AtomicStore8",&[254,25,66,2,229,142,38,],"i32.atomic.store8 [[2,624485,2]]"),
("I32AtomicStore16",&[254,26,66,2,229,142,38,],"i32.atomic.store16 [[2,624485,2]]"),
("I64AtomicStore8",&[254,27,66,2,229,142,38,],"i64.atomic.store8 [[2,624485,2]]"),
("I64AtomicStore16",&[254,28,66,2,229,142,38,],"i64.atomic.store16 [[2,624485,2]]"),
("I64AtomicStore32",&[254,29,66,2,229,142,38,],"i64.atomic.store32 [[2,624485,2]]"),
("I32AtomicRmwAdd",&[254,30,66,2,229,142,38,],"i32.atomic.rmw.add [[2,624485,2]]"),
("I64AtomicRmwAdd",&[254,31,66,2,229,142,38,],"i64.atomic.rmw.add [[2,624485,2]]"),
("I32AtomicRmw8AddU",&[254,32,66,2,229,142,38,],"i32.atomic.rmw8.add_u [[2,624485,2]]"),
("I32AtomicRmw16AddU",&[254,33,66,2,229,142,38,],"i32.atomic.rmw16.add_u [[2,624485,2]]"),
("I64AtomicRmw8AddU",&[254,34,66,2,229,142,38,],"i64.atomic.rmw8.add_u [[2,624485,2]]"),
("I64AtomicRmw16AddU",&[254,35,66,2,229,142,38,],"i64.atomic.rmw16.add_u [[2,624485,2]]"),
("I64AtomicRmw32AddU",&[254,36,66,2,229,142,38,],"i64.atomic.rmw32.add_u [[2,624485,2]]"),
("I32AtomicRmwSub",&[254,37,66,2,229,142,38,],"i32.atomic.rmw.sub [[2,624485,2]]"),
("I64AtomicRmwSub",&[254,38,66,2,229,142,38,],"i64.atomic.rmw.sub [[2,624485,2]]"),
("I32AtomicRmw8SubU",&[254,39,66,2,229,142,38,],"i32.atomic.rmw8.sub_u [[2,624485,2]]"),
("I32AtomicRmw16SubU",&[254,40,66,2,229,142,38,],"i32.atomic.rmw16.sub_u [[2,624485,2]]"),
("I64AtomicRmw8SubU",&[254,41,66,2,229,142,38,],"i64.atomic.rmw8.sub_u [[2,624485,2]]"),
("I64AtomicRmw16SubU",&[254,42,66,2,229,142,38,],"i64.atomic.rmw16.sub_u [[2,624485,2]]"),
("I64AtomicRmw32SubU",&[254,43,66,2,229,142,38,],"i64.atomic.rmw32.sub_u [[2,624485,2]]"),
("I32AtomicRmwAnd",&[254,44,66,2,229,142,38,],"i32.atomic.rmw.and [[2,624485,2]]"),
("I64AtomicRmwAnd",&[254,45,66,2,229,142,38,],"i64.atomic.rmw.and [[2,624485,2]]"),
("I32AtomicRmw8AndU",&[254,46,66,2,229,142,38,],"i32.atomic.rmw8.and_u [[2,624485,2]]"),
("I32AtomicRmw16AndU",&[254,47,66,2,229,142,38,],"i32.atomic.rmw16.and_u [[2,624485,2]]"),
("I64AtomicRmw8AndU",&[254,48,66,2,229,142,38,],"i64.atomic.rmw8.and_u [[2,624485,2]]"),
("I64AtomicRmw16AndU",&[254,49,66,2,229,142,38,],"i64.atomic.rmw16.and_u [[2,624485,2]]"),
("I64AtomicRmw32AndU",&[254,50,66,2,229,142,38,],"i64.atomic.rmw32.and_u [[2,624485,2]]"),
("I32AtomicRmwOr",&[254,51,66,2,229,142,38,],"i32.atomic.rmw.or [[2,624485,2]]"),
("I64AtomicRmwOr",&[254,52,66,2,229,142,38,],"i64.atomic.rmw.or [[2,624485,2]]"),
("I32AtomicRmw8OrU",&[254,53,66,2,229,142,38,],"i32.atomic.rmw8.or_u [[2,624485,2]]"),
("I32AtomicRmw16OrU",&[254,54,66,2,229,142,38,],"i32.atomic.rmw16.or_u [[2,624485,2]]"),
("I64AtomicRmw8OrU",&[254,55,66,2,229,142,38,],"i64.atomic.rmw8.or_u [[2,624485,2]]"),
("I64AtomicRmw16OrU",&[254,56,66,2,229,142,38,],"i64.atomic.rmw16.or_u [[2,624485,2]]"),
("I64AtomicRmw32OrU",&[254,57,66,2,229,142,38,],"i64.atomic.rmw32.or_u [[2,624485,2]]"),
("I32AtomicRmwXor",&[254,58,66,2,229,142,38,],"i32.atomic.rmw.xor [[2,624485,2]]"),
("I64AtomicRmwXor",&[254,59,66,2,229,142,38,],"i64.atomic.rmw.xor [[2,624485,2]]"),
("I32AtomicRmw8XorU",&[254,60,66,2,229,142,38,],"i32.atomic.rmw8.xor_u [[2,624485,2]]"),
("I32AtomicRmw16XorU",&[254,61,66,2,229,142,38,],"i32.atomic.rmw16.xor_u [[2,624485,2]]"),
("I64AtomicRmw8XorU",&[254,62,66,2,229,142,38,],"i64.atomic.rmw8.xor_u [[2,624485,2]]"),
("I64AtomicRmw16XorU",&[254,63,66,2,229,142,38,],"i64.atomic.rmw16.xor_u [[2,624485,2]]"),
("I64AtomicRmw32XorU",&[254,64,66,2,229,142,38,],"i64.atomic.rmw32.xor_u [[2,624485,2]]"),
("I32AtomicRmwXchg",&[254,65,66,2,229,142,38,],"i32.atomic.rmw.xchg [[2,624485,2]]"),
("I64AtomicRmwXchg",&[254,66,66,2,229,142,38,],"i64.atomic.rmw.xchg [[2,624485,2]]"),
("I32AtomicRmw8XchgU",&[254,67,66,2,229,142,38,],"i32.atomic.rmw8.xchg_u [[2,624485,2]]"),
("I32AtomicRmw16XchgU",&[254,68,66,2,229,142,38,],"i32.atomic.rmw16.xchg_u [[2,624485,2]]"),
("I64AtomicRmw8XchgU",&[254,69,66,2,229,142,38,],"i64.atomic.rmw8.xchg_u [[2,624485,2]]"),
("I64AtomicRmw16XchgU",&[254,70,66,2,229,142,38,],"i64.atomic.rmw16.xchg_u [[2,624485,2]]"),
("I64AtomicRmw32XchgU",&[254,71,66,2,229,142,38,],"i64.atomic.rmw32.xchg_u [[2,624485,2]]"),
("I32AtomicRmwCmpxchg",&[254,72,66,2,229,142,38,],"i32.atomic.rmw.cmpxchg [[2,624485,2]]"),
("I64AtomicRmwCmpxchg",&[254,73,66,2,229,142,38,],"i64.atomic.rmw.cmpxchg [[2,624485,2]]"),
("I32AtomicRmw8CmpxchgU",&[254,74,66,2,229,142,38,],"i32.atomic.rmw8.cmpxchg_u [[2,624485,2]]"),
("I32AtomicRmw16CmpxchgU",&[254,75,66,2,229,142,38,],"i32.atomic.rmw16.cmpxchg_u [[2,624485,2]]"),
("I64AtomicRmw8CmpxchgU",&[254,76,66,2,229,142,38,],"i64.atomic.rmw8.cmpxchg_u [[2,624485,2]]"),
("I64AtomicRmw16CmpxchgU",&[254,77,66,2,229,142,38,],"i64.atomic.rmw16.cmpxchg_u [[2,624485,2]]"),
("I64AtomicRmw32CmpxchgU",&[254,78,66,2,229,142,38,],"i64.atomic.rmw32.cmpxchg_u [[2,624485,2]]"),
("GlobalAtomicGet",&[254,79,1,3,],"global.atomic.get [1,3]"),
("GlobalAtomicSet",&[254,80,1,3,],"global.atomic.set [1,3]"),
("GlobalAtomicRmwAdd",&[254,81,1,3,],"global.atomic.rmw.add [1,3]"),
("GlobalAtomicRmwSub",&[254,82,1,3,],"global.atomic.rmw.sub [1,3]"),
("GlobalAtomicRmwAnd",&[254,83,1,3,],"global.atomic.rmw.and [1,3]"),
("GlobalAtomicRmwOr",&[254,84,1,3,],"global.atomic.rmw.or [1,3]"),
("GlobalAtomicRmwXor",&[254,85,1,3,],"global.atomic.rmw.xor [1,3]"),
("GlobalAtomicRmwXchg",&[254,86,1,3,],"global.atomic.rmw.xchg [1,3]"),
("GlobalAtomicRmwCmpxchg",&[254,87,1,3,],"global.atomic.rmw.cmpxchg [1,3]"),
("TableAtomicGet",&[254,88,1,3,],"table.atomic.get [1,3]"),
("TableAtomicSet",&[254,89,1,3,],"table.atomic.set [1,3]"),
("TableAtomicRmwXchg",&[254,90,1,3,],"table.atomic.rmw.xchg [1,3]"),
("TableAtomicRmwCmpxchg",&[254,91,1,3,],"table.atomic.rmw.cmpxchg [1,3]"),
("StructAtomicGet",&[254,92,1,3,3,],"struct.atomic.get [1,3,3]"),
("StructAtomicGetS",&[254,93,1,3,3,],"struct.atomic.get_s [1,3,3]"),
("StructAtomicGetU",&[254,94,1,3,3,],"struct.atomic.get_u [1,3,3]"),
("StructAtomicSet",&[254,95,1,3,3,],"struct.atomic.set [1,3,3]"),
("StructAtomicRmwAdd",&[254,96,1,3,3,],"struct.atomic.rmw.add [1,3,3]"),
("StructAtomicRmwSub",&[254,97,1,3,3,],"struct.atomic.rmw.sub [1,3,3]"),
("StructAtomicRmwAnd",&[254,98,1,3,3,],"struct.atomic.rmw.and [1,3,3]"),
("StructAtomicRmwOr",&[254,99,1,3,3,],"struct.atomic.rmw.or [1,3,3]"),
("StructAtomicRmwXor",&[254,100,1,3,3,],"struct.atomic.rmw.xor [1,3,3]"),
("StructAtomicRmwXchg",&[254,101,1,3,3,],"struct.atomic.rmw.xchg [1,3,3]"),
("StructAtomicRmwCmpxchg",&[254,102,1,3,3,],"struct.atomic.rmw.cmpxchg [1,3,3]"),
("ArrayAtomicGet",&[254,103,1,3,],"array.atomic.get [1,3]"),
("ArrayAtomicGetS",&[254,104,1,3,],"array.atomic.get_s [1,3]"),
("ArrayAtomicGetU",&[254,105,1,3,],"array.atomic.get_u [1,3]"),
("ArrayAtomicSet",&[254,106,1,3,],"array.atomic.set [1,3]"),
("ArrayAtomicRmwAdd",&[254,107,1,3,],"array.atomic.rmw.add [1,3]"),
("ArrayAtomicRmwSub",&[254,108,1,3,],"array.atomic.rmw.sub [1,3]"),
("ArrayAtomicRmwAnd",&[254,109,1,3,],"array.atomic.rmw.and [1,3]"),
("ArrayAtomicRmwOr",&[254,110,1,3,],"array.atomic.rmw.or [1,3]"),
("ArrayAtomicRmwXor",&[254,111,1,3,],"array.atomic.rmw.xor [1,3]"),
("ArrayAtomicRmwXchg",&[254,112,1,3,],"array.atomic.rmw.xchg [1,3]"),
("ArrayAtomicRmwCmpxchg",&[254,113,1,3,],"array.atomic.rmw.cmpxchg [1,3]"),
("RefI31Shared",&[254,114,],"ref.i31_shared"),
];for &(id,bytes,text)in cases{let i=decode(bytes).unwrap();assert_eq!(i.opcode.id,id);assert_eq!(i.length,bytes.len());assert_eq!(encode(i.opcode.id,&i.operands).unwrap(),bytes);let a=i.describe();assert_eq!(a.text,i.to_string());assert_eq!(a.operands.len(),i.operands.len());for span in &a.operands{assert!(!a.text[span.start..span.end].is_empty());}let mut template=InstructionTemplate::new(i.opcode.id).unwrap();assert_eq!(template.holes().len(),i.opcode.fields.len());assert!(template.could_match(bytes));assert!(template.match_instruction(bytes).is_some());for(field,value)in i.opcode.fields.iter().zip(&i.operands){template.set(field.name,value.clone()).unwrap();}assert!(template.match_instruction(bytes).is_some());assert!(template.holes().is_empty());assert_eq!(template.encode().unwrap(),bytes);assert_eq!(assemble(text).unwrap(),bytes);assert_eq!(assemble(&i.to_string()).unwrap(),bytes);assert_eq!(assemble(&i.format_wat()).unwrap(),bytes);for n in 0..bytes.len(){assert!(decode(&bytes[..n]).is_err());}}
}
#[test] fn template_and_malformed(){let mut t=InstructionTemplate::new("I32Const").unwrap();assert!(t.encode().is_err());t.set("value",Value::I(-1)).unwrap();assert_eq!(t.encode().unwrap(),[0x41,0x7f]);assert!(t.match_instruction(&[0x41,0]).is_none());let mut call=InstructionTemplate::new("Call").unwrap();call.set("function_index",Value::I(1)).unwrap();assert!(call.match_instruction(&[0x10,1]).is_some());assert!(decode(&[0x41,0x80,0x80,0x80,0x80,0x08]).is_err());}
}
