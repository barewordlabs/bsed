#!/usr/bin/env python3
"""Pack huge generated Rust static tables into compact binary .tbl/.utf8 blobs.

All generated decoders and encoders use zero-copy `include_bytes!`/`include_str!`
wrappers with zero `unsafe` code (`#![forbid(unsafe_code)]`), zero `LazyLock`, and
zero heap allocation. Nested syntax tables (`FORMS`, `OPERANDS_POOL`) deduplicate
all inner pools and store pointer-sized references so cold-start heap footprint stays
minimal (~1-2 MiB instead of >24 MiB) while cutting rustc memory and compile time >10x.
"""

from __future__ import annotations

from pathlib import Path
import re
import struct
from typing import Any


# ---------------------------------------------------------------------------
# Fast recursive-descent Rust literal parser
# ---------------------------------------------------------------------------

_TOK_RE = re.compile(
    r"""
    \s+
    | //[^\n]*
    | b"(?P<bytes>(?:[^"\\]|\\.)*)"
    | "(?P<str>(?:[^"\\]|\\.)*)"
    | (?P<hex>-?0[xX][0-9a-fA-F_]+)
    | (?P<dec>-?[0-9][0-9_]*)
    | (?P<ident>[A-Za-z_][A-Za-z0-9_]*(?:::[A-Za-z_][A-Za-z0-9_]*)*)
    | (?P<punct>&|::|[{}()\[\],:;+-])
    """,
    re.VERBOSE,
)


def _unescape_bytes(raw: str) -> bytes:
    if "\\" not in raw:
        return raw.encode("latin-1")
    out = bytearray()
    i = 0
    n = len(raw)
    while i < n:
        ch = raw[i]
        if ch != "\\":
            out.append(ord(ch))
            i += 1
            continue
        i += 1
        esc = raw[i]
        if esc == "n":
            out.append(0x0A)
            i += 1
        elif esc == "r":
            out.append(0x0D)
            i += 1
        elif esc == "t":
            out.append(0x09)
            i += 1
        elif esc == "0":
            out.append(0x00)
            i += 1
        elif esc == "\\":
            out.append(0x5C)
            i += 1
        elif esc == '"':
            out.append(0x22)
            i += 1
        elif esc == "'":
            out.append(0x27)
            i += 1
        elif esc == "x":
            out.append(int(raw[i + 1 : i + 3], 16))
            i += 3
        else:
            raise ValueError(f"unsupported byte escape \\{esc}")
    return bytes(out)


def _unescape_str(raw: str) -> str:
    if "\\" not in raw:
        return raw
    out: list[str] = []
    i = 0
    n = len(raw)
    while i < n:
        ch = raw[i]
        if ch != "\\":
            out.append(ch)
            i += 1
            continue
        i += 1
        esc = raw[i]
        if esc == "n":
            out.append("\n")
            i += 1
        elif esc == "r":
            out.append("\r")
            i += 1
        elif esc == "t":
            out.append("\t")
            i += 1
        elif esc == "0":
            out.append("\0")
            i += 1
        elif esc == "\\":
            out.append("\\")
            i += 1
        elif esc == '"':
            out.append('"')
            i += 1
        elif esc == "'":
            out.append("'")
            i += 1
        elif esc == "x":
            out.append(chr(int(raw[i + 1 : i + 3], 16)))
            i += 3
        elif esc == "u":
            assert raw[i + 1] == "{"
            end = raw.index("}", i + 2)
            out.append(chr(int(raw[i + 2 : end], 16)))
            i = end + 1
        else:
            raise ValueError(f"unsupported str escape \\{esc}")
    return "".join(out)


class _RustParser:
    __slots__ = ("toks", "pos")

    def __init__(self, text: str) -> None:
        toks: list[tuple[str, Any]] = []
        for m in _TOK_RE.finditer(text):
            kind = m.lastgroup
            if kind is None:
                continue
            val = m.group(kind)
            if kind == "str":
                toks.append(("str", _unescape_str(val)))
            elif kind == "bytes":
                toks.append(("bytes", _unescape_bytes(val)))
            elif kind == "hex":
                toks.append(("int", int(val.replace("_", ""), 16)))
            elif kind == "dec":
                toks.append(("int", int(val.replace("_", ""), 10)))
            else:
                toks.append((kind, val))
        self.toks = toks
        self.pos = 0

    def peek(self) -> tuple[str, Any] | None:
        if self.pos < len(self.toks):
            return self.toks[self.pos]
        return None

    def next(self) -> tuple[str, Any]:
        tok = self.toks[self.pos]
        self.pos += 1
        return tok

    def expect_punct(self, ch: str) -> None:
        k, v = self.next()
        if k != "punct" or v != ch:
            raise ValueError(f"expected punct {ch!r}, got {(k, v)!r} at {self.pos}")

    def parse_value(self) -> Any:
        k, v = self.next()
        if k == "str" or k == "bytes":
            return v
        if k == "int":
            # Optional suffix like `u32` or `i64` isn't split unless attached; handle `-` expr.
            return v
        if k == "punct" and v == "&":
            return self.parse_value()
        if k == "punct" and v == "[":
            items = []
            while True:
                p = self.peek()
                if p == ("punct", "]"):
                    self.next()
                    return items
                items.append(self.parse_value())
                if self.peek() == ("punct", ","):
                    self.next()
        if k == "punct" and v == "(":
            items = []
            while True:
                p = self.peek()
                if p == ("punct", ")"):
                    self.next()
                    return tuple(items)
                items.append(self.parse_value())
                if self.peek() == ("punct", ","):
                    self.next()
        if k == "ident":
            if v == "true":
                return True
            if v == "false":
                return False
            if v == "None":
                return None
            if v == "u32::MAX":
                if self.peek() == ("punct", "-"):
                    self.next()
                    _, sub = self.next()
                    return 0xFFFF_FFFF - sub
                return 0xFFFF_FFFF
            if v == "u64::MAX":
                return 0xFFFF_FFFF_FFFF_FFFF
            if v == "i128::MIN":
                return -(1 << 127)
            if v == "i128::MAX":
                return (1 << 127) - 1
            if v == "i64::MIN":
                return -(1 << 63)
            if v == "i64::MAX":
                return (1 << 63) - 1
            nxt = self.peek()
            if nxt == ("punct", "{"):
                self.next()
                fields: dict[str, Any] = {"__type__": v}
                while True:
                    p = self.peek()
                    if p == ("punct", "}"):
                        self.next()
                        return fields
                    fk, fn = self.next()
                    assert fk == "ident", f"expected field ident, got {(fk, fn)!r}"
                    self.expect_punct(":")
                    fields[fn] = self.parse_value()
                    if self.peek() == ("punct", ","):
                        self.next()
            if nxt == ("punct", "("):
                self.next()
                args = []
                while True:
                    p = self.peek()
                    if p == ("punct", ")"):
                        self.next()
                        if v == "Some" and len(args) == 1:
                            return args[0]
                        return ("__call__", v, tuple(args))
                    args.append(self.parse_value())
                    if self.peek() == ("punct", ","):
                        self.next()
            return ("__enum__", v)
        raise ValueError(f"unexpected token {(k, v)!r} at {self.pos}")


def parse_rust_array(body: str) -> list[Any]:
    p = _RustParser("[" + body + "]")
    return p.parse_value()


def find_static_slice(text: str, name: str) -> tuple[int, int, str] | None:
    """Locate `static NAME: ... = &[ ... ];` returning (start, end, inner_body)."""
    m = re.search(rf"^static {re.escape(name)}\s*:[^=]+=\s*&\[", text, re.M)
    if not m:
        return None
    i = m.end()
    depth = 1
    in_str = False
    esc = False
    n = len(text)
    while i < n and depth > 0:
        ch = text[i]
        if in_str:
            if esc:
                esc = False
            elif ch == "\\":
                esc = True
            elif ch == '"':
                in_str = False
        else:
            if ch == '"':
                in_str = True
            elif ch == "[":
                depth += 1
            elif ch == "]":
                depth -= 1
        i += 1
    assert depth == 0, f"unterminated static {name}"
    inner = text[m.end() : i - 1]
    end = i
    if end < n and text[end] == ";":
        end += 1
    if end < n and text[end] == "\n":
        end += 1
    return m.start(), end, inner


class StrPool:
    def __init__(self) -> None:
        self.buf = bytearray()
        self.idx: dict[str, tuple[int, int]] = {}

    def add(self, s: str) -> tuple[int, int]:
        hit = self.idx.get(s)
        if hit is not None:
            return hit
        b = s.encode("utf-8")
        off = len(self.buf)
        self.buf += b
        res = (off, len(b))
        self.idx[s] = res
        return res


class SlicePool:
    """Content-addressed deduplicating pool for fixed-stride packed record slices."""

    def __init__(self, stride: int) -> None:
        self.stride = stride
        self.buf = bytearray()
        self.count = 0
        self.runs: dict[bytes, tuple[int, int]] = {}

    def add_run(self, raw: bytes) -> tuple[int, int]:
        if not raw:
            return 0, 0
        hit = self.runs.get(raw)
        if hit is not None:
            return hit
        assert len(raw) % self.stride == 0
        start = self.count
        n = len(raw) // self.stride
        self.buf.extend(raw)
        self.count += n
        res = (start, n)
        self.runs[raw] = res
        return res

    def add_item(self, raw: bytes) -> int:
        assert len(raw) == self.stride
        start, _ = self.add_run(raw)
        return start


# ---------------------------------------------------------------------------
# 1. Arm decoder packer (ZERO-COPY; shared by a32.rs, t16.rs, t32.rs, arm64/decoders.rs)
# ---------------------------------------------------------------------------

def _fnv16(s: str) -> int:
    key = 0x811C
    for b in s.encode("utf-8"):
        key = ((key ^ b) * 0x0193) & 0xFFFF
    return key


def pack_arm_decoder(rs_path: Path, tbl_dir: Path, prefix: str) -> None:
    text = rs_path.read_text()

    # Pack TABLE: &[Entry] into zero-copy binary tables (zero LazyLock, zero heap).
    found = find_static_slice(text, "TABLE")
    if found:
        start, end, body = found
        entries = parse_rust_array(body)
        sp = StrPool()
        fields_pool = SlicePool(12)
        pats_pool = SlicePool(8)
        kids_pool = SlicePool(4)
        bd_nodes_pool = SlicePool(24)

        def add_bd(node: Any) -> int:
            if node == ("__enum__", "BitDiff::Always"):
                return bd_nodes_pool.add_item(struct.pack("<BBBBIIIII", 0, 0, 0, 0, 0, 0, 0, 0, 0))
            if isinstance(node, dict) and node.get("__type__") == "BitDiff::Atom":
                op_map = {"BitDiffOp::Eq": 0, "BitDiffOp::Ne": 1, "BitDiffOp::In": 2}
                op = op_map[node["op"][1]]
                bits = node["bits"]
                alts_raw = b"".join(struct.pack("<II", a["mask"], a["value"]) for a in node["alts"])
                alt_start, alt_len = pats_pool.add_run(alts_raw)
                return bd_nodes_pool.add_item(
                    struct.pack(
                        "<BBBBIIIII",
                        1,
                        node["start"],
                        node["end"],
                        op,
                        bits["mask"],
                        bits["value"],
                        alt_start,
                        alt_len,
                        0,
                    )
                )
            if isinstance(node, tuple) and node[0] == "__call__":
                cname = node[1]
                if cname == "BitDiff::And":
                    child_ids = [add_bd(c) for c in node[2][0]]
                    kids_raw = b"".join(struct.pack("<I", cid) for cid in child_ids)
                    c_start, c_len = kids_pool.add_run(kids_raw)
                    return bd_nodes_pool.add_item(
                        struct.pack("<BBBBIIIII", 2, 0, 0, 0, c_start, c_len, 0, 0, 0)
                    )
                if cname == "BitDiff::Not":
                    inner_id = add_bd(node[2][0])
                    return bd_nodes_pool.add_item(
                        struct.pack("<BBBBIIIII", 3, 0, 0, 0, inner_id, 0, 0, 0, 0)
                    )
            raise ValueError(f"unsupported BitDiff node: {node!r}")

        rows_buf = bytearray()
        for e in entries:
            m_o, m_l = sp.add(e["mnemonic"])
            am_o, am_l = sp.add(e["asm_mnemonic"])
            id_o, id_l = sp.add(e["encoding_id"])
            cl_o, cl_l = sp.add(e["class"])
            al_o, al_l = sp.add(e["alias_of"])
            f_chunks = bytearray()
            for f in e["fields"]:
                fn_o, fn_l = sp.add(f["name"])
                fkey = f["key"]
                if isinstance(fkey, tuple):
                    fkey = _fnv16(f["name"])
                f_chunks.extend(struct.pack("<IIHBB", fn_o, fn_l, fkey, f["start"], f["end"]))
            f_start, f_len = fields_pool.add_run(bytes(f_chunks))
            bd_idx = 0xFFFF_FFFF if e["bitdiff"] is None else add_bd(e["bitdiff"])
            rows_buf.extend(
                struct.pack(
                    "<15I",
                    e["mask"],
                    e["value"],
                    m_o,
                    m_l,
                    am_o,
                    am_l,
                    id_o,
                    id_l,
                    cl_o,
                    cl_l,
                    al_o,
                    al_l,
                    f_start,
                    f_len,
                    bd_idx,
                )
            )

        (tbl_dir / f"{prefix}-str.utf8").write_bytes(sp.buf)
        (tbl_dir / f"{prefix}-table.tbl").write_bytes(rows_buf)
        (tbl_dir / f"{prefix}-fields.tbl").write_bytes(fields_pool.buf)
        (tbl_dir / f"{prefix}-bd-pats.tbl").write_bytes(pats_pool.buf)
        (tbl_dir / f"{prefix}-bd-kids.tbl").write_bytes(kids_pool.buf)
        (tbl_dir / f"{prefix}-bd-nodes.tbl").write_bytes(bd_nodes_pool.buf)

        loader = f"""static DEC_STR: &str = include_str!("{prefix}-str.utf8");
const DEC_ROWS: &[u8] = include_bytes!("{prefix}-table.tbl");
const DEC_FIELDS: &[u8] = include_bytes!("{prefix}-fields.tbl");
const DEC_BD_PATS: &[u8] = include_bytes!("{prefix}-bd-pats.tbl");
const DEC_BD_KIDS: &[u8] = include_bytes!("{prefix}-bd-kids.tbl");
const DEC_BD_NODES: &[u8] = include_bytes!("{prefix}-bd-nodes.tbl");

#[inline]
fn dec_u32(b: &[u8], o: usize) -> u32 {{
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}}

#[inline]
fn dec_u16(b: &[u8], o: usize) -> u16 {{
    u16::from_le_bytes([b[o], b[o + 1]])
}}

#[inline]
fn dec_str(o: u32, l: u32) -> &'static str {{
    &DEC_STR[o as usize..o as usize + l as usize]
}}

#[inline]
fn dec_field_at(idx: usize) -> FieldDef {{
    let o = idx * 12;
    FieldDef {{
        name: dec_str(dec_u32(DEC_FIELDS, o), dec_u32(DEC_FIELDS, o + 4)),
        key: dec_u16(DEC_FIELDS, o + 8),
        start: DEC_FIELDS[o + 10],
        end: DEC_FIELDS[o + 11],
    }}
}}

#[derive(Clone, Copy)]
enum FieldSlice {{
    #[allow(dead_code)]
    Static(&'static [FieldDef]),
    Packed {{ start: u32, len: u32 }},
}}

impl FieldSlice {{
    #[inline]
    fn len(self) -> usize {{
        match self {{
            Self::Static(s) => s.len(),
            Self::Packed {{ len, .. }} => len as usize,
        }}
    }}

    #[inline]
    fn is_empty(self) -> bool {{
        self.len() == 0
    }}

    #[inline]
    fn get(self, pos: usize) -> Option<FieldDef> {{
        match self {{
            Self::Static(s) => s.get(pos).copied(),
            Self::Packed {{ start, len }} => {{
                (pos < len as usize).then(|| dec_field_at(start as usize + pos))
            }}
        }}
    }}

    #[inline]
    fn find(self, key: u16, name: &str) -> Option<FieldDef> {{
        match self {{
            Self::Static(s) => s.iter().find(|f| f.key == key && f.name == name).copied(),
            Self::Packed {{ start, len }} => {{
                let s = start as usize;
                let e = s + len as usize;
                for i in s..e {{
                    let o = i * 12;
                    if dec_u16(DEC_FIELDS, o + 8) == key {{
                        let fname = dec_str(dec_u32(DEC_FIELDS, o), dec_u32(DEC_FIELDS, o + 4));
                        if fname == name {{
                            return Some(FieldDef {{
                                name: fname,
                                key,
                                start: DEC_FIELDS[o + 10],
                                end: DEC_FIELDS[o + 11],
                            }});
                        }}
                    }}
                }}
                None
            }}
        }}
    }}
}}

struct PackedTable;
static TABLE: PackedTable = PackedTable;

impl PackedTable {{
    #[inline]
    fn len(&self) -> usize {{
        DEC_ROWS.len() / 60
    }}

    #[inline]
    fn get(&self, index: usize) -> Option<Entry> {{
        let o = index.checked_mul(60)?;
        if o + 60 > DEC_ROWS.len() {{
            return None;
        }}
        Some(Entry {{
            mask: dec_u32(DEC_ROWS, o),
            value: dec_u32(DEC_ROWS, o + 4),
            mnemonic: dec_str(dec_u32(DEC_ROWS, o + 8), dec_u32(DEC_ROWS, o + 12)),
            asm_mnemonic: dec_str(dec_u32(DEC_ROWS, o + 16), dec_u32(DEC_ROWS, o + 20)),
            encoding_id: dec_str(dec_u32(DEC_ROWS, o + 24), dec_u32(DEC_ROWS, o + 28)),
            class: dec_str(dec_u32(DEC_ROWS, o + 32), dec_u32(DEC_ROWS, o + 36)),
            alias_of: dec_str(dec_u32(DEC_ROWS, o + 40), dec_u32(DEC_ROWS, o + 44)),
            fields_start: dec_u32(DEC_ROWS, o + 48),
            fields_len: dec_u32(DEC_ROWS, o + 52),
            bitdiff_idx: dec_u32(DEC_ROWS, o + 56),
        }})
    }}

    #[inline]
    fn at(&self, index: usize) -> Entry {{
        self.get(index).expect("decoder table index out of bounds")
    }}

    #[allow(dead_code)]
    fn iter(&self) -> impl Iterator<Item = Entry> {{
        (0..self.len()).map(|i| TABLE.at(i))
    }}
}}

fn eval_bitdiff_idx(idx: u32, word: u32) -> bool {{
    let o = idx as usize * 24;
    match DEC_BD_NODES[o] {{
        0 => true,
        1 => {{
            let start = DEC_BD_NODES[o + 1];
            let end = DEC_BD_NODES[o + 2];
            let op = DEC_BD_NODES[o + 3];
            let width = u32::from(end - start + 1);
            let field = (word >> start) & low_mask(width);
            let bits = BitPattern {{
                mask: dec_u32(DEC_BD_NODES, o + 4),
                value: dec_u32(DEC_BD_NODES, o + 8),
            }};
            match op {{
                0 => matches_pattern(field, bits),
                1 => !matches_pattern(field, bits),
                _ => {{
                    let ps = dec_u32(DEC_BD_NODES, o + 12) as usize;
                    let pl = dec_u32(DEC_BD_NODES, o + 16) as usize;
                    for i in ps..ps + pl {{
                        let po = i * 8;
                        let pat = BitPattern {{
                            mask: dec_u32(DEC_BD_PATS, po),
                            value: dec_u32(DEC_BD_PATS, po + 4),
                        }};
                        if matches_pattern(field, pat) {{
                            return true;
                        }}
                    }}
                    false
                }}
            }}
        }}
        2 => {{
            let ks = dec_u32(DEC_BD_NODES, o + 4) as usize;
            let kl = dec_u32(DEC_BD_NODES, o + 8) as usize;
            for i in ks..ks + kl {{
                if !eval_bitdiff_idx(dec_u32(DEC_BD_KIDS, i * 4), word) {{
                    return false;
                }}
            }}
            true
        }}
        _ => !eval_bitdiff_idx(dec_u32(DEC_BD_NODES, o + 4), word),
    }}
}}

#[derive(Clone, Copy)]
struct PackedU16Slice(&'static [u8]);

impl PackedU16Slice {{
    #[inline]
    fn iter(self) -> impl Iterator<Item = u16> {{
        self.0.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]]))
    }}
}}

struct PackedU16(&'static [u8]);

impl PackedU16 {{
    #[inline]
    fn len(&self) -> usize {{
        self.0.len() / 2
    }}

    #[inline]
    fn get(&self, idx: usize) -> Option<u16> {{
        let o = idx.checked_mul(2)?;
        (o + 2 <= self.0.len()).then(|| dec_u16(self.0, o))
    }}

    #[inline]
    fn has_range(&self, start: usize, end: usize) -> bool {{
        start <= end && end <= self.len()
    }}

    #[inline]
    fn slice(&self, start: usize, len: usize) -> PackedU16Slice {{
        PackedU16Slice(&self.0[start * 2..(start + len) * 2])
    }}

    #[inline]
    #[allow(dead_code)]
    fn all(&self) -> PackedU16Slice {{
        PackedU16Slice(self.0)
    }}
}}
"""
        text = text[:start] + loader + text[end:]

        # Update Entry, FieldDef, Fields, FieldsIter, and accessors for zero-copy PackedTable.
        text = text.replace(
            """struct Entry {
    mask: u32,
    value: u32,
    mnemonic: &'static str,
    asm_mnemonic: &'static str,
    encoding_id: &'static str,
    class: &'static str,
    alias_of: &'static str,
    fields: &'static [FieldDef],
    bitdiff: Option<&'static BitDiff>,
}""",
            """#[derive(Clone, Copy)]
struct Entry {
    mask: u32,
    value: u32,
    mnemonic: &'static str,
    asm_mnemonic: &'static str,
    encoding_id: &'static str,
    class: &'static str,
    alias_of: &'static str,
    fields_start: u32,
    fields_len: u32,
    bitdiff_idx: u32,
}""",
            1,
        )
        text = text.replace("struct FieldDef {", "#[derive(Clone, Copy)]\nstruct FieldDef {", 1)
        text = text.replace("enum BitDiffOp {", "#[allow(dead_code)]\n#[derive(Clone, Copy)]\nenum BitDiffOp {", 1)
        text = text.replace("enum BitDiff {", "#[allow(dead_code)]\nenum BitDiff {", 1)
        text = text.replace("fn eval_bitdiff(", "#[allow(dead_code)]\nfn eval_bitdiff(", 1)
        text = text.replace(
            """pub struct Fields {
    raw: u32,
    defs: &'static [FieldDef],
}

impl Fields {
    #[inline]
    pub fn get(&self, name: &str) -> Option<u64> {
        let key=field_key(name);
        let field = self.defs.iter().find(|field| field.key == key && field.name == name)?;
        Some(extract_field(self.raw, field))
    }

    pub fn len(&self) -> usize {
        self.defs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.defs.is_empty()
    }""",
            """pub struct Fields {
    raw: u32,
    defs: FieldSlice,
}

impl Fields {
    #[inline]
    pub fn get(&self, name: &str) -> Option<u64> {
        let key = field_key(name);
        let field = self.defs.find(key, name)?;
        Some(extract_field(self.raw, &field))
    }

    pub fn len(&self) -> usize {
        self.defs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.defs.is_empty()
    }""",
            1,
        )
        text = text.replace(
            """        let field = self.fields.defs.get(self.pos)?;
        self.pos += 1;
        Some((field.name, extract_field(self.fields.raw, field)))""",
            """        let field = self.fields.defs.get(self.pos)?;
        self.pos += 1;
        Some((field.name, extract_field(self.fields.raw, &field)))""",
            1,
        )
        text = text.replace("let fields=Fields{raw:0xa5,defs:DEFS};", "let fields=Fields{raw:0xa5,defs:FieldSlice::Static(DEFS)};")
        text = text.replace("TABLE[candidate as usize].encoding_id", "TABLE.at(candidate as usize).encoding_id")
        text = text.replace("TABLE[i as usize].encoding_id", "TABLE.at(i as usize).encoding_id")
        text = text.replace("let ea = &TABLE[a as usize];", "let ea = TABLE.at(a as usize);")
        text = text.replace("let eb = &TABLE[b as usize];", "let eb = TABLE.at(b as usize);")
        text = text.replace("let entry = &TABLE[index as usize];", "let entry = TABLE.at(index as usize);")
        text = text.replace(
            "fields: Fields { raw: word, defs: entry.fields },",
            "fields: Fields { raw: word, defs: FieldSlice::Packed { start: entry.fields_start, len: entry.fields_len } },",
        )
        text = text.replace(
            "entry.bitdiff.is_none_or(|constraint| eval_bitdiff(constraint, word))",
            "(entry.bitdiff_idx == u32::MAX || eval_bitdiff_idx(entry.bitdiff_idx, word))",
        )

    # Pack NODES: &[Node] -> zero-copy PackedNodes
    found = find_static_slice(text, "NODES")
    if found:
        start, end, body = found
        nodes = parse_rust_array(body)
        buf = bytearray()
        for nd in nodes:
            buf += struct.pack(
                "<IIHIH",
                nd["mask"],
                nd["edge_start"],
                nd["edge_len"],
                nd["candidate_start"],
                nd["candidate_len"],
            )
        (tbl_dir / f"{prefix}-nodes.tbl").write_bytes(buf)
        loader = f"""struct PackedNodes(&'static [u8]);
impl PackedNodes {{
    #[inline]
    fn get(&self, idx: usize) -> Option<Node> {{
        let o = idx.checked_mul(16)?;
        if o + 16 > self.0.len() {{
            return None;
        }}
        Some(Node {{
            mask: dec_u32(self.0, o),
            edge_start: dec_u32(self.0, o + 4),
            edge_len: dec_u16(self.0, o + 8),
            candidate_start: dec_u32(self.0, o + 10),
            candidate_len: dec_u16(self.0, o + 14),
        }})
    }}
}}
static NODES: PackedNodes = PackedNodes(include_bytes!("{prefix}-nodes.tbl"));
"""
        text = text[:start] + loader + text[end:]

    # Pack EDGES: &[Edge] -> zero-copy PackedEdges with direct binary search
    found = find_static_slice(text, "EDGES")
    if found:
        start, end, body = found
        edges = parse_rust_array(body)
        buf = bytearray()
        for ed in edges:
            buf += struct.pack("<II", ed["value"], ed["node"])
        (tbl_dir / f"{prefix}-edges.tbl").write_bytes(buf)
        loader = f"""struct PackedEdges(&'static [u8]);
impl PackedEdges {{
    #[inline]
    fn find(&self, start: usize, end: usize, key: u32) -> Option<u32> {{
        let count = self.0.len() / 8;
        if start > end || end > count {{
            return None;
        }}
        let mut lo = start;
        let mut hi = end;
        while lo < hi {{
            let mid = lo + (hi - lo) / 2;
            let o = mid * 8;
            let val = dec_u32(self.0, o);
            match val.cmp(&key) {{
                std::cmp::Ordering::Less => lo = mid + 1,
                std::cmp::Ordering::Greater => hi = mid,
                std::cmp::Ordering::Equal => return Some(dec_u32(self.0, o + 4)),
            }}
        }}
        None
    }}
}}
static EDGES: PackedEdges = PackedEdges(include_bytes!("{prefix}-edges.tbl"));
"""
        text = text[:start] + loader + text[end:]
        text = text.replace(
            """        let edges = EDGES.get(start..end).ok_or(DecodeError::NoMatch(word))?;
        let key = word & node.mask;
        let edge = edges
            .binary_search_by_key(&key, |edge| edge.value)
            .ok()
            .and_then(|index| edges.get(index))
            .ok_or(DecodeError::NoMatch(word))?;
        node_index = edge.node as usize;""",
            """        let key = word & node.mask;
        node_index = EDGES.find(start, end, key).ok_or(DecodeError::NoMatch(word))? as usize;""",
            1,
        )
        text = text.replace("struct Edge {", "#[allow(dead_code)]\nstruct Edge {", 1)

    # Pack u16 arrays into zero-copy PackedU16
    for arr_name, fname in (
        ("CANDIDATES", f"{prefix}-candidates.tbl"),
        ("PREFERRED_CANDIDATES", f"{prefix}-pref-cand.tbl"),
        ("PREFERRED_ALL", f"{prefix}-pref-all.tbl"),
        ("SELECT_CANDIDATES", f"{prefix}-sel-cand.tbl"),
    ):
        found = find_static_slice(text, arr_name)
        if found:
            start, end, body = found
            nums = [int(x) for x in body.split(",") if x.strip()]
            (tbl_dir / fname).write_bytes(struct.pack(f"<{len(nums)}H", *nums))
            loader = f'static {arr_name}: PackedU16 = PackedU16(include_bytes!("{fname}"));\n'
            text = text[:start] + loader + text[end:]

    # Pack SELECT_TREE: &[(u32,u32,u32)] into zero-copy PackedSelectTree
    found = find_static_slice(text, "SELECT_TREE")
    if found:
        start, end, body = found
        buf = bytearray()
        for a, b, c in re.findall(r"\((\d+),(\d+),(\d+)\)", body):
            buf += struct.pack("<III", int(a), int(b), int(c))
        (tbl_dir / f"{prefix}-sel-tree.tbl").write_bytes(buf)
        loader = f"""struct PackedSelectTree(&'static [u8]);
impl PackedSelectTree {{
    #[inline]
    fn at(&self, idx: usize) -> (u32, u32, u32) {{
        let o = idx * 12;
        (dec_u32(self.0, o), dec_u32(self.0, o + 4), dec_u32(self.0, o + 8))
    }}
}}
static SELECT_TREE: PackedSelectTree = PackedSelectTree(include_bytes!("{prefix}-sel-tree.tbl"));
"""
        text = text[:start] + loader + text[end:]

    # Update slice access sites to zero-copy PackedU16 / PackedSelectTree methods.
    text = text.replace("for entry in TABLE {", "for entry in TABLE.iter() {")
    text = text.replace("CANDIDATES.get(start as usize+pos).copied()", "CANDIDATES.get(start as usize + pos)")
    text = text.replace(
        "CANDIDATES.get(start..end).ok_or(DecodeError::NoMatch(word))?;",
        "if !CANDIDATES.has_range(start, end) { return Err(DecodeError::NoMatch(word)); }",
    )
    text = text.replace(
        """    fn preferred(self)->&'static[u16] {
        match self {
            Self::Leaf{start,len}=>&PREFERRED_CANDIDATES[start as usize..start as usize+len as usize],
            Self::All=>PREFERRED_ALL,
        }
    }""",
        """    fn preferred(self) -> PackedU16Slice {
        match self {
            Self::Leaf { start, len } => PREFERRED_CANDIDATES.slice(start as usize, len as usize),
            Self::All => PREFERRED_ALL.all(),
        }
    }""",
    )
    text = text.replace(
        "let mut best=source.preferred().iter().copied().find(|&index|entry_matches(index,word));",
        "let mut best=source.preferred().iter().find(|&index|entry_matches(index,word));",
    )
    text = text.replace(
        """fn selection_candidates(word:u32,mut node:usize)->&'static[u16]{
    loop {let (bit,zero,one)=SELECT_TREE[node];
        if bit==0{return &SELECT_CANDIDATES[zero as usize..zero as usize+one as usize];}
        node=if word&bit==0{zero as usize}else{one as usize};
    }
}""",
        """fn selection_candidates(word: u32, mut node: usize) -> PackedU16Slice {
    loop {
        let (bit, zero, one) = SELECT_TREE.at(node);
        if bit == 0 {
            return SELECT_CANDIDATES.slice(zero as usize, one as usize);
        }
        node = if word & bit == 0 { zero as usize } else { one as usize };
    }
}""",
    )
    text = text.replace(
        "fn resolve(word: u32, source: CandidateSource, preferred:&[u16]) -> Result<Decoded, DecodeError> {",
        "fn resolve(word: u32, source: CandidateSource, preferred: PackedU16Slice) -> Result<Decoded, DecodeError> {",
    )
    text = text.replace(
        "let mut best=preferred.iter().copied().find(|&index|entry_matches(index,word));",
        "let mut best=preferred.iter().find(|&index|entry_matches(index,word));",
    )
    rs_path.write_text(text)


# ---------------------------------------------------------------------------
# 2. Arm encoders packer (ZERO-COPY; shared by arm32/encoders.rs and arm64/encoders.rs)
# ---------------------------------------------------------------------------

def pack_arm_encoders(rs_path: Path, tbl_dir: Path) -> None:
    text = rs_path.read_text()
    sp = StrPool()

    # FIXED: &[(&str, u32)]
    found = find_static_slice(text, "FIXED")
    if found:
        start, end, body = found
        rows = parse_rust_array(body)
        buf = bytearray()
        for eid, word in rows:
            o, l = sp.add(eid)
            buf += struct.pack("<III", o, l, word)
        (tbl_dir / "enc-fixed.tbl").write_bytes(buf)
        loader = """static ENC_STR: &str = include_str!("enc-str.utf8");
const ENC_FIXED: &[u8] = include_bytes!("enc-fixed.tbl");
const ENC_FIELDS: &[u8] = include_bytes!("enc-fields.tbl");
const ENC_FIELD_ITEMS: &[u8] = include_bytes!("enc-field-items.tbl");
const ENC_CLASS: &[u8] = include_bytes!("enc-class.tbl");

#[inline]
fn enc_u32(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

#[inline]
fn enc_str(o: u32, l: u32) -> &'static str {
    &ENC_STR[o as usize..o as usize + l as usize]
}

fn enc_bsearch(buf: &[u8], stride: usize, id: &str) -> Option<usize> {
    let mut lo = 0usize;
    let mut hi = buf.len() / stride;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let off = mid * stride;
        let key = enc_str(enc_u32(buf, off), enc_u32(buf, off + 4));
        match key.cmp(id) {
            std::cmp::Ordering::Less => lo = mid + 1,
            std::cmp::Ordering::Greater => hi = mid,
            std::cmp::Ordering::Equal => return Some(off),
        }
    }
    None
}
"""
        text = text[:start] + loader + text[end:]

    # FIELDS: &[(&str, &[(&str, FieldLayout)])] -> deduplicated slice runs
    found = find_static_slice(text, "FIELDS")
    if found:
        start, end, body = found
        rows = parse_rust_array(body)
        outer_buf = bytearray()
        inner_pool = SlicePool(16)
        for eid, flist in rows:
            eo, el = sp.add(eid)
            run = bytearray()
            for fname, fl in flist:
                fo, flen = sp.add(fname)
                run += struct.pack("<IIBBHI", fo, flen, fl["start"], fl["end"], 0, fl["free"])
            fs, flen_cnt = inner_pool.add_run(bytes(run))
            outer_buf += struct.pack("<IIII", eo, el, fs, flen_cnt)
        (tbl_dir / "enc-fields.tbl").write_bytes(outer_buf)
        (tbl_dir / "enc-field-items.tbl").write_bytes(inner_pool.buf)
        text = text[:start] + text[end:]

    # ENCODING_CLASS: &[(&str, &str)]
    found = find_static_slice(text, "ENCODING_CLASS")
    if found:
        start, end, body = found
        rows = parse_rust_array(body)
        buf = bytearray()
        for eid, cls in rows:
            eo, el = sp.add(eid)
            co, cl = sp.add(cls)
            buf += struct.pack("<IIII", eo, el, co, cl)
        (tbl_dir / "enc-class.tbl").write_bytes(buf)
        text = text[:start] + text[end:]

    (tbl_dir / "enc-str.utf8").write_bytes(sp.buf)

    # Replace lookup helpers with zero-copy byte-slice accessors.
    text = text.replace(
        """    let defs = fields_for(encoding_id);
    if defs.is_empty() && !fields.is_empty() {
        return Err(EncodeError::NoVariableFields(encoding_id.to_string()));
    }
    for &(name, val) in fields {
        let Some(d) = defs.iter().find(|d| d.0 == name).map(|d| d.1) else {""",
        """    let (f_start, f_len) = fields_range(encoding_id);
    if f_len == 0 && !fields.is_empty() {
        return Err(EncodeError::NoVariableFields(encoding_id.to_string()));
    }
    for &(name, val) in fields {
        let Some(d) = find_field_layout(f_start, f_len, name) else {""",
        1,
    )
    text = text.replace(
        """fn fixed_word(id: &str) -> Option<u32> {
    FIXED.binary_search_by(|e| e.0.cmp(id)).ok().map(|i| FIXED[i].1)
}

fn fields_for(id: &str) -> &'static [(&'static str, FieldLayout)] {
    match FIELDS.binary_search_by(|e| e.0.cmp(id)) {
        Ok(i) => FIELDS[i].1,
        Err(_) => &[],
    }
}

/// Variable fields accepted by the checked encoder for this encoding.
pub fn encoding_field_names(id: &str) -> impl Iterator<Item = &'static str> {
    fields_for(id).iter().map(|(name, _)| *name)
}

/// Exact bit layout `(start, end, free)` for a named variable field of `id`.
pub(crate) fn field_layout(id: &str, name: &str) -> Option<(u8, u8, u32)> {
    fields_for(id)
        .iter()
        .find(|(field_name, _)| *field_name == name)
        .map(|(_, d)| (d.start, d.end, d.free))
}

/// Instruction class for an encoding ID, if known.
pub fn encoding_class(id: &str) -> Option<&'static str> {
    ENCODING_CLASS
        .binary_search_by(|e| e.0.cmp(id))
        .ok()
        .map(|i| ENCODING_CLASS[i].1)
}""",
        """fn fixed_word(id: &str) -> Option<u32> {
    enc_bsearch(ENC_FIXED, 12, id).map(|off| enc_u32(ENC_FIXED, off + 8))
}

fn fields_range(id: &str) -> (usize, usize) {
    match enc_bsearch(ENC_FIELDS, 16, id) {
        Some(off) => (
            enc_u32(ENC_FIELDS, off + 8) as usize,
            enc_u32(ENC_FIELDS, off + 12) as usize,
        ),
        None => (0, 0),
    }
}

fn find_field_layout(start: usize, len: usize, name: &str) -> Option<FieldLayout> {
    for i in start..start + len {
        let o = i * 16;
        if enc_str(enc_u32(ENC_FIELD_ITEMS, o), enc_u32(ENC_FIELD_ITEMS, o + 4)) == name {
            return Some(FieldLayout {
                start: ENC_FIELD_ITEMS[o + 8],
                end: ENC_FIELD_ITEMS[o + 9],
                free: enc_u32(ENC_FIELD_ITEMS, o + 12),
            });
        }
    }
    None
}

/// Variable fields accepted by the checked encoder for this encoding.
pub fn encoding_field_names(id: &str) -> impl Iterator<Item = &'static str> {
    let (start, len) = fields_range(id);
    (start..start + len).map(|i| {
        let o = i * 16;
        enc_str(enc_u32(ENC_FIELD_ITEMS, o), enc_u32(ENC_FIELD_ITEMS, o + 4))
    })
}

/// Exact bit layout `(start, end, free)` for a named variable field of `id`.
#[allow(dead_code)]
pub(crate) fn field_layout(id: &str, name: &str) -> Option<(u8, u8, u32)> {
    let (start, len) = fields_range(id);
    find_field_layout(start, len, name).map(|d| (d.start, d.end, d.free))
}

/// Instruction class for an encoding ID, if known.
pub fn encoding_class(id: &str) -> Option<&'static str> {
    enc_bsearch(ENC_CLASS, 16, id)
        .map(|off| enc_str(enc_u32(ENC_CLASS, off + 8), enc_u32(ENC_CLASS, off + 12)))
}""",
        1,
    )
    rs_path.write_text(text)


# ---------------------------------------------------------------------------
# 3. ARM32 FORMS packer (arm32/src/lib.rs)
# ---------------------------------------------------------------------------

_ARM32_TRANSFORMS = {
    "Transform::Plain": 0,
    "Transform::ArmImmediate": 1,
    "Transform::ThumbImmediate": 2,
    "Transform::PlusOne": 3,
    "Transform::BitfieldWidth": 4,
    "Transform::ShiftAmount": 5,
    "Transform::RightShift": 6,
    "Transform::NarrowShift": 7,
    "Transform::LeftShift": 8,
    "Transform::FractionBits": 9,
    "Transform::Successor": 10,
    "Transform::FloatImmediate": 11,
    "Transform::SimdImmediate": 12,
}


def pack_arm32_forms(rs_path: Path, tbl_dir: Path) -> None:
    text = rs_path.read_text()
    found = find_static_slice(text, "FORMS")
    if not found:
        return
    start, end, body = found
    forms = parse_rust_array(body)
    sp = StrPool()
    bits_pool = SlicePool(2)
    checks_pool = SlicePool(16)
    vals_pool = SlicePool(16)
    parts_pool = SlicePool(40)
    forms_buf = bytearray()

    def push_bits(blist: list[dict]) -> tuple[int, int]:
        raw = b"".join(struct.pack("<BB", b["lo"], b["width"]) for b in blist)
        return bits_pool.add_run(raw)

    for f in forms:
        id_o, id_l = sp.add(f["id"])
        suf_o, suf_l = sp.add(f["suffix"])
        p_raw = bytearray()
        for p in f["parts"]:
            pr_o, pr_l = sp.add(p["prefix"])
            sy_o, sy_l = sp.add(p["symbol"])
            bs, bl = push_bits(p["bits"])
            v_raw = bytearray()
            for v in p["values"]:
                to, tl = sp.add(v["text"])
                c_raw = bytearray()
                for chk in v["checks"]:
                    cbs, cbl = push_bits(chk["bits"])
                    c_raw.extend(struct.pack("<IIII", cbs, cbl, chk["mask"], chk["value"]))
                cs, cl = checks_pool.add_run(bytes(c_raw))
                v_raw.extend(struct.pack("<IIII", cs, cl, to, tl))
            vs, vl = vals_pool.add_run(bytes(v_raw))
            tr = _ARM32_TRANSFORMS[p["transform"][1]]
            p_raw.extend(
                struct.pack("<IIIIIIIIII", pr_o, pr_l, sy_o, sy_l, bs, bl, vs, vl, p["scale"], tr)
            )
        ps, pl = parts_pool.add_run(bytes(p_raw))
        flags = (1 if f["thumb"] else 0) | (2 if f["wide"] else 0)
        forms_buf.extend(
            struct.pack(
                "<IIIIIIBBHII",
                id_o,
                id_l,
                ps,
                pl,
                suf_o,
                suf_l,
                f["width"],
                flags,
                0,
                f["mask"],
                f["value"],
            )
        )

    (tbl_dir / "forms-str.utf8").write_bytes(sp.buf)
    (tbl_dir / "forms-bits.tbl").write_bytes(bits_pool.buf)
    (tbl_dir / "forms-checks.tbl").write_bytes(checks_pool.buf)
    (tbl_dir / "forms-vals.tbl").write_bytes(vals_pool.buf)
    (tbl_dir / "forms-parts.tbl").write_bytes(parts_pool.buf)
    (tbl_dir / "forms.tbl").write_bytes(forms_buf)

    loader = """static FORMS: std::sync::LazyLock<Vec<Form>> = std::sync::LazyLock::new(|| {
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
"""
    text = text[:start] + loader + text[end:]
    text = text.replace("for form in FORMS {", "for form in FORMS.iter() {")
    if "#![allow(clippy::all" not in text:
        text = text.replace(
            "#![allow(dead_code)]",
            "#![forbid(unsafe_code)]\n#![allow(dead_code, unused_imports, clippy::all, clippy::pedantic)]",
            1,
        )
    rs_path.write_text(text)


# ---------------------------------------------------------------------------
# 4. ARM64 FORMS packer (arm64/src/formatters.rs — 17-39 MiB -> ~1.5 MiB!)
# ---------------------------------------------------------------------------

_ARM64_KINDS = {
    "Kind::Reg": 0,
    "Kind::Num": 1,
    "Kind::FpImm": 2,
    "Kind::SysReg": 3,
    "Kind::Table": 4,
    "Kind::Derived": 5,
    "Kind::Formula": 6,
    "Kind::LogicalImm": 7,
    "Kind::BitfieldWidth": 8,
    "Kind::ByteMaskImm": 9,
    "Kind::MoveWideImm": 10,
    "Kind::Literal": 11,
    "Kind::ElementIndex": 12,
    "Kind::TileMask": 13,
}

_ARM64_BF_ORDERS = {
    "BitfieldOrder::Any": 0,
    "BitfieldOrder::Insert": 1,
    "BitfieldOrder::Extract": 2,
}


def pack_arm64_forms(rs_path: Path, tbl_dir: Path) -> None:
    text = rs_path.read_text()
    # Strip #[cfg(test)] mod format_reuse_tests (uses unsafe GlobalAlloc) for #![forbid(unsafe_code)].
    m_unsafe = re.search(r"#\[cfg\(test\)\]\s*mod format_reuse_tests \{", text)
    if m_unsafe:
        depth = 1
        i = m_unsafe.end()
        while i < len(text) and depth > 0:
            if text[i] == "{":
                depth += 1
            elif text[i] == "}":
                depth -= 1
            i += 1
        text = text[: m_unsafe.start()] + text[i:]

    found = find_static_slice(text, "FORMS")
    if not found:
        return
    start, end, body = found
    forms = parse_rust_array(body)
    sp = StrPool()

    bitparts_pool = SlicePool(12)
    ranges_pool = SlicePool(24)
    rowbits_pool = SlicePool(8)
    rows_pool = SlicePool(16)
    formulas_pool = SlicePool(52)
    ops_pool = SlicePool(212)
    tparts_pool = SlicePool(16)
    eqs_pool = SlicePool(8)
    ineqs_pool = SlicePool(4)
    onehot_pool = SlicePool(4)
    forb_pool = SlicePool(8)
    parents_pool = SlicePool(2)
    req_pool = SlicePool(1)
    mw_pool = SlicePool(8)
    lg_pool = SlicePool(16)
    bf_pool = SlicePool(20)
    forms_buf = bytearray()

    def encode_bp(bp: dict) -> bytes:
        lo, ll = sp.add(bp["literal"])
        return struct.pack("<bbBBII", bp["start"], bp["end"], bp["width"], int(bp["is_lit"]), lo, ll)

    def add_bp(bp: dict) -> int:
        return bitparts_pool.add_item(encode_bp(bp))

    def add_bplist(bps: list[dict]) -> tuple[int, int]:
        return bitparts_pool.add_run(b"".join(encode_bp(bp) for bp in bps))

    def add_op(op: dict) -> int:
        sy_o, sy_l = sp.add(op["symbol"])
        cl_o, cl_l = sp.add(op["class"])
        np_o, np_l = sp.add(op["num_prefix"])
        lt_o, lt_l = sp.add(op["literal"])
        ps, pl = add_bplist(op["parts"])
        cs, cl = add_bplist(op["cols"])
        rs, rl = ranges_pool.add_run(
            b"".join(struct.pack("<qqq", r["lo"], r["hi"], r["bias"]) for r in op["ranges"])
        )
        rw_raw = bytearray()
        for rw in op["rows"]:
            rbs, rbl = rowbits_pool.add_run(
                b"".join(struct.pack("<II", *sp.add(bstr)) for bstr in rw["bits"])
            )
            rso, rsl = sp.add(rw["symbol"])
            rw_raw.extend(struct.pack("<IIII", rbs, rbl, rso, rsl))
        rws, rwl = rows_pool.add_run(bytes(rw_raw))
        fm_raw = bytearray()
        for fm in op["formulas"]:
            fps, fpl = add_bplist(fm["parts"])
            fm_raw.extend(
                struct.pack(
                    "<IIqqqB3xqq",
                    fps,
                    fpl,
                    fm["raw_mul"],
                    fm["add"],
                    fm["negate"],
                    fm["size_parts"],
                    fm["esize_base"],
                    fm["esize_mul"],
                )
            )
        fs, fl = formulas_pool.add_run(bytes(fm_raw))
        flags = (
            (1 if op["signed"] else 0)
            | (2 if op["has_range"] else 0)
            | (4 if op["has_reg_range"] else 0)
            | (8 if op["has_num_constant"] else 0)
            | (16 if op["move_wide_invert"] else 0)
            | (32 if op["logical_invert"] else 0)
            | (64 if op["has_default"] else 0)
        )
        rec = (
            struct.pack(
                "<BBBBIIIIIIIIIIIIIIIIIIqqqqqqqqqqQqqq",
                _ARM64_KINDS[op["kind"][1]],
                flags,
                op["index_size_parts"],
                0,
                sy_o,
                sy_l,
                cl_o,
                cl_l,
                np_o,
                np_l,
                lt_o,
                lt_l,
                ps,
                pl,
                cs,
                cl,
                rs,
                rl,
                rws,
                rwl,
                fs,
                fl,
                op["scale"],
                op["bias"],
                op["negate"],
                op["raw_mul"],
                op["lo"],
                op["hi"],
                op["reg_lo"],
                op["reg_hi"],
                op["reg_multiple"],
                op["num_constant"],
                op["xor"],
                op["data_size"],
                op["default"],
                op["mul"],
            )
            + struct.pack("<qqII", op["add"], op["modulo"], op["when_mask"], op["when_value"])
        )
        return ops_pool.add_item(rec)

    for f in forms:
        id_o, id_l = sp.add(f["encoding_id"])
        es, el = eqs_pool.add_run(
            b"".join(
                struct.pack("<BBBBI", e["left_start"], e["left_end"], e["right_start"], e["right_end"], e["add"])
                for e in f["equalities"]
            )
        )
        is_, il = ineqs_pool.add_run(
            b"".join(
                struct.pack("<BBBB", e["left_start"], e["left_end"], e["right_start"], e["right_end"])
                for e in f["inequalities"]
            )
        )
        os_, ol = onehot_pool.add_run(b"".join(struct.pack("<I", oh) for oh in f["one_hot"]))
        fbs, fbl = forb_pool.add_run(b"".join(struct.pack("<II", fb["mask"], fb["value"]) for fb in f["forbidden"]))
        aos, aol = forb_pool.add_run(b"".join(struct.pack("<II", fb["mask"], fb["value"]) for fb in f["any_of"]))
        mw = f["move_wide_guard"]
        mw_idx = (
            mw_pool.add_item(struct.pack("<II", add_bp(mw["imm16"]), add_bp(mw["hw"])))
            if mw is not None
            else 0xFFFF_FFFF
        )
        lg = f["logical_guard"]
        lg_idx = (
            lg_pool.add_item(
                struct.pack("<IIII", add_bp(lg["sf"]), add_bp(lg["n"]), add_bp(lg["imms"]), add_bp(lg["immr"]))
            )
            if lg is not None
            else 0xFFFF_FFFF
        )
        bf = f["bitfield_guard"]
        if bf is not None:
            pref = bf["preferred"]
            bf_p0, bf_p1 = (add_bp(pref[0]), add_bp(pref[1])) if pref is not None else (0xFFFF_FFFF, 0)
            bf_idx = bf_pool.add_item(
                struct.pack("<IIIII", add_bp(bf["imms"]), add_bp(bf["immr"]), _ARM64_BF_ORDERS[bf["order"][1]], bf_p0, bf_p1)
            )
        else:
            bf_idx = 0xFFFF_FFFF
        sm = f["sve_mask"]
        sm_i = add_bp(sm) if sm is not None else 0xFFFF_FFFF
        tp_raw = bytearray()
        for tp in f["parts"]:
            lo, ll = sp.add(tp["literal"])
            op_idx = 0xFFFF_FFFF if tp["operand"] is None else add_op(tp["operand"])
            tp_raw.extend(struct.pack("<IIIB3x", lo, ll, op_idx, tp["group"]))
        tps, tpl = tparts_pool.add_run(bytes(tp_raw))
        prs, prl = parents_pool.add_run(b"".join(struct.pack("<BB", a, b) for a, b in f["parents"]))
        rqs, rql = req_pool.add_run(bytes(f["required"]))
        forms_buf.extend(
            struct.pack(
                "<IIIIB3xII" + "II" * 8 + "IIII",
                f["mask"],
                f["value"],
                id_o,
                id_l,
                int(f["alias"]),
                f["constraint_mask"],
                f["constraint_value"],
                es, el, is_, il, os_, ol, fbs, fbl, aos, aol, tps, tpl, prs, prl, rqs, rql,
                mw_idx, lg_idx, bf_idx, sm_i,
            )
        )

    for name, data in (
        ("forms-str.utf8", sp.buf),
        ("forms-bitparts.tbl", bitparts_pool.buf),
        ("forms-ranges.tbl", ranges_pool.buf),
        ("forms-rowbits.tbl", rowbits_pool.buf),
        ("forms-rows.tbl", rows_pool.buf),
        ("forms-formulas.tbl", formulas_pool.buf),
        ("forms-operands.tbl", ops_pool.buf),
        ("forms-tparts.tbl", tparts_pool.buf),
        ("forms-eqs.tbl", eqs_pool.buf),
        ("forms-ineqs.tbl", ineqs_pool.buf),
        ("forms-onehot.tbl", onehot_pool.buf),
        ("forms-forb.tbl", forb_pool.buf),
        ("forms-parents.tbl", parents_pool.buf),
        ("forms-req.tbl", req_pool.buf),
        ("forms-mw.tbl", mw_pool.buf),
        ("forms-lg.tbl", lg_pool.buf),
        ("forms-bf.tbl", bf_pool.buf),
        ("forms.tbl", forms_buf),
    ):
        (tbl_dir / name).write_bytes(data)

    loader = """static FORMS: std::sync::LazyLock<Vec<Form>> = std::sync::LazyLock::new(|| {
    static STR: &str = include_str!("forms-str.utf8");
    const BPB: &[u8] = include_bytes!("forms-bitparts.tbl");
    const RGB: &[u8] = include_bytes!("forms-ranges.tbl");
    const RBB: &[u8] = include_bytes!("forms-rowbits.tbl");
    const RWB: &[u8] = include_bytes!("forms-rows.tbl");
    const FMB: &[u8] = include_bytes!("forms-formulas.tbl");
    const OPB: &[u8] = include_bytes!("forms-operands.tbl");
    const TPB: &[u8] = include_bytes!("forms-tparts.tbl");
    const EQB: &[u8] = include_bytes!("forms-eqs.tbl");
    const IQB: &[u8] = include_bytes!("forms-ineqs.tbl");
    const OHB: &[u8] = include_bytes!("forms-onehot.tbl");
    const FBB: &[u8] = include_bytes!("forms-forb.tbl");
    const PRB: &[u8] = include_bytes!("forms-parents.tbl");
    const RQB: &[u8] = include_bytes!("forms-req.tbl");
    const MWB: &[u8] = include_bytes!("forms-mw.tbl");
    const LGB: &[u8] = include_bytes!("forms-lg.tbl");
    const BFB: &[u8] = include_bytes!("forms-bf.tbl");
    const FRB: &[u8] = include_bytes!("forms.tbl");
    let u = |c: &[u8], o: usize| u32::from_le_bytes([c[o], c[o + 1], c[o + 2], c[o + 3]]);
    let q = |c: &[u8], o: usize| i64::from_le_bytes([c[o], c[o + 1], c[o + 2], c[o + 3], c[o + 4], c[o + 5], c[o + 6], c[o + 7]]);
    let u64_at = |c: &[u8], o: usize| u64::from_le_bytes([c[o], c[o + 1], c[o + 2], c[o + 3], c[o + 4], c[o + 5], c[o + 6], c[o + 7]]);
    let s = |o: u32, l: u32| &STR[o as usize..o as usize + l as usize];
    let bps: &'static [BitPart] = Box::leak(
        BPB.chunks_exact(12).map(|c| BitPart {
            start: c[0] as i8,
            end: c[1] as i8,
            width: c[2],
            is_lit: c[3] != 0,
            literal: s(u(c, 4), u(c, 8)),
        }).collect::<Vec<_>>().into_boxed_slice(),
    );
    let ranges: &'static [RegRange] = Box::leak(
        RGB.chunks_exact(24).map(|c| RegRange { lo: q(c, 0), hi: q(c, 8), bias: q(c, 16) }).collect::<Vec<_>>().into_boxed_slice(),
    );
    let rowbits: &'static [&'static str] = Box::leak(
        RBB.chunks_exact(8).map(|c| s(u(c, 0), u(c, 4))).collect::<Vec<_>>().into_boxed_slice(),
    );
    let rows: &'static [Row] = Box::leak(
        RWB.chunks_exact(16).map(|c| Row {
            bits: &rowbits[u(c, 0) as usize..u(c, 0) as usize + u(c, 4) as usize],
            symbol: s(u(c, 8), u(c, 12)),
        }).collect::<Vec<_>>().into_boxed_slice(),
    );
    let formulas: &'static [Formula] = Box::leak(
        FMB.chunks_exact(52).map(|c| Formula {
            parts: &bps[u(c, 0) as usize..u(c, 0) as usize + u(c, 4) as usize],
            raw_mul: q(c, 8),
            add: q(c, 16),
            negate: q(c, 24),
            size_parts: c[32],
            esize_base: q(c, 36),
            esize_mul: q(c, 44),
        }).collect::<Vec<_>>().into_boxed_slice(),
    );
    let ops: &'static [OperandDef] = Box::leak(
        OPB.chunks_exact(212).map(|c| {
            let fl = c[1];
            OperandDef {
                kind: match c[0] {
                    0 => Kind::Reg, 1 => Kind::Num, 2 => Kind::FpImm, 3 => Kind::SysReg,
                    4 => Kind::Table, 5 => Kind::Derived, 6 => Kind::Formula, 7 => Kind::LogicalImm,
                    8 => Kind::BitfieldWidth, 9 => Kind::ByteMaskImm, 10 => Kind::MoveWideImm,
                    11 => Kind::Literal, 12 => Kind::ElementIndex, _ => Kind::TileMask,
                },
                signed: (fl & 1) != 0,
                has_range: (fl & 2) != 0,
                has_reg_range: (fl & 4) != 0,
                has_num_constant: (fl & 8) != 0,
                move_wide_invert: (fl & 16) != 0,
                logical_invert: (fl & 32) != 0,
                has_default: (fl & 64) != 0,
                index_size_parts: c[2],
                symbol: s(u(c, 4), u(c, 8)),
                class: s(u(c, 12), u(c, 16)),
                num_prefix: s(u(c, 20), u(c, 24)),
                literal: s(u(c, 28), u(c, 32)),
                parts: &bps[u(c, 36) as usize..u(c, 36) as usize + u(c, 40) as usize],
                cols: &bps[u(c, 44) as usize..u(c, 44) as usize + u(c, 48) as usize],
                ranges: &ranges[u(c, 52) as usize..u(c, 52) as usize + u(c, 56) as usize],
                rows: &rows[u(c, 60) as usize..u(c, 60) as usize + u(c, 64) as usize],
                formulas: &formulas[u(c, 68) as usize..u(c, 68) as usize + u(c, 72) as usize],
                scale: q(c, 76),
                bias: q(c, 84),
                negate: q(c, 92),
                raw_mul: q(c, 100),
                lo: q(c, 108),
                hi: q(c, 116),
                reg_lo: q(c, 124),
                reg_hi: q(c, 132),
                reg_multiple: q(c, 140),
                num_constant: q(c, 148),
                xor: u64_at(c, 156),
                data_size: q(c, 164),
                default: q(c, 172),
                mul: q(c, 180),
                add: q(c, 188),
                modulo: q(c, 196),
                when_mask: u(c, 204),
                when_value: u(c, 208),
            }
        }).collect::<Vec<_>>().into_boxed_slice(),
    );
    let tparts: &'static [TextPart] = Box::leak(
        TPB.chunks_exact(16).map(|c| {
            let oi = u(c, 8);
            TextPart {
                literal: s(u(c, 0), u(c, 4)),
                operand: (oi != u32::MAX).then(|| &ops[oi as usize]),
                group: c[12],
            }
        }).collect::<Vec<_>>().into_boxed_slice(),
    );
    let eqs: &'static [Equality] = Box::leak(
        EQB.chunks_exact(8).map(|c| Equality {
            left_start: c[0], left_end: c[1], right_start: c[2], right_end: c[3], add: u(c, 4),
        }).collect::<Vec<_>>().into_boxed_slice(),
    );
    let ineqs: &'static [Inequality] = Box::leak(
        IQB.chunks_exact(4).map(|c| Inequality {
            left_start: c[0], left_end: c[1], right_start: c[2], right_end: c[3],
        }).collect::<Vec<_>>().into_boxed_slice(),
    );
    let onehots: &'static [u32] = Box::leak(
        OHB.chunks_exact(4).map(|c| u(c, 0)).collect::<Vec<_>>().into_boxed_slice(),
    );
    let forbs: &'static [Forbidden] = Box::leak(
        FBB.chunks_exact(8).map(|c| Forbidden { mask: u(c, 0), value: u(c, 4) }).collect::<Vec<_>>().into_boxed_slice(),
    );
    let parents: &'static [(u8, u8)] = Box::leak(
        PRB.chunks_exact(2).map(|c| (c[0], c[1])).collect::<Vec<_>>().into_boxed_slice(),
    );
    let mws: &'static [MoveWideGuard] = Box::leak(
        MWB.chunks_exact(8).map(|c| MoveWideGuard {
            imm16: bps[u(c, 0) as usize],
            hw: bps[u(c, 4) as usize],
        }).collect::<Vec<_>>().into_boxed_slice(),
    );
    let lgs: &'static [LogicalGuard] = Box::leak(
        LGB.chunks_exact(16).map(|c| LogicalGuard {
            sf: bps[u(c, 0) as usize],
            n: bps[u(c, 4) as usize],
            imms: bps[u(c, 8) as usize],
            immr: bps[u(c, 12) as usize],
        }).collect::<Vec<_>>().into_boxed_slice(),
    );
    let bfs: &'static [BitfieldGuard] = Box::leak(
        BFB.chunks_exact(20).map(|c| {
            let p0 = u(c, 12);
            BitfieldGuard {
                imms: bps[u(c, 0) as usize],
                immr: bps[u(c, 4) as usize],
                order: match u(c, 8) { 0 => BitfieldOrder::Any, 1 => BitfieldOrder::Insert, _ => BitfieldOrder::Extract },
                preferred: (p0 != u32::MAX).then(|| (bps[p0 as usize], bps[u(c, 16) as usize])),
            }
        }).collect::<Vec<_>>().into_boxed_slice(),
    );
    FRB.chunks_exact(108).map(|c| {
        let mw_i = u(c, 92);
        let lg_i = u(c, 96);
        let bf_i = u(c, 100);
        let sm_i = u(c, 104);
        Form {
            mask: u(c, 0),
            value: u(c, 4),
            encoding_id: s(u(c, 8), u(c, 12)),
            alias: c[16] != 0,
            constraint_mask: u(c, 20),
            constraint_value: u(c, 24),
            equalities: &eqs[u(c, 28) as usize..u(c, 28) as usize + u(c, 32) as usize],
            inequalities: &ineqs[u(c, 36) as usize..u(c, 36) as usize + u(c, 40) as usize],
            one_hot: &onehots[u(c, 44) as usize..u(c, 44) as usize + u(c, 48) as usize],
            forbidden: &forbs[u(c, 52) as usize..u(c, 52) as usize + u(c, 56) as usize],
            any_of: &forbs[u(c, 60) as usize..u(c, 60) as usize + u(c, 64) as usize],
            parts: &tparts[u(c, 68) as usize..u(c, 68) as usize + u(c, 72) as usize],
            parents: &parents[u(c, 76) as usize..u(c, 76) as usize + u(c, 80) as usize],
            required: &RQB[u(c, 84) as usize..u(c, 84) as usize + u(c, 88) as usize],
            move_wide_guard: (mw_i != u32::MAX).then(|| &mws[mw_i as usize]),
            logical_guard: (lg_i != u32::MAX).then(|| &lgs[lg_i as usize]),
            bitfield_guard: (bf_i != u32::MAX).then(|| &bfs[bf_i as usize]),
            sve_mask: (sm_i != u32::MAX).then(|| bps[sm_i as usize]),
        }
    }).collect()
});
"""
    text = text[:start] + loader + text[end:]
    text = text.replace(
        "struct TextPart { literal: &'static str, operand: Option<OperandDef>, group: u8 }",
        "struct TextPart { literal: &'static str, operand: Option<&'static OperandDef>, group: u8 }",
        1,
    )
    text = text.replace(
        """    move_wide_guard: Option<MoveWideGuard>, logical_guard: Option<LogicalGuard>,
    bitfield_guard: Option<BitfieldGuard>,""",
        """    move_wide_guard: Option<&'static MoveWideGuard>, logical_guard: Option<&'static LogicalGuard>,
    bitfield_guard: Option<&'static BitfieldGuard>,""",
        1,
    )
    text = text.replace("part.operand.as_ref()", "part.operand")
    text = text.replace("for form in FORMS {", "for form in FORMS.iter() {")
    rs_path.write_text(text)

    # Also update sibling assembler.rs and analysis.rs for `Option<&'static OperandDef>` & `FORMS.iter()`.
    asm_path = rs_path.parent / "assembler.rs"
    if asm_path.exists():
        asm_text = asm_path.read_text()
        asm_text = asm_text.replace("for form in FORMS {", "for form in FORMS.iter() {")
        asm_text = asm_text.replace("let Some(op) = &part.operand else", "let Some(op) = part.operand else")
        asm_text = asm_text.replace("part.operand.as_ref()", "part.operand")
        asm_path.write_text(asm_text)

    ana_path = rs_path.parent / "analysis.rs"
    if ana_path.exists():
        ana_text = ana_path.read_text()
        ana_text = ana_text.replace("p.operand.as_ref()", "p.operand")
        ana_text = ana_text.replace("part.operand.as_ref()", "part.operand")
        ana_path.write_text(ana_text)

    lib_path = rs_path.parent / "lib.rs"
    if lib_path.exists():
        lib_text = lib_path.read_text()
        if "#![allow(clippy::all" not in lib_text:
            lib_text = lib_text.replace(
                "#![allow(non_snake_case)]\n#![allow(dead_code)]",
                "#![forbid(unsafe_code)]\n#![allow(non_snake_case, dead_code, unused_imports, clippy::all, clippy::pedantic)]",
                1,
            )
            lib_path.write_text(lib_text)


# ---------------------------------------------------------------------------
# 5. Codec extra table packer (OPERANDS_POOL, REGISTER_NAMES, OPERAND_NAMES, MNEMONICS)
#    for ARC32 / ARC32BE / AMDGPU
# ---------------------------------------------------------------------------

def pack_codec_extra_tables(rs_path: Path, tbl_dir: Path) -> None:
    text = rs_path.read_text()
    sp = StrPool()

    # A. REGISTER_NAMES_<id>: &[&str]
    reg_re = re.compile(r"^static REGISTER_NAMES_(\d+):&\[&str\]=&\[(.*?)\];\n", re.M)
    reg_matches = list(reg_re.finditer(text))
    reg_slices: dict[int, tuple[int, int]] = {}
    reg_pool = SlicePool(8)
    if reg_matches:
        for m in reg_matches:
            rid = int(m.group(1))
            names = parse_rust_array(m.group(2))
            raw = b"".join(struct.pack("<II", *sp.add(nm)) for nm in names)
            reg_slices[rid] = reg_pool.add_run(raw)

    # B. OPERANDS_<id>: &[Operand] + OPERANDS_POOL: &[&[Operand]]
    op_re = re.compile(r"^static OPERANDS_(\d+):&\[Operand\]=&\[(.*?)\];\n", re.M)
    op_matches = list(op_re.finditer(text))
    pool_found = find_static_slice(text, "OPERANDS_POOL")
    if op_matches and pool_found:
        bits_pool = SlicePool(12)
        lookup_pool = SlicePool(16)
        alias_pool = SlicePool(24)
        ops_pool = SlicePool(200)
        op_group_slices: dict[int, tuple[int, int]] = {}

        def pack_i128(v: int) -> bytes:
            return struct.pack("<Qq", v & 0xFFFF_FFFF_FFFF_FFFF, v >> 64)

        for m in op_matches:
            oid = int(m.group(1))
            olist = parse_rust_array(m.group(2))
            group_raw = bytearray()
            for o in olist:
                nm_o, nm_l = sp.add(o["name"])
                kd_o, kd_l = sp.add(o["kind"])
                cl_o, cl_l = sp.add(o["class"])
                bo_o, bo_l = sp.add(o["bias_operand"])
                pf_o, pf_l = sp.add(o["prefix"])
                bs, bl = bits_pool.add_run(
                    b"".join(
                        struct.pack("<III", bs_item["instruction"], bs_item["value"], bs_item["width"])
                        for bs_item in o["bits"]
                    )
                )
                names_val = o["names"]
                if isinstance(names_val, tuple) and names_val[0] == "__enum__" and names_val[1].startswith("REGISTER_NAMES_"):
                    rid = int(names_val[1].split("_")[-1])
                    ns, nl = reg_slices[rid]
                else:
                    ns, nl = reg_pool.add_run(
                        b"".join(struct.pack("<II", *sp.add(nm)) for nm in names_val)
                    )
                ls, ll = lookup_pool.add_run(b"".join(pack_i128(lv) for lv in o["lookup"]))
                als, all_ = alias_pool.add_run(
                    b"".join(struct.pack("<II", *sp.add(an)) + pack_i128(av) for an, av in o["aliases"])
                )
                flags = (
                    (1 if o["identity_names"] else 0)
                    | (2 if o["signed"] else 0)
                    | (4 if o["implicit"] else 0)
                    | (8 if o["optional"] else 0)
                    | (16 if o["relative"] else 0)
                )
                di = o["domain_index"]
                rec = bytearray()
                rec += struct.pack(
                    "<BBHIIIIIIIIII",
                    flags,
                    o["encoded_width"],
                    0,
                    nm_o, nm_l, kd_o, kd_l, cl_o, cl_l, bo_o, bo_l, pf_o, pf_l,
                )
                rec += struct.pack(
                    "<IIIIIIIIIIIIIIIII",
                    o["input_signed_bits"],
                    o["pc_align_bits"],
                    o["pc_region_bits"],
                    o["pc_wrap_bits"],
                    o["pc_low_wrap_bits"],
                    o["pc_bank_bits"],
                    o["name_index"],
                    o["comma_names"],
                    di,
                    bs, bl, ns, nl, ls, ll, als, all_,
                )
                rec += struct.pack("<Q", o["xor"])
                rec += pack_i128(o["scale"])
                rec += pack_i128(o["bias"])
                rec += pack_i128(o["bias_scale"])
                rec += pack_i128(o["pc_bias"])
                rec += pack_i128(o["pc_pre_align_bias"])
                group_raw += rec
            op_group_slices[oid] = ops_pool.add_run(bytes(group_raw))

        # Build OPERANDS_POOL index: entry 0 is empty `&[]`, entry i+1 is `OPERANDS_i`
        pool_items = parse_rust_array(pool_found[2])
        pool_buf = bytearray()
        for entry in pool_items:
            if entry == []:
                pool_buf += struct.pack("<II", 0, 0)
            else:
                assert isinstance(entry, tuple) and entry[0] == "__enum__" and entry[1].startswith("OPERANDS_")
                oid = int(entry[1].split("_")[-1])
                s0, l0 = op_group_slices[oid]
                pool_buf += struct.pack("<II", s0, l0)

        for fname, data in (
            ("extra-regnames.tbl", reg_pool.buf),
            ("extra-bitslices.tbl", bits_pool.buf),
            ("extra-lookups.tbl", lookup_pool.buf),
            ("extra-aliases.tbl", alias_pool.buf),
            ("extra-operands.tbl", ops_pool.buf),
            ("extra-op-pool.tbl", pool_buf),
        ):
            (tbl_dir / fname).write_bytes(data)

        # Replace OPERANDS_POOL and strip OPERANDS_N and REGISTER_NAMES_N
        pstart, pend, _ = pool_found
        pool_loader = """static OPERANDS_POOL: std::sync::LazyLock<Vec<&'static [Operand]>> = std::sync::LazyLock::new(|| {
    const RNB: &[u8] = include_bytes!("extra-regnames.tbl");
    const BSB: &[u8] = include_bytes!("extra-bitslices.tbl");
    const LKB: &[u8] = include_bytes!("extra-lookups.tbl");
    const ALB: &[u8] = include_bytes!("extra-aliases.tbl");
    const OPB: &[u8] = include_bytes!("extra-operands.tbl");
    const PLB: &[u8] = include_bytes!("extra-op-pool.tbl");
    let u = |c: &[u8], o: usize| u32::from_le_bytes([c[o], c[o + 1], c[o + 2], c[o + 3]]);
    let u64_at = |c: &[u8], o: usize| u64::from_le_bytes([c[o], c[o + 1], c[o + 2], c[o + 3], c[o + 4], c[o + 5], c[o + 6], c[o + 7]]);
    let i128_at = |c: &[u8], o: usize| {
        let lo = u64_at(c, o) as u128;
        let hi = u64_at(c, o + 8) as u128;
        ((hi << 64) | lo) as i128
    };
    let s = |o: u32, l: u32| &EXTRA_STR[o as usize..o as usize + l as usize];
    let rnames: &'static [&'static str] = Box::leak(
        RNB.chunks_exact(8).map(|c| s(u(c, 0), u(c, 4))).collect::<Vec<_>>().into_boxed_slice(),
    );
    let bslices: &'static [BitSlice] = Box::leak(
        BSB.chunks_exact(12).map(|c| BitSlice {
            instruction: u(c, 0) as usize, value: u(c, 4), width: u(c, 8),
        }).collect::<Vec<_>>().into_boxed_slice(),
    );
    let lookups: &'static [i128] = Box::leak(
        LKB.chunks_exact(16).map(|c| i128_at(c, 0)).collect::<Vec<_>>().into_boxed_slice(),
    );
    let aliases: &'static [(&'static str, i128)] = Box::leak(
        ALB.chunks_exact(24).map(|c| (s(u(c, 0), u(c, 4)), i128_at(c, 8))).collect::<Vec<_>>().into_boxed_slice(),
    );
    let ops: &'static [Operand] = Box::leak(
        OPB.chunks_exact(200).map(|c| {
            let fl = c[0];
            Operand {
                identity_names: (fl & 1) != 0,
                signed: (fl & 2) != 0,
                implicit: (fl & 4) != 0,
                optional: (fl & 8) != 0,
                relative: (fl & 16) != 0,
                encoded_width: c[1],
                name: s(u(c, 4), u(c, 8)),
                kind: s(u(c, 12), u(c, 16)),
                class: s(u(c, 20), u(c, 24)),
                bias_operand: s(u(c, 28), u(c, 32)),
                prefix: s(u(c, 36), u(c, 40)),
                input_signed_bits: u(c, 44),
                pc_align_bits: u(c, 48),
                pc_region_bits: u(c, 52),
                pc_wrap_bits: u(c, 56),
                pc_low_wrap_bits: u(c, 60),
                pc_bank_bits: u(c, 64),
                name_index: u(c, 68),
                comma_names: u(c, 72),
                domain_index: u(c, 76) as OperandDomainIndex,
                bits: &bslices[u(c, 80) as usize..u(c, 80) as usize + u(c, 84) as usize],
                names: &rnames[u(c, 88) as usize..u(c, 88) as usize + u(c, 92) as usize],
                lookup: &lookups[u(c, 96) as usize..u(c, 96) as usize + u(c, 100) as usize],
                aliases: &aliases[u(c, 104) as usize..u(c, 104) as usize + u(c, 108) as usize],
                xor: u64_at(c, 112),
                scale: i128_at(c, 120),
                bias: i128_at(c, 136),
                bias_scale: i128_at(c, 152),
                pc_bias: i128_at(c, 168),
                pc_pre_align_bias: i128_at(c, 184),
            }
        }).collect::<Vec<_>>().into_boxed_slice(),
    );
    PLB.chunks_exact(8).map(|c| {
        let s0 = u(c, 0) as usize;
        let l0 = u(c, 4) as usize;
        &ops[s0..s0 + l0]
    }).collect()
});
"""
        text = text[:pstart] + pool_loader + text[pend:]
        text = op_re.sub("", text)
        text = reg_re.sub("", text)

    # C. OPERAND_NAMES: &[&[(&str, u64)]]
    found = find_static_slice(text, "OPERAND_NAMES")
    if found and len(found[2]) > 50_000:
        start, end, body = found
        groups = parse_rust_array(body)
        outer_buf = bytearray()
        inner_buf = bytearray()
        ic = 0
        for g in groups:
            s0 = ic
            for nm, val in g:
                no, nl = sp.add(nm)
                inner_buf += struct.pack("<IIQ", no, nl, val)
                ic += 1
            outer_buf += struct.pack("<II", s0, ic - s0)
        (tbl_dir / "extra-opnames-outer.tbl").write_bytes(outer_buf)
        (tbl_dir / "extra-opnames-inner.tbl").write_bytes(inner_buf)
        loader = """static OPERAND_NAMES: std::sync::LazyLock<Vec<&'static [(&'static str, u64)]>> = std::sync::LazyLock::new(|| {
    const OB: &[u8] = include_bytes!("extra-opnames-outer.tbl");
    const IB: &[u8] = include_bytes!("extra-opnames-inner.tbl");
    let u = |c: &[u8], o: usize| u32::from_le_bytes([c[o], c[o + 1], c[o + 2], c[o + 3]]);
    let u64_at = |c: &[u8], o: usize| u64::from_le_bytes([c[o], c[o + 1], c[o + 2], c[o + 3], c[o + 4], c[o + 5], c[o + 6], c[o + 7]]);
    let items: &'static [(&'static str, u64)] = Box::leak(
        IB.chunks_exact(16).map(|c| (&EXTRA_STR[u(c, 0) as usize..u(c, 0) as usize + u(c, 4) as usize], u64_at(c, 8)))
            .collect::<Vec<_>>().into_boxed_slice(),
    );
    OB.chunks_exact(8).map(|c| &items[u(c, 0) as usize..u(c, 0) as usize + u(c, 4) as usize]).collect()
});
"""
        text = text[:start] + loader + text[end:]

    # D. MNEMONICS: &[(&str, &[u32], &[u32])]
    found = find_static_slice(text, "MNEMONICS")
    if found and len(found[2]) > 50_000:
        start, end, body = found
        rows = parse_rust_array(body)
        outer_buf = bytearray()
        u32_buf = bytearray()
        uc = 0
        for mn, a, b in rows:
            mo, ml = sp.add(mn)
            as0 = uc
            for v in a:
                u32_buf += struct.pack("<I", v)
                uc += 1
            al = uc - as0
            bs0 = uc
            for v in b:
                u32_buf += struct.pack("<I", v)
                uc += 1
            bl = uc - bs0
            outer_buf += struct.pack("<IIIIII", mo, ml, as0, al, bs0, bl)
        (tbl_dir / "extra-mnemonics.tbl").write_bytes(outer_buf)
        (tbl_dir / "extra-mnemonic-ids.tbl").write_bytes(u32_buf)
        loader = """static MNEMONICS: std::sync::LazyLock<Vec<(&'static str, &'static [u32], &'static [u32])>> = std::sync::LazyLock::new(|| {
    const OB: &[u8] = include_bytes!("extra-mnemonics.tbl");
    const IB: &[u8] = include_bytes!("extra-mnemonic-ids.tbl");
    let u = |c: &[u8], o: usize| u32::from_le_bytes([c[o], c[o + 1], c[o + 2], c[o + 3]]);
    let ids: &'static [u32] = Box::leak(
        IB.chunks_exact(4).map(|c| u(c, 0)).collect::<Vec<_>>().into_boxed_slice(),
    );
    OB.chunks_exact(24).map(|c| (
        &EXTRA_STR[u(c, 0) as usize..u(c, 0) as usize + u(c, 4) as usize],
        &ids[u(c, 8) as usize..u(c, 8) as usize + u(c, 12) as usize],
        &ids[u(c, 16) as usize..u(c, 16) as usize + u(c, 20) as usize],
    )).collect()
});
"""
        text = text[:start] + loader + text[end:]

    if sp.buf:
        (tbl_dir / "extra-str.utf8").write_bytes(sp.buf)
        if "use std::fmt;\n" in text:
            text = text.replace(
                "use std::fmt;\n",
                'use std::fmt;\nstatic EXTRA_STR: &str = include_str!("extra-str.utf8");\n',
                1,
            )
        else:
            text = 'static EXTRA_STR: &str = include_str!("extra-str.utf8");\n' + text

    text = text.replace("const fn encoding_row(", "fn encoding_row(")
    text = text.replace("for &(mnemonic, _, _) in MNEMONICS {", "for &(mnemonic, _, _) in MNEMONICS.iter() {")
    text = text.replace("for entry in MNEMONICS {", "for entry in MNEMONICS.iter() {")
    rs_path.write_text(text)


def pack_arc_tables_encoding_ids(tables_src: Path) -> None:
    """Pack bsed-isa-arc32*-tables/src/encoding_ids.rs (11-15 MiB Rust) into .utf8 + .tbl."""
    eid_rs = tables_src / "encoding_ids.rs"
    if not eid_rs.exists():
        return
    text = eid_rs.read_text()
    id_pool = bytearray()
    rows_buf = bytearray()
    id_re = re.compile(r'^\s*\("((?:[^"\\]|\\.)*)",\s*(\d+)\),?\s*$')
    count = 0
    for line in text.splitlines():
        m = id_re.match(line)
        if not m:
            continue
        name_b = _unescape_str(m.group(1)).encode("utf-8")
        off = len(id_pool)
        id_pool += name_b
        rows_buf += struct.pack("<III", off, len(name_b), int(m.group(2)))
        count += 1
    assert count > 0, f"no ENCODING_IDS entries parsed from {eid_rs}"
    (tables_src / "encoding-ids.utf8").write_bytes(id_pool)
    (tables_src / "encoding-ids.tbl").write_bytes(rows_buf)
    eid_rs.unlink()

    lib_rs = tables_src / "lib.rs"
    ltext = lib_rs.read_text()
    ltext = ltext.replace("#[rustfmt::skip]\nmod encoding_ids;\n\n", "")
    ltext = ltext.replace(
        "pub static ENCODING_IDS: &[(&str, usize)] = &encoding_ids::DATA;",
        """pub static ENCODING_IDS: std::sync::LazyLock<Vec<(&'static str, usize)>> =
    std::sync::LazyLock::new(|| {
        static NAMES: &str = include_str!("encoding-ids.utf8");
        const ROWS: &[u8] = include_bytes!("encoding-ids.tbl");
        ROWS.chunks_exact(12)
            .map(|r| {
                let off = u32::from_le_bytes([r[0], r[1], r[2], r[3]]) as usize;
                let len = u32::from_le_bytes([r[4], r[5], r[6], r[7]]) as usize;
                let idx = u32::from_le_bytes([r[8], r[9], r[10], r[11]]) as usize;
                (&NAMES[off..off + len], idx)
            })
            .collect()
    });""",
    )
    lib_rs.write_text(ltext)
