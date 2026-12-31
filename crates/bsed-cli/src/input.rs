//! One handle for probing file headers and reading the requested window.
//! A pipe retains only the intersection of that window with bytes consumed by the probe.
use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom},
    ops::Range,
    path::Path,
};

use crate::files;
use anyhow::Result;

/// Maximum header prefix buffered from a non-seekable pipe to detect container
/// architecture and VMA mappings in O(1) RAM.
pub(super) const PIPE_HEADER_PREFIX_BYTES: usize = 256 * 1024;

pub(super) struct WindowInput<R> {
    input: R,
    origin: u64,
    position: u64,
    length: Option<u64>,
    window: Range<u64>,
    saved: Vec<u8>,
    prefill: Vec<u8>,
    prefill_pos: usize,
    prefill_eof: bool,
}

impl WindowInput<File> {
    pub(super) fn open(path: &Path, window: Range<u64>) -> Result<Self> {
        let (file, origin, length) = files::open_input(path)?;
        Ok(Self {
            input: file,
            origin,
            position: 0,
            length,
            window,
            saved: Vec::new(),
            prefill: Vec::new(),
            prefill_pos: 0,
            prefill_eof: false,
        })
    }

    /// Build a positional [`files::PreparedInput`] view when the underlying
    /// handle is seekable (regular file or redirected stdin), without moving
    /// its stream cursor.
    pub(super) fn try_prepared_view(&self) -> Option<files::PreparedInput> {
        let len = self.length?;
        let file = self.input.try_clone().ok()?;
        Some(files::PreparedInput::from_file(file, self.origin, len))
    }
}

impl<R: Read + Seek> WindowInput<R> {
    /// Use an already open file, whose logical byte zero may be partway through stdin.
    pub(super) fn seekable(input: R, origin: u64, length: u64) -> io::Result<Self> {
        Self::from_seekable(input, origin, length, 0..0)
    }

    pub(super) fn from_seekable(
        mut input: R,
        origin: u64,
        length: u64,
        window: Range<u64>,
    ) -> io::Result<Self> {
        input.seek(SeekFrom::Start(origin))?;
        Ok(Self {
            input,
            origin,
            position: 0,
            length: Some(length),
            window,
            saved: Vec::new(),
            prefill: Vec::new(),
            prefill_pos: 0,
            prefill_eof: false,
        })
    }

    pub(super) fn length(&self) -> Option<u64> {
        self.length
    }

    /// Buffer up to `max_bytes` from the start of a non-seekable pipe without
    /// advancing the logical stream cursor or dropping any bytes, returning
    /// `(prefix_bytes, reached_eof)`.
    pub(super) fn peek_pipe_prefix(&mut self, max_bytes: usize) -> io::Result<(&[u8], bool)> {
        if self.length.is_none()
            && self.position == 0
            && self.prefill.is_empty()
            && !self.prefill_eof
        {
            let mut buf = Vec::new();
            let mut scratch = [0u8; 8192];
            while buf.len() < max_bytes {
                let want = (max_bytes - buf.len()).min(scratch.len());
                match self.input.read(&mut scratch[..want]) {
                    Ok(0) => {
                        self.prefill_eof = true;
                        break;
                    }
                    Ok(n) => buf.extend_from_slice(&scratch[..n]),
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    Err(e) => return Err(e),
                }
            }
            self.prefill = buf;
            self.prefill_pos = 0;
        }
        Ok((&self.prefill[self.prefill_pos..], self.prefill_eof))
    }

    /// Advance a non-seekable pipe from its current logical position to
    /// `self.window.start`, passing every skipped chunk to `observe(offset, bytes)`
    /// so streaming container parsers can inspect later slice headers in O(1) RAM.
    pub(super) fn advance_to_window_observing(
        &mut self,
        mut observe: impl FnMut(u64, &[u8]),
    ) -> io::Result<()> {
        if self.length.is_some() || self.position >= self.window.start {
            return Ok(());
        }
        let mut scratch = [0u8; 8192];
        while self.position < self.window.start {
            let want = (self.window.start - self.position).min(scratch.len() as u64) as usize;
            let off = self.position;
            let n = self.read(&mut scratch[..want])?;
            if n == 0 {
                break;
            }
            observe(off, &scratch[..n]);
        }
        Ok(())
    }

    /// A probe can resolve an instruction width and narrow the initially requested window.
    pub(super) fn read_window(&mut self, end: u64) -> io::Result<Option<Vec<u8>>> {
        let end = end
            .min(self.window.end)
            .min(self.length.unwrap_or(u64::MAX));
        self.saved
            .truncate(usize::try_from(end.saturating_sub(self.window.start)).unwrap_or(usize::MAX));
        if self.length.is_some_and(|size| self.window.start > size) {
            return Ok(None);
        }
        if self.length.is_some() || self.position < self.window.start {
            match self.seek(SeekFrom::Start(self.window.start)) {
                Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => return Ok(None),
                result => {
                    result?;
                }
            }
        }
        let mut remaining = end.saturating_sub(self.position);
        if self.length.is_some() {
            let size = usize::try_from(remaining).map_err(io::Error::other)?;
            self.saved
                .try_reserve_exact(size)
                .map_err(io::Error::other)?;
        }
        if self.prefill_pos < self.prefill.len() && remaining > 0 {
            let avail = self.prefill.len() - self.prefill_pos;
            let take = avail.min(usize::try_from(remaining).unwrap_or(usize::MAX));
            self.saved
                .extend_from_slice(&self.prefill[self.prefill_pos..self.prefill_pos + take]);
            self.prefill_pos += take;
            self.position += take as u64;
            remaining -= take as u64;
            if self.prefill_pos >= self.prefill.len() {
                self.prefill = Vec::new();
                self.prefill_pos = 0;
            }
        }
        let read = (&mut self.input)
            .take(remaining)
            .read_to_end(&mut self.saved)?;
        self.position += read as u64;
        Ok(Some(std::mem::take(&mut self.saved)))
    }

    /// Consume the handle as a streaming reader over `window.start..end` without
    /// buffering the whole window into memory.
    pub(super) fn into_window_reader<'a>(mut self, end: u64) -> io::Result<Box<dyn Read + 'a>>
    where
        R: 'a,
    {
        let end = end
            .min(self.window.end)
            .min(self.length.unwrap_or(u64::MAX));
        if self.length.is_some_and(|size| self.window.start > size) || self.window.start >= end {
            return Ok(Box::new(io::empty()));
        }
        self.saved
            .truncate(usize::try_from(end.saturating_sub(self.window.start)).unwrap_or(usize::MAX));
        if self.length.is_some() || self.position < self.window.start {
            match self.seek(SeekFrom::Start(self.window.start)) {
                Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => {
                    return Ok(Box::new(io::empty()));
                }
                result => {
                    result?;
                }
            }
        }
        let tail_remaining = end.saturating_sub(self.position);
        let tail: Box<dyn Read + 'a> = if self.prefill_pos < self.prefill.len() {
            let rest = self.prefill.split_off(self.prefill_pos);
            Box::new(io::Cursor::new(rest).chain(self.input).take(tail_remaining))
        } else {
            Box::new(self.input.take(tail_remaining))
        };
        if self.saved.is_empty() {
            Ok(tail)
        } else {
            Ok(Box::new(io::Cursor::new(self.saved).chain(tail)))
        }
    }

    /// Offset previews record the original file size. A stream counts the tail without retaining it.
    pub(super) fn measure_length(&mut self) -> io::Result<u64> {
        if let Some(size) = self.length {
            return Ok(size);
        }
        io::copy(&mut *self, &mut io::sink())?;
        Ok(self.position)
    }
}

impl<R: Read> Read for WindowInput<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = if self.prefill_pos < self.prefill.len() {
            let avail = self.prefill.len() - self.prefill_pos;
            let take = avail.min(buf.len());
            buf[..take].copy_from_slice(&self.prefill[self.prefill_pos..self.prefill_pos + take]);
            self.prefill_pos += take;
            if self.prefill_pos >= self.prefill.len() {
                self.prefill = Vec::new();
                self.prefill_pos = 0;
            }
            take
        } else {
            self.input.read(buf)?
        };
        let before = self.position;
        self.position = before
            .checked_add(n as u64)
            .ok_or_else(|| io::Error::other("input offset overflow"))?;
        if self.length.is_none() {
            let lo = before.max(self.window.start);
            let hi = self.position.min(self.window.end);
            if lo < hi {
                self.saved
                    .extend_from_slice(&buf[(lo - before) as usize..(hi - before) as usize]);
            }
        }
        Ok(n)
    }
}

impl<R: Read + Seek> Seek for WindowInput<R> {
    fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
        let to = match from {
            SeekFrom::Start(at) => Some(at),
            SeekFrom::Current(delta) => self.position.checked_add_signed(delta),
            SeekFrom::End(delta) => self.length.and_then(|len| len.checked_add_signed(delta)),
        }
        .ok_or_else(|| io::Error::other("invalid header seek"))?;
        if to == self.position {
            return Ok(to);
        }
        if let Some(length) = self.length {
            if to > length {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
            self.input.seek(SeekFrom::Start(self.origin + to))?;
            self.position = to;
        } else {
            let skip = to
                .checked_sub(self.position)
                .ok_or_else(|| io::Error::other("backward seek on a pipe"))?;
            if io::copy(&mut self.take(skip), &mut io::sink())? != skip {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
        }
        Ok(to)
    }
    fn stream_position(&mut self) -> io::Result<u64> {
        Ok(self.position)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assembly::header;
    use std::cell::Cell;

    /// Any actual read outside the listed extents fails, including read-ahead.
    /// The gaps have no backing allocation.
    struct SparseFile<'a> {
        at: u64,
        spans: Vec<(u64, &'a [u8])>,
        bytes_read: &'a Cell<usize>,
    }

    impl Read for SparseFile<'_> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            let (base, bytes) = self
                .spans
                .iter()
                .find(|(base, bytes)| *base <= self.at && self.at < *base + bytes.len() as u64)
                .expect("read from an unrequested part of the file");
            let index = (self.at - base) as usize;
            buf.copy_from_slice(&bytes[index..index + buf.len()]);
            self.at += buf.len() as u64;
            self.bytes_read.set(self.bytes_read.get() + buf.len());
            Ok(buf.len())
        }
    }

    impl Seek for SparseFile<'_> {
        fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
            let SeekFrom::Start(at) = from else {
                panic!("expected absolute underlying seek")
            };
            self.at = at;
            Ok(at)
        }
    }

    fn check_reads(
        spans: Vec<(u64, &[u8])>,
        window: Range<u64>,
        expected: &[u8],
        arch: &str,
        count: usize,
        width: bool,
    ) {
        let bytes_read = Cell::new(0);
        let size = Some(1 << 30);
        let mut input = WindowInput {
            input: SparseFile {
                at: 0,
                spans,
                bytes_read: &bytes_read,
            },
            origin: 0,
            position: 0,
            length: size,
            window: window.clone(),
            saved: Vec::new(),
            prefill: Vec::new(),
            prefill_pos: 0,
            prefill_eof: false,
        };
        let hints = header::probe(&mut input, size, width).unwrap();
        assert_eq!(hints.names(window.clone()), [arch]);
        assert_eq!(input.read_window(window.end).unwrap().unwrap(), expected);
        assert_eq!(bytes_read.get(), count);
    }

    #[test]
    fn fat32_two_members_read_only_48_directory_bytes_and_four_search_bytes() {
        let offset = 1 << 27;
        let table: Vec<_> = [
            0xcafe_babe_u32,
            2,
            0x0100000c,
            0,
            offset,
            4096,
            12,
            0x01000007,
            3,
            2 * offset,
            4096,
            12,
        ]
        .into_iter()
        .flat_map(u32::to_be_bytes)
        .collect();
        let at = u64::from(offset) + 32;
        let opcode = [0x1f, 0x20, 3, 0xd5];
        check_reads(
            vec![(0, &table), (at, &opcode)],
            at..at + 4,
            &opcode,
            "arm64",
            52,
            false,
        );
    }

    #[test]
    fn pe_reads_dos_and_coff_headers_and_one_search_byte_across_sparse_gaps() {
        let mut dos = [0; 64];
        dos[..2].copy_from_slice(b"MZ");
        let signature = 1_u32 << 27;
        dos[60..].copy_from_slice(&signature.to_le_bytes());
        let mut coff = [0; 24];
        coff[..8].copy_from_slice(&[b'P', b'E', 0, 0, 0x64, 0x86, 1, 0]);
        let at = 1 << 20;
        check_reads(
            vec![(0, &dos), (u64::from(signature), &coff), (at, &[0x90])],
            at..at + 1,
            &[0x90],
            "x86_64",
            89,
            false,
        );
    }

    #[test]
    fn wasm_width_probe_skips_large_custom_section_and_stops_before_code() {
        let prefix = [0, 97, 115, 109, 1, 0, 0, 0, 0, 0x80, 0x80, 0x40]; // one MiB custom section
        let mem_at = prefix.len() as u64 + (1 << 20);
        let memory = [5, 3, 1, 4, 1];
        let at = 456;
        check_reads(
            vec![(0, &prefix), (mem_at, &memory), (at, &[1])],
            at..at + 1,
            &[1],
            "wasm64",
            prefix.len() + memory.len() + 1,
            true,
        );
    }
}
