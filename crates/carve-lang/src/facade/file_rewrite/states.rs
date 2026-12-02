//! Spill a matcher's live alternatives and long tie-breaking histories. A
//! candidate with many internal matches must not consume the whole scan's RAM.
use super::{FileCaptures, FileInput, FileSpan, read_error};
use crate::{CarveError, EngineCapture, State};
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
const LIVE_STATES: usize = 128;

#[derive(Default)]
pub(crate) struct HistoryStore(RefCell<Option<File>>);

impl HistoryStore {
    pub(super) fn reset(&self) {
        self.0.borrow_mut().take();
    }
    fn append(&self, previous: Option<u64>, values: &[u64]) -> Result<u64, CarveError> {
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
    fn load(&self, at: u64, into: &mut Vec<u64>) -> Result<Option<u64>, CarveError> {
        let slot = self.0.borrow();
        let mut record = [0; 8 * (HISTORY_BLOCK + 1)];
        crate::platform_io::read_exact_at(slot.as_ref().ok_or(CarveError::Range)?, at, &mut record)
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

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Priority {
    pub(crate) tail: Vec<u64>,
    last: Option<u64>,
    len: usize,
}
impl Priority {
    pub(crate) fn push(&mut self, value: u64, file: Option<&FileInput>) -> Result<(), CarveError> {
        if self.tail.len() == HISTORY_BLOCK
            && let Some(file) = file
        {
            self.last = Some(file.histories.append(self.last, &self.tail)?);
            self.tail.clear();
        }
        self.tail.push(value);
        self.len += 1;
        Ok(())
    }

    pub(crate) fn compare(&self, other: &Self, file: &FileInput) -> Result<Ordering, CarveError> {
        if self.last.is_none() && other.last.is_none() {
            return Ok(self.tail.cmp(&other.tail));
        }
        let mut a = self.clone();
        let mut b = other.clone();
        fn pop(p: &mut Priority, store: &HistoryStore) -> Result<u64, CarveError> {
            if p.tail.is_empty() {
                p.last = store.load(p.last.ok_or(CarveError::Range)?, &mut p.tail)?;
            }
            p.len -= 1;
            p.tail.pop().ok_or(CarveError::Range)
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
            if a.last == b.last && a.tail == b.tail {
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
            captures: s.captures,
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
            captures: self.captures,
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
    memory: Vec<State>,
    spill: Option<BufWriter<File>>,
}
impl FromIterator<State> for States {
    fn from_iter<I: IntoIterator<Item = State>>(states: I) -> Self {
        Self {
            memory: states.into_iter().collect(),
            spill: None,
        }
    }
}
impl States {
    pub(crate) fn one(state: State) -> Self {
        Self {
            memory: vec![state],
            spill: None,
        }
    }
    pub(crate) fn is_empty(&self) -> bool {
        self.spill.is_none() && self.memory.is_empty()
    }
    // Diagnostic matching uses a slice and can never spill.
    pub(crate) fn snapshot_states(self) -> Vec<State> {
        assert!(self.spill.is_none());
        self.memory
    }
    fn store(writer: &mut BufWriter<File>, state: State) -> Result<(), CarveError> {
        serde_json::to_writer(&mut *writer, &StoredState::from_state(state))
            .map_err(|e| CarveError::Evaluation(e.to_string()))?;
        writer.write_all(b"\n").map_err(read_error)
    }
    pub(crate) fn push(
        &mut self,
        state: State,
        file: Option<&FileInput>,
    ) -> Result<(), CarveError> {
        if self.spill.is_none() && self.memory.len() >= LIVE_STATES && file.is_some() {
            let mut disk = BufWriter::new(tempfile::tempfile().map_err(read_error)?);
            for s in self.memory.drain(..) {
                Self::store(&mut disk, s)?;
            }
            self.spill = Some(disk);
        }
        if let Some(disk) = &mut self.spill {
            Self::store(disk, state)
        } else {
            self.memory.push(state);
            Ok(())
        }
    }
    pub(crate) fn append(
        &mut self,
        other: Self,
        file: Option<&FileInput>,
    ) -> Result<(), CarveError> {
        if self.is_empty() {
            *self = other;
            return Ok(());
        }
        other.visit(file, |s| self.push(s, file))
    }
    pub(crate) fn visit(
        self,
        file: Option<&FileInput>,
        mut f: impl FnMut(State) -> Result<(), CarveError>,
    ) -> Result<(), CarveError> {
        if let Some(writer) = self.spill {
            let input = file.ok_or(CarveError::Range)?;
            let mut disk = writer
                .into_inner()
                .map_err(|e| read_error(e.into_error()))?;
            disk.rewind().map_err(read_error)?;
            let mut reader = BufReader::new(disk);
            let mut line = Vec::new();
            while reader.read_until(b'\n', &mut line).map_err(read_error)? != 0 {
                let state: StoredState = serde_json::from_slice(&line)
                    .map_err(|e| CarveError::Evaluation(e.to_string()))?;
                f(state.state(&input.file))?;
                line.clear();
            }
        } else {
            for s in self.memory {
                f(s)?;
            }
        }
        Ok(())
    }
}
