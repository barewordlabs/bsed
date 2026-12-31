//! Pure, bounded byte operations for the retained host evaluator.

mod cca;
mod cursor;
pub use cursor::owned_byte_type;
mod disfilter;
mod lzmat;
mod nrv;

use crate::{BsedError, value_model::Value};
use bytes::Bytes;
use im::OrdMap;
use std::{borrow::Cow, cell::Cell, io::Read, ops::Range};

pub const HOST_BYTE_LIMIT: usize = 64 * 1024 * 1024;
const PAGE: usize = 1024;
const MAX_LEB128_BYTES: usize = 10;
const INLINE_BYTE_VALUE: usize = 24;

#[derive(Clone, Debug)]
enum ByteStorage {
    Inline([u8; INLINE_BYTE_VALUE]),
    Heap {
        base: Bytes,
        pages: Option<Box<OrdMap<usize, Bytes>>>,
    },
}

/// An immutable byte range. Small slices stay inline without heap allocation,
/// larger slices borrow backing storage, and page overlays allocate lazily only
/// when written.
#[derive(Clone, Debug)]
pub(super) struct ByteValue {
    storage: ByteStorage,
    start: usize,
    len: usize,
}
impl From<Vec<u8>> for ByteValue {
    fn from(value: Vec<u8>) -> Self {
        let len = value.len();
        if len <= INLINE_BYTE_VALUE {
            let mut buf = [0u8; INLINE_BYTE_VALUE];
            buf[..len].copy_from_slice(&value);
            Self {
                storage: ByteStorage::Inline(buf),
                start: 0,
                len,
            }
        } else {
            Self {
                storage: ByteStorage::Heap {
                    base: Bytes::from(value),
                    pages: None,
                },
                start: 0,
                len,
            }
        }
    }
}
impl PartialEq for ByteValue {
    fn eq(&self, other: &Self) -> bool {
        self.len == other.len
            && match (self.contiguous(), other.contiguous()) {
                (Some(a), Some(b)) => a == b,
                _ => (0..self.len).all(|i| self.get(i) == other.get(i)),
            }
    }
}
impl Eq for ByteValue {}

impl ByteValue {
    pub(super) fn from_slice(bytes: &[u8]) -> Self {
        let len = bytes.len();
        if len <= INLINE_BYTE_VALUE {
            let mut buf = [0u8; INLINE_BYTE_VALUE];
            buf[..len].copy_from_slice(bytes);
            Self {
                storage: ByteStorage::Inline(buf),
                start: 0,
                len,
            }
        } else {
            Self {
                storage: ByteStorage::Heap {
                    base: Bytes::copy_from_slice(bytes),
                    pages: None,
                },
                start: 0,
                len,
            }
        }
    }

    pub(super) fn len(&self) -> usize {
        self.len
    }

    pub(super) fn slice(&self, start: usize, end: usize) -> Option<Self> {
        self.range(start, end).ok()?;
        Some(Self {
            start: self.start + start,
            len: end - start,
            storage: self.storage.clone(),
        })
    }

    fn zeros(len: usize) -> Self {
        if len <= INLINE_BYTE_VALUE {
            Self {
                storage: ByteStorage::Inline([0u8; INLINE_BYTE_VALUE]),
                start: 0,
                len,
            }
        } else {
            Self {
                storage: ByteStorage::Heap {
                    base: Bytes::new(),
                    pages: None,
                },
                start: 0,
                len,
            }
        }
    }

    fn contiguous(&self) -> Option<&[u8]> {
        match &self.storage {
            ByteStorage::Inline(buf) => buf.get(self.start..self.start + self.len),
            ByteStorage::Heap { base, pages } => {
                if pages.as_deref().is_none_or(OrdMap::is_empty) {
                    base.get(self.start..self.start + self.len)
                } else {
                    None
                }
            }
        }
    }

    fn as_slice(&self) -> Cow<'_, [u8]> {
        match self.contiguous() {
            Some(bytes) => Cow::Borrowed(bytes),
            None => Cow::Owned(self.to_vec()),
        }
    }

    fn range(&self, start: usize, end: usize) -> Result<Range<usize>, BsedError> {
        if start > end || end > self.len {
            return Err(BsedError::Range);
        }
        Ok(start..end)
    }

    fn get(&self, offset: usize) -> u8 {
        let offset = self.start + offset;
        match &self.storage {
            ByteStorage::Inline(buf) => buf.get(offset).copied().unwrap_or(0),
            ByteStorage::Heap { base, pages } => {
                if let Some(page) = pages.as_deref().and_then(|p| p.get(&(offset / PAGE))) {
                    page[offset % PAGE]
                } else {
                    base.get(offset).copied().unwrap_or(0)
                }
            }
        }
    }

    fn copy_to(&self, offset: usize, output: &mut [u8]) {
        match &self.storage {
            ByteStorage::Inline(buf) => {
                let start = self.start + offset;
                output.copy_from_slice(&buf[start..start + output.len()]);
            }
            ByteStorage::Heap { base, pages } => {
                let mut source = self.start + offset;
                let mut written = 0;
                while written < output.len() {
                    let page = source / PAGE;
                    let at = source % PAGE;
                    let count = (PAGE - at).min(output.len() - written);
                    let target = &mut output[written..written + count];
                    if let Some(data) = pages.as_deref().and_then(|p| p.get(&page)) {
                        target.copy_from_slice(&data[at..at + count]);
                    } else {
                        let available = count.min(base.len().saturating_sub(source));
                        if available != 0 {
                            target[..available].copy_from_slice(&base[source..source + available]);
                        }
                        target[available..].fill(0);
                    }
                    source += count;
                    written += count;
                }
            }
        }
    }

    pub(super) fn to_vec(&self) -> Vec<u8> {
        if let Some(bytes) = self.contiguous() {
            return bytes.to_vec();
        }
        let mut output = vec![0; self.len];
        self.copy_to(0, &mut output);
        output
    }

    pub(super) fn equals_span(
        &self,
        span: &crate::file_rewrite::FileSpan,
    ) -> Result<bool, BsedError> {
        match self.contiguous() {
            Some(bytes) => span.equals_bytes(bytes),
            None => span.equals_bytes(&self.to_vec()),
        }
    }

    fn write(mut self, offset: usize, data: &Self) -> Result<Self, BsedError> {
        let end = offset.checked_add(data.len).ok_or(BsedError::Range)?;
        self.range(offset, end)?;
        match &mut self.storage {
            ByteStorage::Inline(buf) => {
                let dst = self.start + offset;
                data.copy_to(0, &mut buf[dst..dst + data.len]);
                Ok(self)
            }
            ByteStorage::Heap { base, pages } => {
                let page_map = pages.get_or_insert_with(|| Box::new(OrdMap::new()));
                let mut written = 0;
                while written < data.len {
                    let destination = self.start + offset + written;
                    let index = destination / PAGE;
                    let at = destination % PAGE;
                    let count = (PAGE - at).min(data.len - written);
                    let mut page = [0; PAGE];
                    if count != PAGE {
                        if let Some(previous) = page_map.get(&index) {
                            page.copy_from_slice(previous);
                        } else {
                            let start = index * PAGE;
                            let end = (start + PAGE).min(base.len());
                            if start < end {
                                page[..end - start].copy_from_slice(&base[start..end]);
                            }
                        }
                    }
                    data.copy_to(written, &mut page[at..at + count]);
                    page_map.insert(index, Bytes::copy_from_slice(&page));
                    written += count;
                }
                Ok(self)
            }
        }
    }

    fn find(&self, needle: &[u8], start: usize, end: usize) -> Option<usize> {
        if let Some(data) = self.contiguous() {
            return memchr::memmem::find(&data[start..end], needle).map(|at| start + at);
        }
        if needle.len() > end - start {
            return None;
        }
        (start..=end - needle.len()).find(|&at| {
            needle
                .iter()
                .enumerate()
                .all(|(i, &byte)| self.get(at + i) == byte)
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HostBuiltinType {
    Int,
    ByteCount,
    Bytes,
    Bool,
    Endian,
    String,
    ByteCursor,
    CursorOpenResult,
    CursorReadResult,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HostBuiltin {
    ByteCount,
    CountValue,
    Read,
    ReadSigned,
    Encode,
    EncodeSigned,
    Zero,
    Write,
    Concat,
    Find,
    FindMasked,
    CStr,
    CStr16,
    Leb128Field,
    Leb128Decode,
    Leb128Encode,
    Utf8Decode,
    Utf8Encode,
    Utf16Decode,
    Utf16Encode,
    AlignUp,
    Sum,
    Sha256,
    Adler32,
    Lzma,
    Lzmat,
    Cca,
    DisFilter,
    Nrv,
    Check,
    CursorOpen,
    CursorRead,
}

impl HostBuiltin {
    pub fn find(name: &str) -> Option<Self> {
        Some(match name {
            "byte_count" => Self::ByteCount,
            "count_value" => Self::CountValue,
            "bytes_read" => Self::Read,
            "bytes_read_signed" => Self::ReadSigned,
            "bytes_encode" => Self::Encode,
            "bytes_encode_signed" => Self::EncodeSigned,
            "bytes_zero" => Self::Zero,
            "bytes_write" => Self::Write,
            "bytes_concat" => Self::Concat,
            "bytes_find" => Self::Find,
            "bytes_find_masked" => Self::FindMasked,
            "bytes_cstr" => Self::CStr,
            "bytes_cstr16" => Self::CStr16,
            "bytes_leb128" => Self::Leb128Field,
            "leb128_decode" => Self::Leb128Decode,
            "leb128_encode" => Self::Leb128Encode,
            "utf8_decode" => Self::Utf8Decode,
            "utf8_encode" => Self::Utf8Encode,
            "utf16_decode" => Self::Utf16Decode,
            "utf16_encode" => Self::Utf16Encode,
            "align_up" => Self::AlignUp,
            "bytes_sum" => Self::Sum,
            "bytes_sha256" => Self::Sha256,
            "adler32" => Self::Adler32,
            "lzma_decode" => Self::Lzma,
            "lzmat_decode" => Self::Lzmat,
            "cca_decode" => Self::Cca,
            "disfilter_decode" => Self::DisFilter,
            "nrv_decode" => Self::Nrv,
            "check" => Self::Check,
            "cursor_open" => Self::CursorOpen,
            "cursor_read" => Self::CursorRead,
            _ => return None,
        })
    }

    pub fn parameters(self) -> &'static [(&'static str, HostBuiltinType)] {
        use HostBuiltinType::*;
        match self {
            Self::ByteCount => &[("value", Int)],
            Self::CountValue => &[("value", ByteCount)],
            Self::Read | Self::ReadSigned => &[
                ("data", Bytes),
                ("at", Int),
                ("width", Int),
                ("order", Endian),
            ],
            Self::Encode | Self::EncodeSigned => {
                &[("value", Int), ("width", Int), ("order", Endian)]
            }
            Self::Zero => &[("size", Int)],
            Self::Write => &[("data", Bytes), ("at", Int), ("value", Bytes)],
            Self::Concat => &[("left", Bytes), ("right", Bytes)],
            Self::Find => &[
                ("data", Bytes),
                ("needle", Bytes),
                ("start", Int),
                ("end", Int),
            ],
            Self::FindMasked => &[
                ("data", Bytes),
                ("needle", Bytes),
                ("mask", Bytes),
                ("start", Int),
                ("end", Int),
            ],
            Self::CStr | Self::CStr16 | Self::Leb128Field => {
                &[("data", Bytes), ("at", Int), ("end", Int)]
            }
            Self::Leb128Decode => &[("data", Bytes), ("bits", Int), ("signed", Bool)],
            Self::Leb128Encode => &[("value", Int), ("bits", Int), ("signed", Bool)],
            Self::Utf8Decode => &[("data", Bytes)],
            Self::Utf8Encode => &[("text", String)],
            Self::Utf16Decode => &[("data", Bytes), ("order", Endian)],
            Self::Utf16Encode => &[("text", String), ("order", Endian)],
            Self::AlignUp => &[("value", Int), ("alignment", Int)],
            Self::Sum | Self::Sha256 => &[("data", Bytes)],
            Self::Adler32 => &[("data", Bytes), ("seed", Int)],
            Self::Lzma => &[
                ("data", Bytes),
                ("size", Int),
                ("dictionary", Int),
                ("lc", Int),
                ("lp", Int),
                ("pb", Int),
                ("end_marker", Bool),
            ],
            Self::Nrv => &[
                ("data", Bytes),
                ("size", Int),
                ("variant", String),
                ("bits", Int),
            ],
            Self::Lzmat | Self::Cca => &[("data", Bytes), ("limit", Int)],
            Self::DisFilter => &[("data", Bytes), ("table", Bytes), ("size", Int)],
            Self::Check => &[("condition", Bool), ("message", String)],
            Self::CursorOpen => &[("hex", String), ("base", Int)],
            Self::CursorRead => &[
                ("cursor", ByteCursor),
                ("width", Int),
                ("order", Endian),
                ("field", String),
            ],
        }
    }

    pub fn result(self) -> HostBuiltinType {
        use HostBuiltinType::*;
        match self {
            Self::ByteCount => ByteCount,
            Self::CountValue
            | Self::Read
            | Self::ReadSigned
            | Self::Find
            | Self::FindMasked
            | Self::Leb128Decode
            | Self::AlignUp
            | Self::Sum
            | Self::Adler32 => Int,
            Self::Encode
            | Self::EncodeSigned
            | Self::Zero
            | Self::Write
            | Self::Concat
            | Self::CStr
            | Self::CStr16
            | Self::Leb128Field
            | Self::Leb128Encode
            | Self::Utf8Encode
            | Self::Utf16Encode
            | Self::Sha256
            | Self::Lzma
            | Self::Lzmat
            | Self::Cca
            | Self::DisFilter
            | Self::Nrv => Bytes,
            Self::Check => Bool,
            Self::Utf8Decode | Self::Utf16Decode => String,
            Self::CursorOpen => CursorOpenResult,
            Self::CursorRead => CursorReadResult,
        }
    }

    pub(super) fn evaluate(self, args: Vec<Value>, fuel: &Cell<usize>) -> Result<Value, BsedError> {
        // Arguments arrive in signature order after evaluating in source order.
        let mut args = args.into_iter();
        let mut take = || {
            args.next()
                .ok_or_else(|| invalid("missing host operation argument"))
        };
        Ok(match self {
            Self::CursorOpen => cursor::open(take()?, take()?, fuel)?,
            Self::CursorRead => cursor::read(take()?, take()?, take()?, take()?, fuel)?,
            Self::ByteCount | Self::CountValue => {
                let value = take()?.into_int()?;
                u64::try_from(value).map_err(|_| invalid("value is outside ByteCount"))?;
                Value::Int(value)
            }
            Self::Read | Self::ReadSigned => {
                let data = bytes(take()?)?;
                let at = number(take()?)?;
                let width = width(take()?)?;
                let order = little(take()?)?;
                data.range(at, at + width)?;
                let mut buf = [0; 8];
                let raw = if order {
                    data.copy_to(at, &mut buf[..width]);
                    u64::from_le_bytes(buf)
                } else {
                    data.copy_to(at, &mut buf[8 - width..]);
                    u64::from_be_bytes(buf)
                };
                let bits = width * 8;
                let value = if self == Self::ReadSigned && raw >> (bits - 1) != 0 {
                    i128::from(raw) - (1_i128 << bits)
                } else {
                    i128::from(raw)
                };
                Value::Int(value)
            }
            Self::Encode | Self::EncodeSigned => {
                let value = take()?.into_int()?;
                let width = width(take()?)?;
                let bits = width * 8;
                let raw = if self == Self::EncodeSigned {
                    let bound = 1_i128 << (bits - 1);
                    if !(-bound..bound).contains(&value) {
                        return Err(invalid("signed byte integer does not fit its width"));
                    }
                    value as u64
                } else {
                    let value = u64::try_from(value)
                        .map_err(|_| invalid("byte integer is outside UInt64"))?;
                    if width < 8 && value >= 1 << bits {
                        return Err(invalid("byte integer does not fit its width"));
                    }
                    value
                };
                let encoded = if little(take()?)? {
                    raw.to_le_bytes()[..width].to_vec()
                } else {
                    raw.to_be_bytes()[8 - width..].to_vec()
                };
                Value::Bytes(encoded.into())
            }
            Self::Zero => Value::Bytes(ByteValue::zeros(number(take()?)?)),
            Self::Write => {
                let data = bytes(take()?)?;
                let at = number(take()?)?;
                let value = bytes(take()?)?;
                let copied_pages = (at % PAGE + value.len).div_ceil(PAGE);
                if value.len != 0 {
                    charge(fuel, copied_pages * PAGE)?;
                }
                Value::Bytes(data.write(at, &value)?)
            }
            Self::Concat => {
                let left = bytes(take()?)?;
                let right = bytes(take()?)?;
                let size = left.len + right.len;
                if size > HOST_BYTE_LIMIT {
                    return Err(invalid("concatenated bytes exceed the 64 MiB bound"));
                }
                charge(fuel, size)?;
                let mut result = vec![0; size];
                left.copy_to(0, &mut result[..left.len]);
                right.copy_to(0, &mut result[left.len..]);
                Value::Bytes(result.into())
            }
            Self::Find => {
                let data = bytes(take()?)?;
                let needle = bytes(take()?)?;
                let start = number(take()?)?;
                let end = number(take()?)?;
                data.range(start, end)?;
                let count = end - start;
                if needle.len == 0 || needle.len > count {
                    return Ok(Value::Int(if needle.len == 0 { start as i128 } else { -1 }));
                }
                // The noncontiguous implementation visits each position and
                // can compare at most needle.len bytes at that position.
                if data.contiguous().is_none() {
                    charge(fuel, count.saturating_mul(needle.len))?;
                }
                charge(fuel, needle.len)?;
                let found = data.find(&needle.to_vec(), start, end);
                charge(fuel, found.map_or(count, |at| at - start + needle.len))?;
                Value::Int(found.map_or(-1, |at| at as i128))
            }
            Self::FindMasked => {
                let data = bytes(take()?)?;
                let needle = bytes(take()?)?;
                let mask = bytes(take()?)?;
                let start = number(take()?)?;
                let end = number(take()?)?;
                data.range(start, end)?;
                if needle.len != mask.len {
                    return Err(invalid(
                        "byte search mask and needle must have equal lengths",
                    ));
                }
                if needle.len == 0 || needle.len > end - start {
                    return Ok(Value::Int(if needle.len == 0 { start as i128 } else { -1 }));
                }
                let last = end - needle.len;
                // Admit the maximum comparison work before visiting the range.
                charge(fuel, (last - start + 1).saturating_mul(needle.len))?;
                charge(fuel, needle.len + mask.len)?;
                let needle = needle.as_slice();
                let mask = mask.as_slice();
                let contiguous = data.contiguous();
                let found = (start..=last).find(|&at| {
                    needle
                        .iter()
                        .zip(mask.iter())
                        .enumerate()
                        .all(|(i, (&byte, &bits))| {
                            let candidate =
                                contiguous.map_or_else(|| data.get(at + i), |data| data[at + i]);
                            (candidate ^ byte) & bits == 0
                        })
                });
                Value::Int(found.map_or(-1, |at| at as i128))
            }
            Self::CStr | Self::CStr16 => {
                let data = bytes(take()?)?;
                let at = number(take()?)?;
                let end = number(take()?)?;
                data.range(at, end)?;
                charge(fuel, end - at)?;
                let (terminator, width) = if self == Self::CStr {
                    (data.find(&[0], at, end), 1)
                } else {
                    let terminator = (at..end.saturating_sub(1))
                        .step_by(2)
                        .find(|&pos| data.get(pos) == 0 && data.get(pos + 1) == 0);
                    (terminator, 2)
                };
                let terminator = terminator
                    .ok_or_else(|| invalid("unterminated byte string in the selected range"))?;
                Value::Bytes(data.slice(at, terminator + width).ok_or(BsedError::Range)?)
            }
            Self::Leb128Field => {
                let data = bytes(take()?)?;
                let at = number(take()?)?;
                let end = number(take()?)?;
                data.range(at, end)?;
                let scan_end = end.min(at + MAX_LEB128_BYTES);
                charge(fuel, scan_end - at)?;
                let last = (at..scan_end)
                    .find(|&pos| data.get(pos) & 0x80 == 0)
                    .ok_or_else(|| {
                        invalid(
                            "LEB128 field has no terminator within 10 bytes in the selected range",
                        )
                    })?;
                Value::Bytes(data.slice(at, last + 1).ok_or(BsedError::Range)?)
            }
            Self::Leb128Decode => {
                let data = bytes(take()?)?;
                let (bits, signed) = leb128_layout(take()?, take()?)?;
                if data.len > bits.div_ceil(7) {
                    return Err(invalid("LEB128 field is longer than its bit width permits"));
                }
                charge(fuel, data.len)?;
                let mut field = [0; MAX_LEB128_BYTES];
                data.copy_to(0, &mut field[..data.len]);
                let field = &field[..data.len];
                let mut pos = 0;
                let value = if signed {
                    leb128fmt::decode_sint_slice::<i64, 64>(field, &mut pos).map(i128::from)
                } else {
                    leb128fmt::decode_uint_slice::<u64, 64>(field, &mut pos).map(i128::from)
                }
                .map_err(|_| invalid("invalid or truncated LEB128 field"))?;
                if pos != field.len() {
                    return Err(invalid("trailing bytes after LEB128 field"));
                }
                if !leb128_range(bits, signed).contains(&value) {
                    return Err(invalid("LEB128 value does not fit its bit width"));
                }
                Value::Int(value)
            }
            Self::Leb128Encode => {
                let value = take()?.into_int()?;
                let (bits, signed) = leb128_layout(take()?, take()?)?;
                if !leb128_range(bits, signed).contains(&value) {
                    return Err(invalid("LEB128 value does not fit its bit width"));
                }
                charge(fuel, bits.div_ceil(7))?;
                let mut field = [0; MAX_LEB128_BYTES];
                let mut pos = 0;
                let size = if signed {
                    leb128fmt::encode_sint_slice::<i64, 64>(value as i64, &mut field, &mut pos)
                } else {
                    leb128fmt::encode_uint_slice::<u64, 64>(value as u64, &mut field, &mut pos)
                }
                .ok_or_else(|| invalid("LEB128 value could not be encoded"))?;
                Value::Bytes(field[..size].to_vec().into())
            }
            Self::Utf8Decode => {
                let data = bytes(take()?)?;
                charge(fuel, data.len)?;
                let text =
                    String::from_utf8(data.to_vec()).map_err(|_| invalid("invalid UTF-8"))?;
                Value::String(text, false)
            }
            Self::Utf16Decode => {
                let data = bytes(take()?)?;
                let little_endian = little(take()?)?;
                if data.len % 2 != 0 {
                    return Err(invalid("UTF-16 requires a whole number of code units"));
                }
                charge(fuel, data.len + data.len / 2)?;
                let data = data.as_slice();
                let units = data.as_chunks::<2>().0.iter().map(|&pair| {
                    if little_endian {
                        u16::from_le_bytes(pair)
                    } else {
                        u16::from_be_bytes(pair)
                    }
                });
                let mut text = String::new();
                for ch in char::decode_utf16(units) {
                    let ch = ch.map_err(|_| invalid("invalid UTF-16 surrogate pair"))?;
                    if text.len() + ch.len_utf8() > HOST_BYTE_LIMIT {
                        return Err(invalid("decoded text exceeds the 64 MiB bound"));
                    }
                    text.push(ch);
                }
                Value::String(text, false)
            }
            Self::Utf8Encode | Self::Utf16Encode => {
                let text = string(take()?)?;
                if text.len() > HOST_BYTE_LIMIT {
                    return Err(invalid("text exceeds the 64 MiB bound"));
                }
                charge(fuel, text.len())?;
                if self == Self::Utf8Encode {
                    return Ok(Value::Bytes(text.into_bytes().into()));
                }
                let little_endian = little(take()?)?;
                let size = text.encode_utf16().count() * 2;
                if size > HOST_BYTE_LIMIT {
                    return Err(invalid("encoded bytes exceed the 64 MiB bound"));
                }
                charge(fuel, size)?;
                let mut data = Vec::with_capacity(size);
                for unit in text.encode_utf16() {
                    let pair = if little_endian {
                        unit.to_le_bytes()
                    } else {
                        unit.to_be_bytes()
                    };
                    data.extend_from_slice(&pair);
                }
                Value::Bytes(data.into())
            }
            Self::AlignUp => {
                let value = take()?.into_int()?;
                let alignment = take()?.into_int()?;
                if value < 0 || alignment <= 0 {
                    return Err(invalid(
                        "alignment requires a nonnegative value and a positive alignment",
                    ));
                }
                let remainder = value % alignment;
                let padding = if remainder == 0 {
                    0
                } else {
                    alignment - remainder
                };
                Value::Int(
                    value
                        .checked_add(padding)
                        .ok_or_else(|| invalid("alignment result is outside the Int range"))?,
                )
            }
            Self::Sum | Self::Adler32 => {
                let data = bytes(take()?)?;
                charge(fuel, data.len)?;
                let owned;
                let data = match data.contiguous() {
                    Some(data) => data,
                    None => {
                        owned = data.to_vec();
                        &owned
                    }
                };
                if self == Self::Sum {
                    Value::Int(data.iter().map(|&b| i128::from(b)).sum())
                } else {
                    let seed = u32::try_from(take()?.into_int()?)
                        .map_err(|_| invalid("Adler-32 seed is outside UInt32"))?;
                    let (mut low, mut high) = (seed & 0xffff, seed >> 16);
                    for chunk in data.chunks(5552) {
                        for &byte in chunk {
                            low += u32::from(byte);
                            high += low;
                        }
                        low %= 65521;
                        high %= 65521;
                    }
                    Value::Int((high << 16 | low).into())
                }
            }
            Self::Sha256 => {
                use sha2::Digest;
                let data = bytes(take()?)?;
                charge(fuel, data.len)?;
                Value::Bytes(sha2::Sha256::digest(&data.as_slice()[..]).to_vec().into())
            }
            Self::Lzma => {
                let data = bytes(take()?)?;
                let size = number(take()?)?;
                let dictionary = number(take()?)?;
                let lc = number(take()?)?;
                let lp = number(take()?)?;
                let pb = number(take()?)?;
                let end_marker = take()?.into_bool()?;
                if lc > 8 || lp > 4 || pb > 4 {
                    return Err(invalid("invalid LZMA1 properties"));
                }
                charge(fuel, data.len + size + dictionary)?;
                Value::Bytes(
                    decode_lzma(&data.as_slice(), size, dictionary, [lc, lp, pb], end_marker)?
                        .into(),
                )
            }
            Self::Nrv => {
                let data = bytes(take()?)?;
                let size = number(take()?)?;
                let variant = string(take()?)?;
                let bits = number(take()?)?;
                charge(fuel, data.len + size)?;
                Value::Bytes(nrv::decode(&data.as_slice(), size, &variant, bits)?.into())
            }
            Self::Lzmat | Self::Cca => {
                let data = bytes(take()?)?;
                let limit = number(take()?)?;
                charge(fuel, data.len + limit)?;
                let data = data.as_slice();
                let result = match self {
                    Self::Lzmat => lzmat::decode(&data, limit),
                    _ => cca::decode(&data, limit),
                };
                let bytes =
                    result.ok_or_else(|| invalid("invalid or truncated compressed stream"))?;
                Value::Bytes(bytes.into())
            }
            Self::DisFilter => {
                let data = bytes(take()?)?;
                let table = bytes(take()?)?;
                let size = number(take()?)?;
                charge(fuel, data.len + table.len + size)?;
                let out = disfilter::decode(&data.as_slice(), &table.as_slice(), size)
                    .ok_or_else(|| invalid("invalid IA-32 DisFilter streams"))?;
                Value::Bytes(out.into())
            }
            Self::Check => {
                if !take()?.into_bool()? {
                    return Err(BsedError::Evaluation(string(take()?)?));
                }
                Value::Bool(true)
            }
        })
    }
}

fn invalid(message: &str) -> BsedError {
    BsedError::Evaluation(message.into())
}

fn leb128_layout(bits: Value, signed: Value) -> Result<(usize, bool), BsedError> {
    let bits = bits.into_int()?;
    if !(1..=64).contains(&bits) {
        return Err(invalid("LEB128 bit width must be in 1..=64"));
    }
    Ok((bits as usize, signed.into_bool()?))
}

fn leb128_range(bits: usize, signed: bool) -> Range<i128> {
    let limit = 1_i128 << (bits - usize::from(signed));
    if signed { -limit..limit } else { 0..limit }
}

fn number(value: Value) -> Result<usize, BsedError> {
    usize::try_from(value.into_int()?)
        .ok()
        .filter(|&n| n <= HOST_BYTE_LIMIT)
        .ok_or_else(|| invalid("byte operation operand exceeds the 64 MiB bound"))
}

fn bytes(value: Value) -> Result<ByteValue, BsedError> {
    match value {
        Value::Bytes(data) if data.len <= HOST_BYTE_LIMIT => Ok(data),
        _ => Err(invalid("expected Bytes within the 64 MiB bound")),
    }
}

fn string(value: Value) -> Result<String, BsedError> {
    match value {
        Value::String(text, _) => Ok(text),
        _ => Err(invalid("expected String")),
    }
}

fn width(value: Value) -> Result<usize, BsedError> {
    let width = number(value)?;
    if (1..=8).contains(&width) {
        Ok(width)
    } else {
        Err(invalid("byte integer width must be in 1..=8"))
    }
}

fn little(value: Value) -> Result<bool, BsedError> {
    match value {
        Value::Endian(name) if name == "little" => Ok(true),
        Value::Endian(name) if name == "big" => Ok(false),
        _ => Err(invalid("expected little or big byte order")),
    }
}

pub(super) fn charge(fuel: &Cell<usize>, bytes: usize) -> Result<(), BsedError> {
    let remaining = fuel
        .get()
        .checked_sub(bytes.div_ceil(16))
        .ok_or_else(|| invalid("byte operation exceeds its evaluation budget"))?;
    fuel.set(remaining);
    Ok(())
}

fn decode_lzma(
    data: &[u8],
    size: usize,
    dictionary: usize,
    [lc, lp, pb]: [usize; 3],
    end_marker: bool,
) -> Result<Vec<u8>, BsedError> {
    let bad_stream = |_| invalid("invalid raw LZMA1 stream");
    let stream_size = if end_marker { u64::MAX } else { size as u64 };
    let mut decoder = lzma_rust2::LzmaReader::new(
        data,
        stream_size,
        lc as u32,
        lp as u32,
        pb as u32,
        dictionary as u32,
        None,
    )
    .map_err(bad_stream)?;
    let mut output = vec![0; size];
    decoder.read_exact(&mut output).map_err(bad_stream)?;
    // Drive the reader even for an empty output and reject unused input.
    if decoder.read(&mut [0]).map_err(bad_stream)? != 0 || !decoder.into_inner().is_empty() {
        return Err(invalid("raw LZMA1 stream has trailing data"));
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::StringEncoding;

    #[test]
    fn byte_value_inline_and_lazy_pages_match_semantics() {
        let small = ByteValue::from_slice(&[1, 2, 3, 4]);
        assert!(matches!(small.storage, ByteStorage::Inline(_)));
        assert_eq!(small.contiguous(), Some(&[1, 2, 3, 4][..]));
        let sliced = small.slice(1, 3).unwrap();
        assert_eq!(sliced, ByteValue::from_slice(&[2, 3]));
        let written = small.write(1, &ByteValue::from_slice(&[9, 8])).unwrap();
        assert_eq!(written.to_vec(), vec![1, 9, 8, 4]);

        let big_raw: Vec<u8> = (0..64u8).collect();
        let big = ByteValue::from_slice(&big_raw);
        assert!(matches!(big.storage, ByteStorage::Heap { pages: None, .. }));
        assert_eq!(
            big.slice(1, 5).unwrap(),
            ByteValue::from_slice(&[1, 2, 3, 4])
        );
        let big_written = big
            .write(10, &ByteValue::from_slice(&[0xaa, 0xbb]))
            .unwrap();
        assert_eq!(big_written.get(10), 0xaa);
        assert_eq!(big_written.get(11), 0xbb);
        assert_eq!(big_written.get(9), 9);

        let z = ByteValue::zeros(64);
        assert_eq!(z.to_vec(), vec![0u8; 64]);
        let z_written = z.write(5, &ByteValue::from_slice(&[7])).unwrap();
        assert_eq!(z_written.get(5), 7);
        assert_eq!(z_written.get(4), 0);
    }

    #[test]
    fn string_encoding_zero_alloc_matcher_agrees_with_encode() {
        let cases = [
            (StringEncoding::Ascii, "RC"),
            (StringEncoding::AsciiZ, "hello"),
            (StringEncoding::Utf8, "café🦀"),
            (StringEncoding::Utf8Z, "café"),
            (StringEncoding::Utf16Le, "RC🦀"),
            (StringEncoding::Utf16Be, "RC🦀"),
        ];
        for (enc, text) in cases {
            let expected = enc.encode(text).unwrap();
            assert_eq!(enc.encoded_len(text).unwrap(), expected.len());
            assert!(enc.matches_encoded_bytes(text, &expected));
            let mut wrong = expected.clone();
            wrong[0] ^= 0x01;
            assert!(!enc.matches_encoded_bytes(text, &wrong));
            assert!(!enc.matches_encoded_bytes(text, &expected[..expected.len() - 1]));
        }
        assert!(StringEncoding::Ascii.encoded_len("é").is_err());
        assert!(StringEncoding::AsciiZ.encoded_len("a\0b").is_err());
        assert!(StringEncoding::Utf8Z.encoded_len("a\0b").is_err());
    }
}
