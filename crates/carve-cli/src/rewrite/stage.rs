//! Build a sparse output from ordered rewrite pieces. A lazy backing only
//! copies the baseline prefix once an emitted byte differs from it.
use std::{fs::File, io, ops::Range};

use crate::platform::io::{read_exact_at, write_all_at};
use anyhow::Result;
use carve_lang::RewritePiece;

use super::{
    EditFile,
    source::{BLOCK, Source},
};
use crate::files;

pub(super) enum Backing<'a> {
    Private,
    Spool(File),
    Output(&'a File),
    Original(&'a EditFile),
    Changed(&'a EditFile, files::StagedFile<'a>),
}

impl Backing<'_> {
    fn file(&self) -> Option<&File> {
        match self {
            Self::Output(file) => Some(file),
            Self::Changed(_, stage) => Some(stage.file()),
            Self::Spool(file) => Some(file),
            Self::Original(_) | Self::Private => None,
        }
    }
}

pub(super) struct Stage<'a> {
    baseline: &'a Source,
    source: &'a Source,
    dest: Backing<'a>,
    at: u64,
    pending: Vec<u8>,
    scratch: Vec<u8>,
    original: Vec<u8>,
    cached: Range<u64>,
}
impl<'a> Stage<'a> {
    pub(super) fn new(source: &'a Source, baseline: &'a Source, dest: Backing<'a>) -> Self {
        Self {
            baseline,
            source,
            dest,
            at: 0,
            pending: Vec::with_capacity(BLOCK),
            scratch: vec![0; BLOCK],
            original: Vec::new(),
            cached: 0..0,
        }
    }
    // Until the first differing byte the original file already contains our
    // entire output prefix. This also handles multiple resizing edits that cancel.
    fn materialize(&mut self) -> io::Result<()> {
        self.dest = match self.dest {
            Backing::Original(edit) => {
                Backing::Changed(edit, edit.stage().map_err(io::Error::other)?)
            }
            Backing::Private => Backing::Spool(tempfile::tempfile()?),
            _ => return Ok(()),
        };
        self.original.resize(BLOCK, 0);
        self.baseline
            .copy_range(0..self.at, self.dest.file().unwrap(), 0, &mut self.original)
            .map_err(io::Error::other)?;
        Ok(())
    }

    pub(super) fn finish(mut self) -> Result<Option<Source>> {
        self.flush()?;
        if self.at != self.baseline.len {
            self.materialize()?;
        }
        if let Some(file) = self.dest.file() {
            file.set_len(self.at)?;
        }
        self.source.recheck()?;
        match self.dest {
            Backing::Spool(file) => return Ok(Some(Source::temporary(file, self.at))),
            Backing::Private => (),
            Backing::Changed(edit, stage) => edit.publish(stage)?,
            Backing::Original(edit) => edit.check_current()?,
            Backing::Output(_) => (),
        }
        Ok(None)
    }

    fn flush(&mut self) -> io::Result<()> {
        if self.pending.is_empty() {
            return Ok(());
        }
        let end = self.end(self.pending.len() as u64)?;
        if self.dest.file().is_none() {
            let equal = if end <= self.baseline.len {
                self.original.resize(self.pending.len(), 0);
                read_exact_at(
                    &self.baseline.file,
                    self.baseline.origin + self.at,
                    &mut self.original,
                )?;
                self.pending == self.original
            } else {
                false
            };
            if !equal {
                self.materialize()?;
            }
        }
        if let Some(file) = self.dest.file()
            && self.pending.iter().any(|&v| v != 0)
        {
            write_all_at(file, self.at, &self.pending)?;
        }
        self.at = end;
        self.pending.clear();
        Ok(())
    }
    fn end(&self, n: u64) -> io::Result<u64> {
        self.at
            .checked_add(n)
            .ok_or_else(|| io::Error::other("patch output size overflow"))
    }

    fn span(&mut self, input: Option<u64>, len: u64) -> io::Result<()> {
        self.flush()?;
        let end = self.end(len)?;
        if self.dest.file().is_none()
            && (end > self.baseline.len
                || !self
                    .baseline
                    .same_range(self.at, input.map(|i| (self.source, i)), len)?)
        {
            self.materialize()?;
        }
        if let (Some(file), Some(start)) = (self.dest.file(), input) {
            self.cached = 0..0;
            self.source
                .copy_range(start..start + len, file, self.at, &mut self.scratch)
                .map_err(io::Error::other)?;
        }
        self.at = end;
        Ok(())
    }
    fn literal(&mut self, mut bytes: &[u8]) -> io::Result<()> {
        while !bytes.is_empty() {
            let n = bytes.len().min(BLOCK - self.pending.len());
            self.pending.extend_from_slice(&bytes[..n]);
            bytes = &bytes[n..];
            if self.pending.len() == BLOCK {
                self.flush()?;
            }
        }
        Ok(())
    }
    pub(super) fn piece(&mut self, piece: RewritePiece<'_>) -> io::Result<()> {
        match piece {
            RewritePiece::Repeat(bytes, count) => {
                if bytes.is_empty() || count == 0 {
                    return Ok(());
                }
                if count == 1 {
                    return self.literal(bytes);
                }
                let len = count
                    .checked_mul(bytes.len() as u64)
                    .ok_or_else(|| io::Error::other("patch output size overflow"))?;
                if len >= BLOCK as u64 && bytes.iter().all(|v| *v == 0) {
                    return self.span(None, len);
                }
                let batch = ((BLOCK / bytes.len()).max(1) as u64).min(count) as usize;
                let slab = bytes.repeat(batch);
                for _ in 0..count / batch as u64 {
                    self.literal(&slab)?;
                }
                self.literal(&slab[..(count % batch as u64) as usize * bytes.len()])
            }
            RewritePiece::Bytes(b) => self.literal(b),
            RewritePiece::Input(r) => {
                let len = r.end - r.start;
                if len == 0 {
                    return Ok(());
                }
                if len >= BLOCK as u64 {
                    return self.span(Some(r.start), len);
                }
                if !(self.cached.start <= r.start && r.end <= self.cached.end) {
                    let n = (self.source.len - r.start).min(BLOCK as u64) as usize;
                    read_exact_at(
                        &self.source.file,
                        self.source.origin + r.start,
                        &mut self.scratch[..n],
                    )?;
                    self.cached = r.start..r.start + n as u64;
                }
                let mut start = (r.start - self.cached.start) as usize;
                let end = start + len as usize;
                while start < end {
                    let n = (end - start).min(BLOCK - self.pending.len());
                    self.pending
                        .extend_from_slice(&self.scratch[start..start + n]);
                    start += n;
                    if self.pending.len() == BLOCK {
                        self.flush()?;
                    }
                }
                Ok(())
            }
        }
    }
}
