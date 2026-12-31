//! Pinned, seekable input and sparse copying for standalone rewrites.
use crate::platform::{fsid, io as file_io};
use anyhow::{Context, Result, ensure};
use std::{
    fs::{File, Permissions},
    io::{self, Read, Seek, SeekFrom, Write},
    ops::Range,
    path::Path,
};

use super::{EditFile, output_permissions};
use crate::{args::Destination, files};

pub(super) const BLOCK: usize = 128 * 1024;

pub(super) struct Source {
    pub(super) file: File,
    pub(super) origin: u64,
    pub(super) len: u64,
    // A private spool is immutable. External regular files need a change check.
    stamp: Option<fsid::FileStamp>,
    pub(super) permissions: Option<Permissions>,
}

impl Source {
    pub(super) fn temporary(file: File, len: u64) -> Self {
        Self {
            file,
            len,
            origin: 0,
            stamp: None,
            permissions: None,
        }
    }

    fn regular(
        file: File,
        origin: u64,
        stamp: fsid::FileStamp,
        permissions: Option<Permissions>,
    ) -> Self {
        Self {
            file,
            origin,
            len: stamp.len.saturating_sub(origin),
            stamp: Some(stamp),
            permissions,
        }
    }

    fn open(path: &Path) -> Result<Self> {
        let (mut input, origin, length) = files::open_input(path)?;
        let stamp = if length.is_some() {
            match fsid::stamp(&input) {
                Ok(stamp) => Some(stamp),
                // A private spool also supports stdout on platforms without file stamps.
                Err(e) if e.kind() == io::ErrorKind::Unsupported => None,
                Err(e) => return Err(e.into()),
            }
        } else {
            None
        };
        let permissions = if files::stdin_path(path) {
            None
        } else {
            Some(output_permissions(input.metadata()?.permissions()))
        };
        let mut first = [0];
        let mut read = 0;
        if let Some(stamp) = stamp {
            // Procfs and similar virtual files can report zero bytes and still supply data.
            if stamp.len == 0 && origin == 0 {
                read = match input.read_exact(&mut first) {
                    Ok(()) => 1,
                    Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => 0,
                    Err(e) => return Err(e.into()),
                };
            }
            if read == 0 {
                return Ok(Self::regular(input, origin, stamp, permissions));
            }
        }
        // A later header can determine the width of an earlier edit. Keep a
        // seekable private copy until the entire stream and its size are known.
        let mut file = tempfile::tempfile().context("create temporary file for stream input")?;
        file.write_all(&first[..read])?;
        let len = io::copy(&mut input, &mut file)? + read as u64;
        let mut source = Self::temporary(file, len);
        source.permissions = permissions;
        Ok(source)
    }

    pub(super) fn recheck(&self) -> Result<()> {
        if let Some(stamp) = self.stamp {
            ensure!(
                fsid::stamp(&self.file)? == stamp,
                "input changed since it was opened"
            );
        }
        Ok(())
    }

    /// Copy only occupied extents into a new, empty stage. Offsets in `range`
    /// are logical input offsets, including for stdin redirected mid-file.
    pub(super) fn copy_range(
        &self,
        range: Range<u64>,
        dest: &File,
        dest_at: u64,
        buf: &mut [u8],
    ) -> Result<()> {
        let base = self.origin + range.start;
        let end = self.origin + range.end;
        let mut at = base;
        while let Some(extent) = file_io::next_data_range(&self.file, at..end)? {
            at = extent.start;
            while at < extent.end {
                let n = (extent.end - at).min(buf.len() as u64) as usize;
                let chunk = &mut buf[..n];
                file_io::read_exact_at(&self.file, at, chunk)?;
                // Also preserve long zero runs when the filesystem cannot report holes.
                if chunk.iter().any(|&b| b != 0) {
                    file_io::write_all_at(dest, dest_at + (at - base), chunk)?;
                }
                at += n as u64;
            }
        }
        Ok(())
    }

    /// Compare a logical input range against another range or an implicit
    /// zero run, skipping regions reported as holes on both sides.
    pub(super) fn same_range(
        &self,
        at: u64,
        input: Option<(&Source, u64)>,
        len: u64,
    ) -> io::Result<bool> {
        if input.is_some_and(|(other, start)| std::ptr::eq(other, self) && start == at) {
            return Ok(true);
        }
        let extent = |file: &File, origin: u64, offset: u64| -> io::Result<Range<u64>> {
            Ok(
                file_io::next_data_range(file, origin + offset..origin + len)?
                    .map_or(len..len, |r| r.start - origin..r.end - origin),
            )
        };
        let out = self.origin + at;
        let input = input.map(|(other, start)| (&other.file, other.origin + start));
        let (mut a, mut b) = (vec![0; BLOCK], vec![0; BLOCK]);
        let (mut src, mut dst) = (0..0, 0..0);
        let mut at = 0;
        while at < len {
            if at >= src.end {
                src = extent(&self.file, out, at)?;
            }
            if at >= dst.end {
                dst = match input {
                    Some((file, base)) => extent(file, base, at)?,
                    None => len..len,
                };
            }
            at = at.max(src.start.min(dst.start));
            if at == len {
                break;
            }
            let end = if src.start <= at { src.end } else { dst.end };
            while at < end {
                let n = (end - at).min(BLOCK as u64) as usize;
                file_io::read_exact_at(&self.file, out + at, &mut a[..n])?;
                if let Some((file, base)) = input {
                    file_io::read_exact_at(file, base + at, &mut b[..n])?;
                }
                if a[..n] != b[..n] {
                    return Ok(false);
                }
                at += n as u64;
            }
        }
        Ok(true)
    }

    pub(super) fn private(&self) -> bool {
        self.stamp.is_none()
    }
}

pub(super) fn with_prepared_source<T>(
    path: &Path,
    prepared: Option<files::PreparedInput>,
    editing: Option<EditFile>,
    dest: &Destination,
    action: impl FnOnce(&Source, Option<&EditFile>) -> Result<T>,
) -> Result<T> {
    let editing = match editing {
        Some(edit) => Some(edit),
        None => dest.in_place.then(|| EditFile::open(path)).transpose()?,
    };
    let source = if let Some(edit) = &editing {
        Source::regular(edit.file.try_clone()?, 0, edit.stamp, None)
    } else if let Some(prepared) = prepared {
        let permissions = if files::stdin_path(path) {
            None
        } else {
            prepared
                .file
                .metadata()
                .ok()
                .map(|m| output_permissions(m.permissions()))
        };
        if prepared.spooled {
            let mut src = Source::temporary(prepared.file, prepared.len);
            src.permissions = permissions;
            src
        } else {
            match fsid::stamp(&prepared.file) {
                Ok(stamp) => Source::regular(prepared.file, prepared.origin, stamp, permissions),
                Err(e) if e.kind() == io::ErrorKind::Unsupported => {
                    let mut src_file = prepared.file;
                    src_file.seek(SeekFrom::Start(prepared.origin))?;
                    let mut tmp =
                        tempfile::tempfile().context("create temporary file for stream input")?;
                    let len = io::copy(&mut src_file.take(prepared.len), &mut tmp)?;
                    let mut src = Source::temporary(tmp, len);
                    src.permissions = permissions;
                    src
                }
                Err(e) => return Err(e.into()),
            }
        }
    } else {
        Source::open(path)?
    };
    let result = action(&source, editing.as_ref());
    // Actual writes consume all of stdin, including a shared redirected descriptor.
    if files::stdin_path(path) && source.stamp.is_some() {
        (&source.file).seek(SeekFrom::Start(source.origin + source.len))?;
    }
    result
}
