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

pub(super) struct WindowInput<R> {
    input: R,
    origin: u64,
    position: u64,
    length: Option<u64>,
    window: Range<u64>,
    saved: Vec<u8>,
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
        })
    }
}

impl<R: Read + Seek> WindowInput<R> {
    /// Use an already open file, whose logical byte zero may be partway through stdin.
    pub(super) fn seekable(mut input: R, origin: u64, length: u64) -> io::Result<Self> {
        input.seek(SeekFrom::Start(origin))?;
        Ok(Self {
            input,
            origin,
            position: 0,
            length: Some(length),
            window: 0..0,
            saved: Vec::new(),
        })
    }

    pub(super) fn length(&self) -> Option<u64> {
        self.length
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
        let remaining = end.saturating_sub(self.position);
        if self.length.is_some() {
            let size = usize::try_from(remaining).map_err(io::Error::other)?;
            self.saved
                .try_reserve_exact(size)
                .map_err(io::Error::other)?;
        }
        let read = (&mut self.input)
            .take(remaining)
            .read_to_end(&mut self.saved)?;
        self.position += read as u64;
        Ok(Some(std::mem::take(&mut self.saved)))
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
        let n = self.input.read(buf)?;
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
