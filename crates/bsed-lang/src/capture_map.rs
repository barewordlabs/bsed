//! Zero-allocation inline small-buffer capture storage for hot matcher states.
//!
//! Matching against non-matching boundaries (e.g. `n=u8 ??#{n.value} <AA>` or
//! multi-instruction `--asm` patterns with holes) binds captures transiently
//! before later terms reject the candidate. Storing small keys, scalar/insn
//! byte slices, and up to four captures inline eliminates per-boundary heap
//! allocations while keeping `State` compact and spilling seamlessly to
//! `BTreeMap`/`Box` for larger or final matched records.

use crate::EngineCapture;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) const INLINE_BYTES: usize = 16;
const INLINE_CAPTURES: usize = 4;

const FLAG_SCALAR: u8 = 1 << 0;
const FLAG_COUNT: u8 = 1 << 1;
const FLAG_TARGET: u8 = 1 << 2;
const FLAG_TARGET_NEG: u8 = 1 << 3;
const FLAG_TARGET_HI: u8 = 1 << 4;

/// Compact inline-first UTF-8 string (24 bytes total for `N <= 22`, zero heap
/// allocations up to `N` bytes).
#[derive(Clone, Debug)]
pub(crate) enum SmallStr<const N: usize> {
    Inline { buf: [u8; N], len: u8 },
    Heap(Box<str>),
}

impl<const N: usize> SmallStr<N> {
    #[inline]
    pub(crate) fn from_str(s: &str) -> Self {
        let bytes = s.as_bytes();
        if bytes.len() <= N {
            let mut buf = [0u8; N];
            buf[..bytes.len()].copy_from_slice(bytes);
            Self::Inline {
                buf,
                len: bytes.len() as u8,
            }
        } else {
            Self::Heap(s.into())
        }
    }

    /// Format `"{left}.{right}"` inline when it fits within `N` bytes.
    #[inline]
    pub(crate) fn from_pair(left: &str, right: &str) -> Self {
        let a = left.as_bytes();
        let b = right.as_bytes();
        let total = a.len().saturating_add(1).saturating_add(b.len());
        if total <= N {
            let mut buf = [0u8; N];
            buf[..a.len()].copy_from_slice(a);
            buf[a.len()] = b'.';
            buf[a.len() + 1..total].copy_from_slice(b);
            Self::Inline {
                buf,
                len: total as u8,
            }
        } else {
            Self::Heap(format!("{left}.{right}").into_boxed_str())
        }
    }

    /// Format a capture key using the same rule as `qualify(prefix, name)`.
    #[inline]
    pub(crate) fn from_qualified(prefix: Option<&str>, name: &str) -> Self {
        match prefix {
            None => Self::from_str(name),
            Some(p) if p == name => Self::from_str(name),
            Some(p) => Self::from_pair(p, name),
        }
    }

    #[inline]
    pub(crate) fn as_str(&self) -> &str {
        match self {
            Self::Inline { buf, len } => {
                std::str::from_utf8(&buf[..usize::from(*len)]).unwrap_or("")
            }
            Self::Heap(s) => s,
        }
    }

    #[inline]
    pub(crate) fn into_string(self) -> String {
        match self {
            Self::Inline { .. } => self.as_str().to_owned(),
            Self::Heap(s) => s.into_string(),
        }
    }
}

impl<const N: usize> PartialEq for SmallStr<N> {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }
}

impl<const N: usize> Eq for SmallStr<N> {}

impl<const N: usize> PartialOrd for SmallStr<N> {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<const N: usize> Ord for SmallStr<N> {
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        self.as_str().cmp(other.as_str())
    }
}

/// Compact inline-first byte buffer (24 bytes total, zero heap allocations up
/// to 16 bytes — covers every scalar width and every instruction across ISAs).
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum CaptureBytes {
    Inline { buf: [u8; INLINE_BYTES], len: u8 },
    Heap(Box<[u8]>),
}

impl CaptureBytes {
    #[inline]
    pub(crate) const fn empty() -> Self {
        Self::Inline {
            buf: [0; INLINE_BYTES],
            len: 0,
        }
    }

    #[inline]
    pub(crate) fn from_slice(slice: &[u8]) -> Self {
        if slice.len() <= INLINE_BYTES {
            let mut buf = [0u8; INLINE_BYTES];
            buf[..slice.len()].copy_from_slice(slice);
            Self::Inline {
                buf,
                len: slice.len() as u8,
            }
        } else {
            Self::Heap(slice.into())
        }
    }

    #[inline]
    pub(crate) fn from_vec(v: Vec<u8>) -> Self {
        if v.len() <= INLINE_BYTES {
            Self::from_slice(&v)
        } else {
            Self::Heap(v.into_boxed_slice())
        }
    }

    #[inline]
    pub(crate) fn as_slice(&self) -> &[u8] {
        match self {
            Self::Inline { buf, len } => &buf[..usize::from(*len)],
            Self::Heap(v) => v,
        }
    }

    #[inline]
    pub(crate) fn into_vec(self) -> Vec<u8> {
        match self {
            Self::Inline { buf, len } => buf[..usize::from(len)].to_vec(),
            Self::Heap(v) => v.into_vec(),
        }
    }
}

/// Compact internal representation of an [`EngineCapture`] during matching
/// (8-byte aligned without `i128` alignment bloat, zero heap allocs for hot
/// scalars and assembly operands).
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct StateCapture {
    pub(crate) offset: u64,
    scalar_lo: u64,
    scalar_hi: u64,
    aux: u64,
    pub(crate) bytes: CaptureBytes,
    pub(crate) assembly_type: Option<SmallStr<22>>,
    flags: u8,
}

impl StateCapture {
    #[inline]
    pub(crate) fn new(
        offset: u64,
        bytes: CaptureBytes,
        scalar: Option<i128>,
        count: Option<u64>,
        assembly_type: Option<SmallStr<22>>,
        target: Option<i128>,
    ) -> Self {
        let mut flags = 0u8;
        let (scalar_lo, scalar_hi) = match scalar {
            Some(v) => {
                flags |= FLAG_SCALAR;
                let u = v as u128;
                (u as u64, (u >> 64) as u64)
            }
            None => (0, 0),
        };
        let aux = if let Some(c) = count {
            flags |= FLAG_COUNT;
            c
        } else if let Some(t) = target {
            if t < 0 {
                if let Ok(mag) = u64::try_from(t.unsigned_abs()) {
                    flags |= FLAG_TARGET | FLAG_TARGET_NEG;
                    mag
                } else {
                    0
                }
            } else if let Ok(v) = u64::try_from(t) {
                flags |= FLAG_TARGET;
                v
            } else if let Ok(v) = u64::try_from(t - (1i128 << 64)) {
                flags |= FLAG_TARGET | FLAG_TARGET_HI;
                v
            } else {
                0
            }
        } else {
            0
        };
        Self {
            offset,
            scalar_lo,
            scalar_hi,
            aux,
            bytes,
            assembly_type,
            flags,
        }
    }

    #[inline]
    pub(crate) fn scalar(&self) -> Option<i128> {
        (self.flags & FLAG_SCALAR != 0)
            .then_some((((self.scalar_hi as u128) << 64) | (self.scalar_lo as u128)) as i128)
    }

    #[inline]
    pub(crate) fn count(&self) -> Option<u64> {
        (self.flags & FLAG_COUNT != 0).then_some(self.aux)
    }

    #[inline]
    pub(crate) fn target(&self) -> Option<i128> {
        if self.flags & FLAG_TARGET == 0 {
            return None;
        }
        Some(if self.flags & FLAG_TARGET_NEG != 0 {
            -i128::from(self.aux)
        } else if self.flags & FLAG_TARGET_HI != 0 {
            (1i128 << 64) + i128::from(self.aux)
        } else {
            i128::from(self.aux)
        })
    }

    #[inline]
    pub(crate) fn assembly_type_str(&self) -> Option<&str> {
        self.assembly_type.as_ref().map(SmallStr::as_str)
    }

    #[inline]
    pub(crate) fn view(&self) -> CaptureView<'_> {
        CaptureView {
            offset: self.offset,
            bytes: self.bytes.as_slice(),
            scalar: self.scalar(),
            count: self.count(),
            assembly_type: self.assembly_type_str(),
            target: self.target(),
        }
    }

    pub(crate) fn into_engine_capture(self) -> EngineCapture {
        let scalar = self.scalar();
        let count = self.count();
        let target = self.target();
        EngineCapture {
            offset: self.offset,
            bytes: self.bytes.into_vec(),
            scalar,
            count,
            assembly_type: self.assembly_type.map(SmallStr::into_string),
            target,
        }
    }

    pub(crate) fn from_engine_capture(capture: EngineCapture) -> Self {
        Self::new(
            capture.offset,
            CaptureBytes::from_vec(capture.bytes),
            capture.scalar,
            capture.count,
            capture
                .assembly_type
                .as_deref()
                .map(SmallStr::<22>::from_str),
            capture.target,
        )
    }
}

/// Borrowed view over either a [`StateCapture`] or an [`EngineCapture`].
#[derive(Clone, Copy, Debug)]
pub(crate) struct CaptureView<'a> {
    pub(crate) offset: u64,
    pub(crate) bytes: &'a [u8],
    pub(crate) scalar: Option<i128>,
    pub(crate) count: Option<u64>,
    pub(crate) assembly_type: Option<&'a str>,
    pub(crate) target: Option<i128>,
}

impl<'a> From<&'a EngineCapture> for CaptureView<'a> {
    #[inline]
    fn from(c: &'a EngineCapture) -> Self {
        Self {
            offset: c.offset,
            bytes: c.bytes.as_slice(),
            scalar: c.scalar,
            count: c.count,
            assembly_type: c.assembly_type.as_deref(),
            target: c.target,
        }
    }
}

/// Zero-alloc inline-first capture table carried by matcher [`crate::State`].
#[derive(Debug)]
pub(crate) enum CaptureMap {
    Inline {
        entries: [Option<(SmallStr<22>, StateCapture)>; INLINE_CAPTURES],
        len: u8,
    },
    Heap(BTreeMap<String, StateCapture>),
}

impl Clone for CaptureMap {
    #[inline]
    fn clone(&self) -> Self {
        match self {
            Self::Inline { entries, len } => {
                let n = usize::from(*len);
                if n == 0 {
                    return Self::new();
                }
                let mut out: [Option<(SmallStr<22>, StateCapture)>; INLINE_CAPTURES] =
                    [None, None, None, None];
                out[..n].clone_from_slice(&entries[..n]);
                Self::Inline {
                    entries: out,
                    len: *len,
                }
            }
            Self::Heap(map) => Self::Heap(map.clone()),
        }
    }
}

impl Default for CaptureMap {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl CaptureMap {
    #[inline]
    pub(crate) const fn new() -> Self {
        Self::Inline {
            entries: [None, None, None, None],
            len: 0,
        }
    }

    #[inline]
    pub(crate) fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline]
    pub(crate) fn len(&self) -> usize {
        match self {
            Self::Inline { len, .. } => usize::from(*len),
            Self::Heap(map) => map.len(),
        }
    }

    #[inline]
    pub(crate) fn get(&self, key: &str) -> Option<&StateCapture> {
        match self {
            Self::Inline { entries, len } => {
                for slot in &entries[..usize::from(*len)] {
                    if let Some((k, v)) = slot
                        && k.as_str() == key
                    {
                        return Some(v);
                    }
                }
                None
            }
            Self::Heap(map) => map.get(key),
        }
    }

    #[inline]
    pub(crate) fn contains_key(&self, key: &str) -> bool {
        self.get(key).is_some()
    }

    #[inline]
    pub(crate) fn has_nested(&self) -> bool {
        match self {
            Self::Inline { entries, len } => entries[..usize::from(*len)]
                .iter()
                .flatten()
                .any(|(k, _)| k.as_str().contains('.')),
            Self::Heap(map) => map.keys().any(|k| k.contains('.')),
        }
    }

    pub(crate) fn for_each_sorted(&self, mut f: impl FnMut(&str, CaptureView<'_>)) {
        match self {
            Self::Inline { entries, len } => {
                let n = usize::from(*len);
                let mut order = [0usize, 1, 2, 3];
                let slice = &mut order[..n];
                // Insertion sort on <= 4 elements (zero heap allocations).
                for i in 1..n {
                    let mut j = i;
                    while j > 0 {
                        let a = entries[slice[j - 1]].as_ref().unwrap().0.as_str();
                        let b = entries[slice[j]].as_ref().unwrap().0.as_str();
                        if a > b {
                            slice.swap(j - 1, j);
                            j -= 1;
                        } else {
                            break;
                        }
                    }
                }
                for &idx in slice.iter() {
                    if let Some((k, v)) = &entries[idx] {
                        f(k.as_str(), v.view());
                    }
                }
            }
            Self::Heap(map) => {
                for (k, v) in map {
                    f(k.as_str(), v.view());
                }
            }
        }
    }

    pub(crate) fn insert(&mut self, key: SmallStr<22>, value: StateCapture) {
        match self {
            Self::Inline { entries, len } => {
                let n = usize::from(*len);
                for slot in &mut entries[..n] {
                    if let Some((k, v)) = slot
                        && k.as_str() == key.as_str()
                    {
                        *v = value;
                        return;
                    }
                }
                if n < INLINE_CAPTURES {
                    entries[n] = Some((key, value));
                    *len = (n + 1) as u8;
                } else {
                    let mut map = BTreeMap::new();
                    for slot in entries.iter_mut() {
                        if let Some((k, v)) = slot.take() {
                            map.insert(k.into_string(), v);
                        }
                    }
                    map.insert(key.into_string(), value);
                    *self = Self::Heap(map);
                }
            }
            Self::Heap(map) => {
                map.insert(key.into_string(), value);
            }
        }
    }

    pub(crate) fn clear(&mut self) {
        match self {
            Self::Inline { entries, len } => {
                for slot in &mut entries[..usize::from(*len)] {
                    *slot = None;
                }
                *len = 0;
            }
            Self::Heap(map) => map.clear(),
        }
    }

    pub(crate) fn retain(&mut self, mut predicate: impl FnMut(&str) -> bool) {
        match self {
            Self::Inline { entries, len } => {
                let n = usize::from(*len);
                let mut write = 0usize;
                for read in 0..n {
                    let keep = entries[read]
                        .as_ref()
                        .is_some_and(|(k, _)| predicate(k.as_str()));
                    if keep {
                        if write != read {
                            entries[write] = entries[read].take();
                        }
                        write += 1;
                    } else {
                        entries[read] = None;
                    }
                }
                *len = write as u8;
            }
            Self::Heap(map) => map.retain(|k, _| predicate(k.as_str())),
        }
    }

    pub(crate) fn snapshot_keys(&self) -> CaptureKeys {
        match self {
            Self::Inline { entries, len } => {
                let mut keys: [Option<SmallStr<22>>; INLINE_CAPTURES] = [None, None, None, None];
                let n = usize::from(*len);
                for (dst, src) in keys[..n].iter_mut().zip(&entries[..n]) {
                    if let Some((k, _)) = src {
                        *dst = Some(k.clone());
                    }
                }
                CaptureKeys::Inline { keys, len: *len }
            }
            Self::Heap(map) => CaptureKeys::Heap(map.keys().cloned().collect()),
        }
    }

    pub(crate) fn into_engine_map(self) -> BTreeMap<String, EngineCapture> {
        let mut out = BTreeMap::new();
        match self {
            Self::Inline { mut entries, len } => {
                for slot in &mut entries[..usize::from(len)] {
                    if let Some((k, v)) = slot.take() {
                        out.insert(k.into_string(), v.into_engine_capture());
                    }
                }
            }
            Self::Heap(map) => {
                for (k, v) in map {
                    out.insert(k, v.into_engine_capture());
                }
            }
        }
        out
    }

    pub(crate) fn from_engine_map(map: BTreeMap<String, EngineCapture>) -> Self {
        if map.len() <= INLINE_CAPTURES {
            let mut out = Self::new();
            for (k, v) in map {
                out.insert(
                    SmallStr::<22>::from_str(&k),
                    StateCapture::from_engine_capture(v),
                );
            }
            out
        } else {
            Self::Heap(
                map.into_iter()
                    .map(|(k, v)| (k, StateCapture::from_engine_capture(v)))
                    .collect(),
            )
        }
    }
}

/// Zero-alloc snapshot of visible capture names for scoping named/repeated terms.
#[derive(Clone, Debug)]
pub(crate) enum CaptureKeys {
    Inline {
        keys: [Option<SmallStr<22>>; INLINE_CAPTURES],
        len: u8,
    },
    Heap(BTreeSet<String>),
}

impl CaptureKeys {
    #[inline]
    pub(crate) fn contains(&self, key: &str) -> bool {
        match self {
            Self::Inline { keys, len } => keys[..usize::from(*len)]
                .iter()
                .flatten()
                .any(|k| k.as_str() == key),
            Self::Heap(set) => set.contains(key),
        }
    }
}

/// Read-only view over either a matcher [`CaptureMap`] or a finalized
/// `BTreeMap<String, EngineCapture>` without copying or materializing maps.
#[derive(Clone, Copy)]
pub(crate) enum CapturesRef<'a> {
    State(&'a CaptureMap),
    Record(&'a BTreeMap<String, EngineCapture>),
    Empty,
}

#[inline]
fn has_dot_suffix(candidate: &str, name: &str) -> bool {
    let c = candidate.as_bytes();
    let n = name.as_bytes();
    c.len() > n.len() && c[c.len() - n.len() - 1] == b'.' && candidate.ends_with(name)
}

impl<'a> CapturesRef<'a> {
    #[inline]
    pub(crate) fn get(&self, name: &str) -> Option<CaptureView<'a>> {
        match self {
            Self::State(map) => map.get(name).map(StateCapture::view),
            Self::Record(map) => map.get(name).map(CaptureView::from),
            Self::Empty => None,
        }
    }

    #[inline]
    pub(crate) fn contains_key(&self, name: &str) -> bool {
        match self {
            Self::State(map) => map.contains_key(name),
            Self::Record(map) => map.contains_key(name),
            Self::Empty => false,
        }
    }

    /// Find the unique capture whose key ends with `.{name}` (zero allocations).
    pub(crate) fn unique_suffix(&self, name: &str) -> Option<(&'a str, CaptureView<'a>)> {
        let mut found: Option<(&'a str, CaptureView<'a>)> = None;
        match self {
            Self::State(CaptureMap::Inline { entries, len }) => {
                for (k, v) in entries[..usize::from(*len)].iter().flatten() {
                    if has_dot_suffix(k.as_str(), name) {
                        if found.is_some() {
                            return None;
                        }
                        found = Some((k.as_str(), v.view()));
                    }
                }
            }
            Self::State(CaptureMap::Heap(map)) => {
                for (k, v) in map {
                    if has_dot_suffix(k.as_str(), name) {
                        if found.is_some() {
                            return None;
                        }
                        found = Some((k.as_str(), v.view()));
                    }
                }
            }
            Self::Record(map) => {
                for (k, v) in map.iter() {
                    if has_dot_suffix(k.as_str(), name) {
                        if found.is_some() {
                            return None;
                        }
                        found = Some((k.as_str(), CaptureView::from(v)));
                    }
                }
            }
            Self::Empty => {}
        }
        found
    }
}

impl<'a> From<&'a CaptureMap> for CapturesRef<'a> {
    #[inline]
    fn from(map: &'a CaptureMap) -> Self {
        Self::State(map)
    }
}

impl<'a> From<&'a BTreeMap<String, EngineCapture>> for CapturesRef<'a> {
    #[inline]
    fn from(map: &'a BTreeMap<String, EngineCapture>) -> Self {
        Self::Record(map)
    }
}
