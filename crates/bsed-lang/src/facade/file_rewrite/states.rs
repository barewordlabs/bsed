//! Spill a matcher's live alternatives and long tie-breaking histories. A
//! candidate with many internal matches must not consume the whole scan's RAM.
use super::{FileCaptures, FileInput, FileSpan, read_error};
use crate::{BsedError, EngineCapture, State};
use serde::{Deserialize, Serialize};
use std::{
    cell::RefCell,
    cmp::Ordering,
    collections::BTreeMap,
    fs::File,
    io::{BufRead, BufReader, BufWriter, Seek, SeekFrom, Write},
    sync::Arc,
};

const HISTORY_BLOCK: usize = 128;
const INLINE_PRIORITY: usize = 4;
const LIVE_STATES: usize = 128;
/// Hard ceiling on live alternative states within a single [`States`] set
/// (both in-memory and spilled) so ambiguous nested repetitions cannot exhaust
/// RAM or `/tmp` before the step budget stops them.
const MAX_STATES: usize = 16_384;

#[derive(Default)]
pub(crate) struct HistoryStore(RefCell<Option<File>>);

impl HistoryStore {
    pub(super) fn reset(&self) {
        self.0.borrow_mut().take();
    }
    fn append(&self, previous: Option<u64>, values: &[u64]) -> Result<u64, BsedError> {
        let mut slot = self.0.borrow_mut();
        if slot.is_none() {
            *slot = Some(tempfile::tempfile().map_err(read_error)?);
        }
        let file = slot.as_mut().unwrap();
        let at = file.seek(SeekFrom::End(0)).map_err(read_error)?;
        let mut record = [0; 8 * (HISTORY_BLOCK + 1)];
        record[..8].copy_from_slice(&previous.unwrap_or(u64::MAX).to_le_bytes());
        for (word, value) in record[8..].as_chunks_mut::<8>().0.iter_mut().zip(values) {
            *word = value.to_le_bytes();
        }
        file.write_all(&record).map_err(read_error)?;
        Ok(at)
    }
    fn load(&self, at: u64, into: &mut Vec<u64>) -> Result<Option<u64>, BsedError> {
        let slot = self.0.borrow();
        let mut record = [0; 8 * (HISTORY_BLOCK + 1)];
        crate::platform_io::read_exact_at(slot.as_ref().ok_or(BsedError::Range)?, at, &mut record)
            .map_err(read_error)?;
        let previous = u64::from_le_bytes(record[..8].try_into().unwrap());
        into.extend(
            record[8..]
                .as_chunks::<8>()
                .0
                .iter()
                .map(|b| u64::from_le_bytes(*b)),
        );
        Ok((previous != u64::MAX).then_some(previous))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
enum PriorityTail {
    Inline {
        buf: [u64; INLINE_PRIORITY],
        len: u8,
    },
    Heap(Vec<u64>),
}

impl Default for PriorityTail {
    fn default() -> Self {
        Self::Inline {
            buf: [0; INLINE_PRIORITY],
            len: 0,
        }
    }
}

impl PriorityTail {
    #[inline]
    fn as_slice(&self) -> &[u64] {
        match self {
            Self::Inline { buf, len } => &buf[..usize::from(*len)],
            Self::Heap(v) => v.as_slice(),
        }
    }

    #[inline]
    fn len(&self) -> usize {
        match self {
            Self::Inline { len, .. } => usize::from(*len),
            Self::Heap(v) => v.len(),
        }
    }

    #[inline]
    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline]
    fn push(&mut self, value: u64) {
        match self {
            Self::Inline { buf, len } => {
                let n = usize::from(*len);
                if n < INLINE_PRIORITY {
                    buf[n] = value;
                    *len = (n + 1) as u8;
                } else {
                    let mut v = Vec::with_capacity(INLINE_PRIORITY * 2);
                    v.extend_from_slice(buf);
                    v.push(value);
                    *self = Self::Heap(v);
                }
            }
            Self::Heap(v) => v.push(value),
        }
    }

    #[inline]
    fn pop(&mut self) -> Option<u64> {
        match self {
            Self::Inline { buf, len } => {
                let n = usize::from(*len);
                if n == 0 {
                    None
                } else {
                    *len = (n - 1) as u8;
                    Some(buf[n - 1])
                }
            }
            Self::Heap(v) => v.pop(),
        }
    }

    #[inline]
    fn clear(&mut self) {
        match self {
            Self::Inline { len, .. } => *len = 0,
            Self::Heap(v) => v.clear(),
        }
    }

    fn as_mut_heap(&mut self) -> &mut Vec<u64> {
        if let Self::Inline { buf, len } = *self {
            let mut v = Vec::with_capacity(HISTORY_BLOCK);
            v.extend_from_slice(&buf[..usize::from(len)]);
            *self = Self::Heap(v);
        }
        match self {
            Self::Heap(v) => v,
            Self::Inline { .. } => unreachable!(),
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Priority {
    tail: PriorityTail,
    last: Option<u64>,
    len: usize,
}
impl Priority {
    pub(crate) fn len(&self) -> usize {
        self.len
    }

    #[inline]
    pub(crate) fn as_slice(&self) -> &[u64] {
        self.tail.as_slice()
    }

    pub(crate) fn push(&mut self, value: u64, file: Option<&FileInput>) -> Result<(), BsedError> {
        if self.tail.len() == HISTORY_BLOCK
            && let Some(file) = file
        {
            self.last = Some(file.histories.append(self.last, self.tail.as_slice())?);
            self.tail.clear();
        }
        self.tail.push(value);
        self.len += 1;
        Ok(())
    }

    pub(crate) fn compare(&self, other: &Self, file: &FileInput) -> Result<Ordering, BsedError> {
        if self.last.is_none() && other.last.is_none() {
            return Ok(self.tail.as_slice().cmp(other.tail.as_slice()));
        }
        let mut a = self.clone();
        let mut b = other.clone();
        fn pop(p: &mut Priority, store: &HistoryStore) -> Result<u64, BsedError> {
            if p.tail.is_empty() {
                p.last = store.load(p.last.ok_or(BsedError::Range)?, p.tail.as_mut_heap())?;
            }
            p.len -= 1;
            p.tail.pop().ok_or(BsedError::Range)
        }
        let mut result = a.len.cmp(&b.len);
        while a.len > b.len {
            pop(&mut a, &file.histories)?;
        }
        while b.len > a.len {
            pop(&mut b, &file.histories)?;
        }
        // Walk backwards so the earliest differing entry takes precedence.
        while a.len != 0 {
            if a.last == b.last && a.tail.as_slice() == b.tail.as_slice() {
                break;
            }
            let order = pop(&mut a, &file.histories)?.cmp(&pop(&mut b, &file.histories)?);
            if order != Ordering::Equal {
                result = order;
            }
        }
        Ok(result)
    }
}

type Spans = BTreeMap<String, (u64, usize)>;
#[derive(Serialize, Deserialize)]
struct StoredState {
    cursor: usize,
    captures: BTreeMap<String, EngineCapture>,
    bytes: Spans,
    arguments: Spans,
    repetition: Priority,
    alternation: Priority,
}
impl StoredState {
    fn from_state(s: State) -> Self {
        fn store(spans: BTreeMap<String, FileSpan>) -> Spans {
            spans.into_iter().map(|(k, v)| (k, (v.at, v.len))).collect()
        }
        Self {
            cursor: s.cursor,
            captures: s.captures.into_engine_map(),
            bytes: store(s.file_captures.bytes),
            arguments: store(s.file_captures.arguments),
            repetition: s.repetition_priority,
            alternation: s.alternation_priority,
        }
    }
    fn state(self, file: &Arc<File>) -> State {
        let spans = |v: Spans| {
            v.into_iter()
                .map(|(k, (at, len))| {
                    (
                        k,
                        FileSpan {
                            file: file.clone(),
                            at,
                            len,
                        },
                    )
                })
                .collect()
        };
        State {
            cursor: self.cursor,
            captures: crate::CaptureMap::from_engine_map(self.captures),
            file_captures: FileCaptures {
                bytes: spans(self.bytes),
                arguments: spans(self.arguments),
            },
            repetition_priority: self.repetition,
            alternation_priority: self.alternation,
        }
    }
}

#[derive(Default)]
pub(crate) struct States {
    first: Option<State>,
    memory: Vec<State>,
    spill: Option<BufWriter<File>>,
    len: usize,
}
impl FromIterator<State> for States {
    fn from_iter<I: IntoIterator<Item = State>>(states: I) -> Self {
        let mut iter = states.into_iter();
        let first = iter.next();
        let memory: Vec<State> = iter.collect();
        let len = usize::from(first.is_some()) + memory.len();
        Self {
            first,
            memory,
            spill: None,
            len,
        }
    }
}
impl States {
    pub(crate) fn one(state: State) -> Self {
        Self {
            first: Some(state),
            memory: Vec::new(),
            spill: None,
            len: 1,
        }
    }

    #[inline]
    pub(crate) fn into_single(self) -> Result<Option<State>, Self> {
        match self.len {
            0 => Ok(None),
            1 if self.spill.is_none() && self.memory.is_empty() => Ok(self.first),
            _ => Err(self),
        }
    }
    pub(crate) fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub(crate) fn len(&self) -> usize {
        self.len
    }
    /// Collapse capture-free states that share the same `(cursor, rep_len, alt_len)`,
    /// keeping only the single highest-priority survivor (longest/greatest repetition
    /// priority, then smallest alternation priority). Because both priority vectors
    /// have equal prefix lengths and captures are empty, no dominated state can ever
    /// beat the survivor for any suffix continuation.
    pub(crate) fn dedup_equivalent(mut self, file: Option<&FileInput>) -> Result<Self, BsedError> {
        if self.len <= 1 {
            return Ok(self);
        }
        let state_better = |cand: &State, cur: &State| -> Result<bool, BsedError> {
            if let Some(f) = file {
                let rep = cand
                    .repetition_priority
                    .compare(&cur.repetition_priority, f)?;
                if rep != Ordering::Equal {
                    return Ok(rep == Ordering::Greater);
                }
                Ok(cur
                    .alternation_priority
                    .compare(&cand.alternation_priority, f)?
                    == Ordering::Greater)
            } else {
                let rep = cand
                    .repetition_priority
                    .as_slice()
                    .cmp(cur.repetition_priority.as_slice());
                if rep != Ordering::Equal {
                    return Ok(rep == Ordering::Greater);
                }
                Ok(cur
                    .alternation_priority
                    .as_slice()
                    .cmp(cand.alternation_priority.as_slice())
                    == Ordering::Greater)
            }
        };
        let is_capture_free = |s: &State| {
            s.captures.is_empty()
                && s.file_captures.bytes.is_empty()
                && s.file_captures.arguments.is_empty()
        };
        // Zero-allocation in-place fast path for small in-memory state sets
        // (covers 2..=8-arm alternations without allocating a HashMap or Vec).
        if self.spill.is_none() && self.len <= 8 {
            let same_key = |a: &State, b: &State| {
                a.cursor == b.cursor
                    && a.repetition_priority.len() == b.repetition_priority.len()
                    && a.alternation_priority.len() == b.alternation_priority.len()
            };
            let mut write = 0usize;
            for read in 0..self.memory.len() {
                if !is_capture_free(&self.memory[read]) {
                    if write != read {
                        self.memory.swap(write, read);
                    }
                    write += 1;
                    continue;
                }
                if let Some(first) = &mut self.first
                    && is_capture_free(first)
                    && same_key(first, &self.memory[read])
                {
                    if state_better(&self.memory[read], first)? {
                        std::mem::swap(first, &mut self.memory[read]);
                    }
                    continue;
                }
                let mut merged = false;
                for prev in 0..write {
                    if is_capture_free(&self.memory[prev])
                        && same_key(&self.memory[prev], &self.memory[read])
                    {
                        if state_better(&self.memory[read], &self.memory[prev])? {
                            self.memory.swap(prev, read);
                        }
                        merged = true;
                        break;
                    }
                }
                if !merged {
                    if write != read {
                        self.memory.swap(write, read);
                    }
                    write += 1;
                }
            }
            self.memory.truncate(write);
            self.len = usize::from(self.first.is_some()) + self.memory.len();
            return Ok(self);
        }
        let mut seen: std::collections::HashMap<(usize, usize, usize), usize> =
            std::collections::HashMap::new();
        let mut kept: Vec<State> = Vec::with_capacity(self.len.min(LIVE_STATES));
        self.visit(file, |state| {
            if !is_capture_free(&state) {
                kept.push(state);
                return Ok(());
            }
            let key = (
                state.cursor,
                state.repetition_priority.len(),
                state.alternation_priority.len(),
            );
            if let Some(&idx) = seen.get(&key) {
                if state_better(&state, &kept[idx])? {
                    kept[idx] = state;
                }
            } else {
                let idx = kept.len();
                seen.insert(key, idx);
                kept.push(state);
            }
            Ok(())
        })?;
        let mut out = States::default();
        for state in kept {
            out.push(state, file)?;
        }
        Ok(out)
    }
    // Diagnostic matching uses a slice and can never spill.
    pub(crate) fn snapshot_states(self) -> Vec<State> {
        assert!(self.spill.is_none());
        match self.first {
            None => self.memory,
            Some(first) if self.memory.is_empty() => vec![first],
            Some(first) => {
                let mut all = Vec::with_capacity(1 + self.memory.len());
                all.push(first);
                all.extend(self.memory);
                all
            }
        }
    }
    fn store(writer: &mut BufWriter<File>, state: State) -> Result<(), BsedError> {
        serde_json::to_writer(&mut *writer, &StoredState::from_state(state))
            .map_err(|e| BsedError::Evaluation(e.to_string()))?;
        writer.write_all(b"\n").map_err(read_error)
    }
    pub(crate) fn push(&mut self, state: State, file: Option<&FileInput>) -> Result<(), BsedError> {
        if self.len >= MAX_STATES {
            return Err(BsedError::ResourceLimit {
                name: "matcher_steps",
                configured: MAX_STATES as u64,
                required: (self.len + 1) as u64,
            });
        }
        if self.spill.is_none() && self.first.is_none() && self.memory.is_empty() {
            self.first = Some(state);
            self.len = 1;
            return Ok(());
        }
        let in_mem = usize::from(self.first.is_some()) + self.memory.len();
        if self.spill.is_none() && in_mem >= LIVE_STATES && file.is_some() {
            let mut disk = BufWriter::new(tempfile::tempfile().map_err(read_error)?);
            if let Some(first) = self.first.take() {
                Self::store(&mut disk, first)?;
            }
            for s in self.memory.drain(..) {
                Self::store(&mut disk, s)?;
            }
            self.spill = Some(disk);
        }
        if let Some(disk) = &mut self.spill {
            Self::store(disk, state)?;
        } else {
            self.memory.push(state);
        }
        self.len += 1;
        Ok(())
    }
    pub(crate) fn append(
        &mut self,
        other: Self,
        file: Option<&FileInput>,
    ) -> Result<(), BsedError> {
        if self.is_empty() {
            *self = other;
            return Ok(());
        }
        if other.is_empty() {
            return Ok(());
        }
        other.visit(file, |s| self.push(s, file))
    }
    pub(crate) fn visit(
        self,
        file: Option<&FileInput>,
        mut f: impl FnMut(State) -> Result<(), BsedError>,
    ) -> Result<(), BsedError> {
        if let Some(writer) = self.spill {
            let input = file.ok_or(BsedError::Range)?;
            let mut disk = writer
                .into_inner()
                .map_err(|e| read_error(e.into_error()))?;
            disk.rewind().map_err(read_error)?;
            let mut reader = BufReader::new(disk);
            let mut line = Vec::new();
            while reader.read_until(b'\n', &mut line).map_err(read_error)? != 0 {
                let state: StoredState = serde_json::from_slice(&line)
                    .map_err(|e| BsedError::Evaluation(e.to_string()))?;
                f(state.state(&input.file))?;
                line.clear();
            }
        } else {
            if let Some(first) = self.first {
                f(first)?;
            }
            for s in self.memory {
                f(s)?;
            }
        }
        Ok(())
    }
}
