//! `bsed strings` — constant-memory streaming multi-encoding string extractor
//! with container section/VMA awareness and parallel directory traversal.
use std::{
    io::{self, IsTerminal, Read, Write},
    path::{Path, PathBuf},
    sync::Mutex,
};

use anyhow::{Result, ensure};
use ignore::{WalkBuilder, WalkState, overrides::OverrideBuilder};

use crate::{
    args::{StringEncodingMode, Strings},
    color::{ColorConfig, Palette},
    container::VmaMap,
    files,
    input::WindowInput,
};

const CHUNK_BYTES: usize = 64 * 1024;
const OUT_FLUSH_THRESHOLD: usize = 60 * 1024;
const HEX_LOWER: &[u8; 16] = b"0123456789abcdef";
/// Bound per-string memory so pathological multi-GB runs of printable bytes
/// still stream in O(1) RAM.
const MAX_STRING_BYTES: usize = 16 * 1024;

#[inline]
fn push_hex_prefixed_min8(buf: &mut Vec<u8>, value: u64) {
    buf.extend_from_slice(b"0x");
    let mut digits = [b'0'; 16];
    let mut v = value;
    let mut at = 16usize;
    while v != 0 {
        at -= 1;
        digits[at] = HEX_LOWER[(v & 0xf) as usize];
        v >>= 4;
    }
    buf.extend_from_slice(&digits[at.min(8)..]);
}

#[inline]
fn push_dec_u64(buf: &mut Vec<u8>, mut value: u64) {
    let mut digits = [0u8; 20];
    let mut at = 20usize;
    loop {
        at -= 1;
        digits[at] = b'0' + (value % 10) as u8;
        value /= 10;
        if value == 0 {
            break;
        }
    }
    buf.extend_from_slice(&digits[at..]);
}

#[inline]
fn push_json_str_bytes(buf: &mut Vec<u8>, bytes: &[u8]) {
    buf.push(b'"');
    let mut clean_start = 0usize;
    for (i, &b) in bytes.iter().enumerate() {
        let esc: Option<&[u8]> = match b {
            b'"' => Some(b"\\\""),
            b'\\' => Some(b"\\\\"),
            b'\t' => Some(b"\\t"),
            b'\n' => Some(b"\\n"),
            b'\r' => Some(b"\\r"),
            0x08 => Some(b"\\b"),
            0x0c => Some(b"\\f"),
            0x00..=0x1f => {
                if clean_start < i {
                    buf.extend_from_slice(&bytes[clean_start..i]);
                }
                buf.extend_from_slice(&[
                    b'\\',
                    b'u',
                    b'0',
                    b'0',
                    HEX_LOWER[(b >> 4) as usize],
                    HEX_LOWER[(b & 0xf) as usize],
                ]);
                clean_start = i + 1;
                None
            }
            _ => None,
        };
        if let Some(seq) = esc {
            if clean_start < i {
                buf.extend_from_slice(&bytes[clean_start..i]);
            }
            buf.extend_from_slice(seq);
            clean_start = i + 1;
        }
    }
    if clean_start < bytes.len() {
        buf.extend_from_slice(&bytes[clean_start..]);
    }
    buf.push(b'"');
}

#[inline]
fn swar_zero_mask(w: u64) -> u64 {
    const HI: u64 = 0x8080_8080_8080_8080;
    const LO: u64 = 0x7f7f_7f7f_7f7f_7f7f;
    !(((w & LO) + LO) | w) & HI
}

/// Exact lane-independent SWAR predicate: bit 7 of lane `k` (little-endian)
/// is `1` iff byte `k` is printable ASCII (`0x20..=0x7e` or `0x09`), with zero
/// cross-lane carry or borrow on all 256 byte values.
#[inline]
fn swar_printable_mask(w: u64) -> u64 {
    const HI: u64 = 0x8080_8080_8080_8080;
    const LO: u64 = 0x7f7f_7f7f_7f7f_7f7f;
    let lo = w & LO;
    let ascii = !w & HI;
    let ge_20 = (lo + 0x6060_6060_6060_6060) & HI;
    let lt_7f = !(lo + 0x0101_0101_0101_0101) & HI;
    let in_20_7e = ascii & ge_20 & lt_7f;
    let t = (w ^ 0x0909_0909_0909_0909) & LO;
    let eq_09 = !((t + LO) | w) & HI;
    in_20_7e | eq_09
}

#[inline]
fn find_first_printable(bytes: &[u8]) -> Option<usize> {
    let mut i = 0usize;
    let end = bytes.len();
    while i + 8 <= end {
        let w = u64::from_le_bytes(bytes[i..i + 8].try_into().expect("8 bytes"));
        let m = swar_printable_mask(w);
        if m != 0 {
            return Some(i + (m.trailing_zeros() >> 3) as usize);
        }
        i += 8;
    }
    while i < end {
        if is_printable_ascii(bytes[i]) {
            return Some(i);
        }
        i += 1;
    }
    None
}

#[inline]
fn find_first_non_printable(bytes: &[u8]) -> usize {
    const HI: u64 = 0x8080_8080_8080_8080;
    let mut i = 0usize;
    let end = bytes.len();
    while i + 8 <= end {
        let w = u64::from_le_bytes(bytes[i..i + 8].try_into().expect("8 bytes"));
        let m = swar_printable_mask(w);
        if m != HI {
            let non = (!m) & HI;
            return i + (non.trailing_zeros() >> 3) as usize;
        }
        i += 8;
    }
    while i < end {
        if !is_printable_ascii(bytes[i]) {
            return i;
        }
        i += 1;
    }
    end
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum FoundEncoding {
    Ascii,
    Utf8,
    Utf16Le,
    Utf16Be,
}

impl FoundEncoding {
    fn label(self) -> &'static str {
        match self {
            Self::Ascii => "ascii",
            Self::Utf8 => "utf8",
            Self::Utf16Le => "utf16le",
            Self::Utf16Be => "utf16be",
        }
    }
}

struct HitMeta {
    offset: u64,
    byte_len: usize,
    encoding: FoundEncoding,
    text_start: usize,
    text_end: usize,
}

struct HitBatch {
    metas: Vec<HitMeta>,
    arena: Vec<u8>,
    sorted: bool,
    last_key: (u64, usize, u8),
}

impl Default for HitBatch {
    fn default() -> Self {
        Self {
            metas: Vec::new(),
            arena: Vec::new(),
            sorted: true,
            last_key: (0, 0, 0),
        }
    }
}

impl HitBatch {
    #[inline]
    fn push(&mut self, offset: u64, byte_len: usize, encoding: FoundEncoding, text: &str) {
        self.push_bytes(offset, byte_len, encoding, text.as_bytes());
    }

    #[inline]
    fn push_bytes(&mut self, offset: u64, byte_len: usize, encoding: FoundEncoding, bytes: &[u8]) {
        let key = (offset, byte_len, encoding as u8);
        if !self.metas.is_empty() && key < self.last_key {
            self.sorted = false;
        }
        self.last_key = key;
        let text_start = self.arena.len();
        self.arena.extend_from_slice(bytes);
        let text_end = self.arena.len();
        self.metas.push(HitMeta {
            offset,
            byte_len,
            encoding,
            text_start,
            text_end,
        });
    }

    fn is_empty(&self) -> bool {
        self.metas.is_empty()
    }

    fn clear(&mut self) {
        self.metas.clear();
        self.arena.clear();
        self.sorted = true;
        self.last_key = (0, 0, 0);
    }
}

#[inline]
fn is_printable_ascii(b: u8) -> bool {
    (0x20..=0x7e).contains(&b) || b == b'\t'
}

#[inline]
fn is_printable_utf16_unit(u: u16) -> bool {
    (0x20..=0x7e).contains(&u) || u == 0x09
}

#[inline]
fn is_printable_char(c: char) -> bool {
    c == '\t' || (!c.is_control() && c != '\u{fffd}')
}

struct AsciiState {
    start: u64,
    buf: Vec<u8>,
}

impl AsciiState {
    fn new() -> Self {
        Self {
            start: 0,
            buf: Vec::new(),
        }
    }

    fn flush(&mut self, min_len: usize, out: &mut HitBatch) {
        if self.buf.len() >= min_len {
            out.push_bytes(self.start, self.buf.len(), FoundEncoding::Ascii, &self.buf);
        }
        self.buf.clear();
    }

    fn feed(&mut self, chunk_offset: u64, bytes: &[u8], min_len: usize, out: &mut HitBatch) {
        let mut i = 0usize;
        if !self.buf.is_empty() {
            let prefix_len = find_first_non_printable(bytes);
            if prefix_len == 0 {
                self.flush(min_len, out);
                i = 1;
            } else if self.buf.len() + prefix_len >= MAX_STRING_BYTES {
                let take = MAX_STRING_BYTES - self.buf.len();
                self.buf.extend_from_slice(&bytes[..take]);
                self.flush(min_len, out);
                i = take;
            } else if prefix_len == bytes.len() {
                self.buf.extend_from_slice(bytes);
                return;
            } else {
                self.buf.extend_from_slice(&bytes[..prefix_len]);
                self.flush(min_len, out);
                i = prefix_len + 1;
            }
        }
        while i < bytes.len() {
            let Some(rel_start) = find_first_printable(&bytes[i..]) else {
                break;
            };
            i += rel_start;
            let run_len = find_first_non_printable(&bytes[i..]);
            let mut s = &bytes[i..i + run_len];
            let mut s_off = chunk_offset + i as u64;
            while s.len() >= MAX_STRING_BYTES {
                if MAX_STRING_BYTES >= min_len {
                    out.push_bytes(
                        s_off,
                        MAX_STRING_BYTES,
                        FoundEncoding::Ascii,
                        &s[..MAX_STRING_BYTES],
                    );
                }
                s = &s[MAX_STRING_BYTES..];
                s_off += MAX_STRING_BYTES as u64;
            }
            if i + run_len < bytes.len() {
                if s.len() >= min_len {
                    out.push_bytes(s_off, s.len(), FoundEncoding::Ascii, s);
                }
                i += run_len + 1;
            } else {
                if !s.is_empty() {
                    self.start = s_off;
                    self.buf.extend_from_slice(s);
                }
                break;
            }
        }
    }
}

struct Utf8State {
    start: u64,
    buf: String,
    chars: usize,
    pending: [u8; 4],
    pending_len: usize,
    pending_start: u64,
}

impl Utf8State {
    fn new() -> Self {
        Self {
            start: 0,
            buf: String::new(),
            chars: 0,
            pending: [0; 4],
            pending_len: 0,
            pending_start: 0,
        }
    }

    fn flush(&mut self, min_len: usize, out: &mut HitBatch) {
        if self.chars >= min_len {
            out.push(self.start, self.buf.len(), FoundEncoding::Utf8, &self.buf);
        }
        self.buf.clear();
        self.chars = 0;
    }

    fn push_char(&mut self, off: u64, c: char, min_len: usize, out: &mut HitBatch) {
        if is_printable_char(c) {
            if self.buf.is_empty() {
                self.start = off;
            }
            self.buf.push(c);
            self.chars += 1;
            if self.buf.len() >= MAX_STRING_BYTES {
                self.flush(min_len, out);
            }
        } else if !self.buf.is_empty() {
            self.flush(min_len, out);
        }
    }

    fn feed(&mut self, chunk_offset: u64, bytes: &[u8], min_len: usize, out: &mut HitBatch) {
        let mut i = 0usize;
        while i < bytes.len() {
            if self.pending_len == 0 {
                let b = bytes[i];
                if b < 0x80 {
                    let off = chunk_offset + i as u64;
                    if is_printable_ascii(b) {
                        self.push_char(off, b as char, min_len, out);
                    } else if !self.buf.is_empty() {
                        self.flush(min_len, out);
                    }
                    i += 1;
                    continue;
                }
                let expected = if (0xc2..=0xdf).contains(&b) {
                    2
                } else if (0xe0..=0xef).contains(&b) {
                    3
                } else if (0xf0..=0xf4).contains(&b) {
                    4
                } else {
                    if !self.buf.is_empty() {
                        self.flush(min_len, out);
                    }
                    i += 1;
                    continue;
                };
                if i + expected <= bytes.len() {
                    if let Ok(s) = std::str::from_utf8(&bytes[i..i + expected])
                        && let Some(c) = s.chars().next()
                    {
                        self.push_char(chunk_offset + i as u64, c, min_len, out);
                        i += expected;
                        continue;
                    }
                    if !self.buf.is_empty() {
                        self.flush(min_len, out);
                    }
                    i += 1;
                    continue;
                }
                self.pending_start = chunk_offset + i as u64;
                self.pending_len = bytes.len() - i;
                self.pending[..self.pending_len].copy_from_slice(&bytes[i..]);
                break;
            } else {
                let b0 = self.pending[0];
                let expected = if (0xc2..=0xdf).contains(&b0) {
                    2
                } else if (0xe0..=0xef).contains(&b0) {
                    3
                } else {
                    4
                };
                let need = expected - self.pending_len;
                let take = need.min(bytes.len() - i);
                self.pending[self.pending_len..self.pending_len + take]
                    .copy_from_slice(&bytes[i..i + take]);
                self.pending_len += take;
                i += take;
                if self.pending_len == expected {
                    if let Ok(s) = std::str::from_utf8(&self.pending[..expected])
                        && let Some(c) = s.chars().next()
                    {
                        self.push_char(self.pending_start, c, min_len, out);
                        self.pending_len = 0;
                    } else {
                        if !self.buf.is_empty() {
                            self.flush(min_len, out);
                        }
                        // Retry trailing bytes from pending[1..]
                        let mut leftover = [0u8; 3];
                        let leftover_len = expected - 1;
                        leftover[..leftover_len].copy_from_slice(&self.pending[1..expected]);
                        let next_off = self.pending_start + 1;
                        self.pending_len = 0;
                        self.feed(next_off, &leftover[..leftover_len], min_len, out);
                    }
                }
            }
        }
    }

    fn finish(&mut self, min_len: usize, out: &mut HitBatch) {
        while self.pending_len > 0 {
            if !self.buf.is_empty() {
                self.flush(min_len, out);
            }
            let mut leftover = [0u8; 3];
            let leftover_len = self.pending_len - 1;
            leftover[..leftover_len].copy_from_slice(&self.pending[1..self.pending_len]);
            let next_off = self.pending_start + 1;
            self.pending_len = 0;
            if leftover_len > 0 {
                self.feed(next_off, &leftover[..leftover_len], min_len, out);
            }
        }
        self.flush(min_len, out);
    }
}

struct Utf16Phase {
    start: u64,
    buf: String,
    carry: Option<(u64, u8)>,
    little_endian: bool,
    encoding: FoundEncoding,
}

impl Utf16Phase {
    fn new(little_endian: bool) -> Self {
        Self {
            start: 0,
            buf: String::new(),
            carry: None,
            little_endian,
            encoding: if little_endian {
                FoundEncoding::Utf16Le
            } else {
                FoundEncoding::Utf16Be
            },
        }
    }

    fn flush(&mut self, min_len: usize, out: &mut HitBatch) {
        if self.buf.len() >= min_len {
            out.push(self.start, self.buf.len() * 2, self.encoding, &self.buf);
        }
        self.buf.clear();
    }

    fn push_pair(&mut self, off: u64, lo: u8, hi: u8, min_len: usize, out: &mut HitBatch) {
        let unit = if self.little_endian {
            u16::from_le_bytes([lo, hi])
        } else {
            u16::from_be_bytes([lo, hi])
        };
        if is_printable_utf16_unit(unit) {
            if self.buf.is_empty() {
                self.start = off;
            }
            self.buf.push(unit as u8 as char);
            if self.buf.len() * 2 >= MAX_STRING_BYTES {
                self.flush(min_len, out);
            }
        } else if !self.buf.is_empty() {
            self.flush(min_len, out);
        }
    }

    fn feed(
        &mut self,
        chunk_offset: u64,
        bytes: &[u8],
        phase: u64,
        min_len: usize,
        out: &mut HitBatch,
    ) {
        let mut i = 0usize;
        if let Some((carry_off, carry_b)) = self.carry.take() {
            if let Some(&b1) = bytes.first() {
                self.push_pair(carry_off, carry_b, b1, min_len, out);
                i = 1;
            } else {
                self.carry = Some((carry_off, carry_b));
                return;
            }
        } else if !bytes.is_empty() && (chunk_offset & 1) != phase {
            i = 1;
        }
        while i + 1 < bytes.len() {
            if self.buf.is_empty() && i + 8 <= bytes.len() {
                let w = u64::from_le_bytes(bytes[i..i + 8].try_into().expect("8 bytes"));
                let printable = swar_printable_mask(w);
                let zeros = swar_zero_mask(w);
                let valid_pairs = if self.little_endian {
                    (printable & 0x0080_0080_0080_0080) & ((zeros & 0x8000_8000_8000_8000) >> 8)
                } else {
                    (zeros & 0x0080_0080_0080_0080) & ((printable & 0x8000_8000_8000_8000) >> 8)
                };
                if valid_pairs == 0 {
                    i += 8;
                    continue;
                }
                i += ((valid_pairs.trailing_zeros() >> 3) & !1) as usize;
            }
            self.push_pair(
                chunk_offset + i as u64,
                bytes[i],
                bytes[i + 1],
                min_len,
                out,
            );
            i += 2;
        }
        if i < bytes.len() {
            self.carry = Some((chunk_offset + i as u64, bytes[i]));
        }
    }

    fn finish(&mut self, min_len: usize, out: &mut HitBatch) {
        self.carry = None;
        self.flush(min_len, out);
    }
}

struct Scanner {
    min_len: usize,
    ascii: Option<AsciiState>,
    utf8: Option<Utf8State>,
    utf16le: Option<[Utf16Phase; 2]>,
    utf16be: Option<[Utf16Phase; 2]>,
}

impl Scanner {
    fn new(mode: StringEncodingMode, min_len: usize) -> Self {
        let (ascii, utf8, le, be) = match mode {
            StringEncodingMode::Ascii => (true, false, false, false),
            StringEncodingMode::Utf8 => (false, true, false, false),
            StringEncodingMode::Utf16le => (false, false, true, false),
            StringEncodingMode::Utf16be => (false, false, false, true),
            StringEncodingMode::Both => (true, false, true, false),
            StringEncodingMode::All => (false, true, true, true),
        };
        Self {
            min_len,
            ascii: ascii.then(AsciiState::new),
            utf8: utf8.then(Utf8State::new),
            utf16le: le.then(|| [Utf16Phase::new(true), Utf16Phase::new(true)]),
            utf16be: be.then(|| [Utf16Phase::new(false), Utf16Phase::new(false)]),
        }
    }

    fn feed(&mut self, offset: u64, bytes: &[u8], out: &mut HitBatch) {
        if let Some(s) = &mut self.ascii {
            s.feed(offset, bytes, self.min_len, out);
        }
        if let Some(s) = &mut self.utf8 {
            s.feed(offset, bytes, self.min_len, out);
        }
        if let Some([p0, p1]) = &mut self.utf16le {
            p0.feed(offset, bytes, 0, self.min_len, out);
            p1.feed(offset, bytes, 1, self.min_len, out);
        }
        if let Some([p0, p1]) = &mut self.utf16be {
            p0.feed(offset, bytes, 0, self.min_len, out);
            p1.feed(offset, bytes, 1, self.min_len, out);
        }
    }

    fn finish(&mut self, out: &mut HitBatch) {
        if let Some(s) = &mut self.ascii {
            s.flush(self.min_len, out);
        }
        if let Some(s) = &mut self.utf8 {
            s.finish(self.min_len, out);
        }
        if let Some([p0, p1]) = &mut self.utf16le {
            p0.finish(self.min_len, out);
            p1.finish(self.min_len, out);
        }
        if let Some([p0, p1]) = &mut self.utf16be {
            p0.finish(self.min_len, out);
            p1.finish(self.min_len, out);
        }
    }

    /// Earliest file offset of any still-open string run or partial multibyte
    /// sequence across all enabled encoding scanners. Hits at or after this
    /// offset must be held back until open runs resolve so output order across
    /// 64 KiB chunk boundaries is strictly monotonic.
    fn min_active_start(&self) -> Option<u64> {
        let mut earliest: Option<u64> = None;
        let mut observe = |off: u64| {
            earliest = Some(earliest.map_or(off, |cur| cur.min(off)));
        };
        if let Some(s) = &self.ascii
            && !s.buf.is_empty()
        {
            observe(s.start);
        }
        if let Some(s) = &self.utf8 {
            if !s.buf.is_empty() {
                observe(s.start);
            } else if s.pending_len > 0 {
                observe(s.pending_start);
            }
        }
        for phases in [&self.utf16le, &self.utf16be].into_iter().flatten() {
            for p in phases {
                if !p.buf.is_empty() {
                    observe(p.start);
                } else if let Some((carry_off, _)) = p.carry {
                    observe(carry_off);
                }
            }
        }
        earliest
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_hits(
    hits: &mut HitBatch,
    deferred: &mut HitBatch,
    flush_before: Option<u64>,
    args: &Strings,
    path_bytes: &[u8],
    json_path: &[u8],
    show_path: bool,
    vma_map: Option<&VmaMap>,
    vma_delta: Option<u64>,
    palette: Palette,
    emitted: &mut u64,
    out_buf: &mut Vec<u8>,
    out: &mut dyn Write,
) -> Result<bool> {
    if hits.is_empty() {
        return Ok(false);
    }
    if !hits.sorted {
        hits.metas
            .sort_unstable_by_key(|h| (h.offset, h.byte_len, h.encoding as u8));
        hits.sorted = true;
    }
    let ready = match flush_before {
        Some(barrier) => hits.metas.partition_point(|h| h.offset < barrier),
        None => hits.metas.len(),
    };
    if ready == 0 {
        return Ok(false);
    }
    let limit = args.max_count.unwrap_or(u64::MAX);
    let p = palette;
    let mut reached_limit = false;
    for meta in &hits.metas[..ready] {
        if *emitted >= limit {
            reached_limit = true;
            break;
        }
        let text = &hits.arena[meta.text_start..meta.text_end];
        let vma = vma_map
            .and_then(|m| m.resolve(meta.offset))
            .or_else(|| vma_delta.map(|d| meta.offset.wrapping_add(d)));
        if args.json {
            out_buf.extend_from_slice(b"{\"path\":");
            out_buf.extend_from_slice(json_path);
            out_buf.extend_from_slice(b",\"offset\":");
            push_dec_u64(out_buf, meta.offset);
            out_buf.extend_from_slice(b",\"length\":");
            push_dec_u64(out_buf, meta.byte_len as u64);
            out_buf.extend_from_slice(b",\"encoding\":\"");
            out_buf.extend_from_slice(meta.encoding.label().as_bytes());
            out_buf.extend_from_slice(b"\",\"text\":");
            push_json_str_bytes(out_buf, text);
            if let Some(v) = vma {
                out_buf.extend_from_slice(b",\"vma\":");
                push_dec_u64(out_buf, v);
            }
            out_buf.extend_from_slice(b"}\n");
        } else if args.plain {
            out_buf.extend_from_slice(text);
            out_buf.push(b'\n');
        } else if !p.enabled {
            if show_path {
                out_buf.extend_from_slice(path_bytes);
                out_buf.push(b':');
            }
            let coord = if args.vma {
                vma.unwrap_or(meta.offset)
            } else {
                meta.offset
            };
            push_hex_prefixed_min8(out_buf, coord);
            out_buf.extend_from_slice(b" [");
            out_buf.extend_from_slice(meta.encoding.label().as_bytes());
            out_buf.extend_from_slice(b"] ");
            out_buf.extend_from_slice(text);
            out_buf.push(b'\n');
        } else {
            if show_path {
                out_buf.extend_from_slice(p.magenta().as_bytes());
                out_buf.extend_from_slice(path_bytes);
                out_buf.extend_from_slice(p.reset().as_bytes());
                out_buf.extend_from_slice(p.dim().as_bytes());
                out_buf.push(b':');
                out_buf.extend_from_slice(p.reset().as_bytes());
            }
            let coord = if args.vma {
                vma.unwrap_or(meta.offset)
            } else {
                meta.offset
            };
            out_buf.extend_from_slice(p.cyan().as_bytes());
            push_hex_prefixed_min8(out_buf, coord);
            out_buf.extend_from_slice(p.reset().as_bytes());
            out_buf.push(b' ');
            out_buf.extend_from_slice(p.dim().as_bytes());
            out_buf.push(b'[');
            out_buf.extend_from_slice(meta.encoding.label().as_bytes());
            out_buf.push(b']');
            out_buf.extend_from_slice(p.reset().as_bytes());
            out_buf.push(b' ');
            out_buf.extend_from_slice(p.green().as_bytes());
            out_buf.extend_from_slice(text);
            out_buf.extend_from_slice(p.reset().as_bytes());
            out_buf.push(b'\n');
        }
        if out_buf.len() >= OUT_FLUSH_THRESHOLD {
            out.write_all(out_buf)?;
            out_buf.clear();
        }
        *emitted += 1;
        if *emitted >= limit {
            reached_limit = true;
            break;
        }
    }
    if ready == hits.metas.len() || reached_limit {
        hits.clear();
    } else {
        deferred.clear();
        for meta in &hits.metas[ready..] {
            let text = &hits.arena[meta.text_start..meta.text_end];
            deferred.push_bytes(meta.offset, meta.byte_len, meta.encoding, text);
        }
        std::mem::swap(hits, deferred);
    }
    Ok(reached_limit)
}

fn scan_file(
    args: &Strings,
    path: &Path,
    show_path: bool,
    palette: Palette,
    out: &mut dyn Write,
) -> Result<bool> {
    let (mut reader, start_offset, mut vma_map, vma_delta): (
        Box<dyn Read>,
        u64,
        Option<VmaMap>,
        Option<u64>,
    ) = if let Some(sec_name) = &args.section {
        let prepared = files::prepare_seekable(path)?;
        let sec = crate::container::resolve_section_input(
            &prepared,
            path,
            sec_name,
            args.arch.as_deref(),
        )?;
        let (abs_offset, eff_len, eff_vma) = crate::container::apply_section_range(
            &sec,
            args.range.offset.unwrap_or(0),
            args.range.length,
        )?;
        (
            Box::new(prepared.reader(abs_offset, Some(eff_len))?),
            abs_offset,
            None,
            Some(eff_vma.wrapping_sub(abs_offset)),
        )
    } else if files::stdin_path(path) && (args.vma || args.json) {
        let start = args.range.offset.unwrap_or(0);
        let requested_end = args
            .range
            .length
            .map_or(u64::MAX, |len| start.saturating_add(len));
        let mut input = WindowInput::open(path, start..requested_end)?;
        let mut map = if let Some(view) = input.try_prepared_view() {
            crate::container::load_vma_map_input(&view)
        } else {
            let (prefix, complete) =
                input.peek_pipe_prefix(crate::input::PIPE_HEADER_PREFIX_BYTES)?;
            crate::container::load_vma_map_prefix(prefix, complete)
        };
        if let Some(m) = map.as_mut()
            && m.has_pending_slices()
        {
            input.advance_to_window_observing(|off, chunk| m.ingest_stream_bytes(off, chunk))?;
        }
        (input.into_window_reader(requested_end)?, start, map, None)
    } else {
        let vma_map = if (args.vma || args.json) && !files::stdin_path(path) {
            crate::container::load_vma_map_file(path)
        } else {
            None
        };
        let start = args.range.offset.unwrap_or(0);
        (
            Box::new(files::reader(path, start, args.range.length)?),
            start,
            vma_map,
            None,
        )
    };

    let path_str = path.to_string_lossy();
    if matches!(args.encoding, StringEncodingMode::Ascii) {
        return scan_file_ascii_direct(
            &mut *reader,
            start_offset,
            vma_map.as_mut(),
            vma_delta,
            args,
            &path_str,
            show_path,
            palette,
            out,
        );
    }
    let mut out_buf = Vec::with_capacity(64 * 1024);
    let path_bytes = path_str.as_bytes();
    let mut json_path = Vec::new();
    if args.json {
        push_json_str_bytes(&mut json_path, path_bytes);
    }
    let mut scanner = Scanner::new(args.encoding, args.min_len);
    let mut buf = vec![0u8; CHUNK_BYTES];
    let mut hits = HitBatch::default();
    let mut deferred = HitBatch::default();
    let mut off = start_offset;
    let mut emitted = 0u64;

    loop {
        let n = match reader.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e.into()),
        };
        if let Some(m) = vma_map.as_mut()
            && m.has_pending_slices()
        {
            m.ingest_stream_bytes(off, &buf[..n]);
        }
        scanner.feed(off, &buf[..n], &mut hits);
        off = off.saturating_add(n as u64);
        if emit_hits(
            &mut hits,
            &mut deferred,
            scanner.min_active_start(),
            args,
            path_bytes,
            &json_path,
            show_path,
            vma_map.as_ref(),
            vma_delta,
            palette,
            &mut emitted,
            &mut out_buf,
            out,
        )? {
            if !out_buf.is_empty() {
                out.write_all(&out_buf)?;
            }
            return Ok(emitted > 0);
        }
    }
    scanner.finish(&mut hits);
    let _ = emit_hits(
        &mut hits,
        &mut deferred,
        None,
        args,
        path_bytes,
        &json_path,
        show_path,
        vma_map.as_ref(),
        vma_delta,
        palette,
        &mut emitted,
        &mut out_buf,
        out,
    )?;
    if !out_buf.is_empty() {
        out.write_all(&out_buf)?;
    }
    Ok(emitted > 0)
}

#[allow(clippy::too_many_arguments)]
fn scan_file_ascii_direct(
    reader: &mut dyn Read,
    start_offset: u64,
    mut vma_map: Option<&mut VmaMap>,
    vma_delta: Option<u64>,
    args: &Strings,
    path_str: &str,
    show_path: bool,
    palette: Palette,
    out: &mut dyn Write,
) -> Result<bool> {
    let mut out_buf = Vec::with_capacity(64 * 1024);
    let mut buf = vec![0u8; CHUNK_BYTES];
    let mut carry = Vec::new();
    let mut carry_start = 0u64;
    let mut off = start_offset;
    let mut emitted = 0u64;
    let limit = args.max_count.unwrap_or(u64::MAX);
    let min_len = args.min_len;
    let path_bytes = path_str.as_bytes();
    let json = args.json;
    let plain = args.plain;
    let want_vma = args.vma;
    let p = palette;
    let mut json_path = Vec::new();
    if json {
        push_json_str_bytes(&mut json_path, path_bytes);
    }

    let emit_run = |run_start: u64,
                    run: &[u8],
                    vma_map: Option<&VmaMap>,
                    emitted: &mut u64,
                    out_buf: &mut Vec<u8>,
                    out: &mut dyn Write|
     -> Result<bool> {
        if run.len() < min_len {
            return Ok(false);
        }
        if *emitted >= limit {
            return Ok(true);
        }
        if json {
            let vma = vma_map
                .and_then(|m| m.resolve(run_start))
                .or_else(|| vma_delta.map(|d| run_start.wrapping_add(d)));
            out_buf.extend_from_slice(b"{\"path\":");
            out_buf.extend_from_slice(&json_path);
            out_buf.extend_from_slice(b",\"offset\":");
            push_dec_u64(out_buf, run_start);
            out_buf.extend_from_slice(b",\"length\":");
            push_dec_u64(out_buf, run.len() as u64);
            out_buf.extend_from_slice(b",\"encoding\":\"ascii\",\"text\":");
            push_json_str_bytes(out_buf, run);
            if let Some(v) = vma {
                out_buf.extend_from_slice(b",\"vma\":");
                push_dec_u64(out_buf, v);
            }
            out_buf.extend_from_slice(b"}\n");
        } else if plain {
            out_buf.extend_from_slice(run);
            out_buf.push(b'\n');
        } else if !p.enabled {
            if show_path {
                out_buf.extend_from_slice(path_bytes);
                out_buf.push(b':');
            }
            let coord = if want_vma {
                vma_map
                    .and_then(|m| m.resolve(run_start))
                    .or_else(|| vma_delta.map(|d| run_start.wrapping_add(d)))
                    .unwrap_or(run_start)
            } else {
                run_start
            };
            push_hex_prefixed_min8(out_buf, coord);
            out_buf.extend_from_slice(b" [ascii] ");
            out_buf.extend_from_slice(run);
            out_buf.push(b'\n');
        } else {
            if show_path {
                out_buf.extend_from_slice(p.magenta().as_bytes());
                out_buf.extend_from_slice(path_bytes);
                out_buf.extend_from_slice(p.reset().as_bytes());
                out_buf.extend_from_slice(p.dim().as_bytes());
                out_buf.push(b':');
                out_buf.extend_from_slice(p.reset().as_bytes());
            }
            let coord = if want_vma {
                vma_map
                    .and_then(|m| m.resolve(run_start))
                    .or_else(|| vma_delta.map(|d| run_start.wrapping_add(d)))
                    .unwrap_or(run_start)
            } else {
                run_start
            };
            out_buf.extend_from_slice(p.cyan().as_bytes());
            push_hex_prefixed_min8(out_buf, coord);
            out_buf.extend_from_slice(p.reset().as_bytes());
            out_buf.push(b' ');
            out_buf.extend_from_slice(p.dim().as_bytes());
            out_buf.extend_from_slice(b"[ascii]");
            out_buf.extend_from_slice(p.reset().as_bytes());
            out_buf.push(b' ');
            out_buf.extend_from_slice(p.green().as_bytes());
            out_buf.extend_from_slice(run);
            out_buf.extend_from_slice(p.reset().as_bytes());
            out_buf.push(b'\n');
        }
        if out_buf.len() >= OUT_FLUSH_THRESHOLD {
            out.write_all(out_buf)?;
            out_buf.clear();
        }
        *emitted += 1;
        Ok(*emitted >= limit)
    };

    let mut reached_limit = false;
    'chunks: loop {
        let n = match reader.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e.into()),
        };
        let chunk = &buf[..n];
        if let Some(m) = vma_map.as_deref_mut()
            && m.has_pending_slices()
        {
            m.ingest_stream_bytes(off, chunk);
        }
        let vma_ref = vma_map.as_deref();
        let mut i = 0usize;
        if !carry.is_empty() {
            let prefix_len = find_first_non_printable(chunk);
            if prefix_len == 0 {
                if emit_run(
                    carry_start,
                    &carry,
                    vma_ref,
                    &mut emitted,
                    &mut out_buf,
                    out,
                )? {
                    reached_limit = true;
                    break 'chunks;
                }
                carry.clear();
                i = 1;
            } else if carry.len() + prefix_len >= MAX_STRING_BYTES {
                let take = MAX_STRING_BYTES - carry.len();
                carry.extend_from_slice(&chunk[..take]);
                if emit_run(
                    carry_start,
                    &carry,
                    vma_ref,
                    &mut emitted,
                    &mut out_buf,
                    out,
                )? {
                    reached_limit = true;
                    break 'chunks;
                }
                carry.clear();
                i = take;
            } else if prefix_len == chunk.len() {
                carry.extend_from_slice(chunk);
                off = off.saturating_add(n as u64);
                continue;
            } else {
                carry.extend_from_slice(&chunk[..prefix_len]);
                if emit_run(
                    carry_start,
                    &carry,
                    vma_ref,
                    &mut emitted,
                    &mut out_buf,
                    out,
                )? {
                    reached_limit = true;
                    break 'chunks;
                }
                carry.clear();
                i = prefix_len + 1;
            }
        }
        while i < chunk.len() {
            let Some(rel_start) = find_first_printable(&chunk[i..]) else {
                break;
            };
            i += rel_start;
            let run_len = find_first_non_printable(&chunk[i..]);
            let mut s = &chunk[i..i + run_len];
            let mut s_off = off + i as u64;
            while s.len() >= MAX_STRING_BYTES {
                if emit_run(
                    s_off,
                    &s[..MAX_STRING_BYTES],
                    vma_ref,
                    &mut emitted,
                    &mut out_buf,
                    out,
                )? {
                    reached_limit = true;
                    break 'chunks;
                }
                s = &s[MAX_STRING_BYTES..];
                s_off += MAX_STRING_BYTES as u64;
            }
            if i + run_len < chunk.len() {
                if emit_run(s_off, s, vma_ref, &mut emitted, &mut out_buf, out)? {
                    reached_limit = true;
                    break 'chunks;
                }
                i += run_len + 1;
            } else {
                if !s.is_empty() {
                    carry_start = s_off;
                    carry.extend_from_slice(s);
                }
                break;
            }
        }
        off = off.saturating_add(n as u64);
    }
    if !reached_limit && !carry.is_empty() {
        let _ = emit_run(
            carry_start,
            &carry,
            vma_map.as_deref(),
            &mut emitted,
            &mut out_buf,
            out,
        )?;
    }
    if !out_buf.is_empty() {
        out.write_all(&out_buf)?;
    }
    Ok(emitted > 0)
}

pub fn run(
    mut args: Strings,
    color: ColorConfig,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<u8> {
    ensure!(args.min_len >= 1, "--min-len must be at least 1");
    if args.paths.is_empty() {
        args.paths.push(PathBuf::from(if io::stdin().is_terminal() {
            "."
        } else {
            "-"
        }));
    }
    ensure!(
        args.paths.iter().filter(|p| files::stdin_path(p)).count() <= 1,
        "stdin can be read only once"
    );

    let has_dir = args
        .paths
        .iter()
        .any(|p| !files::stdin_path(p) && p.is_dir());
    let has_stdin = args.paths.iter().any(|p| files::stdin_path(p));
    let show_path = args.paths.len() > 1 || has_dir;
    let direct_files = !has_dir && args.glob.is_empty();
    let use_parallel = has_dir && !has_stdin && args.threads != 1;

    let mut walk = if direct_files {
        None
    } else {
        let glob_root = if args.paths.len() == 1 && args.paths[0].is_dir() {
            args.paths[0].as_path()
        } else {
            Path::new(".")
        };
        let mut globs = OverrideBuilder::new(glob_root);
        for glob in &args.glob {
            globs.add(glob)?;
        }
        let mut walk = WalkBuilder::new(&args.paths[0]);
        for path in &args.paths[1..] {
            walk.add(path);
        }
        walk.standard_filters(!args.no_ignore)
            .hidden(!args.hidden)
            .follow_links(args.follow)
            .overrides(globs.build()?)
            .skip_stdout(args.output.as_deref().is_none_or(files::stdin_path));
        if use_parallel {
            walk.threads(args.threads);
        } else {
            walk.sort_by_file_path(Path::cmp);
        }
        Some(walk)
    };

    let palette = if args.json || args.plain {
        Palette::disabled()
    } else {
        color.for_output(args.output.as_deref())
    };
    let err_palette = color.stderr();
    let mut status = 1;

    files::output_if(args.output.as_deref(), out, None, |out, stage| {
        if let (Some(walk), Some(stage)) = (&mut walk, stage) {
            let stage = stage.to_owned();
            let follow = args.follow;
            walk.filter_entry(move |entry| {
                (entry.path().file_name() != stage.file_name() && !follow)
                    || !entry.path().canonicalize().is_ok_and(|path| path == stage)
            });
        }

        let mut found = false;
        let mut failed = false;

        match walk {
            None => {
                for raw_path in &args.paths {
                    let path = if files::stdin_path(raw_path) {
                        Path::new("-")
                    } else {
                        raw_path.as_path()
                    };
                    match scan_file(&args, path, show_path, palette, out) {
                        Ok(hit) => found |= hit,
                        Err(error) => {
                            writeln!(err, "{}", format_path_error(err_palette, path, &error))?;
                            failed = true;
                        }
                    }
                }
            }
            Some(walk) if use_parallel => {
                struct FileOutcome {
                    path: PathBuf,
                    output: Vec<u8>,
                    errors: Vec<String>,
                    found: bool,
                    failed: bool,
                }

                let outcomes: Mutex<Vec<FileOutcome>> = Mutex::new(Vec::new());
                let args_ref = &args;
                walk.build_parallel().run(|| {
                    let outcomes = &outcomes;
                    Box::new(move |entry| {
                        let entry = match entry {
                            Ok(entry) => entry,
                            Err(error) => {
                                if let Ok(mut g) = outcomes.lock() {
                                    g.push(FileOutcome {
                                        path: PathBuf::new(),
                                        output: Vec::new(),
                                        errors: vec![format_walk_error(err_palette, &error)],
                                        found: false,
                                        failed: true,
                                    });
                                }
                                return WalkState::Continue;
                            }
                        };
                        if !(entry.is_stdin()
                            || entry.file_type().is_some_and(|t| t.is_file())
                            || (entry.depth() == 0
                                && std::fs::metadata(entry.path()).is_ok_and(|m| !m.is_dir())))
                        {
                            return WalkState::Continue;
                        }
                        let path = entry.path().to_path_buf();
                        let mut buf = Vec::new();
                        let mut errors = Vec::new();
                        let mut entry_failed = false;
                        let entry_found =
                            match scan_file(args_ref, &path, show_path, palette, &mut buf) {
                                Ok(hit) => hit,
                                Err(error) => {
                                    errors.push(format_path_error(err_palette, &path, &error));
                                    entry_failed = true;
                                    false
                                }
                            };
                        if let Ok(mut g) = outcomes.lock() {
                            g.push(FileOutcome {
                                path,
                                output: buf,
                                errors,
                                found: entry_found,
                                failed: entry_failed,
                            });
                        }
                        WalkState::Continue
                    })
                });

                let mut results = outcomes
                    .into_inner()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                results.sort_by(|a, b| a.path.cmp(&b.path));
                for item in results {
                    for line in item.errors {
                        writeln!(err, "{line}")?;
                    }
                    if !item.output.is_empty() {
                        out.write_all(&item.output)?;
                    }
                    found |= item.found;
                    failed |= item.failed;
                }
            }
            Some(walk) => {
                for entry in walk.build() {
                    let entry = match entry {
                        Ok(entry) => entry,
                        Err(error) => {
                            writeln!(err, "{}", format_walk_error(err_palette, &error))?;
                            failed = true;
                            continue;
                        }
                    };
                    if !(entry.is_stdin()
                        || entry.file_type().is_some_and(|t| t.is_file())
                        || (entry.depth() == 0
                            && std::fs::metadata(entry.path()).is_ok_and(|m| !m.is_dir())))
                    {
                        continue;
                    }
                    let path = if entry.is_stdin() {
                        Path::new("-")
                    } else {
                        entry.path()
                    };
                    match scan_file(&args, path, show_path, palette, out) {
                        Ok(hit) => found |= hit,
                        Err(error) => {
                            writeln!(
                                err,
                                "{}",
                                format_path_error(err_palette, entry.path(), &error)
                            )?;
                            failed = true;
                        }
                    }
                }
            }
        }

        status = if failed {
            2
        } else if found {
            0
        } else {
            1
        };
        Ok(!failed && found)
    })?;

    Ok(status)
}

fn format_walk_error(err_palette: Palette, error: &ignore::Error) -> String {
    let raw = error.to_string();
    let clean = if let Some((head, tail)) = raw.split_once(": IO error for operation on ")
        && let Some(rest) = tail.strip_prefix(head)
    {
        format!("{head}{rest}")
    } else {
        raw
    };
    format!(
        "{}bsed:{} {clean}",
        err_palette.bold_red(),
        err_palette.reset()
    )
}

fn format_path_error(err_palette: Palette, path: &Path, error: &anyhow::Error) -> String {
    let msg = format!("{error:#}");
    let display = path.display().to_string();
    let prefix = format!("{display}: ");
    let open_prefix = format!("open {display}: ");
    let read_prefix = format!("read {display}: ");
    let ignore_marker = format!("operation on {display}: ");
    if msg.starts_with(&prefix)
        || msg.starts_with(&open_prefix)
        || msg.starts_with(&read_prefix)
        || msg.contains(&ignore_marker)
    {
        format!(
            "{}bsed:{} {msg}",
            err_palette.bold_red(),
            err_palette.reset()
        )
    } else {
        format!(
            "{}bsed:{} {prefix}{msg}",
            err_palette.bold_red(),
            err_palette.reset()
        )
    }
}

#[cfg(test)]
mod swar_tests {
    use super::*;

    #[test]
    fn swar_printable_mask_matches_scalar_for_all_bytes_and_carry_neighbors() {
        for b in 0u8..=255 {
            for neighbor in [0x00u8, 0x08, 0x09, 0x1f, 0x20, 0x7e, 0x7f, 0x80, 0x89, 0xff] {
                let bytes = [b, neighbor, b, neighbor, neighbor, b, 0x00, 0xff];
                let w = u64::from_le_bytes(bytes);
                let mask = swar_printable_mask(w);
                for (lane, &byte) in bytes.iter().enumerate() {
                    let swar_bit = ((mask >> (lane * 8 + 7)) & 1) == 1;
                    assert_eq!(
                        swar_bit,
                        is_printable_ascii(byte),
                        "mismatch for byte {byte:#04x} with neighbor {neighbor:#04x} at lane {lane}"
                    );
                }
            }
        }
    }

    #[test]
    fn swar_zero_mask_matches_scalar_for_all_bytes() {
        for b in 0u8..=255 {
            for neighbor in [0x00u8, 0x01, 0x7f, 0x80, 0xff] {
                let bytes = [b, neighbor, 0x00, b, neighbor, 0x01, b, 0xff];
                let w = u64::from_le_bytes(bytes);
                let mask = swar_zero_mask(w);
                for (lane, &byte) in bytes.iter().enumerate() {
                    let swar_bit = ((mask >> (lane * 8 + 7)) & 1) == 1;
                    assert_eq!(swar_bit, byte == 0);
                }
            }
        }
    }

    #[test]
    fn push_json_str_bytes_matches_serde_json() {
        for s in ["hello", "a\"b\\c\td\ne\rf\x08\x0c\x01\x1f", "café🦀日本語"] {
            let mut buf = Vec::new();
            push_json_str_bytes(&mut buf, s.as_bytes());
            assert_eq!(
                std::str::from_utf8(&buf).unwrap(),
                serde_json::to_string(s).unwrap()
            );
        }
    }
}
