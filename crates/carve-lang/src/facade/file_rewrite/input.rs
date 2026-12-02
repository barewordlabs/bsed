use std::{
    cell::RefCell,
    collections::BTreeMap,
    fs::File,
    io::{self, Read},
    ops::Range,
    sync::Arc,
};

use crate::CarveError;
use crate::platform_io::{next_data_range, read_exact_at};

pub(super) const BLOCK: usize = 128 * 1024;

pub(crate) fn read_error(e: io::Error) -> CarveError {
    CarveError::Evaluation(format!("file rewrite I/O: {e}"))
}

/// A capture can be replayed, sliced, or compared without allocating its contents.
#[derive(Clone, Debug)]
pub(crate) struct FileSpan {
    pub(super) file: Arc<File>,
    pub(crate) at: u64,
    pub(crate) len: usize,
}

impl PartialEq for FileSpan {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.file, &other.file) && self.at == other.at && self.len == other.len
    }
}
impl Eq for FileSpan {}

impl FileSpan {
    pub(crate) fn slice(&self, range: Range<usize>) -> Option<Self> {
        (range.start <= range.end && range.end <= self.len).then(|| Self {
            file: self.file.clone(),
            at: self.at + range.start as u64,
            len: range.len(),
        })
    }

    pub(crate) fn equals_bytes(&self, bytes: &[u8]) -> Result<bool, CarveError> {
        if self.len != bytes.len() {
            return Ok(false);
        }
        let mut buf = vec![0; self.len.min(BLOCK)];
        let mut at = self.at;
        for part in bytes.chunks(BLOCK) {
            let out = &mut buf[..part.len()];
            read_exact_at(&self.file, at, out).map_err(read_error)?;
            if out != part {
                return Ok(false);
            }
            at += part.len() as u64;
        }
        Ok(true)
    }

    pub(crate) fn equals_span(&self, other: &Self) -> Result<bool, CarveError> {
        if self.len != other.len {
            return Ok(false);
        }
        if self == other {
            return Ok(true);
        }
        let n = self.len.min(BLOCK);
        let (mut a, mut b) = (vec![0; n], vec![0; n]);
        let mut at = 0;
        while at < self.len {
            let n = (self.len - at).min(BLOCK);
            read_exact_at(&self.file, self.at + at as u64, &mut a[..n]).map_err(read_error)?;
            read_exact_at(&other.file, other.at + at as u64, &mut b[..n]).map_err(read_error)?;
            if a[..n] != b[..n] {
                return Ok(false);
            }
            at += n;
        }
        Ok(true)
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct FileCaptures {
    pub(crate) bytes: BTreeMap<String, FileSpan>,
    pub(crate) arguments: BTreeMap<String, FileSpan>,
}

#[derive(Default)]
struct Page {
    start: usize,
    bytes: Vec<u8>,
}

pub(crate) struct FileInput {
    pub(crate) file: Arc<File>,
    pub(crate) origin: u64,
    pub(crate) len: usize,
    pub(super) histories: super::states::HistoryStore,
    page: RefCell<Page>,
}

impl FileInput {
    pub(super) fn new(file: File, origin: u64, len: usize) -> Self {
        Self {
            file: Arc::new(file),
            origin,
            len,
            histories: Default::default(),
            page: RefCell::new(Page::default()),
        }
    }
    pub(crate) fn span(&self, range: Range<usize>) -> FileSpan {
        FileSpan {
            file: self.file.clone(),
            at: self.origin + range.start as u64,
            len: range.len(),
        }
    }
    pub(crate) fn bytes<T>(
        &self,
        at: usize,
        n: usize,
        f: impl FnOnce(&[u8]) -> T,
    ) -> Result<T, CarveError> {
        let end = at
            .checked_add(n)
            .filter(|&e| e <= self.len)
            .ok_or(CarveError::Range)?;
        let mut page = self.page.borrow_mut();
        if at < page.start || end > page.start + page.bytes.len() {
            page.start = at;
            page.bytes.resize((self.len - at).min(BLOCK.max(n)), 0);
            read_exact_at(&self.file, self.origin + at as u64, &mut page.bytes)
                .map_err(read_error)?;
        }
        Ok(f(&page.bytes[at - page.start..end - page.start]))
    }
    pub(super) fn extent(&self, range: Range<usize>) -> Result<Option<Range<usize>>, CarveError> {
        Ok(next_data_range(
            &self.file,
            self.origin + range.start as u64..self.origin + range.end as u64,
        )
        .map_err(read_error)?
        .map(|r| (r.start - self.origin) as usize..(r.end - self.origin) as usize))
    }
    pub(crate) fn reader(&self, range: Range<usize>) -> impl Read + '_ {
        SpanReader {
            input: self,
            at: range.start,
            end: range.end,
        }
    }
}

pub(crate) struct SpanReader<'a> {
    pub(super) input: &'a FileInput,
    pub(super) at: usize,
    pub(super) end: usize,
}
impl Read for SpanReader<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = buf.len().min(self.end - self.at);
        read_exact_at(
            &self.input.file,
            self.input.origin + self.at as u64,
            &mut buf[..n],
        )?;
        self.at += n;
        Ok(n)
    }
}
